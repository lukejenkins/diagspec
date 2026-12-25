# The per-version `.ksy` profile

**Status:** v1.
**Machine check:** `check_ksy_profile.py` (logic in `ksy_profile.py`, tests in
`tests/test_ksy_profile.py`).

This is the subset of Kaitai Struct that our `.ksy` → deku Rust emitter
accepts. A spec inside the profile must translate **exactly**. A spec outside it
is **refused** with a rule id and a reason, never translated approximately. The
Python and C++ are generated from the same `.ksy`
([`kaitai-emitter.md`](kaitai-emitter.md)), and ksc's output for a spec has to
agree with ours, so every rule below has to hold for **ksc's** output too.

Written from the published `.ksy` format documentation. ksc's source is never
read.

## Why a profile

deku is a derive macro over a **sequential** reader. A field is read once, in
order. Attributes such as `count`, `cond` and `ctx` can refer only to fields
already read. There is no seeking, no lazy instance, and no view of the
enclosing stream's size. Kaitai allows all three. The profile keeps the part of
Kaitai that maps one-to-one onto deku, and it pins the expression semantics that
were found diverging across targets.

## Target shape: one type per wire version

```yaml
seq:
  - id: version
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01          # one user type per wire version
        0xa1: va1
        _: unknown_version # required: unmatched versions keep their bytes
types:
  unknown_version:
    seq:
      - id: raw
        size-eos: true
```

This maps to a deku enum keyed on the version, `#[deku(ctx = "id: i64", id = "id")]`,
with one variant per case ([`deku-target-spec.md`](deku-target-spec.md) T18).
It replaces the flat idiom in which every version's fields sit in
one type behind `if: version == N` and `pos:` instances. `check_ksy_profile.py --census`
reports this shape per spec as information. For the per-code tier it is a rule,
the version pin below. The framing tier has no log-code version, so it is not
judged.

### Version pins: never guess, never drop

One file per log code holds every version of that code. One file per
version was considered and declined. Two rules follow, and
`check_ksy_profile.py --version-pins` checks both:

- **Never guess.** A per-code spec that reads `version` decodes only the
  versions its `switch-on: version` lists. A one-version code still takes the
  switch, with one case. A flat root that reads `version` and decodes every
  value as one layout is a guess about every version nobody checked.
- **Never drop a new version silently.** The `_` case must name a type that is
  one untyped `size-eos` byte array and nothing else, so a record of an unlisted
  version keeps every byte, undecoded. A new version of a code is a find: the
  bytes are there to work from, and a count of records per version shows it.

`ksy_profile.version_pin` gives each spec one of four answers:

| answer | meaning |
|---|---|
| `pinned` | a later root field is `switch-on: version`, with at least one integer case and a keep-the-bytes `_` case |
| `unpinned` | reads `version`, and no root switch is keyed on exactly `version`. A switch on an expression that only mentions `version` counts as unpinned, because its case keys are then not the accepted versions |
| `drops-unknown` | the switch exists, but its `_` case is missing, or names a type that decodes or discards bytes |
| `no-version` | no root field called `version` |

Two lists in `check_ksy_profile.py` hold what is not `pinned`, and
`tests/test_ksy_version_pin_8337.py` pins both:

- `VERSION_PIN_DEBT`: the nine specs that were `unpinned` when the rule landed
  (0x1477, 0x1480, 0x1544, 0x158C, 0x1D20, 0xB062, 0xB141, 0xB192, 0xB193). It
  may only shrink. Pin a spec, then delete its line in the same commit;
  a new spec can never join.
- `NO_VERSION_FIELD`: the four specs whose byte 0 is not a version (0x14D8,
  0x506C, 0x512F, 0xB110), each with what byte 0 is.

Only the root `version` is judged. A nested discriminator, such as a subpacket
version, is not: 0xB062, 0xB192 and 0xB193 already switch on theirs, with their
own keep-the-bytes default.

### Version status

One file holds versions that are grounded to different degrees, so every pinned
spec ends with a `-version-status` block: one entry per case of the root
version switch, keyed like the cases. Kaitai tools skip `-` keys, so the block
changes no generated parser. A spec with no version switch has no block.

```yaml
-version-status:
  0x04: {f3: bound, verdict: ground, fixtures: 4}
  0x09: {f3: untracked, fixtures: 4}
```

| key | meaning |
|---|---|
| `f3` | whether the layout of this version was checked against the modem firmware's own debug log text (F3 messages) printed alongside the same records. `bound`: a check for this exact version is on record (with `f3_scope: code`, a check of the log code as a whole). `legacy-credit`: credited from a check made before checks were recorded per version. `backfill`: a sibling version was checked, this one not yet. `f3-noted`: the log text was looked at, with no recorded result for this version. `never-f3`: not looked at. `untracked`: no record for this version at all |
| `f3_scope` | `code` when the `f3` value was recorded for the log code as a whole, not for this version |
| `verdict` | the recorded result, when there is one. `ground`: the log text labels the fields. `corroborate` / `confirm`: it agrees with the layout. `co-emit`: it is printed with the record and names the part of the firmware that writes it, but does not label the fields. `inconclusive`: the log text is printed at the same time, but no message carries a value that matches a field. `refute`: it contradicted an earlier layout, which was corrected. `demote`: it contradicted how the record was described, and that description was dropped. `silent` / `absent`: the firmware printed nothing that bears on the record. `n/a`: a check does not apply, because the firmware prints nothing for this version or the record carries nothing to check. A `bound` entry with no `verdict` has a check on record whose result is written out in prose rather than as one of these words |
| `fixtures` | how many distinct real records of this version the equivalence tests decode with every leg. `0` would mean no test checks the version at all |

The block is generated from the test fixtures and the review records where the
specs are developed, and refreshed with every release; do not edit it by hand.
`diagspec-filter` keeps the entries of the versions it keeps.

## Constructs

### Allowed

| `.ksy` | deku mapping | notes |
|---|---|---|
| `meta/endian: le` / `be` | the default for every multi-byte field's own `#[deku(endian = "...")]` (no type-level endian) | must be a literal; a switch is refused (`meta`) |
| `u1` `u2` `u4` `u8` `s1` `s2` `s4` `s8`, with optional `le` / `be` suffix | `u8` `u16` `u32` `u64` `i8` ... + per-field `endian` | `u8` / `s8` may be data but never enter an expression (`width`) |
| `f4` `f8` (± suffix) | `f32` / `f64` | data only; floats are not in the expression subset |
| `bN`, N ≤ 8 | `#[deku(bits = N)]`; `b1` → `bool` | bit order and alignment rules below (`bits`) |
| byte array: no `type`, `size: <expr>` | `Vec<u8>`, `count = "<expr>"` | |
| byte array: `size-eos: true` | `Vec<u8>`, `read_all` | last field of its type only (`eos-not-last`) |
| `type: <user>` | nested struct | resolved by local name in this type or an ancestor; `a::b` paths refused (`type-ref`) |
| `type: <user>` + `size: <expr>` | sized substream: generated `read_sized` helper | the inner type sees exactly `<expr>` bytes, as in Kaitai |
| `type: <user>(args)` + `params:` | `ctx = "..."` | params must be an integer type or `bool` (`params`) |
| `repeat: expr` + `repeat-expr:` | `Vec<T>`, `count = "<expr>"` | |
| `repeat: eos` | `Vec<T>`, `read_all` | last field of its type only (`eos-not-last`) |
| `if: <expr>` | `Option<T>`, `cond = "<expr>"` | closes the absent → `Ok(0)` gap; the field can't then be referenced (`ref-kind`) |
| `switch-on` + `cases` | enum with `ctx` + `id`, `id_pat = "_"` default | integer-literal keys, user-type targets, a `_` case required (`switch`) |
| `contents:` | `[u8; N]` with `assert_eq = "[..]"` | with no other keys |
| `enum:` on an integer seq field | raw integer kept; the enum is emitted as named constants | the field can't drive an expression (`enum-ref`) |
| value instance (`value:` only) | an `impl` method; inlined where a seq attribute uses it | the expression subset below |
| `type: str` + `size` / `size-eos` | `Vec<u8>` + a decoded accessor | `encoding: ASCII` or `UTF-8` only (`string`) |
| `type: strz` | `Vec<u8>`, read up to and consuming the `0x00`, terminator excluded | Kaitai's defaults only: no `terminator` / `consume` / `include` / `eos-error` / `size` (`string`) |
| `doc`, `doc-ref`, `title`, `license`, `xref`, `-`-prefixed keys | doc comments / ignored (one exception: the Rust emitter names enum variants from the `-version-filter` key that `diagspec-filter` writes, so a filtered parser keeps the full parser's names) | |

### Refused

| `.ksy` | rule | why |
|---|---|---|
| `pos:` instances, and every other parse instance (`type:` / `size:` / `io:` on an instance) | `parse-instance` | deku reads sequentially; a per-version type reads each version's fields in order, so positional re-reads aren't needed |
| `_io` (`.size`, `.pos`, `.eof`), `_root`, `_parent`, `_index`, `_` | `stream-ref` | no deku equivalent. `_io.size` arithmetic is also behind most of the ksc 0.11 Rust build failures. Pass enclosing values down as `params:` instead of `_parent` |
| `.` member access, `[]` indexing, `.as<T>` casts, method calls (`.size`, `.length`, `.to_i`) | `member-access` | no uniform meaning across the three targets; restructure so the value is a field or param of this type |
| enum members in expressions (`op::set_mask`), refs to an `enum:`-typed field | `enum-ref` | ksc types the field as an enum object, our Rust keeps the integer. Compare the raw integer instead |
| a ref to an array, byte array, struct, float, string or `if:`-gated field | `ref-kind` | an absent `Option`, a list or a float has no shared expression semantics |
| a seq attribute referring to a later field (directly or through a value instance) | `ref-order` | not parsed yet at that point in any target |
| a name that isn't a seq field, param or value instance of this type | `unknown-name` | Kaitai names are type-local; a value from an enclosing type comes in as a `params:` argument |
| `repeat: until` / `repeat-until` | `repeat` | no spec uses it; add it (as a deku `until` closure) when one needs it |
| `process:` | `process` | no spec uses it; decompression and XOR belong in enrichment |
| `valid:`, `pad-right`, `terminator` / `consume` / `include` / `eos-error`, unknown keys | `unknown-key` / `string` | no deku mapping chosen; none needed by a current spec |
| `meta/imports`, `meta/bit-endian: le`, a switch on `meta/endian` | `meta` | one self-contained file per spec; bit order below |
| `bN` with N > 8, a `bN` crossing a byte boundary, a run not ending byte-aligned, `bN` with `if:` / `repeat:` / `size:`, `bNle` / `bNbe` | `bits` | see below |
| switch without `_`, non-literal case keys, primitive case targets | `switch` | without `_`, ksc's Python leaves the field `None` while deku errors |
| `size:` / `repeat-expr:` that can be negative | `negative-count` | the targets disagree: a Python repeat yields nothing, C++ converts to a huge `size_t`, deku errors |
| `size:` that can exceed `0xFFFF` (a bare `u4` / `u8` length) | `unbounded-size` | every generated C++ reader calls `read_bytes(n)`, and the runtime allocates `n` before checking the stream, so a 9-byte input asks for ~4 GB. A DIAG log record is shorter than 64 KB, so no such size can be satisfied anyway. Fix: read the length as `u2` lo + `u2` hi and switch on the hi word, or guard the field with `if: len <= 0xffff`. `repeat-expr:` is not bounded this way: no target allocates a repeat up front, so a garbage count fails at EOF |

A ref to an instance that was refused at its own definition is reported once, as
`refused-ref`, so the census counts root causes rather than cascades.

## Expression subset

The grammar used by `size:`, `repeat-expr:`, `if:`, `switch-on:`, value
instances and type arguments. Precedence follows Kaitai, from lowest to highest
(bitwise operators bind **tighter** than comparisons, as in Python and Rust and
unlike C):

```
expr    := or ( "?" expr ":" expr )?        right-associative
or      := and ( "or" and )*
and     := not ( "and" not )*
not     := "not" not | cmp
cmp     := bitor ( ("=="|"!="|"<"|"<="|">"|">=") bitor )?    not chained
bitor   := bitand ( "|" bitand )*
bitand  := shift ( "&" shift )*
shift   := add ( ("<<"|">>") add )*
add     := mul ( ("+"|"-") mul )*
mul     := unary ( ("*"|"/"|"%") unary )*
unary   := "-" unary | primary
primary := INT | "true" | "false" | NAME | "(" expr ")"
INT     := decimal | 0x.. | 0b.. | 0o..   (underscores allowed)
NAME    := a seq field, param or value instance of THIS type
```

Not in the subset (`syntax`): floats, strings, `^`, `~`, chained comparisons.
Two kinds, `int` and `bool`, never mix (`kind`). `and` / `or` / `not` / `if:`
take bools; arithmetic, `size:`, `repeat-expr:` and `switch-on:` take ints.
Ternary branches must have the same kind.

### Width rule

> Every expression value, intermediate or final, lies in the **shared domain
> [-2³¹, 2³¹)**.

That is the only range where all three targets agree. Python ints are
unbounded, ksc's C++ computes in `int32_t` / `uint32_t`, unified on `i32`
, and our Rust computes in `i64`. The check is static interval
analysis:

- A field ref's range comes from its type: `u1` [0, 255], `s2` [-32768, 32767],
  `bN` [0, 2ᴺ-1], `b1` a bool. A param's range comes from its declared type.
- Each operator propagates the range (`+` adds bounds, `&` with a non-negative
  side is at most the smaller maximum, and so on). Any result outside the domain
  is a `width` violation.
- A **`u4`** ([0, 2³²)) is the one *wide* value. It may appear bare at the root
  of an expression (`size: len`, `switch-on: version`), in a ternary branch, or
  as the operand of `&`, `>>` or a comparison, which bring it back into the
  domain or compare it. It may not appear in `+ - * << /`, because there `uint32`
  wraps in C++ and doesn't in Python: `rec_len - 12` with `rec_len = 5` is
  4294967289 in C++ and -7 in Python. Mask or shift it first.
- `u8` / `s8` never enter an expression (`width`).

Rust emission widens every operand to `i64` first (`(x as i64) << 16`), so the
`u8 << 16` class can't occur. In C++ the rule guarantees that no
promotion or wrap is observable.

### Sign rule (`sign`)

Python floors, C++ and Rust truncate, and right shifts of negatives differ, so:

- `/` and `%`: dividend ≥ 0 and divisor ≥ 1.
- `<<`: operand ≥ 0, shift amount in [0, 31]. `>>`: operand ≥ 0, shift in [0, 63].
- `&` and `|`: both operands ≥ 0.
- A comparison between a wide `u4` and a possibly negative value is refused,
  because C++ converts the negative side to unsigned.

### Guards narrow ranges

A field's own `if:` (an `and`-chain of `name OP literal`) narrows `name` for
that field's `size:` / `repeat-expr:`. A ternary's condition narrows its true
branch the same way. So `size: n - 3` with `if: n >= 3` is accepted, and
`a2 > 1 ? (a2 - 1) * 4 : 0` too. This is sound in every target, because the
guard is evaluated (and short-circuits) first. Nothing else narrows: the analysis
is otherwise path-insensitive, so a bound that only holds in practice ("minimum
12 by the doc") must be written as a guard.

## Bit fields

- Only `meta/bit-endian: be`, the Kaitai default. `bN` then reads **MSB-first**,
  which is also deku's default bit order. ksc's Python emits `read_bits_int_be(N)`.
- **Pin:** `0x512f`'s L3 block reads its second octet as `skip_indicator` (`b4`)
  then `protocol_discriminator` (`b4`). Over the bytes `01 A5 00 FF`, ksc's Python
  yields `skip_indicator = 0xA`, `protocol_discriminator = 0x5`,
  `message_type = 0` (`tests/test_ksy_profile.py::test_bit_order_pin_on_ksc_python`).
  The deku emitter's output must give the same values on the same bytes.
- N ≤ 8, and no field crosses a byte boundary. Then MSB-first single-byte reads
  agree, and deku's `endian` attribute, which applies to multi-byte bit reads,
  never comes into play.
- A run of `bN` fields must **end byte-aligned**. Kaitai realigns to the next
  byte when a byte-sized field follows a bit run, and deku doesn't: it would read
  the next `u1` starting mid-byte. ksc emits `align_to_byte()` in C++; since
  ksc 0.11 the Python runtime realigns on every byte read instead.
- A `bN` field can't take `if:` / `repeat:`, because the run's length would
  become conditional.

## What the census says

`check_ksy_profile.py --census` reports every spec, per-code and framing. **Every
counted spec fits the profile: the migration is complete.** Five framing
specs are census-exempt (next section). The last spec to migrate,
`framing/diag_hdlc_frame`, went 44 → 20 violations and became the fifth
exemption (§ Census exemptions).
`tests/test_ksy_profile.py::test_every_non_exempt_spec_fits` keeps it that way:
a new spec either fits or is exempted by a stated decision.

When the profile was filed, 18 of 61 specs fit: the specs that never
used the flat idiom (`_smoke`, 0x1477, 0x1480, 0x1544, 0x158c, 0x1c8f, 0x1d20,
0xb141, and 10 framing specs, including the `diag_multi_radio_0x98` envelope).
The rest migrated one code per commit. Two migrations needed a
length-dependent layout:

- **0x1476** has one type per layout regime around a shared 68-byte
  `fix_block`. Its v2 length-only fork (291 B `_POS_FMT` vs 797 B MDM9600) is an
  in-bytes switch on the u16 at 19 (`fake_align`'s zero pad vs MDM9600's
  non-zero gps_week). The two residues where that byte and diaggrok's length can
  disagree are pinned by its per-version test, and the carved gps_fix leg
  refuses both.
- **0x1874** (104 violations before migrating, seven versions, two body_type
  tails): its v11 type-6 tail keeps block + entries as one raw `rest`, a
  length-only split the profile cannot express (the entry count reads 1 on
  records that carry none), pinned against diaggrok by its per-version test.

`tests/test_ksy_profile.py::FITS_AT_6574` is a ratchet: a spec that fits stays
fitting, and a migrated spec joins the list.

## Census exemptions

Five framing specs are outside the profile **by decision, not by backlog**
. For the three control opcodes this is option (c) below. The census
lists them last, counts them out of the denominator, and leaves their
violations out of the rule totals; `check_ksy_profile.py::CENSUS_EXEMPT` holds
the set and the reason, pinned by `tests/test_ksy_profile.py`.

| spec | why the profile cannot express it |
|---|---|
| `framing/diag_log_config_0x73.ksy` | A SET_MASK request and its response are the same shape 4 bytes apart (the response inserts `status`). Direction is a root `params: is_response`, supplied from what the capture recorded |
| `framing/diag_ext_msg_config_0x7d.ksy` | Every sub-command's response inserts or replaces one word at the same offset as its request; sub-command 5 puts STATUS exactly where the request's reserved bytes are. Same root `params: is_response` |
| `framing/diag_event_report_0x60.ksy` | The request is the 2-byte frame; the spec sniffs it as `_io.size == 2`. A stream-size test, which deku's sequential reader has no view of |
| `framing/diag_hdlc_stream.ksy` | Each element is a `terminator: 0x7e` scan over still-escaped bytes (`consume`, `include: false`, `eos-error: false` for a capture cut mid-frame). The profile has no terminator construct. The scan sits one layer below the HDLC unescape, which is a transform no layout language expresses, so the bytes it yields are not yet a record layout |
| `framing/diag_hdlc_frame.ksy` | An HDLC frame has no length field. Its body ends where the 0x7E cut ends, minus the 2-byte CRC (`size: _io.size - 3`), and seven inlined bodies (the 0x4B QSH maskset, 0x60, and the identity family 0x00 / 0x13 / 0x1C / 0x1D / 0x7C) tell request from response by that length (`_io.size == N`). Every other violation was fixed first (44 → 20) |

**The HDLC stream.** Its
`string` violations are the frame terminator, and its other seven are
convenience value instances (`is_empty`, `is_runt`, `lead_byte`) that could be
dropped. The terminator cannot. Making the spec fit would need a new profile
construct, a terminator-delimited byte array with deku `until` semantics plus
the unterminated-tail rule, and that buys nothing: a Rust consumer that deframes
HDLC must unescape as it scans, so a deku parser of
escaped elements has no caller. Nothing drift-maps or carves it.
`tests/test_framing_ksy.py` still parses it three-way with ksc. **Revisit
trigger:** a second spec needs a terminator-delimited field, or a Rust consumer
wants escaped frame boundaries from the generated crate.

**The HDLC frame.** It was the last spec of the migration. Of its 44
violations, 24 had nothing to do with the frame length,
and they were fixed before the exemption. The opcode switches compare raw
integers (`diag_opcode` stays as the name table). The 0x4B pair switch has an
explicit `_: opaque_body`. The binding name is `name_len - 1` ASCII bytes plus
a `terminator` u1 instead of a padded strz. `ext_msg_body.source_file` is
unconditional again, the same stanza as `diag_ext_msg_0x79`. The 20 that remain
are one cause. The frame carries no length: the 0x7E cut is the length, so the
body is `_io.size - 3`. Seven inlined bodies then read their direction from the
body length: the 0x4B QSH maskset (4 vs ≥ 16 bytes), 0x60 (1 byte), and the
identity family (empty is the request; for 0x13, malformed). The two `ref-kind`s
are the event stanza copied verbatim from the exempt 0x60 spec.
`test_the_hdlc_frame_carries_only_the_frame_length_class_its_reason_names` pins
that set, so a violation of any other kind fails the test rather than hiding
inside the exemption. Making the frame fit would need option (a) below, a root
`frame_len` param passed down to each body as deku `ctx`, or a CRC-stripped
input contract that still leaves the seven direction sniffs. Nothing
drift-maps or carves the frame. **Revisit trigger:** the same as the control
opcodes: a deku consumer wants dispatched frames from the generated crate.

For the three control opcodes, the direction is **not in the bytes**, and the profile refuses both ways of
supplying it from outside (root `params`, `stream-ref`). The options were:

- **(a)** extend the profile and the emitter with root **integer / bool
  `params:`** (deku top-level `ctx`). ksc already supports this, and the harness
  passes the parameter today. Costs an emitter feature with no consumer.
- **(b)** split each opcode into a request spec and a response spec (two files,
  two `meta/id`s). Costs a second copy of every shared stanza in
  `diag_hdlc_frame.ksy`, whose opcode bodies stay inlined.
- **(c)** leave the three outside the profile as a **documented census
  exemption**. Chosen: nothing carves them (`decoder_drift_map.yaml` and `carve/`
  have no framing entries) and no Rust consumer reads them, so there is no
  decode to keep equivalent.

**Revisit trigger:** a deku consumer wants one of these opcodes. Then (a) is the
route, and the exemption comes off as the spec migrates. The exemption is not
license to let the three drift: `tests/test_framing_ksy.py` still parses them
three-way with ksc, and `fits` stays a measurement, so a spec that comes to fit
must leave `CENSUS_EXEMPT` (a test fails until it does).

The 0xB8B5 "90 B shell exemption" is a different thing: a length-only
record-shape divergence documented inside a spec that **does** fit the profile.

## Decisions log

| Open question | Decision |
|---|---|
| `process:` | refused: unused; enrichment's job |
| `repeat: until` | refused until a spec needs it |
| `repeat: eos` | allowed as the type's last field → `read_all` |
| value instances | allowed, restricted to the expression subset; emitted to all three targets (ksc for py / C++, a method in Rust, inlined into seq attributes) |
| integer width | the shared domain [-2³¹, 2³¹), checked by interval analysis |
| bit order | `be` only, N ≤ 8, no byte crossing, runs end aligned; pinned on 0x512f |
| sized substreams (`size:` + user type) | allowed via a generated `read_sized` helper, so subpacket containers (0xB063 v0x01) stay expressible |
| `_parent` | refused: use `params:` (deku `ctx`) |
| strings | `str` (sized) and default `strz`, ASCII / UTF-8 only. The bytes must decode in the declared encoding: ksc's Python raises otherwise, and the deku emitter checks the same way. ksc's C++ (built with `KS_STR_ENCODING_NONE`) doesn't check, a pre-existing gap between ksc's two outputs that the deku emitter's fuzz found; ksc 0.11 Rust transcodes as windows-1252. **Accepted and documented.** No shipping native leg reads a `str` / `strz` field — the five users are all framing-tier specs, and the framing tier is not carved into a native decoder (`decoder_drift_map.yaml` and `carve/` have no framing entries). `tests/test_string_encoding_6593.py` pins the three behaviours on a 0x7C payload with a 0x85 byte, with the well-formed payload as the positive control. Revisit (option a: byte arrays + enrichment) only if a native leg ever reads one of these strings — the drift map is where that would appear |
| root `params:` | refused (`params`): nothing can supply them to a standalone parse. The three control opcodes that need one for their direction are census-exempt instead (§ Census exemptions) |
