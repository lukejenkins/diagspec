# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1875 - LTE ML1 Serving Cell Timing. Layout only. Source
# of truth; do NOT hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: one type per wire version
# behind `switch-on: version`. byte[0] `version` is a u8 Layer-1 gate,
# corpus-invariant 0x00 across 5.31M records / 433 captures (sidecar aggregate)
# and six chipset generations (SDX20 LM960 / EG18-NA / EG12-GT,
# MDM9250 EM7511 / MC7411, MDM9240 EP06). Any other byte lands in
# `unknown_version` with its bytes kept (diaggrok returns None).
#
# Layout (200 B): an 8 B header - version u8, field_1_u24 (bytes 1-3, the
# high-cardinality field the pre-v3 u32 "version" gate silently dropped 41% of
# records on), num_entries u32 (corpus-invariant 4) - then num_entries x 48 B
# entries. Each entry: sfn_timestamp u64, timing_advance u32 (N_TA in 1xTs,
# F3-grounded), field_12_u32, timing_offset_a/b, the five decoded
# timing_data words field_24/28/32/36/40_u32, and reserved_44, the 4 B tail
# diaggrok skips as a CONST-0 pad (pinned zero by the per-version test).
#
# field_1_u24 is a u2 low word + a u1 high byte composed by a value instance
# (the 0x1874 block_mask idiom): the profile has no 24-bit integer, and the
# composition stays inside its int32 domain. sfn_timestamp is read as one
# native u8 (u64 LE) - diaggrok's (hi << 32) | lo of its two u32 words is the
# same eight bytes, so the diff compares the composed value with a native read.
#
# RAW_FIELDS: version, body.field_1_u24, body.num_entries, and every entry's
# ten integer fields via body.entries[].<name>. ENRICHMENT punt: diaggrok's
# timing_advance_us (N_TA x Ts) and has_timing_data (any byte 24-47 non-zero)
# are derived, out of the diff.
#
# Record length: a short record is a parse error here, and a long one keeps its
# surplus in `trailing` (empty on every committed fixture), where diaggrok v7
# returns None unless len == 8 + 48 x num_entries. That gate is this spec's
# step-6 find: the corpus's only other sizes (287 B, 712 B; one record each)
# are spliced frames, and diaggrok v6 read their first 200 B as valid entries
# (timing_advance up to 4,261,412,864 Ts) - see docs/findings.md.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x1875.py::
# parse_0x1875) over the committed inline-hex fixtures in test_diag_0x1875.py:
# LM960 (SDX20) x2, EG18-NA (SDX20), EM7511 (MDM9250) and EG12-GT (SDX20, a
# non-zero field_1_u24 record the pre-v3 parser dropped).
meta:
  id: diag_0x1875
  title: DIAG log 0x1875 - LTE ML1 serving cell timing
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate, corpus-invariant 0x00
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x00: v00
        _: unknown_version
types:
  v00:
    doc: 200 B record (version byte + 7 B header + 4 x 48 B entries).
    seq:
      - id: field_1_lo       # [1:3] low u16 of field_1_u24 (semantics TBD, F3-silent)
        type: u2
      - id: field_1_hi       # [3]   high byte of field_1_u24
        type: u1
      - id: num_entries      # [4:8] u32 entry count, corpus-invariant 4
        type: u4
      - id: entries          # [8:200] num_entries x 48 B
        type: entry
        repeat: expr
        repeat-expr: num_entries
      - id: trailing         # empty on every committed fixture; surplus stays visible
        size-eos: true
    instances:
      field_1_u24:
        value: 'field_1_lo | (field_1_hi << 16)'
  entry:
    doc: 48 B serving-cell timing entry.
    seq:
      - id: sfn_timestamp    # [0:8]   u64 SFN-clock timestamp (ts64-linear metronome)
        type: u8
      - id: timing_advance   # [8:12]  N_TA in 1xTs (~32.55 ns), F3-grounded
        type: u4
      - id: field_12_u32     # [12:16] semantics TBD (non-zero in ~5.7% of entries)
        type: u4
      - id: timing_offset_a  # [16:20] timing correction value
        type: u4
      - id: timing_offset_b  # [20:24] timing correction value
        type: u4
      - id: field_24_u32     # [24:28] timing_data word, alive (~35% non-zero), TBD
        type: u4
      - id: field_28_u32     # [28:32] timing_data word, sparse (~0.4%), TBD
        type: u4
      - id: field_32_u32     # [32:36] timing_data word, alive (~54%), TBD
        type: u4
      - id: field_36_u32     # [36:40] timing_data word, alive (~54%), TBD
        type: u4
      - id: field_40_u32     # [40:44] timing_data word, sparse (~0%), TBD
        type: u4
      - id: reserved_44      # [44:48] CONST-0 tail diaggrok does not read
        type: u4
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: legacy-credit, fixtures: 6}
