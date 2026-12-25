# The `.ksy` → Python / C++ emitters

**Status:** v1. Apache-2.0, clean-room.
**Code:** `kaitai_emit.py` (emitters), `tests/test_kaitai_emit.py`, and an
optional ksc comparison that runs outside this tree. **Output:**
`generated/py/`, `generated/cpp/`.

These emitters generate the checked-in Python and C++ that ksc used to
generate. **ksc is no longer a build step.** No JVM and no GPLv3 compiler
are needed to regenerate, build, or test anything in this tree. ksc is still
useful as an **independent check**, and only where it happens to be installed.

Written from the published `.ksy` documentation, the per-version profile, the
MIT runtimes' public API, and the public interface of the generated files that
our consumers already call. ksc's source is never read.

## Running it

```sh
python regen.py --all                           # regenerate generated/{py,cpp}
python regen.py --code 0xB062                   # one spec
python kaitai_emit.py --check                   # exit 1 if generated/ is stale
python kaitai_emit.py --cpp ksy/diag_0xb062.ksy
```

`regen.py` is the entry point, and it calls our emitter. The Rust leg is
`rust_emit.py --all`.

## What it accepts

The per-version profile ([`ksy-profile.md`](ksy-profile.md)), plus what the five
census-exempt framing specs need, because Python and C++ can express it even
though deku can't:

| construct | used by |
|---|---|
| `_io.size` in an expression | `diag_hdlc_frame`, `diag_event_report_0x60` |
| a byte array's `.size`, and `name[i]` | `diag_hdlc_stream` |
| `enum::member` in an expression or as a switch key, and a switch on an enum field | `diag_log_config_0x73`, `diag_ext_msg_config_0x7d` |
| root `params:` | `0x73`, `0x7d` |
| `terminator` / `include` / `consume` / `eos-error` byte arrays | `diag_hdlc_stream` |
| value instances with `if:` or `enum:` | `diag_hdlc_stream`, `0x60` |
| refs to an `if:`-gated field, and arithmetic outside the width rule | `0x60`, `0x73`, `0x7d` |

Anything else is refused (`EmitError`, with the path and the reason): `pos:` and
other parse instances, `_root` / `_parent`, `process:`, `repeat: until`,
`pad-right`, `valid:`, little-endian bit fields, `meta/imports`, encodings other
than ASCII / UTF-8, and unknown keys. A refusal means "add the construct, with a
test". Nothing is emitted approximately.

## Output shape: ksc's public API

The output keeps **ksc's public interface**, so no consumer changed when the
generator did. That covers the enrichment legs, the C++ verification dumpers, the
Python harness and the tests:

| | Python (`kaitaistruct`, MIT) | C++11 (vendored runtime, MIT) |
|---|---|---|
| type | `class Diag0xb062(KaitaiStruct)`, nested types as nested classes (`Diag0xb062.RachBodyV2`) | `class diag_0xb062_t : public kaitai::kstruct`, nested as `diag_0xb062_t::rach_body_v2_t` |
| constructor | `Cls(*params, _io, _parent=None, _root=None)` | `T(params..., kaitai::kstream* p__io, P* p__parent = nullptr, R* p__root = nullptr)` |
| integer / float | attribute | accessor returning `uint8_t` … `int64_t`, `float`, `double` |
| `bN` / `b1` | int / bool | `uint64_t` / `bool` |
| byte array, `str`, `strz` | `bytes` / `str` | `std::string` (`bytes_to_str`, so `KS_STR_ENCODING_*` applies) |
| user type | instance | `T*` owned by a `std::unique_ptr` |
| switch | the case's instance | the case type if every case shares it, else `kaitai::kstruct*` (consumers `dynamic_cast`) |
| `repeat` | `list` | `std::vector<E>*` |
| `if:` | attribute absent when the guard is false | `n_x` plus `_is_null_x()` |
| sized substream | `_raw_x` | `_raw_x()`, `_io__raw_x()` (and `_is_null__raw_x()` under `if:`) |
| value instance | memoized `@property` (`None` when its `if:` is false) | memoized `T x()` (plus `_is_null_x()`); the type is a field's own type, or `int32_t` for arithmetic (`int64_t` when an operand is a real 64-bit integer; a `bN` operand is stored as `uint64_t` but does not widen it, as in ksc), or `bool`, or the enum. A literal, or a ternary with a literal branch, is `int32_t` here where ksc picks a narrower type |
| `enums:` | `IntEnum`, fields resolved with `KaitaiStream.resolve_enum` | `enum e_t { E_MEMBER = n }` plus `_is_defined_e_t()` |
| `contents:` | `ValidationNotEqualError` | `kaitai::validation_not_equal_error<std::string>`, same `/seq/N` path |
| `_parent()` type | | the one type that constructs it, else `kaitai::kstruct*` |

The C++ realigns with `align_to_byte()` after a bit run, because the C++
runtime's byte reads don't realign on their own; the 0.11 Python runtime's do.
`repeat: expr` counts through `const int`, `%` goes through
`kaitai::kstream::mod`, and `/` floors in Python (`//`). The profile's sign and
width rules make those agree. The runtime gate (`API_VERSION` /
`KAITAI_STRUCT_VERSION`) comes from `kaitai_emit.RUNTIME_VERSION`, which
`tests/test_bootstrap_and_runtime.py` pins with the vendored C++ runtime and the
`kaitaistruct` floor.

## Verification

- **Freshness** (`test_every_spec_is_emitted_and_generated_is_fresh`). The
  committed `generated/` is exactly a fresh emit of every spec, on every host.
- **Determinism.** Each spec emits identically twice, and identically under
  `PYTHONHASHSEED=1` and `=2`.
- **Compiles clean.** Every `.cpp` builds under `g++ -std=c++11 -Wall -Wextra
  -Werror`.
- **Behaviour without ksc.** A synthetic spec that exercises every construct
  (magic, bit run then a big-endian read, an enum, a sized switch with a `_`
  case, an `if:` field, a parameterized repeated type, `strz`, guarded and enum
  value instances) parses to a pinned tree in Python and to the same tree in
  C++.
- **The whole diagspec suite** runs against our output: the three-way
  equivalence against the reference decoder (diaggrok == py == C++), every
  per-version test, every enrichment leg, and the Rust == Python fuzz.
- **ksc as the independent check** (`test_ours_equals_ksc`, which skips
  without ksc). It compiles every spec with ksc into scratch
  and compares three ways: the **public C++ API**, class by class; the
  **Python** tree (every seq field and value instance, recursively) and every
  refusal (exception type and message); and the **C++** tree and every refusal's
  `what()`. The C++ comparison builds one IR-generated dumper twice, against
  ksc's headers and against ours. Inputs are the registry fixtures, the framing
  builders, a deterministic fuzz set, wrong-magic variants, and optionally
  (`--corpus`) a recording of every root parse the suite performs.
  **First full run (ksc 0.11), with the suite's recording:** 63 / 63
  specs, **101,294 inputs (43,354 parsed), 0 differences**: public API, Python
  trees and refusals, C++ trees and `what()`. The recording is 92,489 distinct
  root parses from the whole diagspec suite.
- **The whole suite on our output, at the switch-over:** 6,493 passed, 21 skipped. That is the
  baseline on ksc's output (6,283 passed, the same 21 skipped) plus this file's
  tests.
- **The check reads red** (`test_the_ksc_check_reads_red`). A planted defect in
  each leg (a value-instance off-by-one in the Python, a validation path in the
  C++, an accessor type in the header) is reported. This control found the one
  hole the first version had: every fuzz payload kept the leading magic, so no
  `contents:` refusal was ever compared. The wrong-magic inputs close it.
- **Mutation pass on the emitter** (copy-restore, regen, the full
  `test_kaitai_emit.py`; 9 of 9 applied, all killed after two test fixes):

  | mutation | killed by |
  |---|---|
  | drop the C++ `align_to_byte()` after a bit run | `cpp_bit_run_realigns_before_a_byte_read` |
  | Python `/` no longer floors | `python_behaviour` (no ksc), `ours_equals_ksc` on 0xB192, 0xB195, 0x73 |
  | `_` case first | `python_behaviour`, `ours_equals_ksc` on 36 specs |
  | switch accessor always `kaitai::kstruct*` | `switch_whose_cases_share_a_type_returns_that_type`. **Survived at first:** no real spec has a switch whose cases share a type, so this test was added |
  | Python enum fields not resolved | `python_behaviour`, `ours_equals_ksc` on 0x73 / 0x7D / 0x98. **Survived at first:** the checker's tree flattened an `IntEnum` to `int`, so a bare int compared equal to ksc's member. It now keeps the enum's identity |
  | arithmetic value instances typed `int64_t` | `public_cpp_api_rules_without_ksc`, `ours_equals_ksc` (public API) on 25 specs |
  | no `_is_null__raw_x()` | `public_cpp_api_rules_without_ksc`, `ours_equals_ksc` (public API) on 7 specs |
  | Python `contents:` path off by one | `python_behaviour`, `ours_equals_ksc` on 13 specs |
  | `strz` keeps its terminator in the stream | `python_behaviour`, `ours_equals_ksc` on 4 specs |

  In the first pass three of the nine (`/`, `int64_t`, `_is_null__raw`) were
  caught **only** by the ksc legs, so a host without ksc would have shipped them
  green. Two ksc-free tests now catch them too (re-run with the ksc legs
  deselected: 3 / 3 killed). **Every one of the nine has a killer that needs no
  ksc.**

## ksc's role: an oracle, never an input

Project policy: **keep ksc installed as an oracle on at least one host where
emitter changes are tested (a test host has 0.11), and rely on it for nothing we
ship, compile, or regenerate.** Concretely:

- `regen.py`, `generated/`, and every build and test path use only our
  emitters and the MIT runtimes. A host without ksc regenerates and tests
  everything; the ksc legs skip (`-rs` shows them).
- **Before landing a change to `kaitai_emit.py`, run the ksc check on a host
  that has ksc** (add `--corpus` with a fresh recording of the suite's parses
  for a large change). The ksc-free tests
  above are the floor; the oracle is the stronger, independent check.
- Never make a build or test **require** ksc. A disagreement means our
  emitter or ksc is wrong: investigate it, and never "fix" it by vendoring ksc
  output.

## Known limits

- **ksc's own C++ doesn't check string encodings** (`KS_STR_ENCODING_NONE`),
  and neither does ours, by construction: we call the same runtime function.
  That is a gap between the two languages, not between ksc and us.
- **The C++ runtime's unterminated tail, fixed in our emitter.**
  `kstream::read_bytes_term(..., eos_error = false)` throws `basic_ios::clear:
  iostream error` at end of stream instead of returning the tail. The cause is
  `kstream::init()`, which arms `eofbit` in the stream's exception mask, so
  `std::getline` raises before the runtime's `eos_error` branch runs. The
  vendored MIT runtime stays untouched. For a field with `eos-error: false`, our
  C++ calls a file-local `diagspec_read_bytes_term_eos_ok()` instead. It counts
  down the bytes left and returns the tail as Python does. Only specs that need
  it get it, and today that is `diag_hdlc_stream` alone. That spec now parses
  123 / 123 of the checker's inputs in C++, tree-identical to Python. Before the
  fix it parsed 14. ksc's C++ still throws there, so the ksc check
  lists it in `EXPECTED_CPP_DIFFERENCES`. A difference is expected only if ksc
  raised exactly that error and ours parsed. The rule lists the error once per
  standard library, because `ios_base::failure::what()` is
  implementation-defined: libc++ (macOS) words the same throw as
  `ios_base::clear: unspecified iostream_category error`. Tests:
  `tests/test_kaitai_emit_eos_tail_6753.py`.
- **Diagrams don't use ksc.** The framing-diagram renderer builds the
  diagrams from the same IR (`build_ir`) and writes both the `.dot` and the SVG
  itself, so it needs neither ksc nor graphviz and its output is byte-identical
  on every host. Nothing in the build needs ksc; it remains only as the
  optional ksc cross-check.
- **Downstream C++ consumers.** Our C++ has the same API as ksc's and gives
  byte-identical dumps, so a consumer built against ksc's output sees no
  change.
