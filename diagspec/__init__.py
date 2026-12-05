# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""diagspec: Kaitai Struct layouts for DIAG log records, and the clean-room
`.ksy` emitters that turn them into Python, C++ and Rust parsers.

Modules:
  ksy_profile        the per-version profile: the Kaitai subset the emitters accept
  check_ksy_profile  the profile linter and census (command line)
  kaitai_emit        .ksy -> Python + C++ (command line)
  rust_emit          .ksy -> Rust on deku (command line)
  regen              regenerate generated/py and generated/cpp (command line)

The emitters read `ksy/` and write `generated/` relative to the repository
root, so work from a clone installed with `pip install -e .`.
"""
