# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""Our `.ksy` → deku-style Rust emitter.

Input is a `.ksy` that fits the per-version profile (`docs/ksy-profile.md`,
checked by `ksy_profile.py`). A spec that doesn't fit is **refused**
(`EmitRefused`, carrying the profile violations), never translated
approximately. Output is deterministic: the same input gives byte-identical
Rust.

Pipeline: `.ksy` → profile check → `build_ir()` (target-neutral; the Python
and C++ emitters in `kaitai_emit.py` share the profile) → `emit_module()`.

Written from the published `.ksy` format documentation and the profile only.
ksc's source is never read (clean-room), and the deku style target comes from
recorded facts, not from rayhunter's code. Target: deku 0.20.2
(MIT OR Apache-2.0).

    rust_emit.py --all       # regenerate generated/rs
    rust_emit.py --check     # exit 1 if generated/rs is stale
    rust_emit.py SPEC.ksy    # print one module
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
from diagspec.ksy_profile import parse_expr  # noqa: E402

KSY_DIR = LIB / "ksy"
OUT_DIR = LIB / "generated" / "rs"
EMITTER = "diagspec rust_emit"
EMITTER_VERSION = "1"
DEKU_VERSION = "0.20.2"

RUST_KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe",
    "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do",
    "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
}
PRIM_RUST = {"u1": "u8", "u2": "u16", "u4": "u32", "u8": "u64",
             "s1": "i8", "s2": "i16", "s4": "i32", "s8": "i64", "f4": "f32", "f8": "f64"}

# Lints a mechanical translation trips by construction (a Kaitai `a >= 0 and a < 9`
# is a `manual_range_contains`; a sign-extension ternary is not `minimal`). Every
# other lint stays on under `clippy -D warnings`.
MODULE_ALLOWS = ("clippy::manual_range_contains", "clippy::nonminimal_bool",
                 "clippy::identity_op", "clippy::precedence")


class EmitRefused(Exception):
    """The spec is outside the profile; carries its violations."""

    def __init__(self, spec: str, violations: list):
        self.violations = violations
        super().__init__(f"{spec}: refused, {len(violations)} profile violation(s): "
                         + "; ".join(str(v) for v in violations[:5]))


# --------------------------------------------------------------------------
# IR
# --------------------------------------------------------------------------
@dataclass
class TypeRef:
    name: str                       # ksy type name
    args: list = field(default_factory=list)   # ASTs


@dataclass
class Field:
    name: str
    kind: str                       # prim | bits | bool | bytes | str | strz | user | switch | contents
    prim: str = ""                  # u1..f8 (without endian suffix)
    endian: str | None = None       # explicit per-field endian override ("le"/"be")
    bits: int = 0
    size: object = None             # AST
    size_eos: bool = False
    repeat: str | None = None       # None | "expr" | "eos"
    repeat_expr: object = None      # AST
    cond: object = None             # AST
    user: TypeRef | None = None
    switch_on: object = None        # AST
    cases: list = field(default_factory=list)  # [(int key | None for `_`, TypeRef)]
    contents: bytes = b""
    enum: str | None = None
    encoding: str = ""              # str / strz: ASCII | UTF-8


@dataclass
class Instance:
    name: str
    expr: object                    # AST
    kind: str                       # int | bool


@dataclass
class Param:
    name: str
    kind: str                       # int | bool
    prim: str                       # u1.. | bool


@dataclass
class TypeIR:
    name: str                       # ksy name (root: meta.id)
    rust: str = ""
    params: list[Param] = field(default_factory=list)
    fields: list[Field] = field(default_factory=list)
    instances: list[Instance] = field(default_factory=list)
    is_root: bool = False


@dataclass
class SpecIR:
    id: str
    endian: str                     # le | be
    types: list[TypeIR]             # root first, then nested types in spec order
    enums: dict[str, dict[int, str]]
    source: str                     # repo-relative .ksy path

    def type(self, name: str) -> TypeIR:
        return next(t for t in self.types if t.name == name)


def camel(name: str) -> str:
    return "".join(p[:1].upper() + p[1:] for p in str(name).split("_") if p)


def _contents_bytes(c) -> bytes:
    if isinstance(c, str):
        return c.encode("utf-8")
    out = bytearray()
    for x in c:
        if isinstance(x, str):
            out += x.encode("utf-8")
        else:
            out.append(int(x) & 0xFF)
    return bytes(out)


def _typeref(text: str) -> TypeRef:
    m = prof.CALL_RE.match(text)
    if not m:
        return TypeRef(text)
    return TypeRef(m.group(1), [parse_expr(a) for a in prof._split_args(m.group(2))])


def _field(attr: dict, meta_encoding: str | None = None) -> Field:
    f = Field(name=str(attr["id"]), kind="")
    f.encoding = str(attr.get("encoding") or meta_encoding or "")
    if "contents" in attr:
        f.kind, f.contents = "contents", _contents_bytes(attr["contents"])
        return f
    t = attr.get("type")
    if "size" in attr:
        f.size = parse_expr(attr["size"])
    f.size_eos = bool(attr.get("size-eos"))
    if attr.get("repeat"):
        f.repeat = attr["repeat"]
        if f.repeat == "expr":
            f.repeat_expr = parse_expr(attr["repeat-expr"])
    if "if" in attr:
        f.cond = parse_expr(attr["if"])
    f.enum = attr.get("enum")
    if t is None:
        f.kind = "bytes"
    elif isinstance(t, dict):
        f.kind = "switch"
        f.switch_on = parse_expr(t["switch-on"])
        for key, target in t["cases"].items():
            k = None if key == "_" else (key if isinstance(key, int) else parse_expr(key)[1])
            f.cases.append((k, _typeref(target)))
        # `_` last, so the deku catch-all arm comes after every literal arm
        f.cases.sort(key=lambda c: c[0] is None)
    elif t in ("str", "strz"):
        f.kind = t
    elif prof.int_type_range(t) or prof.FLOAT_TYPE_RE.match(t):
        m = prof.INT_TYPE_RE.match(t) or prof.FLOAT_TYPE_RE.match(t)
        f.kind = "prim"
        f.prim = t[:2]
        f.endian = m.group(m.lastindex) if m.lastindex and m.group(m.lastindex) in ("le", "be") else None
    elif prof.BIT_TYPE_RE.match(t):
        n = int(prof.BIT_TYPE_RE.match(t).group(1))
        f.kind, f.bits = ("bool", 1) if n == 1 else ("bits", n)
    else:
        f.kind = "user"
        f.user = _typeref(t)
    return f


def build_ir(spec: dict, source: str) -> SpecIR:
    """Spec → IR. Raises EmitRefused when the spec leaves the profile."""
    violations = prof.check_spec(spec)
    if violations:
        raise EmitRefused(source, violations)
    meta = spec["meta"]
    types: list[TypeIR] = []

    def walk(body: dict, name: str, is_root: bool) -> None:
        t = TypeIR(name=name, is_root=is_root)
        for p in body.get("params") or []:
            kind = "bool" if p["type"] == "bool" else "int"
            t.params.append(Param(str(p["id"]), kind, "bool" if kind == "bool" else p["type"][:2]))
        t.fields = [_field(a, meta.get("encoding")) for a in body.get("seq") or []]
        for iname, inst in (body.get("instances") or {}).items():
            node = parse_expr(inst["value"])
            t.instances.append(Instance(str(iname), node, ""))
        types.append(t)
        for sub_name, sub in (body.get("types") or {}).items():
            walk(sub, str(sub_name), False)

    walk(spec, str(meta["id"]), True)
    names = [t.name for t in types]
    for t in types:
        t.rust = camel(t.name) if names.count(t.name) == 1 else camel(f"{t.name}_{names.index(t.name)}")
    enums = {str(k): {int(n): str(v) if not isinstance(v, dict) else str(v.get("id"))
                      for n, v in (e or {}).items()}
             for k, e in (spec.get("enums") or {}).items()}
    ir = SpecIR(id=str(meta["id"]), endian=meta["endian"], types=types, enums=enums, source=source)
    _infer_instance_kinds(ir)
    return ir


def _infer_instance_kinds(ir: SpecIR) -> None:
    for t in ir.types:
        kinds = {f.name: ("bool" if f.kind == "bool" else "int") for f in t.fields}
        kinds.update({p.name: p.kind for p in t.params})
        pending = {i.name: i for i in t.instances}

        def kind_of(node) -> str:
            tag = node[0]
            if tag in ("bool", "cmp", "and", "or", "not"):
                return "bool"
            if tag == "name":
                n = node[1]
                if n in pending and not pending[n].kind:
                    pending[n].kind = kind_of(pending[n].expr)
                return pending[n].kind if n in pending else kinds[n]
            if tag == "tern":
                return kind_of(node[2])
            return "int"

        for i in t.instances:
            if not i.kind:
                i.kind = kind_of(i.expr)


# --------------------------------------------------------------------------
# Expressions
# --------------------------------------------------------------------------
class _ExprCtx:
    """How names render. `attr`: inside a deku attribute, while parsing (earlier
    fields are references, value instances are inlined, and so are params: the
    `skip` field that stores a param shadows its ctx value, so a later field's
    attribute sees `&u8`, not `u8`). `method`: inside an `impl` method on
    the parsed struct."""

    def __init__(self, t: TypeIR, mode: str):
        self.t = t
        self.mode = mode
        self.fields = {f.name: f for f in t.fields}
        self.params = {p.name: p for p in t.params}
        self.instances = {i.name: i for i in t.instances}

    def name(self, n: str) -> str:
        r = rust_ident(n)
        if n in self.instances:
            if self.mode == "attr":
                return expr(self.instances[n].expr, self)
            return f"self.{r}()"
        if n in self.params:
            p = self.params[n]
            base = f"*{r}" if self.mode == "attr" else f"self.{r}"
            return base if p.kind == "bool" else f"({base} as i64)"
        f = self.fields[n]
        base = f"*{r}" if self.mode == "attr" else f"self.{r}"
        return base if f.kind == "bool" else f"({base} as i64)"


_RS_OP = {"and": "&&", "or": "||"}


def expr(node, ctx: _ExprCtx) -> str:
    """Rust for one subset expression. Every binary node is parenthesized once,
    atoms never are, so the output has no `((x))` (clippy::double_parens)."""
    tag = node[0]
    if tag == "int":
        return f"{node[1]}_i64" if node[1] >= 0 else f"({node[1]}_i64)"
    if tag == "bool":
        return "true" if node[1] else "false"
    if tag == "name":
        return ctx.name(node[1])
    if tag == "neg":
        return f"(-{expr(node[1], ctx)})"
    if tag == "not":
        return f"(!{expr(node[1], ctx)})"
    if tag in ("and", "or"):
        return f"({expr(node[1], ctx)} {_RS_OP[tag]} {expr(node[2], ctx)})"
    if tag in ("bin", "cmp"):
        return f"({expr(node[2], ctx)} {node[1]} {expr(node[3], ctx)})"
    if tag == "tern":
        return f"(if {bare(expr(node[1], ctx))} {{ {bare(expr(node[2], ctx))} }} else {{ {bare(expr(node[3], ctx))} }})"
    raise ValueError(f"unknown node {tag}")


def bare(s: str) -> str:
    """Drop one outer pair of parentheses if it encloses the whole string."""
    if not (s.startswith("(") and s.endswith(")")):
        return s
    depth = 0
    for i, ch in enumerate(s):
        depth += ch == "("
        depth -= ch == ")"
        if depth == 0 and i != len(s) - 1:
            return s
    return s[1:-1]


def rust_ident(n: str) -> str:
    return f"r#{n}" if n in RUST_KEYWORDS else n


def _usize(e: str) -> str:
    return f'usize::try_from({bare(e)}).map_err(|_| DekuError::Assertion("negative count or size".into()))?'


# --------------------------------------------------------------------------
# Rust emission
# --------------------------------------------------------------------------
@dataclass
class _Emitted:
    attrs: list[str]
    rtype: str


def _endian_lit(e: str) -> str:
    return "deku::ctx::Endian::Little" if e == "le" else "deku::ctx::Endian::Big"


def _scalar_type(f: Field, ir: SpecIR) -> str:
    if f.kind == "prim":
        return PRIM_RUST[f.prim]
    if f.kind == "bits":
        return "u8"
    if f.kind == "bool":
        return "bool"
    if f.kind in ("bytes", "str", "strz"):
        return "Vec<u8>"
    if f.kind == "user":
        return ir.type(f.user.name).rust
    if f.kind == "switch":
        return ""  # filled by caller (enum name)
    raise ValueError(f.kind)


def _ctx_args(tref: TypeRef, ir: SpecIR, ctx: _ExprCtx) -> list[str]:
    target = ir.type(tref.name)
    out = []
    for p, a in zip(target.params, tref.args):
        e = expr(a, ctx)
        out.append(bare(e) if p.kind == "bool" else f"{bare(e)} as {PRIM_RUST[p.prim]}")
    return out


def _sub_ctx(args: list[str], ir: SpecIR) -> str:
    """The ctx value a sized-substream read passes: (endian, args…) or endian."""
    lit = _endian_lit(ir.endian)
    return f"({lit}, {', '.join(args)})" if args else lit


def _emit_field(f: Field, t: TypeIR, ir: SpecIR, enum_name: str) -> _Emitted:
    if f.kind == "contents":
        lit = "".join(f"\\x{b:02x}" for b in f.contents)
        return _Emitted([f'magic = b"{lit}"'], "")
    ctx = _ExprCtx(t, "attr")
    attrs: list[str] = []
    if f.kind == "switch":
        elem = enum_name
        on = f"{bare(expr(f.switch_on, ctx))}"
        case_args = _switch_args(f, ir, ctx)
        ctx_list = [on] + [a for a, _ in case_args]
    else:
        elem = _scalar_type(f, ir)
        ctx_list = _ctx_args(f.user, ir, ctx) if f.kind == "user" else []

    sized_struct = f.kind in ("user", "switch") and f.size is not None
    # An `if:`-gated repeat of a user type cannot use deku's native `count` +
    # `cond`: `count` wraps the ctx in a `Limit<T, _>` whose `Copy` derive needs
    # `T: Copy`, which a struct element never is (`Option<Vec<u8>>` is fine).
    # The guard and the loop fold into the reader instead (first seen on 0x1350
    # v05 `entries`).
    opt_struct_list = f.kind == "user" and f.repeat and f.cond is not None
    custom = (sized_struct or f.kind in ("str", "strz") or (f.kind == "bytes" and f.repeat)
              or opt_struct_list)
    rtype = elem
    if f.repeat:
        rtype = f"Vec<{rtype}>"
    if f.cond is not None:
        rtype = f"Option<{rtype}>"

    if custom:
        ascii = "true" if f.encoding.upper() == "ASCII" else "false"
        if f.kind == "strz":
            one = f"crate::rt::text(crate::rt::read_strz(deku::reader)?, {ascii})"
        elif f.kind in ("bytes", "str"):
            one = (f"crate::rt::read_bytes(deku::reader, {_usize(expr(f.size, ctx))})"
                   if f.size is not None else "crate::rt::read_rest(deku::reader)")
            if f.kind == "str":
                one = f"crate::rt::text({one}?, {ascii})"
        elif f.kind == "user" and f.size is None:
            one = f"{elem}::from_reader_with_ctx(deku::reader, {_sub_ctx(ctx_list, ir)})"
        else:
            n = _usize(expr(f.size, ctx))
            one = f"crate::rt::read_sized(deku::reader, {n}, {_sub_ctx(ctx_list, ir)})"
        if f.repeat == "expr":
            body = (f"{{ let n = {_usize(expr(f.repeat_expr, ctx))}; let mut v = Vec::with_capacity(n); "
                    f"for _ in 0..n {{ v.push({one}?); }} Ok::<_, DekuError>(v) }}")
        elif f.repeat == "eos":
            body = f"{{ let mut v = Vec::new(); while !deku::reader.end() {{ v.push({one}?); }} Ok::<_, DekuError>(v) }}"
        else:
            body = one
        if f.cond is not None:
            body = f"if {bare(expr(f.cond, ctx))} {{ {body}.map(Some) }} else {{ Ok(None) }}"
        attrs.append(f'reader = "{_q(body)}"')
        return _Emitted(attrs, rtype)

    if f.kind == "prim" and f.endian and f.endian != ir.endian:
        attrs.append(f'endian = "{"little" if f.endian == "le" else "big"}"')
    if f.kind in ("bits", "bool"):
        attrs.append(f"bits = {f.bits}")
    if f.kind in ("bytes", "str"):
        if f.size is not None:
            attrs.append(f'count = "{_q(_usize(expr(f.size, ctx)))}"')
        else:
            attrs.append("read_all")
    if f.repeat == "expr":
        attrs.append(f'count = "{_q(_usize(expr(f.repeat_expr, ctx)))}"')
    elif f.repeat == "eos":
        attrs.append("read_all")
    if f.cond is not None:
        attrs.append(f'cond = "{_q(bare(expr(f.cond, ctx)))}"')
    if ctx_list:
        attrs.append(f'ctx = "{_q(", ".join(ctx_list))}"')
    return _Emitted(attrs, rtype)


def _switch_args(f: Field, ir: SpecIR, ctx: _ExprCtx) -> list[tuple[str, str]]:
    """Distinct case-target argument expressions, as (rendered expr, rust type).
    A deku variant sees only its enum's ctx, so case arguments ride in it."""
    seen: dict[str, str] = {}
    for _, tref in f.cases:
        target = ir.type(tref.name)
        for p, a in zip(target.params, tref.args):
            e = expr(a, ctx)
            rendered = bare(e) if p.kind == "bool" else f"{bare(e)} as {PRIM_RUST[p.prim]}"
            seen.setdefault(rendered, "bool" if p.kind == "bool" else PRIM_RUST[p.prim])
    return list(seen.items())


def _q(s: str) -> str:
    return s.replace("\\", "\\\\").replace('"', '\\"')


def _variant_names(f: Field, ir: SpecIR) -> list[str]:
    base = [ir.type(tref.name).rust for _, tref in f.cases]
    out = []
    for (key, tref), b in zip(f.cases, base):
        if base.count(b) == 1:
            out.append(b)
        else:
            out.append(f"{b}Default" if key is None else f"{b}Id{key:x}" if key >= 0 else f"{b}IdNeg{-key:x}")
    return out


def emit_module(ir: SpecIR) -> str:
    lines = [
        "// SPDX-License-Identifier: Apache-2.0",
        f"// {prof.COPYRIGHT}",
        f"// Generated from {ir.source} by {EMITTER}@{EMITTER_VERSION} (deku {DEKU_VERSION}). Do not edit.",
        "// Profile: docs/ksy-profile.md.",
        f"#![allow({', '.join(MODULE_ALLOWS)})]",
        "",
        "use deku::prelude::*;",
        "",
    ]
    endian_word = "little" if ir.endian == "le" else "big"
    type_names = {t.rust for t in ir.types}
    for t in ir.types:
        enums: list[str] = []
        lines.append("#[derive(Debug, Clone, PartialEq, DekuRead)]")
        if t.is_root:
            lines.append(f'#[deku(endian = "{endian_word}")]')
        else:
            params = "".join(f", {rust_ident(p.name)}: {PRIM_RUST.get(p.prim, 'bool')}" for p in t.params)
            lines.append(f'#[deku(ctx = "endian: deku::ctx::Endian{params}", endian = "endian")]')
        lines.append(f"pub struct {t.rust} {{")
        for p in t.params:
            lines.append(f'    #[deku(skip, default = "{rust_ident(p.name)}")]')
            lines.append(f"    pub {rust_ident(p.name)}: {PRIM_RUST.get(p.prim, 'bool')},")
        for f in t.fields:
            enum_name = f"{t.rust}{camel(f.name)}"
            if enum_name in type_names:
                # type `emm` + switch field `msg` vs a type `emm_msg`
                enum_name += "Switch"
            assert enum_name not in type_names, f"switch enum {enum_name} collides with a type"
            em = _emit_field(f, t, ir, enum_name)
            if f.kind == "contents":
                # magic consumes the bytes; the field holds nothing (unit type)
                lines.append(f"    #[deku({em.attrs[0]})]")
                lines.append(f"    pub {rust_ident(f.name)}: (),")
                continue
            if em.attrs:
                lines.append(f"    #[deku({', '.join(em.attrs)})]")
            lines.append(f"    pub {rust_ident(f.name)}: {em.rtype},")
            if f.kind == "switch":
                enums.append(_emit_enum(f, t, ir, enum_name))
        lines.append("}")
        lines.append("")
        if t.instances:
            mctx = _ExprCtx(t, "method")
            lines.append(f"impl {t.rust} {{")
            for i in t.instances:
                rt = "bool" if i.kind == "bool" else "i64"
                lines.append(f"    pub fn {rust_ident(i.name)}(&self) -> {rt} {{")
                lines.append(f"        {bare(expr(i.expr, mctx))}")
                lines.append("    }")
            lines.append("}")
            lines.append("")
        lines.extend(enums)
        lines.extend(_emit_dump_struct(t, ir))
    for name, members in ir.enums.items():
        lines.append(f"/// Kaitai enum `{name}`: the field keeps its raw integer (profile: enum-ref).")
        lines.append(f"pub mod {rust_ident(name)} {{")
        for value, label in sorted(members.items()):
            lines.append(f"    pub const {label.upper()}: i64 = {value:#x};")
        lines.append("}")
        lines.append("")
    while lines and lines[-1] == "":
        lines.pop()
    return "\n".join(lines) + "\n"


def _emit_enum(f: Field, t: TypeIR, ir: SpecIR, enum_name: str) -> str:
    ctx = _ExprCtx(t, "attr")
    args = _switch_args(f, ir, ctx)
    arg_names = {rendered: f"arg{i}" for i, (rendered, _) in enumerate(args)}
    ctx_decl = "endian: deku::ctx::Endian, id: i64" + "".join(
        f", arg{i}: {ty}" for i, (_, ty) in enumerate(args))
    out = ["#[derive(Debug, Clone, PartialEq, DekuRead)]",
           f'#[deku(ctx = "{ctx_decl}", id = "id", endian = "endian")]',
           f"pub enum {enum_name} {{"]
    for (key, tref), vname in zip(f.cases, _variant_names(f, ir)):
        target = ir.type(tref.name)
        out.append(f'    #[deku(id = "{key}")]' if key is not None else '    #[deku(id_pat = "_")]')
        if target.params:
            names = []
            for p, a in zip(target.params, tref.args):
                e = expr(a, ctx)
                rendered = bare(e) if p.kind == "bool" else f"{bare(e)} as {PRIM_RUST[p.prim]}"
                names.append(arg_names[rendered])
            out.append(f'    {vname}(#[deku(ctx = "{", ".join(names)}")] {target.rust}),')
        else:
            out.append(f"    {vname}({target.rust}),")
    out.append("}")
    out.append("")
    out.append(f"impl crate::rt::Dump for {enum_name} {{")
    out.append("    fn dump(&self, o: &mut String) {")
    out.append("        match self {")
    for vname in _variant_names(f, ir):
        out.append(f"            {enum_name}::{vname}(v) => crate::rt::Dump::dump(v, o),")
    out.append("        }")
    out.append("    }")
    out.append("}")
    out.append("")
    return "\n".join(out)


def _emit_dump_struct(t: TypeIR, ir: SpecIR) -> list[str]:
    """JSON tree: every non-contents seq field, then every value instance, keyed by
    its .ksy name. Params are inputs, not output."""
    keys = [(f.name, f"self.{rust_ident(f.name)}") for f in t.fields if f.kind != "contents"]
    keys += [(i.name, f"self.{rust_ident(i.name)}()") for i in t.instances]
    out = [f"impl crate::rt::Dump for {t.rust} {{", "    fn dump(&self, o: &mut String) {"]
    if not keys:
        out.append('        o.push_str("{}");')
    else:
        out.append("        o.push('{');")
        for n, (k, access) in enumerate(keys):
            sep = "," if n else ""
            out.append(f'        o.push_str("{sep}\\"{k}\\":");')
            out.append(f"        crate::rt::Dump::dump(&{access}, o);")
        out.append("        o.push('}');")
    out += ["    }", "}", ""]
    return out


# --------------------------------------------------------------------------
# Crate
# --------------------------------------------------------------------------
RT_RS = '''// SPDX-License-Identifier: Apache-2.0
// ''' + prof.COPYRIGHT + '''
// Runtime helpers for the generated deku parsers. Generated by %(emitter)s@%(version)s. Do not edit.
use deku::no_std_io::{Cursor, Read, Seek};
use deku::prelude::*;

/// A Kaitai sized substream: read `n` bytes, parse `T` from exactly those bytes.
/// The inner type's `read_all` / eos fields stop at the substream's end.
pub fn read_sized<R: Read + Seek, T, C>(reader: &mut Reader<R>, n: usize, ctx: C) -> Result<T, DekuError>
where
    T: for<'a> DekuReader<'a, C>,
{
    let buf = read_bytes(reader, n)?;
    let mut cur = Cursor::new(buf);
    let mut sub = Reader::new(&mut cur);
    T::from_reader_with_ctx(&mut sub, ctx)
}

/// `n` raw bytes.
pub fn read_bytes<R: Read + Seek>(reader: &mut Reader<R>, n: usize) -> Result<Vec<u8>, DekuError> {
    let mut buf = vec![0u8; n];
    reader.read_bytes(n, &mut buf, deku::ctx::Order::Lsb0)?;
    Ok(buf)
}

/// Every remaining byte.
pub fn read_rest<R: Read + Seek>(reader: &mut Reader<R>) -> Result<Vec<u8>, DekuError> {
    let mut out = Vec::new();
    while !reader.end() {
        out.push(u8::from_reader_with_ctx(reader, ())?);
    }
    Ok(out)
}

/// Kaitai `strz` with its defaults: up to and consuming the 0x00, which is not kept.
pub fn read_strz<R: Read + Seek>(reader: &mut Reader<R>) -> Result<Vec<u8>, DekuError> {
    let mut out = Vec::new();
    loop {
        let b = u8::from_reader_with_ctx(reader, ())?;
        if b == 0 {
            return Ok(out);
        }
        out.push(b);
    }
}

/// A Kaitai `str` / `strz` keeps its bytes, but the bytes must decode in the
/// declared encoding (ASCII or UTF-8), as they must for ksc's Python.
pub fn text(bytes: Vec<u8>, ascii: bool) -> Result<Vec<u8>, DekuError> {
    let ok = if ascii { bytes.is_ascii() } else { std::str::from_utf8(&bytes).is_ok() };
    if ok {
        Ok(bytes)
    } else {
        Err(DekuError::Assertion("string is not valid in its declared encoding".into()))
    }
}

/// The JSON tree the equivalence harness compares with ksc's Python.
pub trait Dump {
    fn dump(&self, o: &mut String);
}

macro_rules! dump_int {
    ($($t:ty),*) => {$(
        impl Dump for $t {
            fn dump(&self, o: &mut String) {
                o.push_str(&self.to_string());
            }
        }
    )*};
}
dump_int!(u8, u16, u32, u64, i8, i16, i32, i64);

impl Dump for bool {
    fn dump(&self, o: &mut String) {
        o.push_str(if *self { "true" } else { "false" });
    }
}

impl Dump for f64 {
    fn dump(&self, o: &mut String) {
        if self.is_finite() {
            o.push_str(&format!("{:?}", self));
        } else {
            o.push_str(&format!("\\"{}\\"", self));
        }
    }
}

impl Dump for f32 {
    fn dump(&self, o: &mut String) {
        f64::from(*self).dump(o);
    }
}

impl<T: Dump> Dump for Vec<T> {
    fn dump(&self, o: &mut String) {
        o.push('[');
        for (i, x) in self.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            x.dump(o);
        }
        o.push(']');
    }
}

impl<T: Dump> Dump for Option<T> {
    fn dump(&self, o: &mut String) {
        match self {
            Some(x) => x.dump(o),
            None => o.push_str("null"),
        }
    }
}
'''

CARGO_TOML = '''# Generated by %(emitter)s@%(version)s. Do not edit.
[package]
name = "diagspec-deku"
version = "0.1.0"
edition = "2021"
license = "Apache-2.0"
publish = false
description = "deku parsers generated from the diagspec .ksy specs by diagspec rust_emit"

[dependencies]
deku = "=%(deku)s"

[[bin]]
name = "dump"
path = "src/bin/dump.rs"
'''


def _dump_bin(irs: list[SpecIR]) -> str:
    arms = []
    for ir in irs:
        root = ir.types[0].rust
        arms.append(f'        "{ir.id}" => parse::<diagspec_deku::{ir.id}::{root}>(bytes),')
    return f'''// SPDX-License-Identifier: Apache-2.0
// {prof.COPYRIGHT}
// Generated by {EMITTER}@{EMITTER_VERSION}. Do not edit.
// usage: dump <spec id> <file>...   one JSON tree (or {{"_error": ...}}) per file
use deku::no_std_io::Cursor;
use deku::prelude::*;
use diagspec_deku::rt::Dump;

fn parse<T: for<'a> DekuReader<'a, ()> + Dump>(bytes: &[u8]) -> String {{
    let mut cur = Cursor::new(bytes);
    let mut reader = Reader::new(&mut cur);
    let mut out = String::new();
    match T::from_reader_with_ctx(&mut reader, ()) {{
        Ok(v) => v.dump(&mut out),
        Err(e) => out = format!("{{{{\\"_error\\":{{:?}}}}}}", e.to_string()),
    }}
    out
}}

fn dump(id: &str, bytes: &[u8]) -> String {{
    match id {{
{chr(10).join(arms)}
        _ => format!("{{{{\\"_error\\":\\"unknown spec {{}}\\"}}}}", id),
    }}
}}

fn main() {{
    let args: Vec<String> = std::env::args().collect();
    for path in &args[2..] {{
        let bytes = std::fs::read(path).expect("read fixture");
        println!("{{}}", dump(&args[1], &bytes));
    }}
}}
'''


SMOKE_TEST_RS = '''// SPDX-License-Identifier: Apache-2.0
// ''' + prof.COPYRIGHT + '''
// Generated by %(emitter)s@%(version)s. Do not edit.
// `cargo test`: the smoke record (ksy/_smoke.ksy) through the generated parser,
// the same six bytes the Python and C++ legs read (tests/test_public_legs.py).
use deku::no_std_io::Cursor;
use deku::prelude::*;
use diagspec_deku::diag_smoke::DiagSmoke;
use diagspec_deku::rt::Dump;

const FIXTURE: [u8; 6] = [0x01, 0x03, 0x00, 0xaa, 0xbb, 0xcc];

fn parse(bytes: &[u8]) -> Result<DiagSmoke, DekuError> {
    let mut cur = Cursor::new(bytes);
    let mut reader = Reader::new(&mut cur);
    DiagSmoke::from_reader_with_ctx(&mut reader, ())
}

#[test]
fn smoke_record_parses() {
    let r = parse(&FIXTURE).expect("smoke fixture parses");
    assert_eq!(r.version, 1);
    assert_eq!(r.count, 3);
    assert_eq!(r.values, vec![0xaa, 0xbb, 0xcc]);
}

#[test]
fn smoke_record_dumps_the_json_tree() {
    let mut out = String::new();
    parse(&FIXTURE).expect("smoke fixture parses").dump(&mut out);
    assert_eq!(out, r#"{"version":1,"count":3,"values":[170,187,204]}"#);
}

#[test]
fn truncated_record_is_an_error_not_a_panic() {
    assert!(parse(&FIXTURE[..5]).is_err());
}
'''


def profile_clean_specs() -> list[Path]:
    out = []
    for p in sorted(KSY_DIR.rglob("*.ksy")):
        if not prof.check_spec(yaml.safe_load(p.read_text())):
            out.append(p)
    return out


def render_crate(paths: list[Path]) -> dict[str, str]:
    """{relative path under generated/rs: content} for the whole crate."""
    irs = []
    files: dict[str, str] = {}
    for p in paths:
        rel = p.resolve().relative_to(LIB).as_posix()
        ir = build_ir(yaml.safe_load(p.read_text()), rel)
        irs.append(ir)
        files[f"src/{ir.id}.rs"] = emit_module(ir)
    irs.sort(key=lambda i: i.id)
    subs = {"emitter": EMITTER, "version": EMITTER_VERSION, "deku": DEKU_VERSION}
    files["Cargo.toml"] = CARGO_TOML % subs
    files["src/rt.rs"] = RT_RS % subs
    files["src/lib.rs"] = ("// SPDX-License-Identifier: Apache-2.0\n"
                           f"// {prof.COPYRIGHT}\n"
                           f"// Generated by {EMITTER}@{EMITTER_VERSION}. Do not edit.\n"
                           "pub mod rt;\n" + "".join(f"pub mod {i.id};\n" for i in irs))
    files["src/bin/dump.rs"] = _dump_bin(irs)
    if any(i.id == "diag_smoke" for i in irs):  # so a bare `cargo test` runs something
        files["tests/smoke.rs"] = SMOKE_TEST_RS % subs
    files[".gitignore"] = "/target\n"
    return dict(sorted(files.items()))


def write_crate(files: dict[str, str], out: Path = OUT_DIR) -> None:
    keep = {"Cargo.lock"}
    for old in out.rglob("*.rs") if out.exists() else []:
        if str(old.relative_to(out)) not in files and "target" not in old.parts:
            old.unlink()
    for rel, text in files.items():
        dst = out / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        if rel not in keep:
            dst.write_text(text)


def stale_files(files: dict[str, str], out: Path = OUT_DIR) -> list[str]:
    stale = [rel for rel, text in files.items()
             if not (out / rel).exists() or (out / rel).read_text() != text]
    on_disk = {str(p.relative_to(out)) for d in ("src", "tests") if (out / d).exists()
               for p in (out / d).rglob("*.rs")}
    stale += sorted(on_disk - set(files))
    return stale


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("spec", nargs="?", type=Path, help="print the Rust module for one .ksy")
    mode = ap.add_mutually_exclusive_group()
    mode.add_argument("--all", action="store_true", help="regenerate generated/rs from every profile-clean spec")
    mode.add_argument("--check", action="store_true", help="exit 1 if generated/rs differs from a fresh emit")
    args = ap.parse_args(argv)
    if args.spec:
        rel = args.spec.resolve().relative_to(LIB).as_posix()
        try:
            print(emit_module(build_ir(yaml.safe_load(args.spec.read_text()), rel)), end="")
        except EmitRefused as e:
            print(e, file=sys.stderr)
            return 2
        return 0
    prof.require_specs(sorted(KSY_DIR.rglob("*.ksy")), KSY_DIR, "diagspec-rust-emit")
    files = render_crate(profile_clean_specs())
    if args.check:
        stale = stale_files(files)
        for s in stale:
            print(f"STALE {s}")
        print(f"{len(files)} file(s), {len(stale)} stale")
        return 1 if stale else 0
    if args.all:
        write_crate(files)
        print(f"wrote {len(files)} file(s) to {OUT_DIR.relative_to(LIB)}")
        return 0
    ap.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
