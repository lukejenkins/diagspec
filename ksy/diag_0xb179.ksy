# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB179 - LTE ML1 Connected Mode LTE Intra-Freq Meas Results.
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# One record per serving carrier per measurement occasion: the carrier's
# serving cell (EARFCN, PCI), the system subframe number, the FILTERED serving
# RSRP/RSRQ, the intra-frequency neighbour table and the detected-cell list.
#
# Per-version profile (docs/ksy-profile.md): one type per layout regime behind
# `switch-on: version`, every byte a named sequential field.
#
#   * version=0x02 -> `v02`: 20 B header, v0x03 without the 4 B cc_word
#     (BandLuxe C505 MDM9200 / C525 MDM9600: Cat-3, no carrier aggregation).
#     diaggrok reports cc_word = cc_idx = 0 for it; those are a default, not
#     wire bytes, so they are out of the v02 diff and pinned by the test.
#   * version=0x03 -> `v03`: 24 B header, u16 EARFCN (T77W595 MDM9625).
#   * version=0x04 -> `v04_v38`: 28 B header, u32 EARFCN (needed above 65535,
#     band 66) and a 2 B pad after the counts (MDM9x40..SDX55).
#   * version=0x38 -> `v04_v38`: the same bytes (SDX62/SDX65/SDX72). Only
#     VALUES differ: cc_word bits 3-5 repeat cc_idx on every unique v0x38
#     record, and on T99W640 builds the pads and cc_word above bit 5 carry
#     junk (below).
#   * anything else -> `unknown_version`, bytes kept (diaggrok declines).
#
# Both regimes are then n_neighbors x 12 B `neighbor` entries, n_detected x
# 16 B `detected_cell` entries, and a 12k B tail (`tail_raw`: always 0 B on
# v0x02, 0/24 B on v0x03,
# 0/12 on v0x04, 0..48 on v0x38, non-zero on 43 unique v0x38 records). diaggrok
# rejects a record whose tail is not a multiple of 12;
# the profile cannot read the record length, so the spec keeps the tail raw
# and tests/test_diag_0xb179_per_version.py pins the modulus.
#
# RAW_FIELDS (per version, the equivalence registry): version, cc_word, cc_idx
# (value instance, cc_word & 7), earfcn, pci, sys_sf, the two RSRP and two RSRQ
# copies, the counts, every neighbor / detected_cell field, tail_raw, and the
# header pads hdr_pad_raw [1:4] / count_pad_raw [26:28]. v02 has no cc_word,
# so its Variant diffs the same set without cc_word / cc_idx / count_pad_raw.
#
# ⭐ THE GAP THIS SPEC FOUND (diaggrok v4): v3 read past both pads. A corpus
# walk (256 captures, 192,124 unique records) has them zero on every v0x03 /
# v0x04 record and live on 243 / 223 of 69,021 unique v0x38 records, every
# example from Foxconn T99W640 SDX72 (FDE2.F0.0.0.1.2.TO.001). F3 is silent on
# them, so they are raw and unnamed, and they are in the diff.
#
# ENRICHMENT (out of the diff): rsrp_dbm = raw/16 - 180, rsrq_db = raw/16 - 30
# (scaling), and diaggrok's per-entry `idx` (an enumeration, not a wire byte).
#
# Fixtures: 9 committed .hex records across five chipset generations
# (v0x02 C525 empty + neighbour/detected, C505 with sys_sf 10240; v0x03
# T77W595; v0x04 EM7565 + a 2-neighbour record; v0x38 EM9291 SCC with a
# 12 B tail, an RM520N-class neighbour/detected record, and a T99W640 record
# with live pads, cc_word junk and a non-zero neighbour pad).
meta:
  id: diag_0xb179
  title: DIAG log 0xB179 - LTE ML1 connected-mode intra-frequency measurement results
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] Layer-1 version gate: 0x02 / 0x03 / 0x04 / 0x38
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x02: v02
        0x03: v03
        0x04: v04_v38
        0x38: v04_v38
        _: unknown_version
types:
  v02:
    doc: 20 B header (u16 EARFCN, no cc_word), then the neighbour and detected tables.
    seq:
      - id: hdr_pad_raw     # [1:4] header pad; zero on all 3,365 v0x02 corpus records
        size: 3
      - id: earfcn          # [4:6] serving EARFCN, u16 (0x60 1611 NEW_CELL_IND freq)
        type: u2
      - id: pci             # [6:8] serving PCI (0x60 1611 NEW_CELL_IND pci)
        type: u2
      - id: sys_sf          # [8:10] system subframe number, SFN*10 + sf (10240 seen)
        type: u2
      - id: rsrp_raw        # [10:12] filtered serving RSRP; dBm = raw/16 - 180 (enrichment)
        type: u2
      - id: rsrp_raw2       # [12:14] second copy, equal on the corpus
        type: u2
      - id: rsrq_raw        # [14:16] filtered serving RSRQ; dB = raw/16 - 30 (enrichment)
        type: u2
      - id: rsrq_raw2       # [16:18] second copy
        type: u2
      - id: n_neighbors     # [18]
        type: u1
      - id: n_detected      # [19]
        type: u1
      - id: neighbors
        type: neighbor
        repeat: expr
        repeat-expr: n_neighbors
      - id: detected
        type: detected_cell
        repeat: expr
        repeat-expr: n_detected
      - id: tail_raw        # surplus after the tables; empty on every v0x02 record
        size-eos: true
  v03:
    doc: 24 B header (u16 EARFCN), then the neighbour and detected tables.
    seq:
      - id: hdr_pad_raw     # [1:4] header pad; zero on every v0x03 record
        size: 3
      - id: cc_word         # [4:8] bits 0-2 cc_idx (0 = PCell); bits 3-5 equal them on v0x03
        type: u4
      - id: earfcn          # [8:10] serving EARFCN, u16 on v0x03
        type: u2
      - id: pci             # [10:12] serving PCI
        type: u2
      - id: sys_sf          # [12:14] system subframe number, SFN*10 + sf
        type: u2
      - id: rsrp_raw        # [14:16] filtered serving RSRP; dBm = raw/16 - 180 (enrichment)
        type: u2
      - id: rsrp_raw2       # [16:18] second copy, equal on the corpus
        type: u2
      - id: rsrq_raw        # [18:20] filtered serving RSRQ; dB = raw/16 - 30 (enrichment)
        type: u2
      - id: rsrq_raw2       # [20:22] second copy
        type: u2
      - id: n_neighbors     # [22]
        type: u1
      - id: n_detected      # [23]
        type: u1
      - id: neighbors
        type: neighbor
        repeat: expr
        repeat-expr: n_neighbors
      - id: detected
        type: detected_cell
        repeat: expr
        repeat-expr: n_detected
      - id: tail_raw        # surplus after the tables; diaggrok keeps it raw
        size-eos: true
    instances:
      cc_idx:
        value: cc_word & 7
  v04_v38:
    doc: 28 B header (u32 EARFCN, 2 B pad after the counts), then the tables.
    seq:
      - id: hdr_pad_raw     # [1:4] header pad; live on some T99W640 v0x38 records (raw)
        size: 3
      - id: cc_word         # [4:8] bits 0-2 cc_idx; bits 3-5 repeat it on v0x38
        type: u4
      - id: earfcn          # [8:12] serving EARFCN, u32 (band 66 > 65535)
        type: u4
      - id: pci             # [12:14] serving PCI
        type: u2
      - id: sys_sf          # [14:16] system subframe number, SFN*10 + sf
        type: u2
      - id: rsrp_raw        # [16:18] filtered serving RSRP (enrichment scale)
        type: u2
      - id: rsrp_raw2       # [18:20] second copy
        type: u2
      - id: rsrq_raw        # [20:22] filtered serving RSRQ (enrichment scale)
        type: u2
      - id: rsrq_raw2       # [22:24] second copy
        type: u2
      - id: n_neighbors     # [24]
        type: u1
      - id: n_detected      # [25]
        type: u1
      - id: count_pad_raw   # [26:28] pad after the counts; live on some T99W640 v0x38 records (raw)
        size: 2
      - id: neighbors
        type: neighbor
        repeat: expr
        repeat-expr: n_neighbors
      - id: detected
        type: detected_cell
        repeat: expr
        repeat-expr: n_detected
      - id: tail_raw        # 12k B tail, k = 0..4 on the corpus; diaggrok keeps it raw
        size-eos: true
    instances:
      cc_idx:
        value: cc_word & 7
  neighbor:
    doc: 12 B intra-frequency neighbour entry.
    seq:
      - id: pci
        type: u2
      - id: rsrp_raw        # filtered neighbour RSRP (enrichment scale)
        type: u2
      - id: rsrp_raw2
        type: u2
      - id: rsrq_raw        # filtered neighbour RSRQ (enrichment scale)
        type: u2
      - id: rsrq_raw2
        type: u2
      - id: pad
        type: u2
  detected_cell:
    doc: 16 B detected-cell entry from the neighbour search. metric / word_b /
      word_c have no oracle label and stay raw.
    seq:
      - id: pci
        type: u2
      - id: pad
        type: u2
      - id: metric          # in the RSRP-raw range (916..1652): CANDIDATE only
        type: u4
      - id: word_b
        type: u4
      - id: word_c
        type: u4
  unknown_version:
    seq:
      - id: raw
        size-eos: true
