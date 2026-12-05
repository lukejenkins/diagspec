# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# Smoke layout - a trivial length-prefixed byte array. No diaggrok counterpart.
# Exists so the harness (regen/equivalence/cpp_verify) can be tested end-to-end
# against a known-good target before any real DIAG code is converted.
meta:
  id: diag_smoke
  title: Smoke-test layout (a length-prefixed byte array)
  license: Apache-2.0
  endian: le
seq:
  - id: version
    type: u1
  - id: count
    type: u2
  - id: values
    type: u1
    repeat: expr
    repeat-expr: count
