# Target spec for generated deku parsers

This is the spec that `harness/rust_emit.py` is held to. It says what one
generated deku parser of a DIAG log record must look like. It was written in a
clean room from two inputs only:

- **deku 0.20.2's own documentation and source** (MIT OR Apache-2.0): the crate
  rustdoc in `deku/src/lib.rs`, the attribute reference in
  `deku/src/attributes.rs`, `deku/src/error.rs`, `deku/src/impls/vec.rs`, the
  `examples/` directory, `CHANGELOG.md`, and the derive in
  `deku_derive/src/macros/`. Cited below as `lib.rs § Heading`,
  `attributes.rs § attr`, and so on.
- **The interface fact sheet**: what the consuming crate (rayhunter)
  expects of a parser it can call. Facts only, no code. Cited as F1..F9:

  | id | fact |
  |---|---|
  | F1 | the parser crate depends on deku 0.20 with features `["logging"]`; the lockfile resolves deku 0.20.2 / deku_derive 0.20.2 |
  | F2 | every crate uses Rust edition 2024 (consumer `rust-version` 1.98.0) |
  | F3 | log record bodies are variants of a body enum selected with deku `id` on `log_type`; the enum takes ctx `log_type: u16, hdr_len: u16`; a body must be able to sit in such an enum and accept or ignore that context |
  | F4 | entry points used: `from_bytes((&data, 0))` and `from_reader_with_ctx(&mut reader, ctx)` |
  | F5 | types derive both `DekuRead` and `DekuWrite` |
  | F6 | endianness is set per field (`endian = "little"` / `"big"`, both occur) |
  | F7 | bit-field parsers use `bit_order = "lsb"` on the type; nested types take the parent's bit order through a ctx of type `deku::ctx::Order` |
  | F8 | malformed or short input returns a deku error, never a panic; `count` length arithmetic saturates; fuzz tests cover header-length underflow |
  | F9 | constants / magic are checked with `assert` / `assert_eq` |

The input language is the `.ksy` profile ([`ksy-profile.md`](ksy-profile.md)).
That document says *which* `.ksy` constructs are accepted; this one says *how*
each accepted construct is spelled in deku. Where the two overlap (the profile
names a deku attribute in its mapping table), this spec wins.

Rule ids (T1..) are what the conformance table in
[`deku-emitter.md`](deku-emitter.md) refers to.

## Crate

**T1. Edition and toolchain.** `edition = "2024"` (F2). `rust-version` is a
floor, not a pin: it is set to the lowest version that builds the crate with
edition 2024, which is at or below the consumer's 1.98.0, so the crate builds in
the consumer's workspace and on any host toolchain that supports edition 2024.

**T2. deku dependency.** `deku = { version = "0.20", features = ["logging"] }`
(F1), with the default features left on: `std`, `bits`, `descriptive-errors`
(`deku/Cargo.toml [features]`). `bits` is needed for `bits = N` fields; `std`
for `Cursor` / `from_reader`. The `logging` feature makes the derive emit
`log::trace!` calls, so the crate also depends on `log`
(`lib.rs § Debugging decoders with the logging feature`: "import the `log`
crate"). The committed `Cargo.lock` resolves deku and deku_derive to 0.20.2.

## Types

**T3. Derives.** Every generated struct and enum derives
`Debug, Clone, PartialEq, DekuRead, DekuWrite` (F5; `lib.rs § Deku`: "Deriving
a struct or enum with `DekuRead` and `DekuWrite` provides bit-level, symmetric,
serialization/deserialization"). No hand-written `DekuReader` impl appears in
place of a derive, except where a construct has no attribute spelling (T17).

**T4. One root type per log code, shaped as a body.** The root type of a
per-code spec (`diag_0x<code>.ksy`) is a log *body*: the bytes after the log
header. It declares the body-enum context and a default for it:

```rust
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x<CODE>, 0")]
pub struct Diag0x<CODE> { ... }
```

- The ctx list matches F3's types and order exactly, so a body enum can pass its
  own ctx straight through: `#[deku(ctx = "log_type, hdr_len")]` on the variant
  field (`attributes.rs § ctx`: field-level ctx is "a list of expressions").
- The body **accepts and ignores** the context (F3 allows either). It ignores
  it because a profile spec never reads the enclosing stream's size
  (`ksy-profile.md`, rule `stream-ref`): the body's extent is the reader it is
  handed. The leading `_` keeps the unused binding warning-free.
- `ctx_default` is what makes a ctx-taking type a container again
  (`attributes.rs § ctx`: "will not implement DekuContainerRead or
  DekuContainerWrite unless ctx_default is also used"; `§ ctx_default`: "Use as
  a stand-alone container, using defaults"). So `from_bytes` works on a bare
  body (F4). The default `log_type` is the spec's own code; `hdr_len` is 0
  ("not supplied").

This is the documented deku idiom for "usable both nested and standalone". The
alternative, a ctx-free body wrapped by the enum without passing ctx, is also
valid deku but cannot later use `hdr_len` without changing every body's
signature; the ctx form keeps the F3 signature fixed now.

Framing-tier roots (`ksy/framing/`) are not log bodies and take no ctx: plain
containers.

**T5. A body enum is part of the crate.** The crate contains one enum that
dispatches every per-code body by `log_type`, in exactly the F3 shape:

```rust
#[deku(ctx = "log_type: u16, hdr_len: u16", id = "log_type")]
pub enum LogBody {
    #[deku(id = "0x<CODE>")]
    Diag0x<CODE>(#[deku(ctx = "log_type, hdr_len")] Diag0x<CODE>),
    ...
}
```

(`attributes.rs § id (top-level)`: the id "is already consumed or is given
externally".) It exists so the crate's own tests prove that every body sits in
an F3 enum; it is not a decoder the consumer must use. It has no catch-all:
`lib.rs § Enums`: "If no variant can be matched and the `default` is not
provided, a DekuError::Parse error will be returned", which is the right answer
for a code this crate does not model (`deku_derive` `deku_read.rs`: "Could not
match enum variant"). The crate's tests read every body both ways, through the
enum and standalone, and require the same value, and write every parsed body
back and read it again.

**T6. Nested types.** Every `types:` entry becomes its own struct. A nested type
receives from its parent exactly what deku forwards (`lib.rs § Composing`: "we
must pass the endian to all children via the context"; `attributes.rs § ctx`:
"Any child struct whose parent struct specifies these attributes MUST receive
them in ctx") plus its `params:`. Since endian is per field (T8) and never set
on a nested-type field, a nested type receives no `Endian`. It receives an
`Order` only under T10.

## Entry points

**T7. Entry points.** Generated code adds no entry point of its own; the
derived ones are the API (F4):

- `DekuContainerRead::from_bytes((&data, 0))` on a root body, returning
  `((rest, bit_offset), value)` (`lib.rs`, trait `DekuContainerRead`). Available
  through `ctx_default` (T4).
- `DekuReader::from_reader_with_ctx(&mut reader, (log_type, hdr_len))` on a
  root body, `()` on a framing root (`lib.rs`, trait `DekuReader`).
- `DekuContainerWrite::to_bytes()` for the write direction (T3).

Helper functions the crate needs (a JSON dump, a sized-substream reader) are
plain functions beside the types and never replace these.

## Integers, endian, bits

**T8. Endian per field.** No `endian` attribute on any type. Every integer and
float field wider than one byte carries `#[deku(endian = "little")]` or
`#[deku(endian = "big")]`, resolved from its `.ksy` type suffix or `meta/endian`
(F6; `attributes.rs § endian`: "Precedence: field > top-level"). One-byte
fields carry none (byte order is meaningless there). Rationale: a top-level
`endian` is forwarded as ctx to every child type (`attributes.rs § endian`
note), which would force every nested type to accept an `Endian` it does not
need; per-field endian keeps nested ctx lists minimal (T6).

**T9. Bit fields, MSB-first.** A `.ksy` `bN` (N ≤ 8, profile `bits`) is
`#[deku(bits = N)]` on the narrowest unsigned type, `bool` for `b1`
(`attributes.rs § bits`). The profile accepts only `bit-endian: be`, which is
deku's default `Msb0` (`attributes.rs § bit_order`: "By default all bits are
read in `Msb0`"), so such a type carries no `bit_order` attribute and passes no
`Order`.

**T10. Bit fields, LSB-first.** If a type's bit fields are LSB-first, the type
carries `#[deku(bit_order = "lsb")]` (F7; `attributes.rs § bit_order`, top-level
example). deku then forwards an `Order` to every field, nested ones included
(`deku_derive` `deku_read.rs`: `field_bit_order = f.bit_order.or(input.bit_order)`),
so each nested type reachable from it declares
`#[deku(bit_order = "order", ctx = "order: deku::ctx::Order")]` (F7; the
`examples/80211.rs` `Flags` pattern). Today's profile refuses `bit-endian: le`,
so no current spec reaches this rule; the emitter must produce this shape, not
another one, when the profile admits it.

## Constants

**T11. Constants are asserted, and kept as fields.** A `.ksy` `contents:` field
becomes a `[u8; N]` field with `#[deku(assert_eq = "[0x.., ...]")]` (F9;
`attributes.rs § assert_eq`). deku also offers `magic`, but `magic` consumes
the bytes without storing them, which F9's `assert` / `assert_eq` vocabulary
does not do. `assert_eq` keeps the constant as a field a consumer can see,
fails a read with `DekuError::Assertion`, and checks again before a write. The
JSON dump leaves the field out, as before: a constant carries no information.
Any other constant check uses `assert = "<bool expr>"` (`attributes.rs §
assert`).

## Sizes and repeats

**T12. Sized byte arrays.** `size: <expr>`, literal or computed, → `Vec<u8>`
with `count = "<expr as usize>"` (`attributes.rs § count`, "Specializations:
`Vec<u8>` ... one invocation to `read_bytes`"). One spelling for every byte
field keeps a field's Rust type independent of whether its `.ksy` size happens
to be a literal; `[u8; N]` is used only for `contents:` (T11), whose length is
part of what it asserts.

**T13. Repeats.** `repeat: expr` → `Vec<T>` with `count`. `repeat: eos` and
`size-eos: true` → `Vec<T>` / `Vec<u8>` with `read_all` (`attributes.rs §
read_all`: "Read values into the container until reader.end() returns true").
`repeat: until` (refused by today's profile) → `until = "|v: &T| ..."`
(`attributes.rs § until`). `bytes_read` (`attributes.rs § bytes_read`) is the
spelling for "N bytes' worth of elements"; the profile has no such construct
today, so it is not emitted.

**T14. Count arithmetic never panics or wraps (F8).** A `count` / size
expression is computed so that no input makes it panic or wrap:

- operands widen to `i64` before any arithmetic, so `u16 << 16` and a
  `hdr_len - 12` underflow cannot happen. The profile's width rule keeps every
  value inside [-2³¹, 2³¹), so no `i64` operation can overflow; a subtraction
  that goes below zero stays a small negative `i64` instead of wrapping. This
  is F8's saturating subtraction in its strict form: where `saturating_sub`
  would silently turn a negative length into 0, the negative value is kept
  and refused at the conversion below;
- the final `i64 → usize` conversion is `usize::try_from(x)` mapped to a
  `DekuError`, never `as usize`;
- no `/` or `%` by a value that can be zero (the profile's `sign` rule
  guarantees divisor ≥ 1).

**T15. Allocation is bounded by the input.** deku allocates before it reads:
`Vec<u8>` with `count` does `vec![0; n]` and `Vec<T>` with `count` does
`Vec::with_capacity(n)` (`impls/vec.rs`). A garbage count therefore must not
reach deku as a huge `n`. The profile already caps every byte `size:` at
`0xFFFF` (rule `unbounded-size`). A `repeat-expr:` whose range, computed from
its operands' types, can exceed `0xFFFF` elements does not use `count`: it is
read by a `reader = "..."` loop that reserves at most `0xFFFF` elements and
grows as elements arrive. The loop reads exactly the same elements, so the
result of every input is unchanged; a garbage count just fails at the end of
the input instead of first asking for gigabytes.

**T16. Errors are DekuError only (F8).** Generated code contains no `unwrap`,
`expect`, `panic!`, `unreachable!`, slice indexing or unchecked arithmetic on
input-derived values. Every failure is a `DekuError` (`error.rs`):
`Incomplete` on short input, `Assertion` from T11, from a refused count (T14)
or from a string outside its declared encoding, `Parse` from an unmatched `id`
(T5). The crate's tests run every body on short and synthetic inputs, and the
equivalence harness runs every spec on truncations, bit flips and seeded random
payloads; any panic there fails the test.

**T17. Sized substreams.** `type: <user>` with `size: <expr>` (the inner type
sees exactly `<expr>` bytes) has no deku attribute: deku reads sequentially from
one reader and has no limit-to-N-bytes for a single nested value
(`attributes.rs` attribute list). It is spelled as a field with
`reader = "..."` / `writer = "..."` (`attributes.rs § reader/writer`) calling a
generated helper that reads `<expr>` bytes and parses the inner type from those
bytes with `from_reader_with_ctx`; the write helper writes the inner value,
pads it with zeros to `<expr>` bytes and refuses one that is longer. Both
return `DekuError` on any failure. Every field that needs a hand-written
`reader` (T15, T17, strings, an `if:`-gated repeat of a struct) has the
matching `writer`, so `DekuWrite` stays derived (T3).

## Versions and conditionals

**T18. Version-keyed enums (`switch-on`).** A `switch-on: <expr>` with integer
cases becomes an enum keyed from ctx, the documented spelling when the id "is
already consumed or is given externally" (`attributes.rs § id (top-level)`):

```rust
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x<CODE>Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "...")]
    UnknownVersion(UnknownVersion),
}
```

The field that precedes it is read normally and passed with
`#[deku(ctx = "*version as i64")]` (`lib.rs § Context`: "`a` is a reference").
The id is an `i64` because a `.ksy` `switch-on` is an expression of the
profile's subset, which every target evaluates in a 64-bit domain; a bare field
is just the simplest such expression. Case arguments that a target type needs
ride in the same ctx (`arg0`, ...), because a variant sees only its enum's ctx.
The `.ksy` `_` case becomes `id_pat = "_"` (`attributes.rs § id_pat`, the
`VariantC` example), so an unlisted version decodes to the keep-the-bytes
variant instead of `DekuError::Parse`, matching the profile's "never drop" pin.
`id_pat` treats a variant's first field as storage for the id on write
(`attributes.rs § id_pat`: "The first field of the variant may be used for
storage"), which does not hold here, so the `_` variant writes its body with a
variant-level `writer` (`attributes.rs` attribute list: `reader` / `writer`,
scope "variant, field"). `id_type` (read the discriminant inside the enum) is
not used, because in every `.ksy` the discriminant is a named field of the
enclosing type that the dump must keep.

**T19. `if:` → `cond` + `Option`.** `if: <expr>` → `Option<T>` with
`cond = "<bool expr>"` (`attributes.rs § cond`). No `default` attribute: the
absent value is `Default::default()`, which is `None` (`attributes.rs §
default`: "Defaults to `Default::default()`").

**T20. Value instances.** A `.ksy` value instance (`value:` only) is not read
from the input, so it is not a struct field: a stored `skip` + `default` field
(`attributes.rs § skip`, `§ default`) would also be compared by `PartialEq` and
can drift from the fields it is computed from after a mutation. It is an
inherent `impl` method returning the computed value, and where a later seq
attribute uses it, its expression is inlined into that attribute (deku
attribute expressions see only fields already read and ctx, `lib.rs § Internal
variables and previously read fields`).

**T21. `params:`.** A nested type's `params:` become its top-level ctx list in
declaration order, with Rust integer / `bool` types (`attributes.rs § ctx`,
top-level "function argument list"); the call site passes
`ctx = "<expr>, ..."`. Field references in a ctx expression are references and
are dereferenced (`lib.rs § Context`). Each param is also kept as a
`#[deku(skip, default = "<param>")]` field (`attributes.rs § skip`, `§ default`),
because a value-instance method (T20) sees only `self`, not the ctx. Such a
field shadows the ctx binding of the same name, so later attributes read it as
a reference (`*param`).

**T22. Enums of names.** A `.ksy` `enum:` on an integer field keeps the raw
integer in the struct (profile `enum-ref`); the names are emitted as `pub const`
items, not as a deku enum, so an unknown value never becomes a parse error.

## Style

**T23. Naming and headers.** Types are `UpperCamelCase` of the `.ksy` id;
fields are the `.ksy` field ids (already `snake_case`, a Rust keyword as a raw
identifier). Each generated file starts with a header that names the `.ksy`
source, the emitter version, this spec, and says the file is generated. `.ksy`
`doc:` text is not copied into the Rust: it stays in the `.ksy`, the one source.

**T24. Visibility.** Types and fields are `pub`, so a consumer can match on a
variant and read a field without accessors.

## How this spec was revised

The first draft was written before the emitter was read. Reading it then showed
places where the draft had picked one of several valid deku spellings without a
reason that holds, and those rules were revised, each with its reason in the
rule: T11 (the dump never carried constants), T12 (one spelling for byte
fields), T14 (a kept negative is stricter than `saturating_sub`), T15 (a loop
instead of a clamp: deku's reader has no remaining-bytes query), T18 (an `i64`
id, and the `_` variant's writer, found when `DekuWrite` first failed to
compile), T21 (stored params) and T23 (no copied docs). Every other rule stands
as first written, and the emitter was changed to meet it.
