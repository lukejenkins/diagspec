# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB88A - LOG_NR5G_MAC_RACH_ATTEMPT, one record per NR random-
# access attempt, Msg1 -> Msg4. Layout only. Source of truth; do NOT
# hand-edit generated/.
#
# Per-version profile (docs/ksy-profile.md): byte[0] `version` selects one of
# THREE fixed-size layouts. Fields are inserted between versions, so each has
# its own type; the record shape (header, Msg1 / Msg2 / Msg3 / Msg4 blocks,
# post-RACH RNTI) is the same:
#
#   * 0x07 -> 108 B SDX55 (M2000, RXM-G1, RM500Q, LV55, SIM8202G-M2)
#   * 0x0a -> 180 B SDX62 (RM520N-GL R03A03/R03A04, FX3100, T99W373)
#   * 0x0e -> 196 B SDX72 Foxconn T99W640 (v0x0a + 16 B ahead of Msg1; the RAR
#             UL grant moves into the Msg2 block)
#
# Any other version lands in `unknown_version` with its bytes kept (diaggrok
# declines it). The corpus carries only these three (2,839 records, 104
# captures, one size per version).
#
# EVERY BYTE IS A NAMED SEQ FIELD, in wire order. Each packed timing word is two
# u2 fields: `<block>_time` (bits 0-9 SFN, 10-15 slot) and `<block>_time_hi`,
# a flag word (0x0100 when the block is filled). Every run diaggrok's offset
# table does not name is a `raw_<offset>` byte array with the same key in
# diaggrok's `residue_raw`, so it is in the diff. Writing this spec is what
# found the Msg4 block and the flag words, which diaggrok v3 left in body_raw
# undecoded; diaggrok v4 decodes / surfaces them (the every-byte-named ⭐ rule).
#
# RAW_FIELDS (in the diff, per version): version, preamble_tx_counter,
# contention_type, msg_bitmask, preamble_index, root_sequence_u, cyclic_shift,
# n_cs (0x0a / 0x0e), ra_rnti, msg3_ccch_sdu, post_rach_rnti, the eight
# `*_time_hi` flag words (diaggrok timing_flags_raw.*) and every raw_<offset>
# run (diaggrok residue_raw.*).
#
# ENRICHMENT / DIFF SEAM, modelled here but out of RAW_FIELDS:
#   * the eight `*_time` words: diaggrok splits each into (sfn, slot) and
#     reports (None, None) for a zero word, a derived view;
#   * tc_rnti / timing_advance / rapid / rar_ul_grant / msg3_c_rnti and the
#     Msg4 block: diaggrok reports None when the msg_bitmask bit of the block
#     is clear, a semantic gate, not layout (msg3_c_rnti also maps the
#     0xFFFF "no C-RNTI CE" sentinel to None);
#   * msg3_ccch (the UL-CCCH UPER decode of msg3_ccch_sdu).
# tests/test_diag_0xb88a_per_version.py pins every one of these against the raw
# field on every fixture: "diaggrok == raw when the gate is open, else None".
#
# Record length: diaggrok accepts len >= the version's size and ignores any
# surplus. A short record is a parse error here; a long one keeps its surplus
# in `trailing` (empty on every committed fixture and every corpus record).
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0xb88a.py,
# _LAYOUT / _TIMING / _RESIDUE) over the 8 committed inline-hex fixtures in
# tests/test_diag_0xb88a.py: 3 v0x07 (M2000 RA failure + Msg1-only, RXM-G1 CBRA),
# 3 v0x0a (T99W373 CBRA + CFRA, RM520N-GL C-RNTI Msg3), 2 v0x0e (T99W640 CBRA +
# C-RNTI Msg3). F3 is silent on this code (no nr5g_mac RACH site) and no NR5G
# RACH 0x60 event exists, so no raw run is given a semantic name.
meta:
  id: diag_0xb88a
  title: DIAG log 0xB88A - NR5G MAC RACH attempt
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x07 (108 B) / 0x0a (180 B) / 0x0e (196 B)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x07: v07
        0x0a: v0a
        0x0e: v0e
        _: unknown_version
types:
  v07:
    doc: 108 B SDX55 record (version byte + 107 B).
    seq:
      - id: raw_001                 # [1:16] header; +2 = 0x02, +15 = 0x01 corpus-wide
        size: 15
      - id: preamble_tx_counter     # [16] 1..10, then a header-only RA-failure record
        type: u1
      - id: raw_017                 # [17:22]
        size: 5
      - id: contention_type         # [22] 0 = contention-free
        type: u1
      - id: msg_bitmask             # [23] bit0 Msg1 .. bit3 Msg4
        type: u1
      - id: raw_024                 # [24:28]
        size: 4
      - id: msg1_time               # [28] packed SFN / slot
        type: u2
      - id: msg1_time_hi            # [30] flag word
        type: u2
      - id: raw_032                 # [32:35] +33 live (9 / 44 / 45 / 46)
        size: 3
      - id: preamble_index          # [35] u8 on v0x07 (u16 on 0x0a / 0x0e)
        type: u1
      - id: raw_036                 # [36:38]
        size: 2
      - id: root_sequence_u         # [38] CANDIDATE, 0..838
        type: u2
      - id: cyclic_shift            # [40] Cv
        type: u2
      - id: ra_rnti                 # [42] 1 + 14 * t_id
        type: u2
      - id: rar_window_start_time   # [44]
        type: u2
      - id: rar_window_start_time_hi  # [46]
        type: u2
      - id: rar_window_end_time     # [48]
        type: u2
      - id: rar_window_end_time_hi  # [50]
        type: u2
      - id: raw_052                 # [52:56] sparse live u16 at +52
        size: 4
      - id: msg2_time               # [56]
        type: u2
      - id: msg2_time_hi            # [58]
        type: u2
      - id: raw_060                 # [60:62]
        size: 2
      - id: tc_rnti                 # [62] gated on bit1 (enrichment)
        type: u2
      - id: timing_advance          # [64] gated on bit1 (enrichment), CANDIDATE
        type: u2
      - id: raw_066                 # [66:68]
        size: 2
      - id: msg3_time               # [68]
        type: u2
      - id: msg3_time_hi            # [70]
        type: u2
      - id: rar_ul_grant            # [72] gated on bit2 (enrichment), CANDIDATE
        type: u4
      - id: raw_076                 # [76:80]
        size: 4
      - id: msg3_ccch_sdu           # [80:86] 48-bit UL-CCCH SDU
        size: 6
      - id: raw_086                 # [86:92]
        size: 6
      - id: msg4_time               # [92] Msg4 block (bit3), CANDIDATE Msg4 time
        type: u2
      - id: msg4_time_hi            # [94]
        type: u2
      - id: cr_timer_start_time     # [96] == msg3_time
        type: u2
      - id: cr_timer_start_time_hi  # [98]
        type: u2
      - id: cr_timer_end_time       # [100] start + ra-ContentionResolutionTimer
        type: u2
      - id: cr_timer_end_time_hi    # [102]
        type: u2
      - id: post_rach_rnti          # [104]
        type: u2
      - id: raw_106                 # [106:108]
        size: 2
      - id: trailing                # empty on every fixture; surplus stays visible
        size-eos: true
  v0a:
    doc: 180 B SDX62 record (version byte + 179 B).
    seq:
      - id: raw_001                 # [1:8] +2 = 0x03, +7 = 0x01 corpus-wide
        size: 7
      - id: preamble_tx_counter     # [8]
        type: u1
      - id: raw_009                 # [9:18]
        size: 9
      - id: contention_type         # [18]
        type: u1
      - id: msg_bitmask             # [19]
        type: u1
      - id: raw_020                 # [20:68] zero on every fixture
        size: 48
      - id: msg1_time               # [68]
        type: u2
      - id: msg1_time_hi            # [70]
        type: u2
      - id: raw_072                 # [72:76] +74 live (9 / 44 / 45 / 46)
        size: 4
      - id: root_sequence_u         # [76]
        type: u2
      - id: preamble_index          # [78]
        type: u2
      - id: cyclic_shift            # [80]
        type: u2
      - id: n_cs                    # [82]
        type: u2
      - id: ra_rnti                 # [84]
        type: u2
      - id: raw_086                 # [86:92] one u16 logged twice, then 0x0000
        size: 6
      - id: rar_window_start_time   # [92]
        type: u2
      - id: rar_window_start_time_hi  # [94]
        type: u2
      - id: rar_window_end_time     # [96]
        type: u2
      - id: rar_window_end_time_hi  # [98]
        type: u2
      - id: raw_100                 # [100:112]
        size: 12
      - id: msg2_time               # [112]
        type: u2
      - id: msg2_time_hi            # [114]
        type: u2
      - id: raw_116                 # [116:118]
        size: 2
      - id: tc_rnti                 # [118]
        type: u2
      - id: timing_advance          # [120]
        type: u2
      - id: raw_122                 # [122:132]
        size: 10
      - id: rapid                   # [132] gated on bit1 (enrichment)
        type: u2
      - id: raw_134                 # [134:136]
        size: 2
      - id: msg3_time               # [136]
        type: u2
      - id: msg3_time_hi            # [138]
        type: u2
      - id: rar_ul_grant            # [140] gated on bit2 (enrichment)
        type: u4
      - id: raw_144                 # [144:148]
        size: 4
      - id: msg3_c_rnti             # [148] gated on bit2, 0xFFFF = none (enrichment)
        type: u2
      - id: raw_150                 # [150:152]
        size: 2
      - id: msg3_ccch_sdu           # [152:158]
        size: 6
      - id: raw_158                 # [158:164]
        size: 6
      - id: msg4_time               # [164]
        type: u2
      - id: msg4_time_hi            # [166]
        type: u2
      - id: cr_timer_start_time     # [168]
        type: u2
      - id: cr_timer_start_time_hi  # [170]
        type: u2
      - id: cr_timer_end_time       # [172]
        type: u2
      - id: cr_timer_end_time_hi    # [174]
        type: u2
      - id: post_rach_rnti          # [176]
        type: u2
      - id: raw_178                 # [178:180]
        size: 2
      - id: trailing
        size-eos: true
  v0e:
    doc: 196 B SDX72 (T99W640) record (version byte + 195 B).
    seq:
      - id: raw_001                 # [1:8] +2 = 0x03, +7 = 0x01 corpus-wide
        size: 7
      - id: preamble_tx_counter     # [8]
        type: u1
      - id: raw_009                 # [9:18]
        size: 9
      - id: contention_type         # [18]
        type: u1
      - id: msg_bitmask             # [19]
        type: u1
      - id: raw_020                 # [20:84] zero on every fixture
        size: 64
      - id: msg1_time               # [84]
        type: u2
      - id: msg1_time_hi            # [86]
        type: u2
      - id: raw_088                 # [88:92] +90 live (44 / 45)
        size: 4
      - id: root_sequence_u         # [92]
        type: u2
      - id: preamble_index          # [94]
        type: u2
      - id: cyclic_shift            # [96]
        type: u2
      - id: n_cs                    # [98]
        type: u2
      - id: ra_rnti                 # [100]
        type: u2
      - id: raw_102                 # [102:108] one u16 logged twice, then 0x0000
        size: 6
      - id: rar_window_start_time   # [108]
        type: u2
      - id: rar_window_start_time_hi  # [110]
        type: u2
      - id: rar_window_end_time     # [112]
        type: u2
      - id: rar_window_end_time_hi  # [114]
        type: u2
      - id: raw_116                 # [116:128]
        size: 12
      - id: msg2_time               # [128]
        type: u2
      - id: msg2_time_hi            # [130]
        type: u2
      - id: rar_ul_grant            # [132] in the Msg2 block on v0x0e: gated on bit1 (enrichment)
        type: u4
      - id: raw_136                 # [136:138]
        size: 2
      - id: tc_rnti                 # [138]
        type: u2
      - id: timing_advance          # [140]
        type: u2
      - id: raw_142                 # [142:152]
        size: 10
      - id: rapid                   # [152]
        type: u2
      - id: raw_154                 # [154:156]
        size: 2
      - id: msg3_time               # [156]
        type: u2
      - id: msg3_time_hi            # [158]
        type: u2
      - id: raw_160                 # [160:166]
        size: 6
      - id: msg3_c_rnti             # [166]
        type: u2
      - id: msg3_ccch_sdu           # [168:174]
        size: 6
      - id: raw_174                 # [174:180]
        size: 6
      - id: msg4_time               # [180]
        type: u2
      - id: msg4_time_hi            # [182]
        type: u2
      - id: cr_timer_start_time     # [184]
        type: u2
      - id: cr_timer_start_time_hi  # [186]
        type: u2
      - id: cr_timer_end_time       # [188]
        type: u2
      - id: cr_timer_end_time_hi    # [190]
        type: u2
      - id: post_rach_rnti          # [192]
        type: u2
      - id: raw_194                 # [194:196]
        size: 2
      - id: trailing
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x07: {f3: bound, verdict: ground, fixtures: 3}
  0x0a: {f3: bound, verdict: inconclusive, fixtures: 3}
  0x0e: {f3: bound, verdict: inconclusive, fixtures: 2}
