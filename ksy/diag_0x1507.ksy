# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1507 - LOG_TLM_FAILED_LOOKUP (canonical LOG_DTV_L1_STATE_CHANGE),
# the TLM cell-DB lookup record. Layout only. Source of truth; do NOT
# hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: byte[0] `version` selects the
# layout through `switch-on: version`. One wire version exists: 0x00, a 24 B
# fixed record (148,806 records / 211 captures, every one 24 B and v0x00, per
# the .scan.json sidecars). Any other version lands in `unknown_version` with
# its bytes kept (diaggrok declines it).
#
# Cell identity, F3-grounded: mcc u16 @6 / mnc u16 @8 / tac u16 @10 /
# cell_id u32 @12 match the plaintext F3 print tle_log.c:669 "MCC:%d, MNC:%d,
# CellId:%d, Physical CellId:%d, TAC:%d, DL Freq:%d" on five chipsets. That
# print's Physical CellId and DL Freq are NOT in this record: the only bytes
# left are the zero runs below.
#
# EVERY BYTE IS A NAMED SEQ FIELD. diaggrok names bytes 0-2, 6-16 and 20; the
# three runs it does not name - reserved_3 [3:6], reserved_17 [17:20],
# reserved_21 [21:24] - are 0x00 on every corpus record (sidecar offset
# histograms) and are pinned zero by tests/test_diag_0x1507_per_version.py.
# F3 confirms the subsystem but is silent on them, so they stay raw, unsized:
# state_a / state_b could be u8 + padding or the low byte of a u32, and
# all-zero bytes cannot tell the two apart.
#
# RAW_FIELDS: version, hdr_b1, hdr_b2, mcc, mnc, tac, cell_id, state_a,
# state_b - every field diaggrok exposes. No enrichment punt: diaggrok does no
# scaling or lookup on this code (payload_size is the record length).
#
# Record length: diaggrok v4 returns None unless the record is EXACTLY 24 B. A
# short record is a parse error here; a long one keeps its surplus in
# `trailing` (empty on every fixture) where diaggrok declines.
meta:
  id: diag_0x1507
  title: DIAG log 0x1507 - TLM cell-database failed lookup
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x00 (24 B)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x00: v00
        _: unknown_version
types:
  v00:
    doc: 24 B TLM cell-lookup record (version byte + 23 B).
    seq:
      - id: hdr_b1           # [1] {0,1}, undecoded
        type: u1
      - id: hdr_b2           # [2] {0x03,0x04}, undecoded
        type: u1
      - id: reserved_3       # [3:6] 0x00 on every corpus record
        size: 3
      - id: mcc              # [6:8] F3-grounded
        type: u2
      - id: mnc              # [8:10] F3-grounded (2- vs 3-digit not encoded)
        type: u2
      - id: tac              # [10:12] F3-grounded
        type: u2
      - id: cell_id          # [12:16] F3-grounded LTE ECI (28-bit)
        type: u4
      - id: state_a          # [16] {1,2,3,4}, undecoded
        type: u1
      - id: reserved_17      # [17:20] 0x00 on every corpus record
        size: 3
      - id: state_b          # [20] {0,1,2,5}, undecoded
        type: u1
      - id: reserved_21      # [21:24] 0x00 on every corpus record
        size: 3
      - id: trailing         # empty on every fixture; surplus stays visible
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: ground, fixtures: 3}
