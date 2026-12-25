# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1874 - MCPM session-power / LTE ML1 DL measurement.
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: byte[0]
# `version` switches to one type per wire version. Every byte of every
# version is a sequential seq field, so a byte diaggrok does not name is a
# `reserved_*` field the per-version test pins, never an unread gap. No
# positional re-reads, no `_io`, no offset selectors.
#
#   version  type  size            chipset (fixtures)
#   0x0c     v0c   50 B            SDX62 RM520N-GL / CFW-3212   CANONICAL recipe
#   0x0b     v0c   50 B            SDX62 TCL MW513U             the v0c layout
#   0x0d     v0d   50 B head+tail  SDX62 Orbic R562L5           tail by body_type @33
#   0x06     v06   247 B           SDX55 FN980 / EM9190 / LV55
#   0x04     v04   52 B            SDX20 LM960 / EG12-GT
#   0x05     v05   76 B            SDX24 EM120R-GL / EM160R-GL
#   0x11     v11   58 B head+tail  SDX72 T99W640                tail by body_type @41
#   0x6b     v6b   56 B            MDM9250 EM7511 / MC7411, SDX12 FM101-GL
#   other    unknown_version (raw bytes kept; diaggrok returns None)
#
# v0x0b SHARES the v0c type. diaggrok v16 (51761796db) parses it with
# _parse_v0c at the same offsets and the same 50 B consequence check: 23,555 /
# 23,555 corpus records, one SDX62 build (MW513U_00_02.00_68 / _72). On that
# build flags @10, flag_11 @11 and subtype_b @13 are zero on every record, and
# rare_flag @15 also carries a 0x60 bit. Both are values, not a layout change,
# so the same type and the same diff apply. Kept as `v0c` (not renamed
# `v0b_v0c`) so the generated v0c_t class that consumers build against is
# unchanged.
#
# Size is a per-version CONSEQUENCE, not the discriminator (size invariance
# != format invariance). diaggrok's per-version size gates, its attested-size
# tables for v0d / v11 and their entry-count laws are VALIDATION, not layout:
# a fixed-size record shorter than its type is an EOF here and None there, a
# longer one keeps its surplus in `trailing` where diaggrok declines, and the
# tail count laws are pinned by tests/test_diag_0x1874_per_version.py.
#
# STAR AUDIT (the ⭐ rule: a layout exists to improve the diaggrok parser), measured for this migration from the
# .scan.json per-offset histograms of every single-version 0x1874 capture
# (~22 M records, 890 captures): every byte diaggrok <= v14 skipped is zero on
# every version EXCEPT v0c byte[6] (0x0c on 360,689 of 15.6 M records) and
# byte[11] (0x01 on 459,270), the two bytes v0d already names flag_6 /
# flag_11 in the same 50 B head. diaggrok v15 surfaces them on v0c too. (v06
# has one record of 5.45 M with ASCII in [1:12], a mis-framed stray.)
#
# WINDOW TIMESTAMPS ARE u64, READ WHOLE. window_start / window_end are the
# MCPM session timer pair (<=48-bit values in a u64 slot). diaggrok reads
# each as one '<Q', so the spec reads a pure u8 field: a field SELECTION that
# keeps uint64_t in ksc's C++ (contrast 0x1526's composed clock). The u24
# header counters (v04 / v05 header_counter, v6b counter_a, v0d t6
# block_mask) are composed in value instances from a u2 + u1 pair: the result
# is below 2^24, inside the profile's shared width domain, so they diff
# three-way where the flat spec could only keep 3-byte raw regions.
#
# ENRICHMENT NOTE: freq_field / measurement_* are RAW wire ints (the
# x75-quantised interpretation is recipe / enrichment; refuted as
# EARFCN and as per-RX dBm on live RM520N-GL), so they diff raw.
# payload_size (== len) is a whole-record aggregate (0x1d20 rule).
meta:
  id: diag_0x1874
  title: DIAG log 0x1874 - MCPM session power / LTE ML1 DL measurement
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] Layer-1 version gate
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x0c: v0c
        0x0b: v0c
        0x0d: v0d
        0x06: v06
        0x04: v04
        0x05: v05
        0x11: v11
        0x6b: v6b
        _: unknown_version
types:
  v0c:
    doc: 50 B SDX62 record (RM520N-GL / CFW-3212), the canonical branch.
    seq:
      - id: header_filler    # [1:3] 0xffff corpus-wide (the v0c / v0d / v11 lineage signature)
        type: u2
      - id: band_or_subtype  # [3] structural {04,09,0d,0e,10,18}
        type: u1
      - id: entry_count      # [4] {00,01,04..07}
        type: u1
      - id: reserved_5       # [5] zero corpus-wide
        type: u1
      - id: flag_6           # [6] 0x0c on 2.3 % of records (diaggrok v15; v0d's flag_6)
        type: u1
      - id: subtype_a        # [7] {00,30,50}
        type: u1
      - id: reserved_8       # [8:10] zero corpus-wide
        size: 2
      - id: flags            # [10] {00,60,a0}
        type: u1
      - id: flag_11          # [11] 0x01 on 2.9 % of records (diaggrok v15; v0d's flag_11)
        type: u1
      - id: reserved_12      # [12] zero corpus-wide
        type: u1
      - id: subtype_b        # [13] {04,06}
        type: u1
      - id: reserved_14      # [14] zero corpus-wide
        type: u1
      - id: rare_flag        # [15] {00,03}
        type: u1
      - id: reserved_16      # [16:22] zero corpus-wide
        size: 6
      - id: freq_field       # [22:24] x75-quantised enum, NOT EARFCN
        type: u2
      - id: reserved_24      # [24] zero corpus-wide
        type: u1
      - id: measurement_a    # [25:29] u24 in practice (byte 28 zero)
        type: u4
      - id: reserved_29      # [29] zero corpus-wide
        type: u1
      - id: measurement_b    # [30:32] x75-quantised
        type: u2
      - id: reserved_32      # [32:34] zero corpus-wide ([33] is body_type on v0d)
        size: 2
      - id: window_start     # [34:42] MCPM session timer START
        type: u8
      - id: window_end       # [42:50] MCPM session timer END
        type: u8
      - id: trailing         # empty on every v0c record (diaggrok's gate is exactly 50 B)
        size-eos: true
  v0d:
    doc: SDX62 Orbic R562L5. The v0c 50 B head, then a tail chosen by body_type.
    seq:
      - id: header_filler    # [1:3] 0xffff (diaggrok refuses a record without it)
        type: u2
      - id: band_or_subtype  # [3]
        type: u1
      - id: entry_count      # [4]
        type: u1
      - id: reserved_5       # [5]
        type: u1
      - id: flag_6           # [6]
        type: u1
      - id: subtype_a        # [7]
        type: u1
      - id: reserved_8       # [8:10]
        size: 2
      - id: flags            # [10]
        type: u1
      - id: flag_11          # [11]
        type: u1
      - id: reserved_12      # [12]
        type: u1
      - id: subtype_b        # [13]
        type: u1
      - id: reserved_14      # [14]
        type: u1
      - id: rare_flag        # [15]
        type: u1
      - id: reserved_16      # [16:22]
        size: 6
      - id: freq_field       # [22:24]
        type: u2
      - id: reserved_24      # [24]
        type: u1
      - id: measurement_a    # [25:29]
        type: u4
      - id: reserved_29      # [29]
        type: u1
      - id: measurement_b    # [30:32]
        type: u2
      - id: reserved_32      # [32]
        type: u1
      - id: body_type        # [33] tail selector {4,6,7}
        type: u1
      - id: window_start     # [34:42]
        type: u8
      - id: window_end       # [42:50]
        type: u8
      - id: tail
        type:
          switch-on: body_type
          cases:
            4: v0d_t4
            6: v0d_t6
            7: v0d_t7
            _: unknown_tail
  v0d_t4:
    doc: body_type 4, head only (50 B).
    seq:
      - id: trailing
        size-eos: true
  v0d_t6:
    doc: body_type 6 (153 / 166 / 179 B). 153 B carries no entries though entry_count reads 1.
    seq:
      - id: sub_version      # [50] 2 on every record (diaggrok refuses another)
        type: u1
      - id: block_mask_lo    # [51:53] low u16 of the u24 block mask
        type: u2
      - id: block_mask_hi    # [53] high byte of the u24 block mask
        type: u1
      - id: block            # [54:149] diaggrok tail_block_hex (None when all zero)
        size: 95
      - id: entry_count      # [149:153] u32; one 13 B entry per count when len > 153
        type: u4
      - id: entries          # [153:] 13 B entries to the end (diaggrok's count law is validation)
        type: v0d_t6_entry
        repeat: eos
    instances:
      block_mask:
        value: 'block_mask_lo | (block_mask_hi << 16)'
  v0d_t6_entry:
    seq:
      - id: raw
        size: 13
  v0d_t7:
    doc: body_type 7 (248 / 535 / 576 B). A 198 B block holding the entry count, then 41 B entries.
    seq:
      - id: block_pre        # [50:176] first 126 B of diaggrok's 198 B tail block
        size: 126
      - id: entry_count      # [176] u8 count of 41 B entries
        type: u1
      - id: block_post       # [177:248] last 71 B of the tail block
        size: 71
      - id: entries          # [248:] entry_count x 41 B
        type: v0d_t7_entry
        repeat: expr
        repeat-expr: entry_count
      - id: trailing         # empty when diaggrok's count law holds
        size-eos: true
  v0d_t7_entry:
    seq:
      - id: raw
        size: 41
  v06:
    doc: 247 B SDX55 record (FN980 / EM9190 / LV55).
    seq:
      - id: reserved_1       # [1:4] zero corpus-wide
        size: 3
      - id: num_entries      # [4] {4,10,11,18,19}
        type: u1
      - id: band_or_subtype  # [5]
        type: u1
      - id: cell_info        # [6]
        type: u1
      - id: reserved_7       # [7:9] zero corpus-wide
        size: 2
      - id: freq_field       # [9:11] x75-quantised enum
        type: u2
      - id: reserved_11      # [11] zero corpus-wide
        type: u1
      - id: measurement_a    # [12:16]
        type: u4
      - id: measurement_b    # [16:20]
        type: u4
      - id: body_raw         # [20:231] event-gated body; diaggrok body_hex (None when all zero)
        size: 211
      - id: window_start     # [231:239]
        type: u8
      - id: window_end       # [239:247]
        type: u8
      - id: trailing
        size-eos: true
  v04:
    doc: 52 B SDX20 record (LM960 / EG12-GT / EG18-NA).
    seq:
      - id: header_counter_lo  # [1:3] low u16 of the u24 header counter
        type: u2
      - id: header_counter_hi  # [3] high byte of the u24 header counter
        type: u1
      - id: sub_count        # [4]
        type: u1
      - id: valid_flag       # [5]
        type: u1
      - id: cell_info        # [6]
        type: u1
      - id: reserved_7       # [7:9] zero corpus-wide
        size: 2
      - id: freq_field       # [9:11]
        type: u2
      - id: reserved_11      # [11] zero corpus-wide
        type: u1
      - id: measurement_a    # [12:16]
        type: u4
      - id: measurement_b    # [16:20]
        type: u4
      - id: measurement_c    # [20:24]
        type: u4
      - id: measurement_d    # [24:28]
        type: u4
      - id: measurement_e    # [28:32]
        type: u4
      - id: word_32          # [32:36]
        type: u4
      - id: window_start     # [36:44]
        type: u8
      - id: window_end       # [44:52]
        type: u8
      - id: trailing
        size-eos: true
    instances:
      header_counter:
        value: 'header_counter_lo | (header_counter_hi << 16)'
  v05:
    doc: 76 B SDX24 record (EM120R-GL / EM160R-GL). v04 plus a 24 B region before the windows.
    seq:
      - id: header_counter_lo  # [1:3]
        type: u2
      - id: header_counter_hi  # [3]
        type: u1
      - id: sub_count        # [4]
        type: u1
      - id: flag_5           # [5]
        type: u1
      - id: cell_info        # [6]
        type: u1
      - id: reserved_7       # [7:9] zero corpus-wide
        size: 2
      - id: freq_field       # [9:11]
        type: u2
      - id: reserved_11      # [11] zero corpus-wide
        type: u1
      - id: measurement_a    # [12:16]
        type: u4
      - id: measurement_b    # [16:20]
        type: u4
      - id: measurement_c    # [20:24]
        type: u4
      - id: measurement_d    # [24:28]
        type: u4
      - id: measurement_e    # [28:32]
        type: u4
      - id: reserved_32      # [32:36] zero corpus-wide
        size: 4
      - id: aux_36           # [36:40]
        type: u4
      - id: aux_40           # [40:44]
        type: u4
      - id: aux_44           # [44:48]
        type: u4
      - id: reserved_48      # [48:53] zero corpus-wide
        size: 5
      - id: freq_field_2     # [53:55]
        type: u2
      - id: reserved_55      # [55:60] zero corpus-wide
        size: 5
      - id: window_start     # [60:68]
        type: u8
      - id: window_end       # [68:76]
        type: u8
      - id: trailing
        size-eos: true
    instances:
      header_counter:
        value: 'header_counter_lo | (header_counter_hi << 16)'
  v11:
    doc: SDX72 T99W640. A 58 B head (v0c's fields moved), then a tail chosen by body_type.
    seq:
      - id: header_filler    # [1:3] 0xffff (diaggrok refuses a record without it)
        type: u2
      - id: band_or_subtype  # [3]
        type: u1
      - id: entry_count      # [4]
        type: u1
      - id: reserved_5       # [5:20] zero corpus-wide
        size: 15
      - id: rare_flag        # [20]
        type: u1
      - id: reserved_21      # [21] zero corpus-wide
        type: u1
      - id: flag_22          # [22]
        type: u1
      - id: subtype_a        # [23]
        type: u1
      - id: reserved_24      # [24:26] zero corpus-wide
        size: 2
      - id: field_26         # [26]
        type: u1
      - id: flag_27          # [27]
        type: u1
      - id: flag_28          # [28]
        type: u1
      - id: reserved_29      # [29] zero corpus-wide
        type: u1
      - id: freq_field       # [30:32]
        type: u2
      - id: reserved_32      # [32:37] zero corpus-wide
        size: 5
      - id: flag_37          # [37]
        type: u1
      - id: measurement_b    # [38:40]
        type: u2
      - id: reserved_40      # [40] zero corpus-wide
        type: u1
      - id: body_type        # [41] tail selector {4,6,7}
        type: u1
      - id: window_start     # [42:50]
        type: u8
      - id: window_end       # [50:58]
        type: u8
      - id: tail
        type:
          switch-on: body_type
          cases:
            4: v11_t4
            6: v11_t6
            7: v11_t7
            _: unknown_tail
  v11_t4:
    doc: body_type 4, head only (58 B).
    seq:
      - id: trailing
        size-eos: true
  v11_t6:
    doc: |
      body_type 6 (86 / 98 / 158 B without entries; 174..222 B with 16 B
      entries from 158). The block runs from 82 to min(len, 158) and the
      entries follow it, so where the block ENDS is a property of the record
      length alone: entry_count reads 1 on the 86 / 98 / 158 B records that
      carry none, and the mask does not decide it either (diaggrok's note).
      The profile has no view of the stream size, so block + entries stay
      one raw `rest` here, a length-only split like 0xB063 v0x31's entries;
      tests/test_diag_0x1874_per_version.py pins diaggrok's tail_block_hex /
      tail_entries against it.
    seq:
      - id: sub_version      # [58:62] 2 on every record (diaggrok refuses another)
        type: u4
      - id: block_mask       # [62:66]
        type: u4
      - id: aux              # [66:78] three u32
        type: u4
        repeat: expr
        repeat-expr: 3
      - id: entry_count      # [78] 16 B entries when len > 158 (count law); reads 1 on records without
        type: u1
      - id: reserved_79      # [79:82] zero corpus-wide: the upper bytes of a u32 count, as v0d's @149
        size: 3
      - id: rest             # [82:] the 4 / 16 / 76 B block, then entry_count x 16 B entries
        size-eos: true
  v11_t7:
    doc: body_type 7 (271 / 295 / 319 / 343 B). A 213 B block holding the entry count, then 24 B entries.
    seq:
      - id: block_pre        # [58:131] first 73 B of diaggrok's 213 B tail block
        size: 73
      - id: entry_count      # [131] u8 count of 24 B entries
        type: u1
      - id: block_post       # [132:271] last 139 B of the tail block
        size: 139
      - id: entries          # [271:] entry_count x 24 B
        type: v11_t7_entry
        repeat: expr
        repeat-expr: entry_count
      - id: trailing         # empty when diaggrok's count law holds
        size-eos: true
  v11_t7_entry:
    seq:
      - id: raw
        size: 24
  v6b:
    doc: 56 B MDM9250 record (EM7511 / MC7411) and SDX12 FM101-GL.
    seq:
      - id: counter_a_lo     # [1:3] low u16 of the u24 counter
        type: u2
      - id: counter_a_hi     # [3] high byte of the u24 counter
        type: u1
      - id: reserved         # [4:52] zero on idle captures (diaggrok reserved_all_zero)
        size: 48
      - id: field_b          # [52:56]
        type: u4
      - id: trailing
        size-eos: true
    instances:
      counter_a:
        value: 'counter_a_lo | (counter_a_hi << 16)'
  unknown_tail:
    seq:
      - id: raw
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x04: {f3: bound, verdict: ground, fixtures: 2}
  0x05: {f3: bound, verdict: ground, fixtures: 2}
  0x06: {f3: bound, verdict: ground, fixtures: 3}
  0x0b: {f3: bound, verdict: ground, fixtures: 3}
  0x0c: {f3: bound, verdict: ground, fixtures: 4}
  0x0d: {f3: bound, verdict: ground, fixtures: 7}
  0x11: {f3: bound, verdict: ground, fixtures: 7}
  0x6b: {f3: bound, verdict: ground, fixtures: 2}
