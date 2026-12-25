# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xb141 v0x79 - LTE per-subframe Rx-chain count + 4-lane Q14
# filter coefficients. Layout only. Source of truth; do not hand-edit
# generated/.
#
# Body RE'd over 21,148 records / 5 LM960 (SDX20) captures, all
# 524 B = 4 B header + 10 x 52 B records. Semantics and grounding live in the
# diaggrok parser docstring (diag_0xb141.py): num_rx is F3-grounded against the
# ARD (Adaptive Rx Diversity) numRx / rxmap prints, sfn/subframe against the
# ARD sf_now prints; coef_a_q14/coef_b_q14 are CANDIDATE Q14 filter weights
# (0x4000 = 1.0); word_32..word_48 are unnamed raw words.
#
# Version gate:`switch-on: version` lists the one checked
# version, 0x79 (diaggrok's gate; the whole corpus, 40,448 records in 11
# captures, all 524 B). Any other byte 0 is `unknown_version`, which keeps every
# byte undecoded rather than reading it as the v0x79 layout. diaggrok also
# returns None for a size that is not 4 + 52 * num_records. Here a
# short record is a parse error and a long one keeps its surplus in `trailing`.
meta:
  id: diag_0xb141
  title: DIAG log 0xB141 - LTE per-subframe Rx-chain count and filter coefficients
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] u8 = 0x79 (LL1 interface version on this firmware)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x79: v79
        _: unknown_version
types:
  v79:
    doc: 4 B header (incl. the version byte) + num_records x 52 B records.
    seq:
      - id: hdr_b1             # [1] bits 3..7 = num_records, bits 0..2 = 0
        type: u1
      - id: hdr_reserved       # [2:4] u16 = 0
        type: u2
      - id: records            # [4:] num_records x 52 B per-subframe records
        type: record
        repeat: expr
        repeat-expr: num_records
      - id: trailing           # empty on every 4 + 52 * n record; surplus stays visible
        size-eos: true
    instances:
      num_records:
        value: hdr_b1 >> 3
      hdr_b1_low:
        value: hdr_b1 & 7
  record:
    seq:
      - id: sfn            # +0  u16 0..1023 (bits 10..15 = 0)
        type: u2
      - id: subframe       # +2  u8 0..9
        type: u1
      - id: reserved_3     # +3  u8 = 0
        type: u1
      - id: num_rx         # +4  u32 active Rx chains (2 / 4), F3-grounded
        type: u4
      - id: reserved_8     # +8  u32 = 0
        type: u4
      - id: reserved_12    # +12 u32 = 0
        type: u4
      - id: coef_a_q14     # +16 4 x u16 per-lane weight, Q14 (CANDIDATE)
        type: u2
        repeat: expr
        repeat-expr: 4
      - id: coef_b_q14     # +24 4 x u16 per-lane weight, Q14 (CANDIDATE)
        type: u2
        repeat: expr
        repeat-expr: 4
      - id: word_32        # +32 raw; ping-pongs per sub-frame (buffer-address-like)
        type: u4
      - id: word_36        # +36 raw; ping-pongs per sub-frame
        type: u4
      - id: word_40        # +40 raw
        type: u4
      - id: word_44        # +44 raw
        type: u4
      - id: word_48        # +48 raw flag-like word
        type: u4
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x79: {f3: bound, verdict: ground, fixtures: 3}
