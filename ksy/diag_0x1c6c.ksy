# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1C6C - injected-event XML trace, a multi-subsystem stream
# whose CM serving-system events carry the WiGLE fields. Layout only.
# Source of truth; do NOT hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: byte[0] `version` selects the
# layout through `switch-on: version`. One wire version exists: 0x00
# (1,009,742 sidecar records / 621 captures, all v0x00, 364 distinct record
# sizes from 10 B up). Any other version lands in `unknown_version` with its
# bytes kept (diaggrok declines it).
#
# The record is a u32 zero prefix and then an ASCII-ish XML fragment running to
# the end of the record; there is no length field. diaggrok calls byte[0] the
# version (its Layer-1 gate) and also exposes the whole u32 as `prefix`. Here
# byte[0] is `version` and bytes 1-3 are `prefix_hi`, 0x00 on every corpus
# record (sidecar offset histograms), pinned zero by
# tests/test_diag_0x1c6c_per_version.py. F3 confirms the subsystem (the CM SS
# event callbacks) but is silent on the prefix, so it stays raw.
#
# `text` is a BYTE ARRAY, not `type: str`: the profile allows str only as
# ASCII / UTF-8, and corpus values carry raw non-ASCII bytes
# (value="\x01\x0f\xda"), which an ASCII str would refuse. diaggrok decodes the
# same bytes latin-1 (lossless) and exposes them raw as `text_bytes`.
#
# RAW_FIELDS: version, body.text (<- diaggrok text_bytes). body.prefix_hi is
# out of the diff (diaggrok has only the whole u32 `prefix`, always 0).
#
# Enrichment punt: everything diaggrok derives from the text - the open tag's
# event attrs + inject/expect category, the <arg>/<rv>/<rp>/<info> (name,
# value) pairs across the full and terse dialects, indexed-arg arrays, and the
# TS 24.008 BCD decode of *plmn_id arrays. That is a tag grammar over text, not
# a byte layout.
#
# Short records: diaggrok needs >= 6 B, an all-zero prefix and a leading '<'
# after optional whitespace. This spec reads any record of >= 4 B (text may be
# empty); the stricter gates are diaggrok's, and the per-version test pins
# that the spec errors only below 4 B.
meta:
  id: diag_0x1c6c
  title: DIAG log 0x1C6C - injected-event XML trace
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x00 (LSB of the zero prefix)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x00: v00
        _: unknown_version
types:
  v00:
    doc: u32 zero prefix (version byte + 3 B) then the XML text to end of record.
    seq:
      - id: prefix_hi        # [1:4] 0x00 on every corpus record
        size: 3
      - id: text             # [4:] XML fragment, latin-1 bytes, no terminator
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: ground, fixtures: 14}
