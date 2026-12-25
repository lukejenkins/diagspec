# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB176 - LTE ML1 initial-acquisition results (cell search +
# PBCH decode), one record per ML1 acquisition attempt on one EARFCN.
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: one type per layout regime
# behind `switch-on: version`. byte[0] selects one of THREE header regimes in
# front of the SAME three lists:
#
#   * 0x01        -> v01      12 B header, u16 earfcn (MDM9200 / MDM9625)
#   * 0x03        -> v03      16 B header, 6-bit band index, n_black in the
#                             header word (MDM9x30 / MDM9x40 / MDM9x50 / SDX20)
#   * 0x10, 0x20  -> v10_v20  16 B header, 8-bit band index, all three counts
#                             in the count word (MDM9207 / SDX55 / SDX6x)
#
# then n_black x u4 black-cell PCIs, n_cell x 16 B `cell`, n_pbch x 12 B
# `pbch` (both element types shared by every regime). Any other version lands
# in `unknown_version` with its bytes kept (diaggrok declines it).
#
# EVERY BYTE IS A NAMED SEQ FIELD. The header and count words are bit-packed
# LITTLE-ENDIAN u32s and the profile's bN reads MSB-first without crossing a
# byte (v10_v20's n_cell is bits 6-10), so each word is one raw u2 / u4 seq
# field and its bit-fields are value instances (the 0xB114 idiom). The bits
# diaggrok does not name are value instances too (`*_hi*`), pinned zero by
# tests/test_diag_0xb176_per_version.py against the corpus sidecars:
#   reserved_1 [1:4] and v01 reserved_7: zero on all 65,350 corpus records;
#   v03 count_word bits 8-31, v10_v20 count_word bits 11-31: zero corpus-wide;
#   cell pci_word bits 10-15: zero (the bounded walk, docs/findings.md).
#
# RAW_FIELDS (per regime): version, earfcn, band_index, header_raw,
# n_black, n_cell, n_pbch, black_cell_pcis, and per cell search_word / pci /
# cp_flag / freq_offset_raw / word8_raw / energy, per pbch search_word / mib /
# freq_err / pci / info_raw.
#
# ENRICHMENT PUNT: diaggrok's `band` (band_index + 1, +64 on a v03 EARFCN >=
# 65536: the 6-bit index wraps), `duplex` ("TDD"/"FDD" from the `tdd` bit;
# diaggrok keeps no raw int for it), `acq_failed` / pbch `crc_pass` (bool views of one raw bit each; the diff
# compares by repr, so a bool never equals the ksy's int), the MIB sub-fields
# (dl_bandwidth, phich_*, sfn, sib1_br_raw: shifts of `mib`), the cell
# `timing_raw` / `frame_bndry` (shifts of `search_word`), and data_density.
# The per-version test pins every one of them against the raw fields here.
#
# Record length: diaggrok returns None when the record is shorter than its
# header or than the lists its counts declare; here that is a parse error. A
# LONGER record keeps its header in diaggrok with empty lists and
# layout_ok=False; here the lists parse and the surplus stays in `trailing`.
# Every committed fixture closes exactly (layout_ok=True, trailing empty).
meta:
  id: diag_0xb176
  title: DIAG log 0xB176 - LTE ML1 initial acquisition results
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x01 / 0x03 / 0x10 / 0x20
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        0x03: v03
        0x10: v10_v20
        0x20: v10_v20
        _: unknown_version
types:
  v01:
    doc: 12 B header (incl. the version byte), MDM9200 / MDM9625, then the lists.
    seq:
      - id: reserved_1          # [1:4] zero corpus-wide
        size: 3
      - id: earfcn              # [4:6] u16: pre-Rel-12 silicon, no 65536+ EARFCNs
        type: u2
      - id: header_byte         # [6] bits 0-5 band_index, bit 6 tdd, bit 7 acq_failed
        type: u1
      - id: reserved_7          # [7] zero corpus-wide (diaggrok folds it into header_raw)
        type: u1
      - id: count_word          # [8:12] bits 0-19 raw, 20-22 n_black, 23-25 n_pbch, 26-30 n_cell
        type: u4
      - id: black_cell_pcis
        type: u4
        repeat: expr
        repeat-expr: n_black
      - id: cells
        type: cell
        repeat: expr
        repeat-expr: n_cell
      - id: pbch
        type: pbch
        repeat: expr
        repeat-expr: n_pbch
      - id: trailing            # empty on every committed fixture
        size-eos: true
    instances:
      band_index:
        value: header_byte & 0x3f
      tdd:
        value: (header_byte >> 6) & 1
      acq_failed:
        value: header_byte >> 7
      header_raw:               # diaggrok: byte 7 above the 20 raw count-word bits
        value: (reserved_7 << 20) | (count_word & 0xfffff)
      n_black:
        value: (count_word >> 20) & 7
      n_pbch:
        value: (count_word >> 23) & 7
      n_cell:
        value: (count_word >> 26) & 0x1f
      count_word_hi1:           # bit 31, unnamed by diaggrok
        value: count_word >> 31
  v03:
    doc: 16 B header (incl. the version byte), MDM9x30-class / SDX20, then the lists.
    seq:
      - id: reserved_1          # [1:4] zero corpus-wide
        size: 3
      - id: earfcn              # [4:8]
        type: u4
      - id: header_word         # [8:12] bits 0-5 band_index, 6 tdd, 7 acq_failed, 8-27 raw, 28-31 n_black
        type: u4
      - id: count_word          # [12:16] bits 0-2 n_pbch, 3-7 n_cell, 8-31 zero
        type: u4
      - id: black_cell_pcis
        type: u4
        repeat: expr
        repeat-expr: n_black
      - id: cells
        type: cell
        repeat: expr
        repeat-expr: n_cell
      - id: pbch
        type: pbch
        repeat: expr
        repeat-expr: n_pbch
      - id: trailing
        size-eos: true
    instances:
      band_index:
        value: header_word & 0x3f
      tdd:
        value: (header_word >> 6) & 1
      acq_failed:
        value: (header_word >> 7) & 1
      header_raw:
        value: (header_word >> 8) & 0xfffff
      n_black:
        value: header_word >> 28
      n_pbch:
        value: count_word & 7
      n_cell:
        value: (count_word >> 3) & 0x1f
      count_word_hi24:          # bits 8-31, unnamed by diaggrok
        value: count_word >> 8
  v10_v20:
    doc: 16 B header (incl. the version byte), MDM9207 / SDX55 / SDX6x, then the lists.
    seq:
      - id: reserved_1          # [1:4] zero corpus-wide
        size: 3
      - id: earfcn              # [4:8]
        type: u4
      - id: header_word         # [8:12] bits 0-7 band_index, 8 tdd, 9 acq_failed, 10-31 raw
        type: u4
      - id: count_word          # [12:16] bits 0-2 n_black, 3-5 n_pbch, 6-10 n_cell, 11-31 zero
        type: u4
      - id: black_cell_pcis
        type: u4
        repeat: expr
        repeat-expr: n_black
      - id: cells
        type: cell
        repeat: expr
        repeat-expr: n_cell
      - id: pbch
        type: pbch
        repeat: expr
        repeat-expr: n_pbch
      - id: trailing
        size-eos: true
    instances:
      band_index:
        value: header_word & 0xff
      tdd:
        value: (header_word >> 8) & 1
      acq_failed:
        value: (header_word >> 9) & 1
      header_raw:
        value: header_word >> 10
      n_black:
        value: count_word & 7
      n_pbch:
        value: (count_word >> 3) & 7
      n_cell:
        value: (count_word >> 6) & 0x1f
      count_word_hi21:          # bits 11-31, unnamed by diaggrok
        value: count_word >> 11
  cell:
    doc: One detected cell (16 B), strongest first.
    seq:
      - id: search_word         # +0 bits 0-7 0xFF; frame_bndry = >> 11; timing_raw = >> 16
        type: u4
      - id: pci_word            # +4 bits 0-8 pci, bit 9 cp_flag, bits 10-15 zero
        type: u2
      - id: freq_offset_raw     # +6 F3 `freq_off` (v0x01)
        type: s2
      - id: word8_raw           # +8 zero on v0x03+, populated on MDM9200
        type: u4
      - id: energy              # +12 F3 `sss` / `sss_metric`
        type: u4
    instances:
      pci:
        value: pci_word & 0x1ff
      cp_flag:
        value: (pci_word >> 9) & 1
      pci_word_hi6:             # bits 10-15, unnamed by diaggrok
        value: pci_word >> 10
  pbch:
    doc: One PBCH decode result (12 B); join to a cell on pci.
    seq:
      - id: search_word         # +0 equals the decoded cell's search_word
        type: u4
      - id: mib                 # +4 24-bit TS 36.331 MIB, MSB-aligned (bits 8-31)
        type: u4
      - id: freq_err            # +8
        type: s2
      - id: pci_word            # +10 bits 0-8 pci, 9-14 info_raw, 15 crc_pass
        type: u2
    instances:
      pci:
        value: pci_word & 0x1ff
      info_raw:
        value: (pci_word >> 9) & 0x3f
      crc_pass:
        value: pci_word >> 15
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, fixtures: 6}
  0x03: {f3: bound, verdict: ground, fixtures: 2}
  0x10: {f3: bound, verdict: ground, fixtures: 2}
  0x20: {f3: bound, verdict: ground, fixtures: 3}
