# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB8FF - NR5G downlink receive configuration: the cell (PCI),
# the time (SFN / subframe), the scrambling state and, on all but the 2944 B
# format, the tuned carrier. Layout only. Source of truth; do NOT
# hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: one type per wire layout,
# every byte a named sequential field, no pos: instances.
#
# VERSION GATE. The header is `u16 minor, u16 major`. byte[0] (`version`, the
# minor's low byte) selects v0x01 or v0x08; any other value lands in
# `unknown_version` with its bytes kept. Inside a version the layout is chosen
# by the major word, an in-bytes switch, so no layout depends on the record
# length:
#
#   version  major  size    type           records  silicon
#   0x01     0      2944 B  v01_blocks     136,851  SDX55: RM500Q-AE, RXM-G1,
#                                                   SIM8202G-M2, M2000, FX2000, LV55
#   0x01     2      420 B   v01_compact_r2  74,578  SDX55: EM9190, FT980m, R500L5
#   0x01     3      480 B   v01_compact_r3   8,672  SDX62 RM520N-GL, M3000B;
#                                                   SDX65 M3100
#   0x01     3      948 B   v01_compact_r3       1  SDX62 RM520N-GL: the 480 B
#                                                   record plus 468 B (below)
#   0x08     3      1000 B  v08_r3           3,079  SDX62: MW513U
#
# The switch key folds in the minor's high byte (byte[1], 0x00 on all 223,181
# corpus records), so a record whose u16 minor is not exactly 1 or 8 parses as
# `unknown_layout`, as does any major not listed. diaggrok declines both.
#
# SHAPE. All four layouts are built on one receive struct. `rx_core` is the part
# they share, struct +8..+132; the offsets in its comments are struct-relative.
#   * 2944 B is eight 368 B blocks. Each block starts with its own 8 B header:
#     the u32 `marker` (0x00000001, which on block 0 IS the record's minor and
#     major) and a time word whose bits 14+ are the block index 0..7. In 956
#     walked records blocks 1..7 hold their header and nothing else.
#   * 420 / 480 B put the struct after the 8 B record header. Its first 8 bytes
#     are a mask byte, three raw bytes and the configuration-time word. A
#     56 B carrier region (`rx_carrier`, struct +132..+188) follows `rx_core`;
#     the 2944 B block has no such region, so it has no carrier fields.
#   * 1000 B is the 480 B record with two u32 masks and 512 more bytes put
#     between the record header and the struct, which then starts at 528.
#   * 948 B is the 480 B record with 468 more bytes after it. See THE 948 B
#     RECORD below.
#
# GROUNDING: F3-VERDICT v0x01 and v0x08 are GROUND.
#   pci               F3 "Proc NR5G ... PCI %u" on RXM-G1 (4,164/4,164, six
#                     cells) and M3100 (4,221/4,221); an independent decoder's
#                     handover sequence on two EM9190 drives
#   scrambling_state  the x2 register of the TS 38.211 section 5.2.1 Gold
#                     sequence; run backwards it gives the PCI (3,078 of 3,079
#                     v0x08 records, and 15 v0x01 captures)
#   rx_center_khz,    F3 rf_nr5g_cfg_cc.c:252 "c_khz %d bw %d scs %d" on all 8
#   rx_bw_index       v0x08 carriers; the M3100 carrier print on 480 B; and the
#                     CORESET#0 position from each cell's MIB
#   sfn, subframe     advance in step with the record timestamps
#   config_time       is the record's own time when `config_mask & 6` is
#                     non-zero and an earlier one otherwise: exactly so on
#                     v0x08 (3,079 of 3,079). On the 420 / 480 B formats it is
#                     in the record's own subframe in 73,924 of 74,314 records
#                     with the bits set (most of the rest are one subframe
#                     away) and in 1 of 474 without, where it repeats the
#                     previous record's word (451 of 472); 78 captures
# F3 is SILENT on everything else (and on config_time and the two words below,
# in the two F3-bearing captures searched for them), and 0x60 events are silent
# on the 11 v0x08 captures, so the rest is raw with positional names.
# `word_104` and `word_116` are raw by that rule although they are not noise.
# In 77,001 walked records `word_116` is zero exactly when `word_58` is
# (59,492); otherwise it is a second x2 state whose seed has `word_58` as its
# low 16 bits (17,509 of 17,509), and `word_104` is then `scrambling_state`
# again in all but eleven records, where it is another cell's state.
#
# RAW_FIELDS, per Variant:
#   v01_blocks       version, version_major, time_word, sfn, subframe, and block
#                    0's pci, word_58, meas_word, scrambling_state, word_104,
#                    word_116
#   v01_compact_r2,  the same through the compact head, plus config_mask,
#   v01_compact_r3   config_time, config_sfn, config_half_ms, cell_bw_index
#   v08_r3           as the compact formats, with the two u32 masks
# ENRICHMENT (out of the diff, pinned by tests/test_diag_0xb8ff_per_version.py):
#   * rx_center_khz / rx_bw_index: diaggrok gives None where the record holds
#     0 (no carrier tuned), so the raw value and diaggrok's differ by design.
#   * scrambling_c_init (the Gold sequence run back 1600 steps),
#     rx_bandwidth_khz (a table lookup) and rx_carrier_stale (a bool).
#   * blocks 1..7 of the 2944 B format: diaggrok lists a block only when it is
#     populated, so the 7 x 368 B are compared through body_raw instead.
#   * extension_raw: diaggrok gives hex, or None when there is no extension,
#     where `trailing` is bytes, possibly empty.
# diaggrok keeps the whole record in body_raw, and the per-version test pins
# body_raw == the seq fields concatenated on every fixture of every layout, so
# each raw region below is checked against diaggrok on the Python leg.
#
# Record length: diaggrok declines any record that is not exactly one of its
# sizes. Here a short record is a parse error and a long one keeps its surplus
# in `trailing`, which is empty on every committed fixture but the 948 B one.
#
# THE 948 B RECORD. One record in the corpus, the first 0xB8FF record of an
# RM520N-GL capture whose other 366 are 480 B. It is a whole frame, not two
# joined ones. Its first 480 bytes are a 480 B record: every field below reads
# the same cell, scrambling state and carrier as the records after it, and
# every byte that is constant on the 480 B layout has its usual value except
# `hdr_b10`, which is 3. It therefore parses as `v01_compact_r3` and its last
# 468 bytes land in `trailing`; diaggrok returns the same bytes raw as
# `extension_raw`. No switch is built on `hdr_b10`, and no field is named
# inside the 468 bytes, because one record cannot confirm either. What can be
# said: 480 = 12 + 468, so the surplus has the size of a second struct counted
# from its `config_time`, and read that way its PCI slot, scrambling state and
# carrier slot hold another cell on another carrier. F3 in the capture names
# one carrier only.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0xb8ff.py::
# parse_0xb8ff) over the thirteen committed real-corpus .bin fixtures:
# 2 x 2944 B (RXM-G1, RM500Q-AE), 1 x 420 B (EM9190), 3 x 480 B (M3100,
# 2 x RM520N-GL), 1 x 948 B (RM520N-GL) and 6 x 1000 B (MW513U).
meta:
  id: diag_0xb8ff
  title: DIAG log 0xB8FF - NR5G downlink receive configuration
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: low byte of the u16 minor
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        0x08: v08
        _: unknown_version
types:
  rx_core:
    doc: |
      Struct +8..+132, 124 B, the same on all four layouts. Offsets in the
      comments are relative to the struct, not to the record.
    seq:
      - id: raw_8                 # +8..+56  48 B live configuration bytes; F3-silent, raw
        size: 48
      - id: pci                   # +56 u16 PhysCellId, 0..1007 (F3 GROUND)
        type: u2
      - id: word_58               # +58 u16: 0, or 1008 + a PCI (usually this cell's); raw
        type: u2
      - id: reserved_60           # +60 0x0000 on every walked record
        type: u2
      - id: cell_bw_index         # +62 bandwidth index of the cell; 0x00 on every 2944 B record
        type: u1
      - id: reserved_63           # +63 0x00 on every walked record
        type: u1
      - id: meas_word             # +64 u32, about ten values corpus-wide; not an RSRP; raw
        type: u4
      - id: raw_68                # +68..+100 32 B; F3-silent, raw
        size: 32
      - id: scrambling_state      # +100 u32 Gold-sequence x2 register after Nc = 1600
        type: u4
      - id: word_104              # +104 u32: 0, scrambling_state again, or another cell's state; raw
        type: u4
      - id: reserved_108          # +108 0 on every walked record
        type: u4
      - id: scrambling_state_dup  # +112 == scrambling_state on every walked record
        type: u4
      - id: word_116              # +116 u32: 0, or a second x2 state whose seed ends in word_58; raw
        type: u4
      - id: reserved_120          # +120 0 on every walked record
        type: u4
      - id: raw_124               # +124..+132 8 B; F3-silent, raw
        size: 8
  rx_carrier:
    doc: Struct +132..+188, 56 B. Present on the 420 / 480 / 1000 B layouts only.
    seq:
      - id: raw_132               # +132..+180 48 B; F3-silent, raw
        size: 48
      - id: raw_180               # +180 u8: 1 with a carrier tuned on 480 / 1000 B, else 0; raw
        type: u1
      - id: rx_bw_index           # +181 bandwidth index of the tuned carrier; 0 = none
        type: u1
      - id: reserved_182          # +182 0x0000 on every walked record
        type: u2
      - id: rx_center_khz         # +184 u32 centre frequency of the tuned carrier, kHz; 0 = none
        type: u4
  rx_block:
    doc: One of blocks 1..7 of the 2944 B layout, 368 B with its own header.
    seq:
      - id: marker                # +0 u32 0x00000001: the record's minor and major, repeated
        type: u4
      - id: time_word             # +4 u32: the record's low 14 bits, block index in bits 14+
        type: u4
      - id: core                  # +8..+132
        type: rx_core
      - id: raw_132               # +132..+368 236 B; F3-silent, raw
        size: 236
  compact_head:
    doc: Bytes 4..196 of a 420 / 480 B record, the part the two share.
    seq:
      - id: time_word             # [4:8] bits 0-9 SFN, bits 10-13 subframe, bits 14+ raw (live)
        type: u4
      - id: config_mask           # [8] raw apart from bits 1-2 (see config_time)
        type: u1
      - id: reserved_9            # [9] 0x00 on all 83,250 records
        type: u1
      - id: hdr_b10               # [10] 0x01 on all 83,250 records of 420 / 480 B, 0x03 on the 948 B one; raw
        type: u1
      - id: hdr_b11               # [11] one of 0 / 2 / 4 / 6 / 8, evenly spread; raw
        type: u1
      - id: config_time           # [12:16] time the receive configuration was last applied
        type: u4
      - id: core                  # [16:140] struct +8..+132
        type: rx_core
      - id: carrier               # [140:196] struct +132..+188
        type: rx_carrier
    instances:
      sfn:
        value: time_word & 0x3ff
      subframe:
        value: (time_word >> 10) & 0xf
      config_sfn:
        value: (config_time >> 4) & 0x3ff
      config_half_ms:                 # time in the frame, 0.5 ms units
        value: (config_time >> 16) & 0x1f
  v01:
    doc: Minor 0x01. Three layouts, chosen by the major word.
    seq:
      - id: version_hi            # [1] high byte of the u16 minor; 0x00 corpus-wide
        type: u1
      - id: version_major         # [2:4] u16 major: 0 / 2 / 3
        type: u2
      - id: layout
        type:
          switch-on: (version_hi << 16) | version_major
          cases:
            0: v01_blocks
            2: v01_compact_r2
            3: v01_compact_r3
            _: unknown_layout
  v01_blocks:
    doc: 2944 B, eight 368 B blocks. Block 0's first 4 bytes are the record header.
    seq:
      - id: time_word             # [4:8] bits 0-9 SFN, bits 10-13 subframe, bits 14+ block index (0)
        type: u4
      - id: core                  # [8:132] block 0, struct +8..+132
        type: rx_core
      - id: raw_132               # [132:368] block 0, 236 B; F3-silent, raw
        size: 236
      - id: blocks                # [368:2944] blocks 1..7
        type: rx_block
        repeat: expr
        repeat-expr: 7
      - id: trailing              # empty on every committed fixture; surplus stays visible
        size-eos: true
    instances:
      sfn:
        value: time_word & 0x3ff
      subframe:
        value: (time_word >> 10) & 0xf
  v01_compact_r2:
    doc: 420 B.
    seq:
      - id: head                  # [4:196]
        type: compact_head
      - id: reserved_188          # [196:200] struct +188; 0 on every walked record
        type: u4
      - id: raw_192               # [200:420] 220 B; F3-silent, raw
        size: 220
      - id: trailing              # empty on every committed fixture; surplus stays visible
        size-eos: true
  v01_compact_r3:
    doc: 480 B. The one 948 B record is this layout with 468 more bytes in `trailing`.
    seq:
      - id: head                  # [4:196]
        type: compact_head
      - id: reserved_188          # [196:200] struct +188; 0 on every walked record
        type: u4
      - id: raw_192               # [200:212] 12 B: a second carrier slot, set on the M3100 only; raw
        size: 12
      - id: raw_204               # [212:480] 268 B; F3-silent, raw
        size: 268
      - id: trailing              # [480:] empty at 480 B; the 468 B extension of the 948 B record, raw
        size-eos: true
  v08:
    doc: Minor 0x08. One layout is known, major 3.
    seq:
      - id: version_hi            # [1] high byte of the u16 minor; 0x00 corpus-wide
        type: u1
      - id: version_major         # [2:4] u16 major: 3
        type: u2
      - id: layout
        type:
          switch-on: (version_hi << 16) | version_major
          cases:
            3: v08_r3
            _: unknown_layout
  v08_r3:
    doc: 1000 B. The 480 B record with 520 bytes put ahead of the struct.
    seq:
      - id: time_word             # [4:8] bits 0-9 SFN, bits 10-13 subframe; bits 14+ zero on every walked record
        type: u4
      - id: event_mask            # [8:12] bit 5 opens / bit 6 closes the SIB1 window; else raw
        type: u4
      - id: config_mask           # [12:16] bit 0: carrier not updated yet; bits 1-2: see config_time
        type: u4
      - id: raw_16                # [16:132] 116 B live; F3-silent, raw
        size: 116
      - id: reserved_132          # [132:528] 396 B, zero on every walked record
        size: 396
      - id: reserved_528          # [528:532] struct +0; 0 on every walked record
        type: u4
      - id: config_time           # [532:536] struct +4: time the receive configuration was last applied
        type: u4
      - id: core                  # [536:660] struct +8..+132
        type: rx_core
      - id: carrier               # [660:716] struct +132..+188
        type: rx_carrier
      - id: reserved_188          # [716:720] struct +188; 0 on every walked record
        type: u4
      - id: raw_192               # [720:732] 12 B second carrier slot; zero on every walked record
        size: 12
      - id: raw_204               # [732:1000] 268 B; F3-silent, raw
        size: 268
      - id: trailing              # empty on every committed fixture; surplus stays visible
        size-eos: true
    instances:
      sfn:
        value: time_word & 0x3ff
      subframe:
        value: (time_word >> 10) & 0xf
      config_sfn:
        value: (config_time >> 4) & 0x3ff
      config_half_ms:                 # time in the frame, 0.5 ms units
        value: (config_time >> 16) & 0x1f
  unknown_layout:
    doc: A minor / major pair this spec does not model. Every byte after the major is kept.
    seq:
      - id: raw
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 7}
  0x08: {f3: bound, verdict: ground, fixtures: 6}
