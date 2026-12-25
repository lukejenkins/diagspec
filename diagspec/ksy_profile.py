# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""The per-version `.ksy` profile: the Kaitai subset our deku emitter accepts.

`docs/ksy-profile.md` is the human statement of the profile. This
module is its machine check: `check_spec()` takes one `.ksy` and returns every
place it leaves the profile, each with a stable rule id and a reason. A spec with
no violations is one the deku emitter must be able to translate exactly;
a spec with violations is refused, never translated approximately.

Written from the published `.ksy` format documentation only. ksc's source is
never read (clean-room).

The expression subset is parsed here too (`parse_expr`), and the AST it returns
is the one the emitter consumes, so the check and the emitter cannot disagree on
what an expression means.

Width rule (where the `i32` unification and `u8 << 16` bugs came from):
every expression value, intermediate or final, must fit in the **shared domain**
[-2^31, 2^31). That is where Python's unbounded ints, the `int32_t`/`uint32_t`
ksc's C++ computes in, and Rust's `i64` all agree. It is checked statically by
interval analysis: a field ref's range comes from its type, and each operator
propagates it. A `u4` field ([0, 2^32)) is the one value allowed outside the
domain, and only as the operand of `&`, `>>` or a comparison, which bring it
back (or compare it) without arithmetic that would wrap in C++.
"""
from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

import yaml

# The copyright line every spec, emitter and generated source file carries.
COPYRIGHT = "Copyright 2026 Luke Jenkins"

#: Top-level key holding a per-code spec's status per decoded version, one
#: entry per case of the root `switch-on: version` (docs/ksy-profile.md,
#: Version status). It is metadata: no emitter reads it. (Not every `-` key
#: is: rust_emit names variants from `-version-filter`.)
VERSION_STATUS_KEY = "-version-status"

DOMAIN_LO = -(1 << 31)
DOMAIN_HI = (1 << 31) - 1
#: Largest byte count a size: may ask for. A DIAG log record is shorter
#: than 64 KB, so a larger size can never be satisfied; the generated C++
#: `read_bytes(n)` allocates n first, so a garbage u4 length asks for ~4 GB.
SIZE_MAX_BYTES = 0xFFFF

# --------------------------------------------------------------------------
# Rule ids. Stable: the census aggregates on them and the doc cites them.
# --------------------------------------------------------------------------
RULES = {
    "unknown-key": "a key the profile does not allow at this level",
    "meta": "meta block: endian must be a literal le/be, bit-endian be, no imports",
    "parse-instance": "an instance that parses (pos:/type:/size:/io:), not a pure value",
    "stream-ref": "_io / _root / _parent / _index / _ in an expression",
    "member-access": "'.' member access, [] indexing, method call or .as<> cast",
    "enum-ref": "an enum member literal, or a ref to an enum-typed field, in an expression",
    "ref-kind": "a ref to an array, byte array, struct, float, string or if:-gated field",
    "ref-order": "a seq attribute that refers to a later (not yet parsed) field",
    "refused-ref": "a ref to an instance the profile already refused at its definition",
    "unknown-name": "a name that is not a seq field, param or value instance of this type",
    "width": "a value that can leave the shared domain [-2^31, 2^31), or a wide (u4) "
             "operand used outside & / >> / comparison",
    "sign": "/, %, >>, &, | or a signed/unsigned comparison on a possibly-negative operand",
    "negative-count": "a size: or repeat-expr: that can be negative",
    "unbounded-size": "a size: that can exceed 0xFFFF (a bare u4 length): every C++ reader "
                      "allocates it before checking the stream",
    "kind": "a bool where an int is needed, or the reverse",
    "syntax": "an expression the subset cannot parse (floats, strings, ^, ~, ...)",
    "bits": "bit-field rule: bN with N > 8, a field crossing a byte boundary, a run "
            "not ending byte-aligned, or bN with if:/repeat:",
    "switch": "switch rule: cases must be int literals to user types, with a `_` default",
    "type-ref": "unknown type, nested a::b path, or an unsupported built-in",
    "eos-not-last": "repeat: eos / size-eos: true on a field that is not its type's last",
    "string": "string rule: str needs size/size-eos, strz takes no overrides, ASCII/UTF-8 only",
    "repeat": "repeat: until, or repeat: expr without repeat-expr",
    "process": "process: (decompression / XOR / rotation)",
    "params": "a param that is not an integer or bool",
}

INT_TYPE_RE = re.compile(r"^([us])([1248])(le|be)?$")
FLOAT_TYPE_RE = re.compile(r"^f([48])(le|be)?$")
BIT_TYPE_RE = re.compile(r"^b(\d+)(le|be)?$")
CALL_RE = re.compile(r"^([a-z_][a-z0-9_]*)\((.*)\)$", re.S)
ENCODINGS = {"ASCII", "UTF-8"}

SEQ_KEYS = {"id", "type", "size", "size-eos", "repeat", "repeat-expr", "if",
            "contents", "enum", "doc", "doc-ref", "encoding"}
SEQ_REFUSED = {
    "process": "process", "repeat-until": "repeat", "terminator": "string",
    "consume": "string", "include": "string", "eos-error": "string",
    "pad-right": "string", "valid": "unknown-key", "pos": "parse-instance",
    "io": "parse-instance",
}
TYPE_KEYS = {"meta", "seq", "instances", "types", "enums", "doc", "doc-ref", "params"}
META_KEYS = {"id", "endian", "bit-endian", "title", "file-extension", "license",
             "ks-version", "encoding", "xref", "application", "tags"}
INSTANCE_KEYS = {"value", "doc", "doc-ref"}
STREAM_NAMES = {"_io", "_root", "_parent", "_index", "_", "_on", "_sizeof", "_buf"}


@dataclass(frozen=True)
class Violation:
    rule: str
    path: str
    message: str

    def __str__(self) -> str:
        return f"[{self.rule}] {self.path}: {self.message}"


class ProfileError(Exception):
    def __init__(self, rule: str, message: str):
        super().__init__(message)
        self.rule = rule
        self.message = message


# --------------------------------------------------------------------------
# Expression subset: tokenizer + Pratt-style recursive descent.
#
# AST (plain tuples, consumed by the emitter):
#   ("int", value)            ("bool", value)          ("name", ident)
#   ("neg", x)                ("not", x)
#   ("bin", op, l, r)   op in + - * / % << >> & |
#   ("cmp", op, l, r)   op in == != < <= > >=
#   ("and", l, r)             ("or", l, r)             ("tern", c, a, b)
# --------------------------------------------------------------------------
_TOKEN_RE = re.compile(r"""
    (?P<ws>\s+)
  | (?P<float>\d[\d_]*\.\d[\d_]*(?:[eE][+-]?\d+)?)
  | (?P<int>0[xX][0-9a-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*)
  | (?P<name>[A-Za-z_][A-Za-z0-9_]*)
  | (?P<str>"(?:[^"\\]|\\.)*"|'[^']*')
  | (?P<op><<|>>|<=|>=|==|!=|::|[-+*/%&|^~<>?:().\[\],])
""", re.X)


def _tokenize(text: str) -> list[tuple[str, str]]:
    out, pos = [], 0
    while pos < len(text):
        m = _TOKEN_RE.match(text, pos)
        if not m:
            raise ProfileError("syntax", f"cannot tokenize at {text[pos:pos + 12]!r}")
        pos = m.end()
        kind = m.lastgroup
        if kind == "ws":
            continue
        if kind == "float":
            raise ProfileError("syntax", f"float literal {m.group()} (floats are not in the subset)")
        if kind == "str":
            raise ProfileError("syntax", f"string literal {m.group()} (strings are not in the subset)")
        out.append((kind, m.group()))
    out.append(("end", ""))
    return out


def _int_literal(text: str) -> int:
    t = text.replace("_", "").lower()
    if t.startswith("0x"):
        return int(t[2:], 16)
    if t.startswith("0b"):
        return int(t[2:], 2)
    if t.startswith("0o"):
        return int(t[2:], 8)
    return int(t, 10)


_BIN_PREC = [  # lowest first; comparisons and logic handled separately
    ("|",), ("&",), ("<<", ">>"), ("+", "-"), ("*", "/", "%"),
]


class _Parser:
    def __init__(self, text: str):
        self.toks = _tokenize(text)
        self.i = 0

    def peek(self) -> tuple[str, str]:
        return self.toks[self.i]

    def take(self) -> tuple[str, str]:
        tok = self.toks[self.i]
        self.i += 1
        return tok

    def expect(self, value: str) -> None:
        kind, v = self.take()
        if v != value:
            raise ProfileError("syntax", f"expected {value!r}, got {v or 'end of expression'!r}")

    def parse(self):
        node = self.ternary()
        kind, v = self.peek()
        if kind != "end":
            self._refuse_postfix(v)
            raise ProfileError("syntax", f"unexpected {v!r}")
        return node

    def ternary(self):
        cond = self.or_()
        if self.peek()[1] == "?":
            self.take()
            a = self.ternary()
            self.expect(":")
            b = self.ternary()
            return ("tern", cond, a, b)
        return cond

    def or_(self):
        node = self.and_()
        while self.peek() == ("name", "or"):
            self.take()
            node = ("or", node, self.and_())
        return node

    def and_(self):
        node = self.not_()
        while self.peek() == ("name", "and"):
            self.take()
            node = ("and", node, self.not_())
        return node

    def not_(self):
        if self.peek() == ("name", "not"):
            self.take()
            return ("not", self.not_())
        return self.cmp()

    def cmp(self):
        left = self.binary(0)
        op = self.peek()[1]
        if op in ("==", "!=", "<", "<=", ">", ">="):
            self.take()
            right = self.binary(0)
            if self.peek()[1] in ("==", "!=", "<", "<=", ">", ">="):
                raise ProfileError("syntax", "chained comparison")
            return ("cmp", op, left, right)
        return left

    def binary(self, level: int):
        if level == len(_BIN_PREC):
            return self.unary()
        node = self.binary(level + 1)
        while True:
            op = self.peek()[1]
            if op == "^" and level == 0:
                raise ProfileError("syntax", "'^' (xor) is not in the subset")
            if op not in _BIN_PREC[level]:
                return node
            self.take()
            node = ("bin", op, node, self.binary(level + 1))

    def unary(self):
        v = self.peek()[1]
        if v == "-":
            self.take()
            inner = self.unary()
            if inner[0] == "int":
                return ("int", -inner[1])
            return ("neg", inner)
        if v == "~":
            raise ProfileError("syntax", "'~' (bitwise not) is not in the subset")
        return self.primary()

    def primary(self):
        kind, v = self.take()
        if kind == "int":
            node = ("int", _int_literal(v))
        elif kind == "name" and v in ("true", "false"):
            node = ("bool", v == "true")
        elif kind == "name":
            if v in STREAM_NAMES or v.startswith("_"):
                raise ProfileError("stream-ref", f"`{v}` refers to the stream or parse context; "
                                   "deku reads sequentially and has no equivalent")
            if self.peek()[1] == "::":
                raise ProfileError("enum-ref", f"enum member `{v}::...`: compare the raw integer instead")
            node = ("name", v)
        elif v == "(":
            node = self.ternary()
            self.expect(")")
        else:
            raise ProfileError("syntax", f"unexpected {v or 'end of expression'!r}")
        self._refuse_postfix(self.peek()[1])
        return node

    @staticmethod
    def _refuse_postfix(v: str) -> None:
        if v == ".":
            raise ProfileError("member-access", "'.' member access / method / .as<> cast")
        if v == "[":
            raise ProfileError("member-access", "'[]' indexing")
        if v == "(":
            raise ProfileError("member-access", "function call")


def parse_expr(text) -> tuple:
    """Parse one subset expression. Raises ProfileError naming the rule it breaks."""
    if isinstance(text, bool):
        return ("bool", text)
    if isinstance(text, int):
        return ("int", text)
    if not isinstance(text, str):
        raise ProfileError("syntax", f"expression of YAML type {type(text).__name__}")
    return _Parser(text).parse()


# --------------------------------------------------------------------------
# Symbols and interval analysis
# --------------------------------------------------------------------------
@dataclass
class Sym:
    name: str
    origin: str                 # "seq" | "param" | "value"
    kind: str | None = None     # "int" | "bool" | None (not referable)
    lo: int = 0
    hi: int = 0
    seq_index: int = -1         # position in seq for origin == "seq"
    refusal: tuple[str, str] | None = None  # (rule, reason) if referencing it is refused
    expr: object = None         # parsed AST for value instances
    raw_expr: object = None
    max_seq_dep: int = -1       # highest seq index a value instance depends on


@dataclass(frozen=True)
class Range:
    kind: str                   # "int" | "bool"
    lo: int = 0
    hi: int = 0

    @property
    def wide(self) -> bool:
        return self.kind == "int" and (self.lo < DOMAIN_LO or self.hi > DOMAIN_HI)


BOOL = Range("bool")


def int_type_range(t: str) -> tuple[int, int] | None:
    m = INT_TYPE_RE.match(t)
    if not m:
        return None
    bits = int(m.group(2)) * 8
    if m.group(1) == "u":
        return 0, (1 << bits) - 1
    return -(1 << (bits - 1)), (1 << (bits - 1)) - 1


_FLIP = {"<": ">", "<=": ">=", ">": "<", ">=": "<=", "==": "=="}


def guard_bounds(cond, base: dict[str, tuple[int, int]]) -> dict[str, tuple[int, int]]:
    """Bounds a condition implies when it is TRUE, for `and`-chains of
    `name OP literal` / `literal OP name`. Anything else implies nothing.

    Sound in every target because the guard is evaluated, and short-circuits,
    before the guarded expression: a field's `if:` before its `size:` /
    `repeat-expr:`, a ternary's condition before its true branch.
    """
    out = dict(base)

    def add(name: str, lo: int, hi: int) -> None:
        olo, ohi = out.get(name, (-(1 << 64), 1 << 64))
        out[name] = (max(olo, lo), min(ohi, hi))

    def walk(c) -> None:
        if c[0] == "and":
            walk(c[1])
            walk(c[2])
            return
        if c[0] != "cmp":
            return
        op, a, b = c[1], c[2], c[3]
        if a[0] == "int" and b[0] == "name":
            op, a, b = _FLIP.get(op), b, a
        if op is None or a[0] != "name" or b[0] != "int":
            return
        k = b[1]
        big = 1 << 64
        bounds = {"==": (k, k), ">=": (k, big), ">": (k + 1, big),
                  "<=": (-big, k), "<": (-big, k - 1)}.get(op)
        if bounds:
            add(a[1], *bounds)

    walk(cond)
    return out


class _Eval:
    """Type/kind + interval evaluation of one expression in one type's scope."""

    def __init__(self, scope: dict[str, Sym], ctx: "_TypeCtx", limit_seq: int | None):
        self.scope = scope
        self.ctx = ctx
        self.limit_seq = limit_seq   # refs must be to seq fields with index < limit_seq
        self.max_seq = -1
        self.narrow: dict[str, tuple[int, int]] = {}  # guard-implied bounds in force

    def ev(self, node, allow_wide: bool = False) -> Range:
        tag = node[0]
        if tag == "int":
            v = node[1]
            if not DOMAIN_LO <= v <= DOMAIN_HI:
                raise ProfileError("width", f"literal {v:#x} is outside [-2^31, 2^31)")
            return Range("int", v, v)
        if tag == "bool":
            return BOOL
        if tag == "name":
            return self.name(node[1], allow_wide)
        if tag == "neg":
            r = self.int_(node[1])
            return self.fit(Range("int", -r.hi, -r.lo), "unary -")
        if tag == "not":
            self.bool_(node[1])
            return BOOL
        if tag in ("and", "or"):
            self.bool_(node[1])
            self.bool_(node[2])
            return BOOL
        if tag == "tern":
            self.bool_(node[1])
            saved = dict(self.narrow)
            self.narrow = guard_bounds(node[1], self.narrow)
            try:
                a = self.ev(node[2], allow_wide)
            finally:
                self.narrow = saved
            b = self.ev(node[3], allow_wide)
            if a.kind != b.kind:
                raise ProfileError("kind", "ternary branches differ in kind (int vs bool)")
            if a.kind == "bool":
                return BOOL
            return Range("int", min(a.lo, b.lo), max(a.hi, b.hi))
        if tag == "cmp":
            op = node[1]
            a = self.ev(node[2], allow_wide=True)
            b = self.ev(node[3], allow_wide=True)
            if a.kind != b.kind:
                raise ProfileError("kind", f"'{op}' compares int with bool")
            if a.kind == "bool" and op not in ("==", "!="):
                raise ProfileError("kind", f"'{op}' on bools")
            if a.kind == "int" and ((a.wide and b.lo < 0) or (b.wide and a.lo < 0)):
                raise ProfileError("sign", f"'{op}' compares a u4 with a possibly-negative value "
                                   "(C++ converts the negative side to unsigned)")
            return BOOL
        if tag == "bin":
            return self.binop(node[1], node[2], node[3])
        raise ProfileError("syntax", f"unknown node {tag}")

    def int_(self, node, allow_wide: bool = False) -> Range:
        r = self.ev(node, allow_wide)
        if r.kind != "int":
            raise ProfileError("kind", "a bool where an int is needed")
        return r

    def bool_(self, node) -> None:
        if self.ev(node).kind != "bool":
            raise ProfileError("kind", "an int where a bool is needed")

    @staticmethod
    def fit(r: Range, what: str) -> Range:
        if r.wide:
            raise ProfileError("width", f"{what} can reach [{r.lo}, {r.hi}], outside [-2^31, 2^31)")
        return r

    def binop(self, op, ln, rn) -> Range:
        wide_ok = op in ("&", ">>")
        a = self.int_(ln, allow_wide=wide_ok)
        b = self.int_(rn, allow_wide=(op == "&"))
        if op == "+":
            return self.fit(Range("int", a.lo + b.lo, a.hi + b.hi), "'+'")
        if op == "-":
            return self.fit(Range("int", a.lo - b.hi, a.hi - b.lo), "'-'")
        if op == "*":
            ps = [a.lo * b.lo, a.lo * b.hi, a.hi * b.lo, a.hi * b.hi]
            return self.fit(Range("int", min(ps), max(ps)), "'*'")
        if op in ("/", "%"):
            if a.lo < 0 or b.lo < 1:
                raise ProfileError("sign", f"'{op}' needs a non-negative dividend and a divisor >= 1 "
                                   "(Python floors, C++ and Rust truncate)")
            if op == "/":
                return Range("int", a.lo // b.hi, a.hi // b.lo)
            return Range("int", 0, min(a.hi, b.hi - 1))
        if op == "<<":
            if a.lo < 0 or b.lo < 0 or b.hi > 31:
                raise ProfileError("sign", "'<<' needs a non-negative operand and a shift in [0, 31]")
            return self.fit(Range("int", a.lo << b.lo, a.hi << b.hi), "'<<'")
        if op == ">>":
            if a.lo < 0 or b.lo < 0 or b.hi > 63:
                raise ProfileError("sign", "'>>' needs a non-negative operand and a shift in [0, 63] "
                                   "(arithmetic vs logical shift differ on negatives)")
            return self.fit(Range("int", a.lo >> b.hi, a.hi >> b.lo), "'>>'")
        if op in ("&", "|"):
            if a.lo < 0 or b.lo < 0:
                raise ProfileError("sign", f"'{op}' on a possibly-negative operand")
            if op == "&":
                return self.fit(Range("int", 0, min(a.hi, b.hi)), "'&'")
            top = max(a.hi, b.hi)
            return self.fit(Range("int", max(a.lo, b.lo), (1 << top.bit_length()) - 1), "'|'")
        raise ProfileError("syntax", f"operator {op!r}")

    def name(self, ident: str, allow_wide: bool) -> Range:
        sym = self.scope.get(ident)
        if sym is None:
            raise ProfileError("unknown-name", f"`{ident}` is not a seq field, param or value instance here")
        if sym.refusal:
            if sym.origin == "value":
                raise ProfileError("refused-ref", f"`{ident}` was refused at its definition")
            raise ProfileError(*sym.refusal)
        if sym.origin == "seq":
            if self.limit_seq is not None and sym.seq_index >= self.limit_seq:
                raise ProfileError("ref-order", f"`{ident}` is parsed later (seq[{sym.seq_index}])")
            self.max_seq = max(self.max_seq, sym.seq_index)
        if sym.origin == "value":
            r = self.ctx.value_range(ident)
            dep = self.ctx.syms[ident].max_seq_dep
            if self.limit_seq is not None and dep >= self.limit_seq:
                raise ProfileError("ref-order", f"value instance `{ident}` depends on seq[{dep}], "
                                   "which is parsed later")
            self.max_seq = max(self.max_seq, dep)
        else:
            r = BOOL if sym.kind == "bool" else Range("int", sym.lo, sym.hi)
        if r.kind == "int" and ident in self.narrow:
            lo, hi = self.narrow[ident]
            r = Range("int", max(r.lo, lo), min(r.hi, hi))
        if r.wide and not allow_wide:
            raise ProfileError("width", f"`{ident}` is wide ([{r.lo}, {r.hi}]); mask (&) or shift (>>) "
                               "it into [-2^31, 2^31) before arithmetic")
        return r


# --------------------------------------------------------------------------
# Spec walk
# --------------------------------------------------------------------------
@dataclass
class _TypeCtx:
    path: str
    body: dict
    parent: "_TypeCtx | None"
    syms: dict[str, Sym] = field(default_factory=dict)
    out: list[Violation] = field(default_factory=list)
    _ranges: dict[str, Range] = field(default_factory=dict)
    _active: set[str] = field(default_factory=set)

    def flag(self, rule: str, where: str, message: str) -> None:
        self.out.append(Violation(rule, f"{self.path}{where}", message))

    def resolve_type(self, name: str) -> "dict | None":
        ctx = self
        while ctx is not None:
            types = ctx.body.get("types") or {}
            if name in types:
                return types[name]
            ctx = ctx.parent
        return None

    def value_range(self, ident: str) -> Range:
        if ident in self._ranges:
            return self._ranges[ident]
        if ident in self._active:
            raise ProfileError("syntax", f"value instance `{ident}` depends on itself")
        sym = self.syms[ident]
        self._active.add(ident)
        try:
            ev = _Eval(self.syms, self, limit_seq=None)
            # A bare wide value at the root is safe: nothing can wrap.
            r = ev.ev(sym.expr, allow_wide=True)
            sym.max_seq_dep = ev.max_seq
        finally:
            self._active.discard(ident)
        self._ranges[ident] = r
        return r


def _check_meta(meta, out: list[Violation]) -> None:
    if not isinstance(meta, dict):
        out.append(Violation("meta", "meta", "missing meta block"))
        return
    for k in meta:
        if k.startswith("-"):
            continue
        if k == "imports":
            out.append(Violation("meta", "meta.imports", "imports are refused (one self-contained file per spec)"))
        elif k not in META_KEYS:
            out.append(Violation("unknown-key", f"meta.{k}", f"meta key `{k}`"))
    if meta.get("endian") not in ("le", "be"):
        out.append(Violation("meta", "meta.endian", "endian must be the literal `le` or `be`"))
    if meta.get("bit-endian", "be") != "be":
        out.append(Violation("meta", "meta.bit-endian", "only bit-endian `be` (MSB-first, deku's default)"))
    enc = meta.get("encoding")
    if enc is not None and enc not in ENCODINGS:
        out.append(Violation("string", "meta.encoding", f"encoding {enc!r}; only ASCII / UTF-8"))


def _attr_symbol(name: str, attr: dict, index: int) -> Sym:
    """What a later expression may know about this seq field."""
    sym = Sym(name, "seq", seq_index=index)
    t = attr.get("type")
    if "if" in attr:
        sym.refusal = ("ref-kind", f"`{name}` is if:-gated (an Option in Rust, None in Python)")
    elif "repeat" in attr:
        sym.refusal = ("ref-kind", f"`{name}` is an array")
    elif "enum" in attr:
        sym.refusal = ("enum-ref", f"`{name}` is enum-typed; ksc types it as an enum object")
    elif t is None:
        sym.refusal = ("ref-kind", f"`{name}` is a byte array")
    elif isinstance(t, str) and int_type_range(t):
        lo, hi = int_type_range(t)
        if hi > (1 << 32) - 1 or lo < DOMAIN_LO:
            sym.refusal = ("width", f"`{name}` is a 64-bit integer; not usable in expressions")
        else:
            sym.kind, sym.lo, sym.hi = "int", lo, hi
    elif isinstance(t, str) and BIT_TYPE_RE.match(t):
        n = int(BIT_TYPE_RE.match(t).group(1))
        if n == 1:
            sym.kind = "bool"
        else:
            sym.kind, sym.lo, sym.hi = "int", 0, (1 << n) - 1
    else:
        sym.refusal = ("ref-kind", f"`{name}` is a {'switch' if isinstance(t, dict) else t} "
                       "(struct / float / string)")
    return sym


def _param_symbol(p: dict, ctx: _TypeCtx, i: int) -> Sym | None:
    name = p.get("id")
    t = p.get("type")
    sym = Sym(str(name), "param")
    if t == "bool":
        sym.kind = "bool"
    elif isinstance(t, str) and int_type_range(t) and int_type_range(t)[1] <= (1 << 32) - 1:
        sym.kind = "int"
        sym.lo, sym.hi = int_type_range(t)
    else:
        ctx.flag("params", f".params[{i}]", f"param `{name}` of type {t!r}; only integer and bool params")
        sym.refusal = ("params", f"param `{name}` is not an integer or bool")
    return sym


def _check_expr(ctx: _TypeCtx, where: str, raw, want: str, limit_seq: int | None,
                count: bool = False, guard=None, byte_size: bool = False) -> None:
    try:
        node = parse_expr(raw)
        ev = _Eval(ctx.syms, ctx, limit_seq)
        if guard is not None:
            ev.narrow = guard_bounds(guard, {})
        r = ev.ev(node, allow_wide=True)
        if r.kind != want:
            raise ProfileError("kind", f"expected {want}, got {r.kind}")
        if count and r.lo < 0:
            raise ProfileError("negative-count", f"can be negative ([{r.lo}, {r.hi}]); the targets "
                               "disagree there (a Python repeat yields nothing, C++ converts it to a "
                               "huge size_t, deku errors)")
        if byte_size and r.hi > SIZE_MAX_BYTES:
            raise ProfileError("unbounded-size", f"can reach {r.hi:#x} bytes, past {SIZE_MAX_BYTES:#x}; "
                               "the C++ reader allocates it before checking the stream. Read a u4 "
                               "length as u2 lo + u2 hi and switch on the hi word, "
                               "or guard it with `if: len <= 0xffff`")
    except ProfileError as e:
        ctx.flag(e.rule, where, f"{e.message}  (expr: {raw!r})")


def _check_call(ctx: _TypeCtx, where: str, tref: str, limit_seq: int) -> None:
    m = CALL_RE.match(tref)
    name, args = (m.group(1), m.group(2)) if m else (tref, None)
    if "::" in name:
        ctx.flag("type-ref", where, f"nested type path `{name}`; reference types by local name")
        return
    target = ctx.resolve_type(name)
    if target is None:
        ctx.flag("type-ref", where, f"unknown type `{name}`")
        return
    params = target.get("params") or []
    arglist = _split_args(args) if args is not None else []
    if len(arglist) != len(params):
        ctx.flag("type-ref", where, f"`{name}` takes {len(params)} argument(s), got {len(arglist)}")
        return
    for i, (arg, p) in enumerate(zip(arglist, params)):
        want = "bool" if p.get("type") == "bool" else "int"
        _check_expr(ctx, f"{where}({i})", arg, want, limit_seq)


def _split_args(text: str) -> list[str]:
    out, depth, cur = [], 0, ""
    for ch in text:
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


def _check_seq_attr(ctx: _TypeCtx, i: int, attr: dict, is_last: bool, bitpos: int) -> int:
    """Check one seq entry. Returns the bit position after it (-1 = byte-aligned, not in a run)."""
    where = f".seq[{i}]({attr.get('id', '?')})"
    for k in attr:
        if k.startswith("-") or k in SEQ_KEYS:
            continue
        ctx.flag(SEQ_REFUSED.get(k, "unknown-key"), f"{where}.{k}", f"seq key `{k}`")
    t = attr.get("type")
    guard = None
    if "if" in attr:
        _check_expr(ctx, f"{where}.if", attr["if"], "bool", limit_seq=i)
        try:
            guard = parse_expr(attr["if"])
        except ProfileError:
            guard = None
    rep = attr.get("repeat")
    if rep is not None:
        if rep == "expr":
            if "repeat-expr" not in attr:
                ctx.flag("repeat", f"{where}.repeat", "repeat: expr without repeat-expr")
            else:
                _check_expr(ctx, f"{where}.repeat-expr", attr["repeat-expr"], "int", i,
                            count=True, guard=guard)
        elif rep == "eos":
            if not is_last:
                ctx.flag("eos-not-last", f"{where}.repeat", "repeat: eos is only exact as the last field")
        else:
            ctx.flag("repeat", f"{where}.repeat", f"repeat: {rep} (until is not in the profile)")
    elif "repeat-expr" in attr:
        ctx.flag("repeat", f"{where}.repeat-expr", "repeat-expr without repeat: expr")
    if "size" in attr:
        _check_expr(ctx, f"{where}.size", attr["size"], "int", i, count=True, guard=guard,
                    byte_size=True)
    if attr.get("size-eos") and not is_last:
        ctx.flag("eos-not-last", f"{where}.size-eos", "size-eos is only exact as the last field")
    if "contents" in attr:
        extra = set(attr) - {"id", "contents", "doc", "doc-ref"}
        extra = {k for k in extra if not k.startswith("-")}
        if extra:
            ctx.flag("unknown-key", where, f"contents: combined with {sorted(extra)}")
        return -1

    # bit fields
    bm = BIT_TYPE_RE.match(t) if isinstance(t, str) else None
    if bm:
        n = int(bm.group(1))
        if bm.group(2):
            ctx.flag("bits", f"{where}.type", f"`{t}`: per-field bit endianness is refused")
        if n > 8:
            ctx.flag("bits", f"{where}.type", f"`{t}`: bit fields wider than 8 bits are refused")
        for k in ("if", "repeat", "size", "enum"):
            if k in attr:
                ctx.flag("bits", f"{where}.{k}", f"`{t}` with {k}: makes the bit run's length conditional")
        start = max(bitpos, 0)
        if (start % 8) + min(n, 8) > 8:
            ctx.flag("bits", f"{where}.type", f"`{t}` at bit {start % 8} crosses a byte boundary")
        return start + n
    if bitpos > 0 and bitpos % 8:
        ctx.flag("bits", where, f"previous bit run ends at bit {bitpos % 8}, not byte-aligned "
                 "(Kaitai realigns here, deku does not)")

    if isinstance(t, dict):
        _check_switch(ctx, where, t, i)
    elif isinstance(t, str):
        if t in ("str", "strz"):
            enc = attr.get("encoding", (ctx_root(ctx).body.get("meta") or {}).get("encoding"))
            if enc not in ENCODINGS:
                ctx.flag("string", f"{where}.encoding", f"encoding {enc!r}; only ASCII / UTF-8")
            if t == "str" and "size" not in attr and not attr.get("size-eos"):
                ctx.flag("string", where, "str needs size: or size-eos:")
            if t == "strz" and ("size" in attr or attr.get("size-eos")):
                ctx.flag("string", where, "strz with size:/size-eos: (padded strz) is refused")
        elif int_type_range(t) or FLOAT_TYPE_RE.match(t):
            if "size" in attr or attr.get("size-eos"):
                ctx.flag("unknown-key", where, f"size on primitive `{t}`")
            if "enum" in attr and not int_type_range(t):
                ctx.flag("unknown-key", f"{where}.enum", "enum on a non-integer")
            if "encoding" in attr:
                ctx.flag("unknown-key", f"{where}.encoding", "encoding on a number")
        else:
            _check_call(ctx, f"{where}.type", t, i)
    elif t is None:
        if "size" not in attr and not attr.get("size-eos"):
            ctx.flag("unknown-key", where, "byte array needs size: or size-eos:")
        if "enum" in attr:
            ctx.flag("unknown-key", f"{where}.enum", "enum on a byte array")
    else:
        ctx.flag("type-ref", f"{where}.type", f"type of YAML kind {type(t).__name__}")
    return -1


def _check_switch(ctx: _TypeCtx, where: str, t: dict, i: int) -> None:
    extra = set(t) - {"switch-on", "cases"}
    if extra:
        ctx.flag("switch", f"{where}.type", f"switch keys {sorted(extra)}")
    _check_expr(ctx, f"{where}.type.switch-on", t.get("switch-on"), "int", i)
    cases = t.get("cases") or {}
    if "_" not in cases:
        ctx.flag("switch", f"{where}.type.cases", "no `_` default case (Python yields None, deku errors)")
    for key, target in cases.items():
        cw = f"{where}.type.cases[{key}]"
        if key != "_":
            if isinstance(key, bool) or not isinstance(key, int):
                try:
                    node = parse_expr(key)
                except ProfileError as e:
                    ctx.flag(e.rule, cw, e.message)
                    continue
                if node[0] != "int":
                    ctx.flag("switch", cw, f"case key {key!r} is not an integer literal")
                    continue
        if not isinstance(target, str) or int_type_range(target) or FLOAT_TYPE_RE.match(target) \
                or BIT_TYPE_RE.match(target) or target in ("str", "strz"):
            ctx.flag("switch", cw, f"case target {target!r}: cases must name user types")
            continue
        _check_call(ctx, cw, target, i)


def ctx_root(ctx: _TypeCtx) -> _TypeCtx:
    while ctx.parent is not None:
        ctx = ctx.parent
    return ctx


def _check_type(body: dict, path: str, parent: _TypeCtx | None, out: list[Violation]) -> None:
    ctx = _TypeCtx(path, body, parent)
    for k in body:
        if k.startswith("-") or k in TYPE_KEYS:
            continue
        ctx.flag("unknown-key", f".{k}", f"type key `{k}`")
    if parent is not None and "meta" in body:
        ctx.flag("meta", ".meta", "meta inside a nested type")

    if parent is None and body.get("params"):
        ctx.flag("params", ".params", "params on the root type: nothing can supply them to a "
                 "standalone parse")
    for i, p in enumerate(body.get("params") or []):
        sym = _param_symbol(p, ctx, i)
        ctx.syms[sym.name] = sym

    seq = body.get("seq") or []
    for i, attr in enumerate(seq):
        if isinstance(attr, dict) and "id" in attr:
            ctx.syms[str(attr["id"])] = _attr_symbol(str(attr["id"]), attr, i)

    instances = body.get("instances") or {}
    for name, inst in instances.items():
        iw = f".instances.{name}"
        if not isinstance(inst, dict) or "value" not in inst:
            keys = sorted(inst) if isinstance(inst, dict) else []
            ctx.flag("parse-instance", iw, f"parse instance ({', '.join(keys)}); only value instances")
            ctx.syms[name] = Sym(name, "value", refusal=("parse-instance", f"`{name}` is a parse instance"))
            continue
        for k in inst:
            if not (k.startswith("-") or k in INSTANCE_KEYS):
                ctx.flag("enum-ref" if k == "enum" else "parse-instance", f"{iw}.{k}",
                         f"value instance key `{k}`")
        try:
            node = parse_expr(inst["value"])
            ctx.syms[name] = Sym(name, "value", expr=node, raw_expr=inst["value"])
        except ProfileError as e:
            ctx.syms[name] = Sym(name, "value", refusal=(e.rule, f"value instance `{name}` is outside the subset"))
            ctx.flag(e.rule, f"{iw}.value", f"{e.message}  (expr: {inst['value']!r})")

    for name, sym in ctx.syms.items():
        if sym.origin == "value" and sym.refusal is None:
            try:
                ctx.value_range(name)
            except ProfileError as e:
                sym.refusal = (e.rule, f"value instance `{name}`: {e.message}")
                ctx.flag(e.rule, f".instances.{name}.value", f"{e.message}  (expr: {sym.raw_expr!r})")

    bitpos = -1
    for i, attr in enumerate(seq):
        if not isinstance(attr, dict):
            ctx.flag("unknown-key", f".seq[{i}]", "seq entry is not a mapping")
            continue
        bitpos = _check_seq_attr(ctx, i, attr, i == len(seq) - 1, bitpos)
    if bitpos > 0 and bitpos % 8:
        ctx.flag("bits", ".seq", f"type ends inside a bit run (bit {bitpos % 8})")

    out.extend(ctx.out)
    for name, sub in (body.get("types") or {}).items():
        if isinstance(sub, dict):
            _check_type(sub, f"{path}types.{name}", ctx, out)


def check_spec(spec: dict) -> list[Violation]:
    """Every place `spec` (a loaded .ksy document) leaves the profile."""
    out: list[Violation] = []
    _check_meta(spec.get("meta"), out)
    _check_type(spec, "", None, out)
    return out


def check_file(path: Path) -> list[Violation]:
    return check_spec(yaml.safe_load(Path(path).read_text()))


def is_per_version_shape(spec: dict) -> bool:
    """Informational: the root dispatches its body on an earlier root seq field.

    That is the shape the per-version profile restructures towards (`seq: version` + a switch-on
    the version). Not a profile rule: the framing tier has no version byte.
    """
    seq = spec.get("seq") or []
    names = set()
    for attr in seq:
        t = attr.get("type") if isinstance(attr, dict) else None
        if isinstance(t, dict) and str(t.get("switch-on", "")).strip() in names:
            return True
        if isinstance(attr, dict) and "id" in attr:
            names.add(str(attr["id"]))
    return False


#: The four answers `version_pin` gives, and what each means for a record whose
#: version nobody checked.
VERSION_PIN_STATUSES = {
    "pinned": "decodes the listed versions; any other keeps its bytes undecoded",
    "unpinned": "reads `version` and decodes every value as one layout: a guess",
    "drops-unknown": "dispatches on `version`, but the `_` case does not keep the bytes",
    "no-version": "no root field called `version`",
}

_VERSION_NAME_RE = re.compile(r"(?<![A-Za-z0-9_])version(?![A-Za-z0-9_])")


def keeps_bytes(types: dict, name) -> bool:
    """True when type ``name`` is one untyped `size-eos` byte array and nothing else.

    That is the only shape that keeps every byte of an unchecked version and
    decodes none of them.
    """
    body = types.get(name) if isinstance(name, str) else None
    if not isinstance(body, dict):
        return False
    seq = body.get("seq") or []
    return (len(seq) == 1 and isinstance(seq[0], dict) and seq[0].get("size-eos") is True
            and "type" not in seq[0] and not body.get("instances")
            and not body.get("params"))


def version_pin(spec: dict) -> dict:
    """How the root handles its `version` field (the version-pin rule).

    Returns ``{"status": ..., "versions": [...], "default": ...}``. The status
    is one of `VERSION_PIN_STATUSES`:

    - ``pinned``: a later root field is a `switch-on: version` with at least one
      integer case and a `_` case naming a `keeps_bytes` type. ``versions``
      lists the integer cases: the versions the spec decodes.
    - ``unpinned``: the root reads `version` and no root switch is keyed on
      exactly `version`. Every value is decoded as the same layout. A switch on
      an expression that only mentions `version` counts as unpinned too, because
      its case keys are then not the accepted versions.
    - ``drops-unknown``: the switch exists, but its `_` case is missing or names
      a type that decodes or discards bytes.
    - ``no-version``: the root has no field called `version`.

    Only the root `version` is judged. A nested discriminator (a subpacket
    version, say) is not.
    """
    seq = [a for a in (spec.get("seq") or []) if isinstance(a, dict)]
    types = spec.get("types") or {}
    seen_version = False
    mentions = None
    for attr in seq:
        t = attr.get("type")
        if seen_version and isinstance(t, dict) and "switch-on" in t:
            on = str(t.get("switch-on", "")).strip()
            cases = t.get("cases") or {}
            if on == "version":
                versions = sorted(k for k in cases if isinstance(k, int) and not isinstance(k, bool))
                default = cases.get("_")
                ok = bool(versions) and keeps_bytes(types, default)
                return {"status": "pinned" if ok else "drops-unknown",
                        "versions": versions, "default": default}
            if _VERSION_NAME_RE.search(on):
                mentions = on
        if attr.get("id") == "version":
            seen_version = True
    if not seen_version:
        return {"status": "no-version", "versions": [], "default": None}
    return {"status": "unpinned", "versions": [], "default": None, "switch_on": mentions}


#: Exit status of a command line that found no spec to work on.
NO_SPECS_EXIT = 2


def require_specs(specs: list[Path], ksy_dir: Path, tool: str) -> list[Path]:
    """Return ``specs``, or stop the command line when there are none.

    A run over every spec that finds no spec has measured nothing, so it must
    not report success. That happens when the package is installed without a
    clone (the specs are not package data) and the command runs from outside
    one: ``ksy_dir`` then names a directory with no ``.ksy`` in it.
    """
    if specs:
        return specs
    print(f"{tool}: no .ksy specs under {ksy_dir}. The commands read ksy/ and "
          f"write generated/ in a diagspec clone: git clone the repository and "
          f"run `pip install -e .` there.", file=sys.stderr)
    raise SystemExit(NO_SPECS_EXIT)
