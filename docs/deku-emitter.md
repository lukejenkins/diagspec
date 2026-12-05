# The `.ksy` → deku Rust emitter

**Status:** v2. Apache-2.0, clean-room.
**Code:** `rust_emit.py` (emitter), `tests/test_rust_emit.py`, and an
equivalence harness that runs outside this tree. **Output:** `generated/rs/`, a
Cargo crate. **Style spec:** [`deku-target-spec.md`](deku-target-spec.md).

The emitter turns a `.ksy` that fits the per-version profile
([`ksy-profile.md`](ksy-profile.md)) into deku Rust: derived structs and
version-keyed enums. Its siblings in `kaitai_emit.py` generate the Python and
C++ from the same specs ([`kaitai-emitter.md`](kaitai-emitter.md)); ksc
generated those before. A spec outside the profile is **refused**
(`EmitRefused`, with the profile violations); it's never translated
approximately.

## Provenance

The `.ksy` side is written from the published `.ksy` documentation and the
profile; ksc's source is never read.

The Rust output style is clean room to two specs and nothing else:

- **deku 0.20.2** (MIT OR Apache-2.0): its rustdoc, attribute reference,
  examples, changelog and derive source;
- **the interface rayhunter expects** of a parser crate it consumes, as recorded
  in a facts-only interface fact sheet: deku 0.20 with the `logging`
  feature, Rust edition 2024, log bodies that are variants of a body enum
  dispatched by `id` on `log_type` with ctx `log_type: u16, hdr_len: u16`,
  `DekuRead` + `DekuWrite`, endian set per field, `lsb` bit order passed to
  nested types as a `deku::ctx::Order` ctx, and no panics on malformed input.

[`deku-target-spec.md`](deku-target-spec.md) is that spec: rules T1..T24, each
citing the deku item or the fact it comes from. The table below maps every
output convention to its rule.

## Running it

```sh
python rust_emit.py --all                  # regenerate generated/rs
python rust_emit.py --check                # exit 1 if generated/rs is stale
python rust_emit.py ksy/diag_0xb114.ksy    # print one module
cd generated/rs && cargo build --offline && cargo test --offline \
  && cargo clippy --offline --all-targets -- -D warnings
```

`--all` emits every profile-clean spec. A spec joins the crate as soon as it
fits, which is how the per-version migrations land in Rust. The crate
asks for `deku = { version = "0.20", features = ["logging"] }` plus `log`, and
the committed `Cargo.lock` resolves deku and deku_derive 0.20.2; it builds
`--offline` from the cargo cache. `target/` is ignored.

## Conformance to the spec

Each convention of the v1 output (emitter version 1) against the spec, and what
v2 changed. `differs` rows were changed in the emitter; nothing is left
non-conforming.

| convention | rule | v1 | status | v2 |
|---|---|---|---|---|
| edition / rust-version | T1 | 2021, none | differs | `edition = "2024"`, `rust-version = "1.85"` (the 2024 floor, below the consumer's 1.98) |
| deku dependency | T2 | `deku = "=0.20.2"`, no features | differs | `deku = { version = "0.20", features = ["logging"] }`, `log = "0.4"`; lock stays 0.20.2 |
| derives | T3 | `DekuRead` only | differs | `Debug, Clone, PartialEq, DekuRead, DekuWrite` on every type |
| per-code root | T4 | `#[deku(endian = "little")]`, no ctx | differs | `#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x<code>, 0")]`; framing roots stay plain |
| body enum | T5 | none | differs | `src/log_body.rs`: `enum LogBody`, `ctx = "log_type: u16, hdr_len: u16", id = "log_type"`, one variant per code, with tests |
| nested-type ctx | T6 | `ctx = "endian: deku::ctx::Endian[, params]", endian = "endian"` | differs | params only; no ctx attribute when there are none |
| entry points | T7 | `dump` called `from_reader_with_ctx(.., ())` | differs | `dump` calls `from_bytes((bytes, 0))`; bodies also read through `from_reader_with_ctx(.., (log_type, hdr_len))` in the tests |
| endian | T8 | type-level, field `endian` only where a suffix differs from `meta/endian` | differs | every multi-byte field carries its own `endian = "little"` / `"big"`; no type-level endian |
| `bN` MSB-first | T9 | `bits = N`, no `bit_order` | conforms | unchanged |
| `lsb` bit order | T10 | unreachable: the profile refuses `bit-endian: le` | n/a | unchanged; the profile has to admit it first |
| `contents:` | T11 | `magic = b".."`, field `()` | differs | `[u8; N]` with `assert_eq = "[..]"` |
| byte `size:` | T12 | `Vec<u8>` + `count` | conforms | unchanged |
| repeats | T13 | `count` / `read_all` | conforms | unchanged |
| count arithmetic | T14 | `i64` operands, `usize::try_from(..)` → `DekuError` | conforms | unchanged |
| allocation | T15 | deku `count` on every `repeat: expr`, so a `u4` count pre-allocated | differs | a count whose range can pass `0xFFFF` is a `reader` loop that reserves at most `rt::PREALLOC_MAX` |
| errors | T16 | `DekuError` only, no `unwrap` in parsers | conforms | unchanged |
| sized substream | T17 | `reader = "crate::rt::read_sized(..)"` | differs (no writer) | plus `writer = "crate::rt::write_sized(..)"`; every `reader` field has a `writer` |
| `switch-on` enum | T18 | `ctx = "endian: deku::ctx::Endian, id: i64[, argN]"`, `id_pat = "_"` last | differs | `ctx = "id: i64[, argN]"`; the `_` variant has a variant-level `writer` |
| `if:` | T19 | `Option<T>` + `cond` | conforms | unchanged |
| value instances | T20 | `impl` method, inlined into attributes | conforms | unchanged |
| `params:` | T21 | ctx + `skip, default` field | conforms | unchanged |
| `enums:` | T22 | `pub mod <enum> { pub const .. }` | conforms | unchanged |
| naming, header | T23 | source + emitter version | conforms | header also names the style spec; `gen` (reserved in 2024) is a raw identifier |
| visibility | T24 | `pub` | conforms | unchanged |

The JSON `dump` shape the equivalence tests compare is unchanged: every
non-`contents` seq field, then every value instance, keyed by its `.ksy` name.

## Output shape

| `.ksy` | emitted Rust |
|---|---|
| per-code root (`diag_0x<code>`) | `#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x<code>, 0")] pub struct Diag0x<code> { .. }` |
| framing root, nested type | no ctx, or `#[deku(ctx = "<params>")]` |
| `switch-on` + `cases` | `pub enum <Type><Field>` (`<Type><Field>Switch` when a type already has that name, e.g. `emm.msg` beside a type `emm_msg`) with `ctx = "id: i64[, argN]"`, `id = "id"`; one variant per case, `#[deku(id_pat = "_", writer = "..")]` last |
| case target with args | the args ride in the enum's ctx (`arg0..`); a variant sees only its enum's ctx |
| `uN` / `sN` / `fN` | `u8..u64` / `i8..i64` / `f32` / `f64`; every multi-byte one with `endian = "little"` / `"big"` (its suffix, else `meta/endian`) |
| `bN` / `b1` | `#[deku(bits = N)] u8` / `bool` |
| byte array `size:` / `size-eos` | `Vec<u8>` with `count` / `read_all` |
| `repeat: expr` / `eos` | `Vec<T>` with `count` / `read_all`; a count that can pass `0xFFFF` → `reader` / `writer` loop |
| `if:` | `Option<T>` with `cond`; folded into the reader when the field has one |
| `size:` + user type / switch | `reader = "crate::rt::read_sized(deku::reader, n, ctx)"`, `writer = "crate::rt::write_sized(deku::writer, n, v, ctx)"`, a sized substream |
| `if:` + `repeat: expr` on a user type | `Option<Vec<T>>` read by a `reader =` loop with the guard folded in. deku's native `count` wraps the ctx in a `Limit<T, _>` whose `Copy` derive needs `T: Copy`, so it only compiles for primitive elements (which keep `count` + `cond`). First needed by 0x1350 v05 `entries` |
| `contents:` | `#[deku(assert_eq = "[0x..]")] pub x: [u8; N]` |
| `str` / `strz` | `Vec<u8>` through `crate::rt::text(..)`, which rejects bytes outside the declared encoding, as ksc's Python does; written back by `rt::write_bytes` / `rt::write_strz` |
| `params:` | ctx, plus a `#[deku(skip, default = "p")]` field so value instances can read it. That field **shadows** the ctx value, so a later field's attribute reads the param as a reference: `*p` (first exercised by 0xB0E2's `emm(sec_hdr_type)`; the unit test had only string-matched it) |
| value instance | `pub fn name(&self) -> i64` (or `bool`); **inlined** where a seq attribute uses it, because deku can't call a method on a struct it hasn't finished building |
| `enums:` | `pub mod <enum> { pub const MEMBER: i64 = ..; }`; the field keeps its raw integer |

Every expression is computed in `i64` (`(*x as i64) << 16`), so the
`u8 << 16` class can't occur. The profile's width rule keeps the results inside
[-2³¹, 2³¹), so `i64` agrees with ksc's Python and C++.

Each module allows four style lints that a mechanical translation trips by
construction: `manual_range_contains` (`n >= 3 and n < 9`), `nonminimal_bool`,
`identity_op` and `precedence`. Every other lint stays on under `-D warnings`.

## Verification

- **Build and lint.** `cargo build` and `cargo clippy --all-targets -D warnings`
  pass on the whole crate (`test_clippy_is_clean`). A positive control (an
  injected `x == x`) fails the same clippy run.
- **Body enum and write-back** (`cargo test`, `src/log_body.rs`, T5): every log
  body is read through `LogBody::from_reader_with_ctx(.., (log_type, hdr_len))`
  and standalone through `from_bytes`, on short and synthetic payloads; both
  must agree, an unmodelled `log_type` must be an error, and every parsed body
  must write back (`DekuWrite`) to bytes that read again to the same value.
- **Style rules** (`tests/test_rust_emit.py`): the body ctx and its default
  (T4), the manifest and body enum (T1, T2, T5), both derives on every type
  (T3), per-field endian with no nested `Endian` ctx (T6, T8), `assert_eq`
  constants (T11), and the non-pre-allocating loop for an unbounded count (T15).
  Mutation, v2: dropping `assert_eq` is killed by the unit test and by
  `0x99`'s equivalence.
- **Equivalence with the generated Python** (`test_rust_equals_generated_python`,
  one case per spec). Before the Python was generated by our own emitter
  this compared against ksc's Python. It is now our two emitters checking each
  other, and an independent check against ksc covers both. The Rust `dump`
  binary prints a JSON tree of every seq field and value instance. The
  equivalence harness builds the same tree from the Python object, guided by the
  same IR, and the two must be identical. `None` ↔ `null` is exact, so the
  absent → `Ok(0)` gap is closed. Inputs: every registry fixture of the
  code (all variants), the framing builders, plus a deterministic fuzz set
  (seeded random payloads, prefixed with the spec's leading magic, and
  truncations and bit flips of the real fixtures). Verdicts: `equal`,
  `both-error` (both refuse), or a failure (`mismatch` / `py-error` /
  `rust-error`). A spec where nothing parses fails the test, because it measured
  nothing.
  **First full run: 858 equal, 935 both-error, 0 disagreements over 1,793
  payloads, 20 specs.**
- **Bit-order pin** (`test_bit_order_pin_on_deku`): the profile's fixture
  `01 A5 00 FF` gives `skip_indicator 0xA`, `protocol_discriminator 0x5` on deku,
  matching ksc's Python.
- **Determinism:** `render_crate` twice is identical; one module under
  `PYTHONHASHSEED=1` and `=2` is identical; `--check` holds the committed crate
  to a fresh emit.
- **Mutation pass on the emitter, v1 output** (copy-restore, full test file, 9 of 9
  applied, 9 of 9 killed):

  | mutation | killed by |
  |---|---|
  | drop `bits = N` | `bit_order_pin_on_deku`, `per_field_endian_override_and_bits` |
  | invert the per-field endian override | `per_field_endian_override_and_bits` only: no profile-clean spec with fixtures had a `be` field at first. **Re-run once 0xB0E1 (`nas_mac: u4be`) joined:** also `rust_equals_ksc_python[diag_0xb0e1]`, as is dropping the override |
  | count / size off by one | 17 tests, incl. 14 specs' equivalence |
  | drop native `cond` | `count_cond_and_read_all`, `0x1544` equivalence |
  | `_` case first | `0xb063` / `0xb114` equivalence, `switch_is_a_ctx_keyed_enum..` |
  | ignore sized substreams | `0xb063` equivalence, `sized_substream_folds..` |
  | `strz` keeps its terminator | `0x7c` equivalence only, through its well-formed fixture |
  | drop `magic` | 11 tests, incl. 10 framing specs' equivalence |
  | `s2` → `u16` | `0x1477` / `0x1480` / `0xb114` equivalence |

- **Second reference: ksc 0.11's Rust target**. It's a separate tool,
  not a test, because it needs ksc 0.11 (run-only) and network for
  the Kaitai Rust runtime, which is only on git. It runs `ksc -t rust` on every profile-clean spec and generates a
  `dump` over ksc's accessors from our IR, so the JSON has our `rt::Dump` shape.
  It then diffs that against our `dump` on the same payloads as
  `test_rust_equals_ksc_python`. Its verdict logic is pinned offline by its own
  tests.
  **Result: AGREE.** 20 specs, 1,748 payloads (52 real):
  827 equal, 878 both-error, **0 mismatch**. The other verdicts:
  - **14 `none->default`, all on `0x1544`.** This is the absent → 0 gap:
    ksc-Rust reads an off-branch `if:` field as 0, where ours gives `None`.
  - **29 `ksc-rust-only-accepts`**, on the fuzzed `0x7c` / `0x00` strings. ksc-Rust
    decodes `encoding: ASCII` as windows-1252 (`0x85` becomes `…`), while ours
    and ksc's Python refuse it. This is the Rust sibling of the C++ string
    encoding gap.

  **`0xb114` is not compared:** ksc 0.11's Rust for it doesn't compile
  (`E0308`: a ternary with `i32` / `u16` arms). The tool is known to read red: a
  stale, little-endian `nas_mac` build of our crate gave 29 `mismatch` on 0xB0E1.

## Known limits

- **ksc's C++ doesn't check string encodings.** The C++ harness builds with
  `KS_STR_ENCODING_NONE`, so a non-ASCII byte in an `encoding: ASCII` field
  parses in C++ and fails in Python and in our Rust. The fuzz found this. It was
  already a gap between ksc's own two outputs; the profile doc records it.
- **The ksc 0.11 Rust reference is not part of the test suite.** It needs a
  ksc 0.11 install and network, so the tests compare against the generated
  Python only, and the Rust reference is run by hand.
- **Floats:** a NaN or infinity is compared as the strings `"NaN"` / `"inf"`.
