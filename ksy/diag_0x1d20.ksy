# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1d20 - NR5G ML1 per-cell measurement. Layout only.
# Semantics (metric_a/metric_b scale/offset, index->beam/SSB mapping) live in
# enrichment/. Source of truth; do not hand-edit generated/.
#
# Layout (RE'd from the 52+20N size lattice, cross-generation validated):
#   fixed 52-byte header, then a stride-20 per-cell array to end-of-stream.
# Only the fields diaggrok exposes as raw on-wire values are named; the
# still-unexplained header/cell bytes are kept as sized byte gaps so offsets
# stay exact without over-claiming semantics.
#
# Version gate: `switch-on: version` lists the one checked version,
# 0x01. It is diaggrok's gate and the whole corpus, 28,718 records in 122
# captures, every size 52 + 20 * n. Any other byte 0 is `unknown_version`,
# which keeps every byte undecoded rather than reading it as this layout.
meta:
  id: diag_0x1d20
  title: DIAG log 0x1D20 - NR5G ML1 per-cell measurement
  license: Apache-2.0
  endian: le
seq:
  - id: version
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        _: unknown_version
types:
  v01:
    doc: 52 B header (incl. the version byte), then stride-20 cells to EOS.
    seq:
      - id: header_pre_systime      # [1:4] - unexplained header tail, preserved raw
        size: 3
      - id: sys_time                # [4:8]  u32 - paired key with 0x1d5e[4:8]
        type: u4
      - id: slot_time               # [8:12] u32 - paired key with 0x1d5e[10:14]
        type: u4
      - id: header_filter_gains     # [12:24] 3x f32 serving-cell filter-gain candidates
        size: 12
      - id: arfcn_candidate         # [24:26] u16 NR-ARFCN candidate
        type: u2
      - id: header_mid_gap          # [26:31] unexplained header tail
        size: 5
      - id: reported_cell_count     # [31] u8 firmware count (== num cells + 1, or 0)
        type: u1
      - id: header_post_gap         # [32:52] unexplained header tail
        size: 20
      - id: cells                   # stride-20 per-cell blocks to EOS ((size-52)//20)
        type: cell
        repeat: eos
  cell:
    seq:
      - id: index               # [0] u8 beam/SSB/cell-list index (6..84), not a full PCI
        type: u1
      - id: cell_flags          # [1:8] packed flags, not a clean float
        size: 7
      - id: metric_a            # [8:12] f32 per-cell measurement candidate
        type: f4
      - id: cell_packed         # [12:16] mostly zero, one MSB-varying byte
        size: 4
      - id: metric_b            # [16:20] f32 second measurement candidate
        type: f4
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 3}
