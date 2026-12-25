# diagspec

Byte layouts for Qualcomm DIAG log records, written as
[Kaitai Struct](https://kaitai.io/) `.ksy` specs, and the clean-room emitters
that turn them into Python, C++ and Rust parsers.

- **Specs:** `ksy/diag_0x*.ksy` hold one DIAG log code each, with one type per wire
  version behind a `switch-on: version`. `ksy/framing/` holds the containers and
  opcodes around them: the HDLC stream and frame, DLF and QMDL2 files, and the
  `0x79` / `0x92` / `0x98` / `0x99` / `0x9D` / `0x9E` envelopes.
- **Emitters:** `diagspec/kaitai_emit.py` (Python + C++11) and `diagspec/rust_emit.py`
  (Rust on [deku](https://crates.io/crates/deku)). Both accept the restricted
  per-version profile in
  [`docs/ksy-profile.md`](https://github.com/lukejenkins/diagspec/blob/main/docs/ksy-profile.md),
  and refuse anything outside it instead of emitting an approximation.
- **Generated parsers:** `generated/py`, `generated/cpp` and `generated/rs` (a Cargo
  crate) ship ready to use. They are regenerated from the specs on every release
  and checked against a fresh emit, so they never lag the specs.
- **Log codes and versions:** [`generated/log-codes.md`](https://github.com/lukejenkins/diagspec/blob/main/generated/log-codes.md) lists
  every log code with the wire versions its spec decodes, generated from the specs.

<!-- diagspec-catalog: totals (generated: run `diagspec-catalog --all`) -->
**88 log codes and 234 log code versions**: 84 codes decode 234 (code, version) layouts, and 4 codes have a single layout with no `version` field. 20 more specs cover the framing and containers around the records.
<!-- /diagspec-catalog -->

The specs model the bytes only. Units, enum meanings and cross-record joins belong
to the decoder that consumes them. The reference decoder these layouts are checked
against is [diaggrok](https://github.com/lukejenkins/diaggrok).

## Quick start

```sh
git clone https://github.com/lukejenkins/diagspec && cd diagspec
python -m venv .venv && . .venv/bin/activate
pip install -e '.[test]'

diagspec-check-profile --census # every spec against the profile (a bare run lists
                                #   each violation, and exits 1 on the five exempt specs)
diagspec-regen --all            # rewrite generated/py + generated/cpp
diagspec-rust-emit --all        # rewrite generated/rs
diagspec-emit --check           # exit 1 if generated/py or generated/cpp is stale
diagspec-catalog --all          # rewrite generated/log-codes.md (--check: exit 1 if stale)
diagspec-filter ksy/diag_0xb0c0.ksy --versions 0x14,0x1e --out mine/
                                # one code's spec + Python / C++ / Rust parsers for chosen
                                #   versions only (other versions keep their bytes, undecoded)
pytest                          # the test suite (C++ and Rust legs skip without a compiler / cargo)
```

Work from a clone. The emitters read `ksy/` and write `generated/` relative to the
repository root.

Parsing one record with the generated Python:

```python
import sys
sys.path.insert(0, "generated/py")
from diag_0x1476 import Diag0x1476      # needs the kaitaistruct runtime (the `runtime` extra)

rec = Diag0x1476.from_bytes(payload)     # payload: the log record body after the DIAG log header
print(rec.version, rec.body)
```

The C++ parsers build against the vendored runtime in `runtime/cpp/` with
`-std=c++11 -DKS_STR_ENCODING_NONE -Iruntime/cpp -Igenerated/cpp`. The Rust crate
in `generated/rs` builds with `cargo build`, and its `dump` binary prints one JSON
tree per input file.

## Documentation

- [`docs/ksy-profile.md`](https://github.com/lukejenkins/diagspec/blob/main/docs/ksy-profile.md):
  the profile, the rules the checker enforces, and the census exemptions.
- [`docs/kaitai-emitter.md`](https://github.com/lukejenkins/diagspec/blob/main/docs/kaitai-emitter.md):
  the Python and C++ emitter, and the public API it keeps.
- [`docs/deku-emitter.md`](https://github.com/lukejenkins/diagspec/blob/main/docs/deku-emitter.md):
  the Rust emitter.

## Provenance

The emitters are a clean-room implementation. They were written from the published
`.ksy` format documentation and the public API of the MIT-licensed Kaitai runtimes.
The source of the Kaitai Struct compiler (`ksc`, GPLv3) was never read, and nothing
here needs it. `ksc` serves only as an optional outside check: compiling the same
specs with it and comparing the two outputs field by field is a useful
cross-check, but it is not a build step.

The specs were written from observed record bytes, and checked against the modems'
own firmware output and the over-the-air messages they carry.

## Third-party components

| Component | License | How it is used |
|---|---|---|
| Kaitai Struct C++/STL runtime | MIT | vendored byte for byte in `runtime/cpp/`, with its own `LICENSE` |
| [kaitaistruct](https://pypi.org/project/kaitaistruct/) | MIT | Python runtime the generated Python imports (not vendored) |
| [PyYAML](https://pypi.org/project/PyYAML/) | MIT | reads the specs (not vendored) |
| [deku](https://crates.io/crates/deku) 0.20.2 | MIT OR Apache-2.0 | crate the generated Rust uses, pinned in `generated/rs/Cargo.toml` (not vendored) |

## Contributing

This repository is generated from a private working tree by a carve step, so it is
not edited in place. Issues and pull requests are welcome: an accepted change is
ported upstream and arrives here in the next carve.

## License

Apache-2.0. See
[LICENSE](https://github.com/lukejenkins/diagspec/blob/main/LICENSE) and
[NOTICE](https://github.com/lukejenkins/diagspec/blob/main/NOTICE). The vendored
C++ runtime keeps its MIT license
([runtime/cpp/LICENSE](https://github.com/lukejenkins/diagspec/blob/main/runtime/cpp/LICENSE)).
