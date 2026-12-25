# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""Our `.ksy` → Python and C++ emitters.

These replace `kaitai-struct-compiler` (ksc, GPLv3, JVM) at build time. The
output keeps **ksc's public API**, so every consumer (the enrichment legs, the
cpp_verify dumpers, the Python harness and tests) compiles and runs unchanged:

  * Python: one `KaitaiStruct` subclass per type, nested as the `.ksy` nests
    them, CamelCase names, the same attributes, `@property` value instances,
    `IntEnum` enums resolved with `KaitaiStream.resolve_enum`, on the MIT
    `kaitaistruct` runtime.
  * C++11: one `kaitai::kstruct` subclass per type, `<name>_t` classes nested
    the same way, the same accessor names and types (`std::unique_ptr` owners,
    `kaitai::kstruct*` for a switch whose cases differ, `n_x` /
    `_is_null_x()` for an `if:` field, lazily memoized value instances), on the
    vendored MIT runtime in `runtime/cpp/`.

ksc stays an **independent check**, never a build step:
`harness/ksc_check.py` compiles the same specs with ksc (when it is installed)
and diffs our output against it field by field on every fixture, and diffs
the public C++ API.

Input is the Kaitai subset our specs use: the per-version profile
(`docs/ksy-profile.md`) plus what the five census-exempt framing specs need
(`_io.size`, a byte array's `.size` and `[i]`, enum members in expressions and
switch keys, root `params:`, `terminator` byte arrays, value instances with
`if:` / `enum:`). Anything else is **refused** (`EmitError`), never emitted
approximately. Output is deterministic.

Written from the published `.ksy` format documentation, the profile, the MIT
runtimes' public API, and the generated files' public interface that our
consumers already call. ksc's source is never read: the emitter is a
clean-room implementation.

    kaitai_emit.py --all             # regenerate generated/{py,cpp}
    kaitai_emit.py --check           # exit 1 if stale
    kaitai_emit.py --py SPEC.ksy     # print one module
    kaitai_emit.py --cpp SPEC.ksy    # print header + source
"""
from __future__ import annotations

import argparse
import sys
from dataclasses import dataclass, field
from pathlib import Path

import yaml

LIB = Path(__file__).resolve().parents[1]
if str(LIB) not in sys.path:
    sys.path.insert(0, str(LIB))

from diagspec import ksy_profile as prof  # noqa: E402

KSY_DIR = LIB / "ksy"
GEN_PY = LIB / "generated" / "py"
GEN_CPP = LIB / "generated" / "cpp"
EMITTER = "diagspec kaitai_emit"
EMITTER_VERSION = "1"
# The generated-file header names the spec by its path under the diagspec root
# (ksy/diag_0x1476.ksy) and says how to regenerate without naming a script path,
# so the same bytes are right in this tree and in the public carve.
# Line 1 of every generated file is its SPDX tag (the specs and the emitter are
# Apache-2.0, and so is what they generate).
REGEN_HINT = "Do not edit: change the .ksy and regenerate."
# The MIT runtimes the output is written against (`kaitaistruct` API_VERSION,
# C++ KAITAI_STRUCT_VERSION). Pinned with the vendored C++ runtime, the
# requirements.txt floor and the optional checker's ksc (test_bootstrap_and_runtime).
RUNTIME_VERSION = "0.11"
_RT_MAJOR, _RT_MINOR = (int(x) for x in RUNTIME_VERSION.split("."))

SEQ_KEYS = {"id", "type", "size", "size-eos", "repeat", "repeat-expr", "if", "contents",
            "enum", "encoding", "terminator", "consume", "include", "eos-error",
            "doc", "doc-ref"}
TYPE_KEYS = {"meta", "seq", "instances", "types", "enums", "doc", "doc-ref", "params"}
META_KEYS = {"id", "endian", "bit-endian", "title", "file-extension", "license",
             "encoding", "ks-version", "xref", "tags", "application"}
INSTANCE_KEYS = {"value", "if", "enum", "doc", "doc-ref"}
ENCODINGS = {"ASCII", "UTF-8"}


class EmitError(Exception):
    """The spec uses a construct these emitters don't translate."""


def _known(keys, allowed: set, where: str) -> None:
    bad = sorted(k for k in keys if k not in allowed and not str(k).startswith("-"))
    if bad:
        raise EmitError(f"{where}: unsupported key(s) {bad}")


# --------------------------------------------------------------------------
# Expressions: the profile grammar plus the exempt specs' postfix forms
#
# Extra AST nodes on top of `ksy_profile.parse_expr`'s:
#   ("io_size",)              `_io.size`
#   ("len", node)             `name.size` / `name.length` on a byte array
#   ("index", node, node)     `name[i]` on a byte array (an unsigned byte)
#   ("enum", enum, member)    `enum::member`
# --------------------------------------------------------------------------
class _Parser(prof._Parser):
    def primary(self):
        kind, v = self.take()
        if kind == "int":
            node = ("int", prof._int_literal(v))
        elif kind == "name" and v in ("true", "false"):
            node = ("bool", v == "true")
        elif kind == "name" and v == "_io":
            self.expect(".")
            k2, attr = self.take()
            if attr != "size":
                raise EmitError(f"`_io.{attr}`: only `_io.size` is supported")
            node = ("io_size",)
        elif kind == "name":
            if v.startswith("_"):
                raise EmitError(f"`{v}`: only `_io.size` reaches the parse context")
            if self.peek()[1] == "::":
                self.take()
                node = ("enum", v, self.take()[1])
            else:
                node = ("name", v)
        elif v == "(":
            node = self.ternary()
            self.expect(")")
        else:
            raise EmitError(f"unexpected {v or 'end of expression'!r}")
        while True:
            nxt = self.peek()[1]
            if nxt == ".":
                self.take()
                attr = self.take()[1]
                if attr not in ("size", "length") or node[0] != "name":
                    raise EmitError(f"`.{attr}`: only a byte array's `.size` is supported")
                node = ("len", node)
            elif nxt == "[":
                self.take()
                idx = self.ternary()
                self.expect("]")
                node = ("index", node, idx)
            elif nxt == "(":
                raise EmitError("method calls are not supported")
            else:
                return node

    def parse(self):
        node = self.ternary()
        if self.peek()[0] != "end":
            raise EmitError(f"unexpected {self.peek()[1]!r}")
        return node


def parse_expr(text):
    if isinstance(text, bool):
        return ("bool", text)
    if isinstance(text, int):
        return ("int", text)
    if not isinstance(text, str):
        raise EmitError(f"expression of YAML type {type(text).__name__}")
    try:
        return _Parser(text).parse()
    except prof.ProfileError as e:
        raise EmitError(f"{text!r}: {e.message}") from None


# --------------------------------------------------------------------------
# IR
# --------------------------------------------------------------------------
@dataclass
class TypeRef:
    name: str
    args: list = field(default_factory=list)       # ASTs


@dataclass
class Field:
    name: str
    kind: str          # prim | bits | bool | bytes | str | strz | user | switch | contents
    index: int = 0
    prim: str = ""     # u1..f8, without the endian suffix
    endian: str = ""   # resolved: le | be ("" for one-byte and bit types)
    bits: int = 0
    size: object = None
    size_eos: bool = False
    terminator: int | None = None
    include: bool = False
    consume: bool = True
    eos_error: bool = True
    repeat: str | None = None                      # None | expr | eos
    repeat_expr: object = None
    cond: object = None
    user: TypeRef | None = None
    switch_on: object = None
    cases: list = field(default_factory=list)      # [(key AST | None, TypeRef)]
    contents: bytes = b""
    enum: str | None = None
    encoding: str = ""

    @property
    def sized(self) -> bool:
        """A user / switch field read from its own substream."""
        return self.kind in ("user", "switch") and (self.size is not None or self.size_eos)


@dataclass
class Instance:
    name: str
    expr: object
    cond: object = None
    enum: str | None = None


@dataclass
class Param:
    name: str
    type: str          # u1.. | s1.. | bool


@dataclass
class TypeIR:
    name: str
    parent: TypeIR | None = None                   # the type this one is DEFINED in
    params: list[Param] = field(default_factory=list)
    fields: list[Field] = field(default_factory=list)
    instances: list[Instance] = field(default_factory=list)
    types: list[TypeIR] = field(default_factory=list)
    enums: dict[str, dict[int, str]] = field(default_factory=dict)
    path: str = ""                                 # "/types/foo" for validation messages

    @property
    def chain(self) -> list[TypeIR]:
        out, t = [], self
        while t is not None:
            out.append(t)
            t = t.parent
        return out[::-1]


@dataclass
class SpecIR:
    id: str
    endian: str
    root: TypeIR
    source: str

    def all_types(self) -> list[TypeIR]:
        out: list[TypeIR] = []

        def walk(t: TypeIR) -> None:
            out.append(t)
            for c in t.types:
                walk(c)
        walk(self.root)
        return out


def _contents_bytes(c) -> bytes:
    if isinstance(c, str):
        return c.encode("utf-8")
    if isinstance(c, int):
        return bytes([c & 0xFF])
    out = bytearray()
    for x in c:
        out += x.encode("utf-8") if isinstance(x, str) else bytes([int(x) & 0xFF])
    return bytes(out)


def _typeref(text: str) -> TypeRef:
    m = prof.CALL_RE.match(str(text))
    if not m:
        return TypeRef(str(text))
    return TypeRef(m.group(1), [parse_expr(a) for a in prof._split_args(m.group(2))])


def _field(attr: dict, index: int, meta: dict, where: str) -> Field:
    _known(attr, SEQ_KEYS, where)
    f = Field(name=str(attr["id"]), kind="", index=index)
    f.encoding = str(attr.get("encoding") or meta.get("encoding") or "")
    if "contents" in attr:
        if set(attr) - {"id", "contents", "doc", "doc-ref"}:
            raise EmitError(f"{where}: `contents:` with other keys")
        f.kind, f.contents = "contents", _contents_bytes(attr["contents"])
        return f
    if "size" in attr:
        f.size = parse_expr(attr["size"])
    f.size_eos = bool(attr.get("size-eos"))
    if "terminator" in attr:
        f.terminator = int(attr["terminator"])
        f.include = bool(attr.get("include", False))
        f.consume = bool(attr.get("consume", True))
        f.eos_error = bool(attr.get("eos-error", True))
    elif {"include", "consume", "eos-error"} & set(attr):
        raise EmitError(f"{where}: include / consume / eos-error without terminator")
    if attr.get("repeat"):
        f.repeat = attr["repeat"]
        if f.repeat == "expr":
            f.repeat_expr = parse_expr(attr["repeat-expr"])
        elif f.repeat != "eos":
            raise EmitError(f"{where}: repeat: {f.repeat}")
    if "if" in attr:
        f.cond = parse_expr(attr["if"])
    f.enum = attr.get("enum")
    t = attr.get("type")
    if t is None:
        f.kind = "bytes"
        if f.size is None and not f.size_eos and f.terminator is None:
            raise EmitError(f"{where}: byte array needs size:, size-eos: or terminator:")
    elif isinstance(t, dict):
        f.kind = "switch"
        f.switch_on = parse_expr(t["switch-on"])
        for key, target in t["cases"].items():
            k = None if key == "_" else parse_expr(key)
            f.cases.append((k, _typeref(target)))
        f.cases.sort(key=lambda c: c[0] is None)     # `_` last
    elif t == "strz":
        f.kind = "strz"
        if f.size is not None or f.size_eos or f.terminator is not None:
            raise EmitError(f"{where}: strz with size / terminator")
    elif t == "str":
        f.kind = "str"
    elif prof.INT_TYPE_RE.match(t) or prof.FLOAT_TYPE_RE.match(t):
        m = prof.INT_TYPE_RE.match(t) or prof.FLOAT_TYPE_RE.match(t)
        f.kind = "prim"
        f.prim = t[:2]
        width = int(t[1])
        suffix = m.group(m.lastindex) if m.lastindex and m.group(m.lastindex) in ("le", "be") else None
        f.endian = "" if width == 1 else (suffix or meta["endian"])
    elif prof.BIT_TYPE_RE.match(t):
        bm = prof.BIT_TYPE_RE.match(t)
        if bm.group(2):
            raise EmitError(f"{where}: {t}: only big-endian bit fields")
        n = int(bm.group(1))
        f.kind, f.bits = ("bool", 1) if n == 1 else ("bits", n)
    else:
        f.kind = "user"
        f.user = _typeref(t)
    if f.kind in ("str",) and f.size is None and not f.size_eos and f.terminator is None:
        raise EmitError(f"{where}: str needs size:, size-eos: or terminator:")
    if f.kind in ("str", "strz") and f.encoding not in ENCODINGS:
        raise EmitError(f"{where}: encoding {f.encoding!r}")
    return f


def build_ir(spec: dict, source: str) -> SpecIR:
    meta = spec.get("meta") or {}
    _known(meta, META_KEYS, "meta")
    if meta.get("imports"):
        raise EmitError("meta/imports")
    if meta.get("bit-endian", "be") != "be":
        raise EmitError("meta/bit-endian: only be")
    if meta.get("endian") not in ("le", "be"):
        raise EmitError("meta/endian must be le or be")

    def walk(body: dict, name: str, parent: TypeIR | None, path: str) -> TypeIR:
        _known(body, TYPE_KEYS, path or "/")
        t = TypeIR(name=name, parent=parent, path=path)
        for p in body.get("params") or []:
            ptype = str(p["type"])
            if ptype != "bool" and not prof.INT_TYPE_RE.match(ptype):
                raise EmitError(f"{path}/params/{p['id']}: type {ptype}")
            t.params.append(Param(str(p["id"]), ptype))
        t.fields = [_field(a, i, meta, f"{path}/seq/{i}")
                    for i, a in enumerate(body.get("seq") or [])]
        for iname, inst in (body.get("instances") or {}).items():
            if "value" not in inst:      # the specific reason before the generic key check
                raise EmitError(f"{path}/instances/{iname}: parse instances are not supported")
            _known(inst, INSTANCE_KEYS, f"{path}/instances/{iname}")
            t.instances.append(Instance(str(iname), parse_expr(inst["value"]),
                                        parse_expr(inst["if"]) if "if" in inst else None,
                                        inst.get("enum")))
        t.enums = {str(k): {int(n): str(v.get("id")) if isinstance(v, dict) else str(v)
                            for n, v in (e or {}).items()}
                   for k, e in (body.get("enums") or {}).items()}
        for sub_name, sub in (body.get("types") or {}).items():
            t.types.append(walk(sub, str(sub_name), t, f"{path}/types/{sub_name}"))
        return t

    root = walk(spec, str(meta["id"]), None, "")
    ir = SpecIR(id=str(meta["id"]), endian=meta["endian"], root=root, source=source)
    _resolve(ir)
    return ir


def lookup_type(t: TypeIR, name: str) -> TypeIR:
    """Kaitai resolves a type name in the referring type, then its ancestors."""
    for scope in reversed(t.chain):
        for c in scope.types:
            if c.name == name:
                return c
        if scope.parent is None and scope.name == name:
            return scope
    raise EmitError(f"type `{name}` not found from `{t.name}`")


def lookup_enum(t: TypeIR, name: str) -> tuple[TypeIR, dict[int, str]]:
    for scope in reversed(t.chain):
        if name in scope.enums:
            return scope, scope.enums[name]
    raise EmitError(f"enum `{name}` not found from `{t.name}`")


def _resolve(ir: SpecIR) -> None:
    """Fail early on dangling type / enum names, and on recursion through enums."""
    for t in ir.all_types():
        for f in t.fields:
            if f.user:
                lookup_type(t, f.user.name)
            for _, ref in f.cases:
                lookup_type(t, ref.name)
            if f.enum:
                if f.kind != "prim" or f.prim.startswith("f"):
                    raise EmitError(f"{t.name}.{f.name}: enum on a non-integer field")
                lookup_enum(t, f.enum)
        for i in t.instances:
            if i.enum:
                lookup_enum(t, i.enum)


def instantiators(ir: SpecIR) -> dict[int, set[int]]:
    """For each type (by id), the types that construct it. ksc's `_parent` type."""
    out: dict[int, set[int]] = {id(t): set() for t in ir.all_types()}
    for t in ir.all_types():
        for f in t.fields:
            refs = ([f.user] if f.user else []) + [r for _, r in f.cases]
            for r in refs:
                out[id(lookup_type(t, r.name))].add(id(t))
    return out


def load(path: Path) -> SpecIR:
    path = Path(path)
    try:
        rel = path.resolve().relative_to(LIB).as_posix()
    except ValueError:
        rel = path.name
    return build_ir(yaml.safe_load(path.read_text()), rel)


# --------------------------------------------------------------------------
# Symbol typing (shared by both targets)
# --------------------------------------------------------------------------
_CPP_PRIM = {"u1": "uint8_t", "u2": "uint16_t", "u4": "uint32_t", "u8": "uint64_t",
             "s1": "int8_t", "s2": "int16_t", "s4": "int32_t", "s8": "int64_t",
             "f4": "float", "f8": "double"}
_INT_RANK = {"bool": 0, "int8_t": 1, "uint8_t": 1, "int16_t": 2, "uint16_t": 2,
             "int32_t": 3, "uint32_t": 3, "int64_t": 4, "uint64_t": 4}


class Scope:
    """Names visible inside one type: seq fields, params, value instances."""

    def __init__(self, ir: SpecIR, t: TypeIR, cx: CppNames | None = None):
        self.ir = ir
        self.t = t
        self.cx = cx
        self.fields = {f.name: f for f in t.fields}
        self.params = {p.name: p for p in t.params}
        self.instances = {i.name: i for i in t.instances}
        self._itype: dict[str, str] = {}

    def kind(self, name: str) -> str:
        if name in self.fields:
            return "field"
        if name in self.params:
            return "param"
        if name in self.instances:
            return "instance"
        raise EmitError(f"{self.t.name}: unknown name `{name}`")

    # C++ types: what ksc's accessors return, which consumers already rely on.
    def cpp_type(self, name: str) -> str:
        k = self.kind(name)
        if k == "param":
            p = self.params[name]
            return "bool" if p.type == "bool" else _CPP_PRIM[p.type[:2]]
        if k == "field":
            return self.cx.field_value_type(self.t, self.fields[name])
        if name not in self._itype:
            self._itype[name] = "?"          # recursion guard
            i = self.instances[name]
            if i.enum:
                self._itype[name] = self.cx.enum_type(self.t, i.enum)
            else:
                self._itype[name] = self.expr_cpp_type(i.expr)
        if self._itype[name] == "?":
            raise EmitError(f"{self.t.name}: value instance `{name}` refers to itself")
        return self._itype[name]

    def expr_cpp_type(self, node) -> str:
        tag = node[0]
        if tag in ("bool", "cmp", "and", "or", "not"):
            return "bool"
        if tag == "int":
            return "int32_t" if prof.DOMAIN_LO <= node[1] <= prof.DOMAIN_HI else "int64_t"
        if tag == "name":
            return self.cpp_type(node[1])
        if tag == "enum":
            return self.cx.enum_type(self.t, node[1])
        if tag == "io_size":
            return "int32_t"
        if tag == "len":
            return "int32_t"
        if tag == "index":
            return "uint8_t"
        if tag == "neg":
            self.expr_cpp_type(node[1])      # typed first: resolves names, catches self-reference
            return self._arith(self._is_wide(node[1]))
        if tag == "bin":
            self.expr_cpp_type(node[2])
            self.expr_cpp_type(node[3])
            return self._arith(self._is_wide(node[2]), self._is_wide(node[3]))
        if tag == "tern":
            a, b = self.expr_cpp_type(node[2]), self.expr_cpp_type(node[3])
            if a == b:
                return a
            if a in _INT_RANK and b in _INT_RANK and "bool" not in (a, b):
                return self._arith(self._is_wide(node[2]), self._is_wide(node[3]))
            raise EmitError(f"{self.t.name}: ternary branches of types {a} / {b}")
        raise EmitError(f"unknown node {tag}")

    def _is_wide(self, node) -> bool:
        """Whether an operand is a real 64-bit integer, for `_arith`.

        The stored C++ type does not answer this. A bN field is stored as
        `uint64_t`, yet it holds at most 8 bits (the profile's `bits` rule) and
        ksc types arithmetic over one as `int32_t`: `(hi << 8) | lo` with a b4
        `hi` is `int32_t length()` in ksc's header. Widening on the stored type
        gave `int64_t` there, a public-API difference (found on 0xB8C0, the
        first spec with a bit field in a value instance). So a bN operand, and
        an instance or ternary that only passes one through, is not wide.
        """
        tag = node[0]
        if tag == "int":
            return not prof.DOMAIN_LO <= node[1] <= prof.DOMAIN_HI
        if tag == "name":
            k = self.kind(node[1])
            if k == "field":
                f = self.fields[node[1]]
                return f.kind == "prim" and not f.enum and f.prim in ("u8", "s8")
            if k == "param":
                return self.params[node[1]].type[:2] in ("u8", "s8")
            i = self.instances[node[1]]
            return False if i.enum else self._is_wide(i.expr)
        if tag == "neg":
            return self._is_wide(node[1])
        if tag in ("bin", "tern"):
            return self._is_wide(node[2]) or self._is_wide(node[3])
        return False

    @staticmethod
    def _arith(*wide: bool) -> str:
        """Kaitai integer arithmetic yields a signed 32-bit result, widened to
        64 bits when an operand is a real 64-bit integer (`_is_wide`)."""
        return "int64_t" if any(wide) else "int32_t"


# --------------------------------------------------------------------------
# Python
# --------------------------------------------------------------------------
def camel(name: str) -> str:
    return "".join(p[:1].upper() + p[1:] for p in str(name).split("_") if p)


PY_KEYWORDS = {"False", "None", "True", "and", "as", "assert", "async", "await", "break",
               "class", "continue", "def", "del", "elif", "else", "except", "finally", "for",
               "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or",
               "pass", "raise", "return", "try", "while", "with", "yield"}


def py_ident(n: str) -> str:
    if n in PY_KEYWORDS:
        raise EmitError(f"`{n}` is a Python keyword")
    return n


def py_class(t: TypeIR) -> str:
    return ".".join(camel(x.name) for x in t.chain)


def py_enum(ir: SpecIR, t: TypeIR, enum: str) -> str:
    owner, _ = lookup_enum(t, enum)
    return f"{py_class(owner)}.{camel(enum)}"


def py_bytes_lit(b: bytes) -> str:
    return 'b"' + "".join(f"\\x{x:02x}" for x in b) + '"'


_PY_OP = {"/": "//"}


def py_expr(node, sc: Scope) -> str:
    tag = node[0]
    if tag == "int":
        return str(node[1])
    if tag == "bool":
        return "True" if node[1] else "False"
    if tag == "name":
        return f"self.{py_ident(node[1])}"
    if tag == "enum":
        owner, members = lookup_enum(sc.t, node[1])
        if node[2] not in members.values():
            raise EmitError(f"enum {node[1]} has no member {node[2]}")
        return f"{py_class(owner)}.{camel(node[1])}.{node[2]}"
    if tag == "io_size":
        return "self._io.size()"
    if tag == "len":
        return f"len({py_expr(node[1], sc)})"
    if tag == "index":
        return f"{py_expr(node[1], sc)}[{py_expr(node[2], sc)}]"
    if tag == "neg":
        return f"(-{py_expr(node[1], sc)})"
    if tag == "not":
        return f"(not {py_expr(node[1], sc)})"
    if tag in ("and", "or"):
        return f"({py_expr(node[1], sc)} {tag} {py_expr(node[2], sc)})"
    if tag in ("bin", "cmp"):
        return f"({py_expr(node[2], sc)} {_PY_OP.get(node[1], node[1])} {py_expr(node[3], sc)})"
    if tag == "tern":
        return f"({py_expr(node[2], sc)} if {py_expr(node[1], sc)} else {py_expr(node[3], sc)})"
    raise EmitError(f"unknown node {tag}")


def _py_read_prim(f: Field) -> str:
    return f"self._io.read_{f.prim}{f.endian}()"


def _py_read_bytes(f: Field, sc: Scope) -> str:
    if f.terminator is not None:
        return (f"self._io.read_bytes_term({f.terminator}, {f.include}, {f.consume}, "
                f"{f.eos_error})")
    if f.size_eos:
        return "self._io.read_bytes_full()"
    return f"self._io.read_bytes({py_expr(f.size, sc)})"


class _PyEmitter:
    def __init__(self, ir: SpecIR):
        self.ir = ir
        self.lines: list[str] = []
        self.uses_enum = any(t.enums for t in ir.all_types())

    def w(self, depth: int, text: str = "") -> None:
        self.lines.append(("    " * depth + text) if text else "")

    def module(self) -> str:
        self.w(0, "# SPDX-License-Identifier: Apache-2.0")
        self.w(0, f"# {prof.COPYRIGHT}")
        self.w(0, f"# Generated by {EMITTER} v{EMITTER_VERSION} from {self.ir.source}.")
        self.w(0, f"# {REGEN_HINT}")
        self.w(0, "# type: ignore")
        self.w(0)
        self.w(0, "import kaitaistruct")
        self.w(0, "from kaitaistruct import KaitaiStruct, KaitaiStream, BytesIO")
        if self.uses_enum:
            self.w(0, "from enum import IntEnum")
        self.w(0)
        self.w(0)
        self.w(0, f"if getattr(kaitaistruct, 'API_VERSION', (0, 9)) < ({_RT_MAJOR}, {_RT_MINOR}):")
        self.w(1, f'raise Exception("Incompatible Kaitai Struct Python API: {RUNTIME_VERSION} or later '
                  f'is required, but you have %s" % (kaitaistruct.__version__))')
        self.w(0)
        self.type_(self.ir.root, 0)
        return "\n".join(self.lines).rstrip() + "\n"

    def type_(self, t: TypeIR, d: int) -> None:
        sc = Scope(self.ir, t)
        cls = camel(t.name)
        self.w(d, f"class {cls}(KaitaiStruct):")
        for ename, members in t.enums.items():
            self.w(d + 1)
            self.w(d + 1, f"class {camel(ename)}(IntEnum):")
            for n, m in sorted(members.items()):
                self.w(d + 2, f"{py_ident(m)} = {n}")
        self.w(d + 1)
        params = "".join(f"{py_ident(p.name)}, " for p in t.params)
        self.w(d + 1, f"def __init__(self, {params}_io, _parent=None, _root=None):")
        self.w(d + 2, f"super({py_class(t)}, self).__init__(_io)")
        self.w(d + 2, "self._parent = _parent")
        self.w(d + 2, "self._root = _root or self" if t.parent is None else "self._root = _root")
        for p in t.params:
            self.w(d + 2, f"self.{p.name} = {p.name}")
        self.w(d + 2, "self._read()")
        self.w(d + 1)
        self.w(d + 1, "def _read(self):")
        if not t.fields:
            self.w(d + 2, "pass")
        for f in t.fields:
            self.field(t, sc, f, d + 2)
        for i in t.instances:
            self.instance(t, sc, i, d + 1)
        for c in t.types:
            self.w(d + 1)
            self.type_(c, d + 1)
        self.w(d)

    def field(self, t: TypeIR, sc: Scope, f: Field, d: int) -> None:
        name = py_ident(f.name)
        if f.cond is not None:
            self.w(d, f"if {py_expr(f.cond, sc)}:")
            d += 1
        if f.kind == "contents":
            lit = py_bytes_lit(f.contents)
            self.w(d, f"self.{name} = self._io.read_bytes({len(f.contents)})")
            self.w(d, f"if not self.{name} == {lit}:")
            self.w(d + 1, f"raise kaitaistruct.ValidationNotEqualError({lit}, self.{name}, "
                          f'self._io, u"{t.path}/seq/{f.index}")')
            return
        if f.repeat is None:
            self.element(t, sc, f, d, lambda v: f"self.{name} = {v}",
                         lambda v: f"self._raw_{name} = {v}", f"self._raw_{name}")
            return
        self.w(d, f"self.{name} = []")
        if f.sized:
            self.w(d, f"self._raw_{name} = []")
        if f.repeat == "eos":           # no `_index` in the subset, so no counter
            self.w(d, "while not self._io.is_eof():")
        else:
            self.w(d, f"for i in range({py_expr(f.repeat_expr, sc)}):")
        self.element(t, sc, f, d + 1, lambda v: f"self.{name}.append({v})",
                     lambda v: f"self._raw_{name}.append({v})", f"self._raw_{name}[-1]")

    def element(self, t: TypeIR, sc: Scope, f: Field, d: int, put, put_raw, raw_ref: str) -> None:
        """Read one element of `f` and store it through `put(value_expr)`."""
        if f.kind == "prim":
            v = _py_read_prim(f)
            if f.enum:
                v = f"KaitaiStream.resolve_enum({py_enum(self.ir, t, f.enum)}, {v})"
            self.w(d, put(v))
        elif f.kind == "bits":
            self.w(d, put(f"self._io.read_bits_int_be({f.bits})"))
        elif f.kind == "bool":
            self.w(d, put("self._io.read_bits_int_be(1) != 0"))
        elif f.kind == "bytes":
            self.w(d, put(_py_read_bytes(f, sc)))
        elif f.kind == "str":
            self.w(d, put(f'({_py_read_bytes(f, sc)}).decode("{f.encoding}")'))
        elif f.kind == "strz":
            self.w(d, put(f'(self._io.read_bytes_term(0, False, True, True)).decode("{f.encoding}")'))
        elif f.kind == "user":
            self.user(t, sc, f, f.user, d, put, put_raw, raw_ref)
        elif f.kind == "switch":
            self.w(d, f"_on = {py_expr(f.switch_on, sc)}")
            first = True
            for key, ref in f.cases:
                if key is None:
                    if first:          # only `_`: unconditional
                        self.user(t, sc, f, ref, d, put, put_raw, raw_ref)
                        return
                    self.w(d, "else:")
                else:
                    self.w(d, f"{'if' if first else 'elif'} _on == {py_expr(key, sc)}:")
                first = False
                self.user(t, sc, f, ref, d + 1, put, put_raw, raw_ref)
        else:
            raise EmitError(f"field kind {f.kind}")

    def user(self, t: TypeIR, sc: Scope, f: Field, ref: TypeRef, d: int, put, put_raw,
             raw_ref: str) -> None:
        target = lookup_type(t, ref.name)
        args = "".join(f"{py_expr(a, sc)}, " for a in ref.args)
        if len(ref.args) != len(target.params):
            raise EmitError(f"{t.name}.{f.name}: {ref.name} takes {len(target.params)} args")
        io = "self._io"
        if f.sized:
            raw = "self._io.read_bytes_full()" if f.size_eos else \
                f"self._io.read_bytes({py_expr(f.size, sc)})"
            self.w(d, put_raw(raw))
            self.w(d, f"_io__raw_{f.name} = KaitaiStream(BytesIO({raw_ref}))")
            io = f"_io__raw_{f.name}"
        self.w(d, put(f"{py_class(target)}({args}{io}, self, self._root)"))

    def instance(self, t: TypeIR, sc: Scope, i: Instance, d: int) -> None:
        name = py_ident(i.name)
        self.w(d)
        self.w(d, "@property")
        self.w(d, f"def {name}(self):")
        self.w(d + 1, f"if hasattr(self, '_m_{name}'):")
        self.w(d + 2, f"return self._m_{name}")
        self.w(d + 1)
        v = py_expr(i.expr, sc)
        if i.enum:
            v = f"KaitaiStream.resolve_enum({py_enum(self.ir, t, i.enum)}, {v})"
        if i.cond is not None:
            self.w(d + 1, f"if {py_expr(i.cond, sc)}:")
            self.w(d + 2, f"self._m_{name} = {v}")
        else:
            self.w(d + 1, f"self._m_{name} = {v}")
        self.w(d + 1)
        self.w(d + 1, f"return getattr(self, '_m_{name}', None)")


def emit_py(ir: SpecIR) -> str:
    return _PyEmitter(ir).module()


# --------------------------------------------------------------------------
# C++11
# --------------------------------------------------------------------------
CPP_KEYWORDS = {
    "alignas", "alignof", "and", "and_eq", "asm", "auto", "bitand", "bitor", "bool", "break",
    "case", "catch", "char", "class", "compl", "const", "constexpr", "const_cast", "continue",
    "decltype", "default", "delete", "do", "double", "dynamic_cast", "else", "enum", "explicit",
    "export", "extern", "false", "float", "for", "friend", "goto", "if", "inline", "int", "long",
    "mutable", "namespace", "new", "noexcept", "not", "not_eq", "nullptr", "operator", "or",
    "or_eq", "private", "protected", "public", "register", "reinterpret_cast", "return",
    "short", "signed", "sizeof", "static", "static_assert", "static_cast", "struct", "switch",
    "template", "this", "thread_local", "throw", "true", "try", "typedef", "typeid", "typename",
    "union", "unsigned", "using", "virtual", "void", "volatile", "wchar_t", "while", "xor",
    "xor_eq",
}


def cpp_ident(n: str) -> str:
    if n in CPP_KEYWORDS:
        raise EmitError(f"`{n}` is a C++ keyword")
    return n


class CppNames:
    """C++ spellings of the spec's types, enums and fields."""

    def __init__(self, ir: SpecIR):
        self.ir = ir
        inst = instantiators(ir)
        by_id = {id(t): t for t in ir.all_types()}
        self.parent_of: dict[int, str] = {}
        for t in ir.all_types():
            users = inst[id(t)]
            if t.parent is not None and len(users) == 1:
                self.parent_of[id(t)] = self.cls(by_id[next(iter(users))]) + "*"
            else:
                self.parent_of[id(t)] = "kaitai::kstruct*"

    def cls(self, t: TypeIR) -> str:
        return "::".join(f"{x.name}_t" for x in t.chain)

    def enum_type(self, t: TypeIR, enum: str) -> str:
        owner, _ = lookup_enum(t, enum)
        return f"{self.cls(owner)}::{enum}_t"

    def enum_member(self, t: TypeIR, enum: str, member: str) -> str:
        owner, members = lookup_enum(t, enum)
        if member not in members.values():
            raise EmitError(f"enum {enum} has no member {member}")
        return f"{self.cls(owner)}::{enum.upper()}_{member.upper()}"

    def elem_type(self, t: TypeIR, f: Field) -> str:
        """The stored type of one element (`std::unique_ptr<...>` for structs)."""
        if f.kind == "prim":
            return self.enum_type(t, f.enum) if f.enum else _CPP_PRIM[f.prim]
        if f.kind == "bits":
            return "uint64_t"
        if f.kind == "bool":
            return "bool"
        if f.kind in ("bytes", "str", "strz", "contents"):
            return "std::string"
        return f"std::unique_ptr<{self.struct_type(t, f)}>"

    def struct_type(self, t: TypeIR, f: Field) -> str:
        if f.kind == "user":
            return self.cls(lookup_type(t, f.user.name))
        targets = {self.cls(lookup_type(t, r.name)) for _, r in f.cases}
        return targets.pop() if len(targets) == 1 else "kaitai::kstruct"

    def field_value_type(self, t: TypeIR, f: Field) -> str:
        """What the accessor returns."""
        if f.repeat:
            return f"std::vector<{self.elem_type(t, f)}>*"
        if f.kind in ("user", "switch"):
            return self.struct_type(t, f) + "*"
        return self.elem_type(t, f)


def cpp_int_lit(v: int) -> str:
    if prof.DOMAIN_LO <= v <= prof.DOMAIN_HI:
        return str(v)
    if 0 <= v <= 0xFFFF_FFFF:
        return f"{v}UL"
    return f"{v}LL"


def cpp_expr(node, sc: Scope) -> str:
    tag = node[0]
    if tag == "int":
        return cpp_int_lit(node[1])
    if tag == "bool":
        return "true" if node[1] else "false"
    if tag == "name":
        return f"{cpp_ident(node[1])}()"
    if tag == "enum":
        return sc.cx.enum_member(sc.t, node[1], node[2])
    if tag == "io_size":
        return "_io()->size()"
    if tag == "len":
        return f"{cpp_expr(node[1], sc)}.size()"
    if tag == "index":
        return f"static_cast<uint8_t>({cpp_expr(node[1], sc)}.at({cpp_expr(node[2], sc)}))"
    if tag == "neg":
        return f"(-{cpp_expr(node[1], sc)})"
    if tag == "not":
        return f"(!{cpp_expr(node[1], sc)})"
    if tag in ("and", "or"):
        return f"({cpp_expr(node[1], sc)} {'&&' if tag == 'and' else '||'} {cpp_expr(node[2], sc)})"
    if tag == "bin" and node[1] == "%":
        return f"kaitai::kstream::mod({cpp_expr(node[2], sc)}, {cpp_expr(node[3], sc)})"
    if tag in ("bin", "cmp"):
        return f"({cpp_expr(node[2], sc)} {node[1]} {cpp_expr(node[3], sc)})"
    if tag == "tern":
        return f"(({cpp_expr(node[1], sc)}) ? ({cpp_expr(node[2], sc)}) : ({cpp_expr(node[3], sc)}))"
    raise EmitError(f"unknown node {tag}")


def cpp_str_lit(b: bytes) -> str:
    return 'std::string("' + "".join(f"\\x{x:02X}" for x in b) + f'", {len(b)})'


class _CppEmitter:
    def __init__(self, ir: SpecIR):
        self.ir = ir
        self.cx = CppNames(ir)
        self.types = ir.all_types()

    # ---- header -----------------------------------------------------------
    def header(self) -> str:
        ir = self.ir
        L: list[str] = []
        L.append("// SPDX-License-Identifier: Apache-2.0")
        L.append(f"// {prof.COPYRIGHT}")
        L.append("#pragma once")
        L.append("")
        L.append(f"// Generated by {EMITTER} v{EMITTER_VERSION} from {ir.source}.")
        L.append(f"// {REGEN_HINT}")
        L.append("")
        L.append(f"class {ir.root.name}_t;")
        L.append("")
        L.append('#include "kaitai/kaitaistruct.h"')
        L.append("#include <stdint.h>")
        L.append("#include <memory>")
        if any(t.enums for t in self.types):
            L.append("#include <set>")
        if any(f.repeat for t in self.types for f in t.fields):
            L.append("#include <vector>")
        L.append("")
        L.append(f"#if KAITAI_STRUCT_VERSION < {_RT_MAJOR * 10**6 + _RT_MINOR * 10**3}L")
        L.append(f'#error "Incompatible Kaitai Struct C++/STL API: version {RUNTIME_VERSION} or later '
                 f'is required"')
        L.append("#endif")
        L.append("")
        self.class_decl(ir.root, 0, L)
        return "\n".join(L) + "\n"

    def class_decl(self, t: TypeIR, d: int, L: list[str]) -> None:
        cx = self.cx
        sc = Scope(self.ir, t, cx)
        ind = "    " * d
        name = f"{t.name}_t"
        L.append(f"{ind}class {name} : public kaitai::kstruct {{")
        L.append("")
        L.append(f"{ind}public:")
        for c in t.types:
            L.append(f"{ind}    class {c.name}_t;")
        for ename, members in t.enums.items():
            L.append("")
            L.append(f"{ind}    enum {ename}_t {{")
            items = sorted(members.items())
            for k, (n, m) in enumerate(items):
                comma = "," if k < len(items) - 1 else ""
                L.append(f"{ind}        {ename.upper()}_{m.upper()} = {cpp_int_lit(n)}{comma}")
            L.append(f"{ind}    }};")
            L.append(f"{ind}    static bool _is_defined_{ename}_t({ename}_t v);")
            L.append("")
            L.append(f"{ind}private:")
            L.append(f"{ind}    static const std::set<{ename}_t> _values_{ename}_t;")
            L.append("")
            L.append(f"{ind}public:")
        L.append("")
        params = "".join(f"{self.param_type(p)} p_{p.name}, " for p in t.params)
        L.append(f"{ind}    {name}({params}kaitai::kstream* p__io, "
                 f"{cx.parent_of[id(t)]} p__parent = nullptr, "
                 f"{self.ir.root.name}_t* p__root = nullptr);")
        L.append("")
        L.append(f"{ind}private:")
        L.append(f"{ind}    void _read();")
        L.append("")
        L.append(f"{ind}public:")
        L.append(f"{ind}    ~{name}();")
        for c in t.types:
            L.append("")
            self.class_decl(c, d + 1, L)
        for i in t.instances:
            ty = sc.cpp_type(i.name)
            L.append("")
            L.append(f"{ind}private:")
            L.append(f"{ind}    bool f_{i.name};")
            L.append(f"{ind}    {ty} m_{i.name};")
            if i.cond is not None:
                L.append(f"{ind}    bool n_{i.name};")
                L.append("")
                L.append(f"{ind}public:")
                L.append(f"{ind}    bool _is_null_{i.name}() {{ {i.name}(); return n_{i.name}; }};")
            L.append("")
            L.append(f"{ind}public:")
            L.append(f"{ind}    {ty} {cpp_ident(i.name)}();")
        L.append("")
        L.append(f"{ind}private:")
        acc: list[str] = []
        for f in t.fields:
            n = cpp_ident(f.name)
            if f.repeat:
                L.append(f"{ind}    std::unique_ptr<std::vector<{cx.elem_type(t, f)}>> m_{n};")
                acc.append(f"{cx.field_value_type(t, f)} {n}() const {{ return m_{n}.get(); }}")
            elif f.kind in ("user", "switch"):
                L.append(f"{ind}    std::unique_ptr<{cx.struct_type(t, f)}> m_{n};")
                acc.append(f"{cx.field_value_type(t, f)} {n}() const {{ return m_{n}.get(); }}")
            else:
                ty = cx.elem_type(t, f)
                L.append(f"{ind}    {ty} m_{n};")
                acc.append(f"{ty} {n}() const {{ return m_{n}; }}")
            if f.cond is not None:
                L.append(f"{ind}    bool n_{n};")
                L.append("")
                L.append(f"{ind}public:")
                L.append(f"{ind}    bool _is_null_{n}() {{ {n}(); return n_{n}; }};")
                if f.sized:      # the raw bytes are present exactly when the field is
                    L.append(f"{ind}    bool _is_null__raw_{n}() {{ return n_{n}; }};")
                L.append("")
                L.append(f"{ind}private:")
        for p in t.params:
            L.append(f"{ind}    {self.param_type(p)} m_{p.name};")
            acc.append(f"{self.param_type(p)} {cpp_ident(p.name)}() const {{ return m_{p.name}; }}")
        L.append(f"{ind}    {self.ir.root.name}_t* m__root;")
        L.append(f"{ind}    {cx.parent_of[id(t)]} m__parent;")
        acc.append(f"{self.ir.root.name}_t* _root() const {{ return m__root; }}")
        acc.append(f"{cx.parent_of[id(t)]} _parent() const {{ return m__parent; }}")
        for f in t.fields:
            if not f.sized:
                continue
            n = f.name
            if f.repeat:
                L.append(f"{ind}    std::unique_ptr<std::vector<std::string>> m__raw_{n};")
                L.append(f"{ind}    std::unique_ptr<std::vector<std::unique_ptr<kaitai::kstream>>> "
                         f"m__io__raw_{n};")
                acc.append(f"std::vector<std::string>* _raw_{n}() const "
                           f"{{ return m__raw_{n}.get(); }}")
                acc.append(f"std::vector<std::unique_ptr<kaitai::kstream>>* _io__raw_{n}() const "
                           f"{{ return m__io__raw_{n}.get(); }}")
            else:
                L.append(f"{ind}    std::string m__raw_{n};")
                L.append(f"{ind}    std::unique_ptr<kaitai::kstream> m__io__raw_{n};")
                acc.append(f"std::string _raw_{n}() const {{ return m__raw_{n}; }}")
                acc.append(f"kaitai::kstream* _io__raw_{n}() const {{ return m__io__raw_{n}.get(); }}")
        L.append("")
        L.append(f"{ind}public:")
        for a in acc:
            L.append(f"{ind}    {a}")
        L.append(f"{ind}}};")

    @staticmethod
    def param_type(p: Param) -> str:
        return "bool" if p.type == "bool" else _CPP_PRIM[p.type[:2]]

    # ---- source -----------------------------------------------------------
    def source(self) -> str:
        ir = self.ir
        L: list[str] = []
        L.append("// SPDX-License-Identifier: Apache-2.0")
        L.append(f"// {prof.COPYRIGHT}")
        L.append(f"// Generated by {EMITTER} v{EMITTER_VERSION} from {ir.source}.")
        L.append(f"// {REGEN_HINT}")
        L.append("")
        L.append(f'#include "{ir.id}.h"')
        if any(f.kind == "contents" for t in self.types for f in t.fields):
            L.append('#include "kaitai/exceptions.h"')
        if any(f.terminator is not None and not f.eos_error
               for t in self.types for f in t.fields):
            L.extend(_CPP_EOS_OK_HELPER_SRC)
        for t in self.types:
            for ename, members in t.enums.items():
                q = self.cx.cls(t)
                L.append("")
                L.append(f"const std::set<{q}::{ename}_t> {q}::_values_{ename}_t{{")
                for n, m in sorted(members.items()):
                    L.append(f"    {q}::{ename.upper()}_{m.upper()},")
                L.append("};")
                L.append(f"bool {q}::_is_defined_{ename}_t({q}::{ename}_t v) {{")
                L.append(f"    return {q}::_values_{ename}_t.find(v) != "
                         f"{q}::_values_{ename}_t.end();")
                L.append("}")
        for t in self.types:
            self.class_def(t, L)
        return "\n".join(L) + "\n"

    def class_def(self, t: TypeIR, L: list[str]) -> None:
        cx = self.cx
        sc = Scope(self.ir, t, cx)
        q = cx.cls(t)
        name = f"{t.name}_t"
        root = f"{self.ir.root.name}_t"
        params = "".join(f"{self.param_type(p)} p_{p.name}, " for p in t.params)
        L.append("")
        L.append(f"{q}::{name}({params}kaitai::kstream* p__io, {cx.parent_of[id(t)]} p__parent, "
                 f"{root}* p__root) : kaitai::kstruct(p__io) {{")
        L.append("    m__parent = p__parent;")
        L.append("    m__root = p__root ? p__root : this;" if t.parent is None else
                 "    m__root = p__root;")
        for p in t.params:
            L.append(f"    m_{p.name} = p_{p.name};")
        for i in t.instances:
            L.append(f"    f_{i.name} = false;")
        L.append("    _read();")
        L.append("}")
        L.append("")
        L.append(f"void {q}::_read() {{")
        prev_bits = False
        for f in t.fields:
            is_bits = f.kind in ("bits", "bool")
            if prev_bits and not is_bits:
                L.append("    m__io->align_to_byte();")
            prev_bits = is_bits
            self.field(t, sc, f, 1, L)
        L.append("}")
        L.append("")
        L.append(f"{q}::~{name}() {{")
        L.append("}")
        for i in t.instances:
            ty = sc.cpp_type(i.name)
            n = i.name
            L.append("")
            L.append(f"{ty} {q}::{n}() {{")
            L.append(f"    if (f_{n})")
            L.append(f"        return m_{n};")
            L.append(f"    f_{n} = true;")
            v = cpp_expr(i.expr, sc)
            if i.enum:
                v = f"static_cast<{ty}>({v})"
            if i.cond is not None:
                L.append(f"    n_{n} = true;")
                L.append(f"    if ({cpp_expr(i.cond, sc)}) {{")
                L.append(f"        n_{n} = false;")
                L.append(f"        m_{n} = {v};")
                L.append("    }")
            else:
                L.append(f"    m_{n} = {v};")
            L.append(f"    return m_{n};")
            L.append("}")

    def field(self, t: TypeIR, sc: Scope, f: Field, d: int, L: list[str]) -> None:
        cx = self.cx
        n = cpp_ident(f.name)
        ind = "    " * d
        if f.cond is not None:
            L.append(f"{ind}n_{n} = true;")
            L.append(f"{ind}if ({cpp_expr(f.cond, sc)}) {{")
            L.append(f"{ind}    n_{n} = false;")
            d += 1
            ind = "    " * d
        if f.kind == "contents":
            lit = cpp_str_lit(f.contents)
            L.append(f"{ind}m_{n} = m__io->read_bytes({len(f.contents)});")
            L.append(f"{ind}if (!(m_{n} == {lit})) {{")
            L.append(f"{ind}    throw kaitai::validation_not_equal_error<std::string>({lit}, m_{n}, "
                     f'm__io, std::string("{t.path}/seq/{f.index}"));')
            L.append(f"{ind}}}")
        elif f.repeat is None:
            self.element(t, sc, f, d, L, lambda v: f"m_{n} = {v};",
                         lambda v: f"m__raw_{n} = {v};", f"m__raw_{n}",
                         lambda s: f"m__io__raw_{n} = std::unique_ptr<kaitai::kstream>("
                                   f"new kaitai::kstream({s}));", f"m__io__raw_{n}.get()")
        else:
            elem = cx.elem_type(t, f)
            L.append(f"{ind}m_{n} = std::unique_ptr<std::vector<{elem}>>(new std::vector<{elem}>());")
            if f.sized:
                L.append(f"{ind}m__raw_{n} = std::unique_ptr<std::vector<std::string>>("
                         f"new std::vector<std::string>());")
                L.append(f"{ind}m__io__raw_{n} = std::unique_ptr<std::vector<std::unique_ptr<"
                         f"kaitai::kstream>>>(new std::vector<std::unique_ptr<kaitai::kstream>>());")
            if f.repeat == "eos":       # no `_index` in the subset, so no counter
                L.append(f"{ind}while (!m__io->is_eof()) {{")
                inner = d + 1
            else:
                L.append(f"{ind}const int l_{n} = {cpp_expr(f.repeat_expr, sc)};")
                L.append(f"{ind}for (int i = 0; i < l_{n}; i++) {{")
                inner = d + 1
            # push_back(<prvalue>), no std::move: every value here is a temporary
            # (a unique_ptr(new T(...)), a read_*() result, a bytes_to_str()), and
            # std::move around a prvalue only defeats copy elision. clang 19 and
            # Apple clang 21 reject that under -Wall -Werror (-Wpessimizing-move);
            # g++ does not, which is why the g++ leg alone read green.
            self.element(t, sc, f, inner, L, lambda v: f"m_{n}->push_back({v});",
                         lambda v: f"m__raw_{n}->push_back({v});",
                         f"m__raw_{n}->at(m__raw_{n}->size() - 1)",
                         lambda s: f"m__io__raw_{n}->emplace_back(new kaitai::kstream({s}));",
                         f"m__io__raw_{n}->back().get()")
            L.append(f"{ind}}}")
        if f.cond is not None:
            L.append(f"{'    ' * (d - 1)}}}")

    def _read_bytes(self, f: Field, sc: Scope) -> str:
        if f.terminator is not None:
            b = lambda x: "true" if x else "false"  # noqa: E731
            if not f.eos_error:
                # The runtime's own eos_error=false path throws at EOF.
                return (f"{_CPP_EOS_OK_HELPER}(m__io, {f.terminator}, {b(f.include)}, "
                        f"{b(f.consume)})")
            return (f"m__io->read_bytes_term({f.terminator}, {b(f.include)}, {b(f.consume)}, "
                    f"{b(f.eos_error)})")
        if f.size_eos:
            return "m__io->read_bytes_full()"
        return f"m__io->read_bytes({cpp_expr(f.size, sc)})"

    def element(self, t, sc, f, d, L, put, put_raw, raw_ref, put_io, io_ref) -> None:
        ind = "    " * d
        cx = self.cx
        if f.kind == "prim":
            v = f"m__io->read_{f.prim}{f.endian}()"
            if f.enum:
                v = f"static_cast<{cx.enum_type(t, f.enum)}>({v})"
            L.append(ind + put(v))
        elif f.kind == "bits":
            L.append(ind + put(f"m__io->read_bits_int_be({f.bits})"))
        elif f.kind == "bool":
            L.append(ind + put("m__io->read_bits_int_be(1)"))
        elif f.kind == "bytes":
            L.append(ind + put(self._read_bytes(f, sc)))
        elif f.kind == "str":
            L.append(ind + put(f'kaitai::kstream::bytes_to_str({self._read_bytes(f, sc)}, '
                               f'"{f.encoding}")'))
        elif f.kind == "strz":
            L.append(ind + put(f'kaitai::kstream::bytes_to_str(m__io->read_bytes_term(0, false, '
                               f'true, true), "{f.encoding}")'))
        elif f.kind == "user":
            self.user(t, sc, f, f.user, d, L, put, put_raw, raw_ref, put_io, io_ref)
        elif f.kind == "switch":
            only_default = len(f.cases) == 1 and f.cases[0][0] is None
            if only_default:
                self.user(t, sc, f, f.cases[0][1], d, L, put, put_raw, raw_ref, put_io, io_ref)
                return
            L.append(f"{ind}switch ({cpp_expr(f.switch_on, sc)}) {{")
            for key, ref in f.cases:
                L.append(f"{ind}case {cpp_expr(key, sc)}: {{" if key is not None
                         else f"{ind}default: {{")
                self.user(t, sc, f, ref, d + 1, L, put, put_raw, raw_ref, put_io, io_ref)
                L.append(f"{ind}    break;")
                L.append(f"{ind}}}")
            L.append(f"{ind}}}")
        else:
            raise EmitError(f"field kind {f.kind}")

    def user(self, t, sc, f, ref, d, L, put, put_raw, raw_ref, put_io, io_ref) -> None:
        ind = "    " * d
        target = lookup_type(t, ref.name)
        if len(ref.args) != len(target.params):
            raise EmitError(f"{t.name}.{f.name}: {ref.name} takes {len(target.params)} args")
        args = "".join(f"{cpp_expr(a, sc)}, " for a in ref.args)
        io = "m__io"
        if f.sized:
            raw = "m__io->read_bytes_full()" if f.size_eos else \
                f"m__io->read_bytes({cpp_expr(f.size, sc)})"
            L.append(ind + put_raw(raw))
            L.append(ind + put_io(raw_ref))
            io = io_ref
        cls = self.cx.cls(target)
        L.append(ind + put(f"std::unique_ptr<{cls}>(new {cls}({args}{io}, this, m__root))"))


# kaitai::kstream::read_bytes_term(term, include, consume, eos_error=false)
# throws `basic_ios::clear: iostream error` at end of stream instead of returning
# the tail. kstream::init() arms eofbit in the exception mask, so std::getline
# raises the moment it reaches EOF, before the runtime's eos_error branch runs.
# The vendored MIT runtime stays untouched. A spec with an `eos-error: false`
# terminator gets this file-local reader instead. It counts down the bytes left,
# so it never reads past the end: read_u1() on the last byte does not set eofbit.
# The result is what the Python runtime returns. ksc's C++ still throws here;
# harness/ksc_check.py records that as an expected difference.
_CPP_EOS_OK_HELPER = "diagspec_read_bytes_term_eos_ok"
_CPP_EOS_OK_HELPER_SRC = [
    "",
    "namespace {",
    "// The unterminated tail of an `eos-error: false` terminator, as the Python",
    "// runtime returns it. kstream::read_bytes_term throws at EOF here.",
    f"std::string {_CPP_EOS_OK_HELPER}(kaitai::kstream* io, char term, bool include, "
    "bool consume) {",
    "    std::string result;",
    "    uint64_t left = io->size() - io->pos();",
    "    while (left > 0) {",
    "        --left;",
    "        const char c = static_cast<char>(io->read_u1());",
    "        if (c == term) {",
    "            if (include)",
    "                result.push_back(c);",
    "            if (!consume)",
    "                io->seek(io->pos() - 1);",
    "            return result;",
    "        }",
    "        result.push_back(c);",
    "    }",
    "    return result;",
    "}",
    "}  // namespace",
]


def emit_cpp(ir: SpecIR) -> tuple[str, str]:
    e = _CppEmitter(ir)
    return e.header(), e.source()


# --------------------------------------------------------------------------
# Driver
# --------------------------------------------------------------------------
def all_ksys() -> list[Path]:
    return sorted(KSY_DIR.glob("*.ksy")) + sorted((KSY_DIR / "framing").glob("*.ksy"))


def render(ksy: Path) -> dict[Path, str]:
    """Every output file for one spec, keyed by its path under generated/."""
    ir = load(ksy)
    h, cpp = emit_cpp(ir)
    return {GEN_PY / f"{ir.id}.py": emit_py(ir),
            GEN_CPP / f"{ir.id}.h": h,
            GEN_CPP / f"{ir.id}.cpp": cpp}


def write_all(ksys: list[Path] | None = None) -> list[Path]:
    written = []
    for ksy in ksys or all_ksys():
        for path, text in render(ksy).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.exists() or path.read_text() != text:
                path.write_text(text)
                written.append(path)
    return written


def stale(ksys: list[Path] | None = None) -> list[Path]:
    out = []
    for ksy in ksys or all_ksys():
        for path, text in render(ksy).items():
            if not path.exists() or path.read_text() != text:
                out.append(path)
    return out


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--all", action="store_true", help="regenerate generated/py and generated/cpp")
    g.add_argument("--check", action="store_true", help="exit 1 if any generated file is stale")
    g.add_argument("--py", type=Path, metavar="SPEC", help="print one spec's Python")
    g.add_argument("--cpp", type=Path, metavar="SPEC", help="print one spec's C++ header + source")
    args = ap.parse_args(argv)
    if args.py:
        sys.stdout.write(emit_py(load(args.py)))
        return 0
    if args.cpp:
        h, c = emit_cpp(load(args.cpp))
        sys.stdout.write(h + "\n" + c)
        return 0
    prof.require_specs(all_ksys(), KSY_DIR, "diagspec-emit")
    if args.check:
        bad = stale()
        for p in bad:
            print(f"STALE {p.relative_to(LIB)}")
        print(f"{'FAIL' if bad else 'OK'}: {len(bad)} stale file(s) over {len(all_ksys())} specs")
        return 1 if bad else 0
    written = write_all()
    print(f"OK: {len(all_ksys())} specs, {len(written)} file(s) rewritten")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
