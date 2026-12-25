# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB14A - LTE LL1 per-subframe CSF spectral efficiency.
# Registry name RESERVED. Layout only. Source of truth; do NOT hand-edit
# generated/.
#
# Per-version profile, see docs/ksy-profile.md: one type per LAYOUT REGIME
# behind `switch-on: version`, every byte a named sequential field, no pos:
# instances.
#
#   * 0x01       -> v01      row form, 616 B (19 rows, MDM9600) or 808 B
#                            (25 rows, MDM9x15)
#   * 0x16, 0x65 -> v16_v65  row form, 808 B (25 rows)
#   * 0x8e       -> v8e      rank form, 312 B (90 B tail)
#   * 0xa1       -> va1      rank form, 316 B (94 B tail)
#   * anything else -> unknown_version (bytes kept; diaggrok declines).
#
# Every version: [0] version, [1:3] hdr_word u2 (bits 0-3 subframe, bits 4-13
# sfn, bits 14-15 carrier_lo). The 10-bit sfn crosses a byte, so the word is
# read whole and split by value instances.
#
# Rank form (rank_body):
#   [3]       carrier_hi u1, the high part of carrier_idx
#   [4:8]     config_word u4, 0xFFFFFFFF on real records
#   [8:12]    rank_valid, one u1 per rank 1..4
#   [12:26]   wideband_raw, 7 x u2
#   [26:40]   aux_raw, not named
#   [40:222]  csf_tables, 7 x 13 x u2
#   [222:]    tail_raw, not named, 90 B on v8e and 94 B on va1
# The words and the tables share one order: rank 1; rank 2 codeword 0, 1;
# rank 3 codeword 0, 1; rank 4 codeword 0, 1. Each word is the mean of
# its table's live slots, in bits per symbol x 4096: weighted by the resource
# blocks per subband at 25 / 50 RB, equal weights at 100 RB. The words and tables
# of a rank whose rank_valid byte is 0 are not filled, and the tables then
# hold stale memory.
#
# Row form (v01, v16_v65):
#   [3]       num_rb_raw u1: 24 / 50 / 100 on 0x16 and 0x65 at 25 / 50 /
#             100 RB; 53 / 101 on 0x01
#   [4:8]     config_word u4, not named
#   [8:]      rbg_rows, N x 16 x u2, one row per resource block group. Rows
#             past the cell's RBG count (13 / 17 / 25) are zero or stale.
#
# v01 is one version at two lengths that no byte tells apart, so its rows run
# to the end of the record: 19 rows at 616 B, 25 at 808 B. The per-version test
# pins both counts. v16_v65 has a fixed 25.
#
# EVERY BYTE IS A NAMED SEQ FIELD. That walk found four gaps in diaggrok:
# the rank_valid and wideband words were reachable only inside body_raw, tables
# 3-6 were described as always filled when they are the rank 3 and 4 tables,
# the fifth carrier read as carrier 0, and the row form was opaque.
#
# RAW_FIELDS: every byte of the record on every version. hdr_word is diffed as
# sfn, subframe and (rank form) carrier_idx.
#
# ENRICHMENT PUNT: diaggrok's subband_count (fill of table 0), live_row_count
# (num_rb_raw to RBG count), spectral_efficiency (words and tables / 4096 for
# the valid ranks), data_density, payload_size and body_raw are derived or
# passthrough views, out of the diff.
#
# F3 carries no label for the body on any build checked, so aux_raw, tail_raw,
# config_word and the 16 row columns stay raw.
#
# Record length: diaggrok returns None unless the record is exactly one of its
# version's sizes. A short record is a parse error here. A long one keeps its
# surplus in `trailing` (empty on every committed fixture), except on v01,
# where a surplus is read as more rows.
meta:
  id: diag_0xb14a
  title: DIAG log 0xB14A - LTE LL1 per-subframe CSF spectral efficiency
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        0x16: v16_v65
        0x65: v16_v65
        0x8e: v8e
        0xa1: va1
        _: unknown_version
types:
  v01:
    doc: Row form, 19 rows (616 B) or 25 rows (808 B).
    seq:
      - id: hdr_word         # [1:3] sfn << 4 | subframe; bits 14-15 read 0
        type: u2
      - id: num_rb_raw       # [3] 53 at 25 RB, 101 at 100 RB
        type: u1
      - id: config_word      # [4:8] not named
        type: u4
      - id: rbg_rows         # [8:] one row per resource block group
        type: rbg_row
        repeat: eos
    instances:
      sfn:
        value: '(hdr_word >> 4) & 0x3ff'
      subframe:
        value: 'hdr_word & 0xf'
  v16_v65:
    doc: Row form, 25 rows (808 B).
    seq:
      - id: hdr_word         # [1:3] sfn << 4 | subframe; bits 14-15 read 0
        type: u2
      - id: num_rb_raw       # [3] 24 / 50 / 100 at 25 / 50 / 100 RB
        type: u1
      - id: config_word      # [4:8] not named
        type: u4
      - id: rbg_rows         # [8:808] one row per resource block group
        type: rbg_row
        repeat: expr
        repeat-expr: 25
      - id: trailing         # empty on every committed fixture; surplus stays visible
        size-eos: true
    instances:
      sfn:
        value: '(hdr_word >> 4) & 0x3ff'
      subframe:
        value: 'hdr_word & 0xf'
  rbg_row:
    doc: One resource block group, 16 values. The columns are not named.
    seq:
      - id: values
        type: u2
        repeat: expr
        repeat-expr: 16
  v8e:
    doc: Rank form, 312 B.
    seq:
      - id: ranks            # [1:222]
        type: rank_body
      - id: tail_raw         # [222:312] not named
        size: 90
      - id: trailing         # empty on every committed fixture; surplus stays visible
        size-eos: true
  va1:
    doc: Rank form, 316 B.
    seq:
      - id: ranks            # [1:222]
        type: rank_body
      - id: tail_raw         # [222:316] not named
        size: 94
      - id: trailing         # empty on every committed fixture; surplus stays visible
        size-eos: true
  rank_body:
    doc: Bytes 1..221 of the rank form, shared by v8e and va1.
    seq:
      - id: hdr_word         # [1:3] carrier_lo << 14 | sfn << 4 | subframe
        type: u2
      - id: carrier_hi       # [3] high part of carrier_idx, 0 or 1
        type: u1
      - id: config_word      # [4:8] 0xFFFFFFFF on real records
        type: u4
      - id: rank_valid       # [8:12] rank 1..4 hypothesis filled
        type: u1
        repeat: expr
        repeat-expr: 4
      - id: wideband_raw     # [12:26] mean of each table, bits per symbol x 4096
        type: u2
        repeat: expr
        repeat-expr: 7
      - id: aux_raw          # [26:40] not named
        size: 14
      - id: csf_tables       # [40:222] per (rank, codeword), order in the header
        type: csf_table
        repeat: expr
        repeat-expr: 7
    instances:
      sfn:
        value: '(hdr_word >> 4) & 0x3ff'
      subframe:
        value: 'hdr_word & 0xf'
      carrier_idx:
        value: '(hdr_word >> 14) | (carrier_hi << 2)'
  csf_table:
    doc: One (rank, codeword) table, 13 CSI subband slots.
    seq:
      - id: slots            # bits per symbol x 4096; 0 past the cell's subband count
        type: u2
        repeat: expr
        repeat-expr: 13
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 4}
  0x16: {f3: bound, verdict: ground, fixtures: 2}
  0x65: {f3: bound, verdict: ground, fixtures: 2}
  0x8e: {f3: bound, verdict: ground, fixtures: 2}
  0xa1: {f3: bound, verdict: ground, fixtures: 4}
