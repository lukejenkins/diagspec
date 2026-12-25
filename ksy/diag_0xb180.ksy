# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB180 - LTE ML1 Neighbor Measurements packet.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile (docs/ksy-profile.md): one type per wire version behind
# `switch-on: version`, no pos: instances, every byte a sequential seq field.
# byte[0] is the version; byte[1] is a sub-layout tag on v0x04:
#
#   ver   b1    header  block   silicon / modems                 sizes
#   ----  ----  ------  ------  -------------------------------  --------------------
#   0x05  0x01  12 B    32 B    modern, cross-vendor (MDM9607,   44/76/108/140/172/
#                               MDM9250, SDX20, SDX55, ...)       204/236 (N = 1..7)
#   0x04  0x01   8 B    32 B    Foxconn T77W595 (MDM9625)        40/72
#   0x04  0x00   8 B    28 B    Sierra MC7700 (MDM9200)          36/64/92/120/148
#   0x04  0x00   8 B    32 B    BandLuxe C505 (MDM9200)          40/72/104
#   0x02  0x00   8 B    20 B    Pantech UML290 (MDM9600)         28..148 (8 + 20 x slots)
#
# v0x05 HEADER. version u1, subtag u1 (0x01 on 736,295 of 736,296 corpus
# records), 2 zero bytes, earfcn u4 (the MEASURED carrier), then the count word
# u2 and 2 zero bytes. The count word is (N << 6) | low6: byte 9 is non-zero on
# exactly the N >= 4 records (1,933 = 1,696 + 209 + 26 + 2 in the sidecar
# census), and word >> 6 == N held on all 72,449 records of a three-capture
# walk. ⭐ diaggrok <= v10 read it as a u8, so it "wrapped modulo 4" and its
# integrity gate only checked N mod 4; parser v11 reads the u16 and gates N
# exactly. The low 6 bits (6/7/8/9/17 in the corpus) have no F3 label: raw.
#
# v0x04 HEADER. version, subtag, 2 zero bytes, earfcn u2, a u1 count byte and a
# zero byte (2,120 / 2,120 records). No v0x04 record counts 4+ blocks, so a u2
# read of the count can't be told from the u1 diaggrok uses; the u1 + zero
# byte here is what the bytes show.
#
# v0x02 HEADER (diaggrok v12). version, subtag (zero), 2 zero bytes, earfcn
# u2, then the count word u2 = (N << 6) | low6 (low6 = 6 on every corpus
# record). N counts the POPULATED slots, which are the first N; the slots past
# N are padding (w0..w3 zero, w4 uninitialised memory). The size gives the
# slot count, so `slots` is `repeat: eos` and the N gate is diaggrok's.
#
# BLOCK20 (v0x02). Five LE words; F3 / 0xB181 / 0xB196-grounded in diaggrok v12:
#   w0  pci [0:9], flags [15:17] (0b11), == rsrp_raw low 7 [17:24]
#   w1  rsrp [0:9] (/2 - 141 dBm), rsrq [9:16] (/4 - 30 dB), == rsrq [16:23],
#       rsrp_coarse [23:28] (== (rsrp - 29) // 2), w1_hi [28:32] (1)
#   w2  raw (zero except 3 corpus blocks)
#   w3/w4  0x7FF [0:11], ttl_ref_time_ant0/1 [11:30], flags [30:32]
#          (v0x05 w5/w6's signature; names are a structural transfer)
#
# ⛔ LENGTH-ONLY DIVERGENCE (v0x04 subtag 0x00). The MC7700 (28 B blocks) and
# the C505 (32 B blocks) share the header byte for byte; only the record length
# tells them apart (8 + 28N vs 8 + 32N, colliding at 232 B, which diaggrok
# drops). The profile can't read the length, so `mc7700_shaped` keeps the
# blocks as one raw `rest` (the 0x1874 v11 type-6 precedent).
# tests/test_diag_0xb180_per_version.py pins rest == diaggrok's cells joined,
# and diaggrok's size-picked stride, on every subtag-0x00 fixture.
#
# BLOCK (32 B, v0x05 and v0x04 subtag 0x01). Eight LE words; diaggrok decodes
# the bit fields from them (F3-grounded on v0x05 against lte_ml1_md.c "Ngbr Cell
# %d LL RSRP / RSRQ / RSSI" on MC7411 / LM960 / T77W968). Value instances pull
# out the same raw (unscaled) subfields:
#   w0  pci [0:9], rssi [9:20], rsrp [20:32]      w1  == rsrp [0:12], rsrp_alt [12:24], 0 [24:32]
#   w2  == rsrp_alt [0:12], rsrq [12:22], == rsrq [22:32]
#   w3  rsrq_alt [0:10], == rsrq_alt [10:20], w3_hi [20:32]
#   w4  ftl_off s16 [0:16], zero [16:32]           w5/w6  0x7FF [0:11], ttl_ref_time [11:30], flags [30:32]
#   w7  raw trailer (low byte 0x45 / 0xC5 on v0x05; uninitialised on the C505's last block)
# ⭐ ftl_off: diaggrok <= v10 read w4 as reserved. Its low half is an s16 that
# equals the `ftl_off` argument of F3 "Ngbr meas req (earfcn,pci) ... ftl_off
# %d" for the same cell on 663 / 663 blocks (five sessions, four chipset
# families, every non-zero value: 29, -12, 435, -125, 133); F3 prints it
# sign-extended to 32 bits. Live on ~0.3 % of v0x05 records. Named because F3
# names it; parser v11 decodes it.
#
# DIFF SEAM (the equivalence registry, one Variant per version). In the diff:
# version, body.subtag, body.earfcn, body.cell_count_field (every version). The block array is
# pure layout, out of the diff: diaggrok exposes it as raw `cells` (bytes) plus
# a `neighbors` decode whose padding slots carry only {populated: False}, so no
# per-block path resolves on both sides. The per-version test cross-checks
# every block of every fixture (words joined == cells[k]; value instances ==
# neighbors[k] on populated blocks); the Rust leg diffs the whole structure.
#
# ENRICHMENT PUNT. rsrp/rssi/rsrq in dBm/dB (raw/16 - 180 / -110 / -30), the
# `populated` test (any of the first 24 bytes), num_cells / data_density /
# payload_size (size-derived), and the count gates (N, or populated mod 4 on
# the C505) are diaggrok semantics.
meta:
  id: diag_0xb180
  title: DIAG log 0xB180 - LTE ML1 neighbour measurements
  license: Apache-2.0
  endian: le
seq:
  - id: version             # [0] 0x05 modern, 0x04 MDM9200 / MDM9625, 0x02 MDM9600
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x05: v05
        0x04: v04
        0x02: v02
        _: unknown_version
types:
  v05:
    doc: 12 B header + N x 32 B neighbour blocks.
    seq:
      - id: subtag          # [1] 0x01 (diaggrok subtag)
        type: u1
      - id: reserved_2      # [2:4] zero corpus-wide
        type: u2
      - id: earfcn          # [4:8] measured-carrier EARFCN
        type: u4
      - id: cell_count_field  # [8:10] (N << 6) | low6 (diaggrok cell_count_field, v11)
        type: u2
      - id: reserved_10     # [10:12] zero corpus-wide
        type: u2
      - id: blocks
        type: block
        repeat: eos
    instances:
      count_n:
        value: 'cell_count_field >> 6'
      count_low6:
        value: 'cell_count_field & 0x3f'
  v04:
    doc: 8 B header, then the layout the subtag selects.
    seq:
      - id: subtag          # [1] 0x01 -> 32 B blocks; 0x00 -> MC7700-shaped (28 or 32 B)
        type: u1
      - id: reserved_2      # [2:4] zero corpus-wide
        type: u2
      - id: earfcn          # [4:6] u16 EARFCN
        type: u2
      - id: cell_count_field  # [6] u1 count byte (diaggrok cell_count_field)
        type: u1
      - id: reserved_7      # [7] zero on 2,120 / 2,120 records
        type: u1
      - id: layout
        type:
          switch-on: subtag
          cases:
            0x01: blocks32
            0x00: mc7700_shaped
            _: opaque_tail
  v02:
    doc: v0x02 (MDM9600) - 8 B header + slots x 20 B; the first count_n are populated.
    seq:
      - id: subtag          # [1] zero corpus-wide (diaggrok subtag)
        type: u1
      - id: reserved_2      # [2:4] zero corpus-wide
        type: u2
      - id: earfcn          # [4:6] u16 measured-carrier EARFCN
        type: u2
      - id: cell_count_field  # [6:8] (N << 6) | low6 (diaggrok cell_count_field)
        type: u2
      - id: slots
        type: block20
        repeat: eos
    instances:
      count_n:
        value: 'cell_count_field >> 6'
      count_low6:
        value: 'cell_count_field & 0x3f'
  block20:
    doc: One 20 B v0x02 neighbour slot, five LE words (padding past count_n).
    seq:
      - id: w0              # pci [0:9], flags [15:17], == rsrp low 7 [17:24]
        type: u4
      - id: w1              # rsrp [0:9], rsrq [9:16], == rsrq [16:23], rsrp_coarse [23:28], w1_hi [28:32]
        type: u4
      - id: w2              # raw (diaggrok w2_raw)
        type: u4
      - id: w3              # 0x7FF [0:11], ttl_ref_time_ant0 [11:30], flags [30:32]
        type: u4
      - id: w4              # 0x7FF [0:11], ttl_ref_time_ant1 [11:30], flags [30:32]; uninitialised on padding
        type: u4
    instances:
      pci:
        value: 'w0 & 0x1ff'
      w0_flags_raw:
        value: '(w0 >> 15) & 0x3'
      rsrp_raw:
        value: 'w1 & 0x1ff'
      rsrq_raw:
        value: '(w1 >> 9) & 0x7f'
      rsrp_coarse_raw:
        value: '(w1 >> 23) & 0x1f'
      w1_hi_raw:
        value: '(w1 >> 28) & 0xf'
      ttl_ref_time_ant0:
        value: '(w3 >> 11) & 0x7ffff'
      ttl_ref_time_ant1:
        value: '(w4 >> 11) & 0x7ffff'
  blocks32:
    doc: v0x04 subtag 0x01 (T77W595) - v0x05-shaped 32 B blocks.
    seq:
      - id: blocks
        type: block
        repeat: eos
  mc7700_shaped:
    doc: v0x04 subtag 0x00 - 28 B (MC7700) or 32 B (C505) blocks, told apart only by length.
    seq:
      - id: rest
        size-eos: true
  opaque_tail:
    doc: v0x04 with a subtag diaggrok does not implement (it declines the record).
    seq:
      - id: rest
        size-eos: true
  block:
    doc: One 32 B neighbour block, eight LE words.
    seq:
      - id: w0              # pci [0:9], rssi [9:20], rsrp [20:32]
        type: u4
      - id: w1              # == rsrp [0:12], rsrp_alt [12:24], zero [24:32]
        type: u4
      - id: w2              # == rsrp_alt [0:12], rsrq [12:22], == rsrq [22:32]
        type: u4
      - id: w3              # rsrq_alt [0:10], == rsrq_alt [10:20], w3_hi [20:32]
        type: u4
      - id: ftl_off         # w4 [0:16], s16 - F3 "Ngbr meas req ... ftl_off" (diaggrok ftl_off)
        type: s2
      - id: w4_hi           # w4 [16:32], zero on every corpus block
        type: u2
      - id: w5              # 0x7FF [0:11], ttl_ref_time_ant0 [11:30], flags [30:32]
        type: u4
      - id: w6              # 0x7FF [0:11], ttl_ref_time_ant1 [11:30], flags [30:32]
        type: u4
      - id: w7              # raw trailer (diaggrok w7_raw)
        type: u4
    instances:
      pci:
        value: 'w0 & 0x1ff'
      rssi_raw:
        value: '(w0 >> 9) & 0x7ff'
      rsrp_raw:
        value: '(w0 >> 20) & 0xfff'
      rsrp_alt_raw:
        value: '(w1 >> 12) & 0xfff'
      rsrq_raw:
        value: '(w2 >> 12) & 0x3ff'
      rsrq_alt_raw:
        value: 'w3 & 0x3ff'
      w3_hi_raw:
        value: '(w3 >> 20) & 0xfff'
      ttl_ref_time_ant0:
        value: '(w5 >> 11) & 0x7ffff'
      ttl_ref_time_ant1:
        value: '(w6 >> 11) & 0x7ffff'
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x02: {f3: bound, verdict: ground, fixtures: 4}
  0x04: {f3: bound, verdict: ground, fixtures: 9}
  0x05: {f3: bound, verdict: ground, fixtures: 5}
