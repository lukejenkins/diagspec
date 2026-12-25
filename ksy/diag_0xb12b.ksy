# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB12B - LTE LL1 VPE scheduler record. Registry name
# LOG_LTE_LL1_VPE_SCHEDULER. Layout only. Source of truth; do NOT hand-edit
# generated/.
#
# Per-version profile, docs/ksy-profile.md: one type per LAYOUT REGIME behind
# `switch-on: version`, every byte a named sequential field, no pos:
# instances. byte[0] selects the regime:
#
#   * 0x16, 0x17 -> v16_v17, 172 B (MDM9625, MDM9207).
#   * 0x29 -> v29, 84 B: ten 8 B subframes (MDM9x30).
#   * 0x65 -> v65: ten subframes of 20 B (204 B record, SDX24) or 28 B
#     (284 B record, MDM9x50).
#   * 0x79, 0x7a -> v79_v7a, 96 B (MDM9250, SDX20).
#   * 0xa3, 0xa4, 0xa5, 0xa6 -> va, fixed per-carrier arrays (SDX55 to SDX72):
#     544 or 684 B on 0xa3, 548 B on the others.
#   * 0xac -> vac, the same quantities for N carriers, 36 + 64 * N B (SDX72).
#
# All start with the version, header_word (u16, SFN and subframe with a
# per-version bit packing) and header_byte3 (zero except on 0xac, 0 or 1).
#
# CLOCK SLOTS (va, vac). A slot is a 24-bit value of the 19.2 MHz STMR; bit 24
# set means "no time". Some words shift the slot left by 2 or 4 and put flags
# or the carrier index below it, so 0x01000000, 0x04000000 and 0x10000000 are
# one empty slot at three shifts. Fields that carry one are named *_raw.
#
# v65 IS ONE VERSION WITH TWO STRIDES, and the record length is not visible
# here. The u32 at 24 tells them apart: at the 20 B stride it is the second
# subframe's code_word, whose top byte is never zero (55,170 of 55,170
# records); at the 28 B stride it is padding of the first subframe, always
# zero (54,097 of 54,097). So the first subframe's shared 20 B and that word
# are read first, and that word picks the type of what follows.
#
# RAW_FIELDS (per version): every byte of the record. The per-version test
# rebuilds the payload from the spec's fields.
#
# F3: header_word is GROUND on 0x16, 0x17, 0x65, 0x79, 0x7a, 0xa6 and 0xac,
# SILENT on 0xa3, 0xa4 and 0xa5, INCONCLUSIVE on 0x29. In the body, F3 names
# sf_bound_raw on 0xac: it is the sf_bound of an LL1 macrosleep print for the
# same subframe plus 19,582 ticks (92 of 92). No print names another body
# field, so those keep neutral names. The VPE scheduler's own prints carry only
# a subframe number, a carrier id and flags that were not joined to a field.
# 0x60: LABELED on 0xa3 and 0xa4. The SCell state event gives an index and a
# state; while SCell i is active, entry i of carrier_timers holds a time (4,907
# of 4,907), and bit 4 of carrier_config word0 is never set on an inactive one
# (0 of 40,660). So the array position is the serving-cell index. On 0xa6 and
# 0xac no SCell went active; no event names a field on 0x17, 0x29, 0x65, 0x79
# or 0x7a; no event stream in the 0x16 and 0xa5 captures checked.
#
# ENRICHMENT, out of the diff: sfn / subframe (masks of header_word), stmr_sf
# (the low 24 bits of block1_timer_b_raw), sf_bound, code (the top byte of
# code_word), live_carriers, enabled_carriers, variant and payload_size.
#
# Record length: diaggrok returns None unless the (size, version) pair is one
# it knows. A short record is a parse error here. A long one keeps its surplus
# in `trailing` (empty on every committed fixture), or on va in tail_words.
meta:
  id: diag_0xb12b
  title: DIAG log 0xB12B - LTE LL1 VPE scheduler record
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x16: v16_v17
        0x17: v16_v17
        0x29: v29
        0x65: v65
        0x79: v79_v7a
        0x7a: v79_v7a
        0xa3: va
        0xa4: va
        0xa5: va
        0xa6: va
        0xac: vac
        _: unknown_version
types:
  v16_v17:
    doc: Versions 0x16 and 0x17, 172 B.
    seq:
      - id: header_word     # [1:3] subframe bits 0-3, SFN bits 4-13
        type: u2
      - id: header_byte3    # [3] zero on every record measured
        type: u1
      - id: head_words      # [4:32] on 0x16 the first three are 19.2 MHz clock values
        type: u4
        repeat: expr
        repeat-expr: 7
      - id: word_32         # [32:36] never above 0x7800
        type: u4
      - id: word_36         # [36:40]
        type: u4
      - id: tail_words      # [40:172] live at 72, 104, 120, 124, 132 and 136 only
        type: u4
        repeat: expr
        repeat-expr: 33
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  v29:
    doc: Version 0x29, 84 B.
    seq:
      - id: header_word     # [1:3] a frame counter
        type: u2
      - id: header_byte3    # [3] zero on every record measured
        type: u1
      - id: subframes       # [4:84]
        type: subframe_v29
        repeat: expr
        repeat-expr: 10
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  subframe_v29:
    seq:
      - id: code_word       # +0 a small code in the top byte
        type: u4
      - id: word4           # +4 zero on every record measured
        type: u4
  v65:
    doc: Version 0x65, 204 or 284 B. See the header for the two strides.
    seq:
      - id: header_word     # [1:3] SFN bits 0-9
        type: u2
      - id: header_byte3    # [3] zero on every record measured
        type: u1
      - id: first           # [4:24] subframe 0, the 20 B both strides share
        type: subframe_20
      - id: word_24         # [24:28] subframe 1's code_word, or padding of subframe 0
        type: u4
      - id: rest
        type:
          switch-on: word_24
          cases:
            0: v65_rest_28
            _: v65_rest_20
  v65_rest_20:
    doc: The 204 B record after offset 28.
    seq:
      - id: word4           # [28:32] subframe 1, after its code_word
        type: u4
      - id: word8           # [32:36]
        type: s4
      - id: word12          # [36:40]
        type: s4
      - id: word16          # [40:44]
        type: u4
      - id: subframes       # [44:204] subframes 2..9
        type: subframe_20
        repeat: expr
        repeat-expr: 8
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  v65_rest_28:
    doc: The 284 B record after offset 28.
    seq:
      - id: word_28         # [28:32] last padding word of subframe 0
        type: u4
      - id: subframes       # [32:284] subframes 1..9
        type: subframe_28
        repeat: expr
        repeat-expr: 9
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  subframe_20:
    doc: One subframe at the 20 B stride.
    seq:
      - id: code_word       # +0 a small code in the top byte
        type: u4
      - id: word4           # +4
        type: u4
      - id: word8           # +8 negative on some 284 B records
        type: s4
      - id: word12          # +12 negative on some 284 B records; zero at 204 B
        type: s4
      - id: word16          # +16 zero on every record measured
        type: u4
  subframe_28:
    doc: One subframe at the 28 B stride.
    seq:
      - id: code_word       # +0 a small code in the top byte
        type: u4
      - id: word4           # +4
        type: u4
      - id: word8           # +8
        type: s4
      - id: word12          # +12
        type: s4
      - id: tail_words      # +16 zero on every record measured
        type: u4
        repeat: expr
        repeat-expr: 3
  v79_v7a:
    doc: Versions 0x79 and 0x7a, 96 B.
    seq:
      - id: header_word     # [1:3] SFN bits 0-9, subframe bits 10-13
        type: u2
      - id: header_byte3    # [3] zero on every record measured
        type: u1
      - id: mask_word       # [4:8] one bit set on most records, not the header subframe
        type: u4
      - id: code_word       # [8:12] a small code in the top byte
        type: u4
      - id: word_12         # [12:16]
        type: u4
      - id: word_16         # [16:20] negative on many records
        type: s4
      - id: word_20         # [20:24] zero on every record measured
        type: s4
      - id: slots           # [24:80]
        type: slot
        repeat: expr
        repeat-expr: 7
      - id: tail_words      # [80:96]
        type: u4
        repeat: expr
        repeat-expr: 4
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  slot:
    seq:
      - id: valid           # +0 0 or 1
        type: u4
      - id: value           # +4 non-zero exactly when valid is 1
        type: u4
  va:
    doc: Versions 0xa3 to 0xa6, fixed arrays whatever the carrier count.
    seq:
      - id: header_word     # [1:3] SFN and subframe, shift 1 / 11 (0xa3, 0xa4) or 2 / 12
        type: u2
      - id: header_byte3    # [3] zero on every record measured
        type: u1
      - id: carrier_config  # [4:116]
        type: words_16
        repeat: expr
        repeat-expr: 7
      - id: reserved_116    # [116:132] zero on every record measured
        type: u4
        repeat: expr
        repeat-expr: 4
      - id: carrier_timers  # [132:228]
        type: timers_12
        repeat: expr
        repeat-expr: 8
      - id: spans           # [228:284]
        type: span
        repeat: expr
        repeat-expr: 2
      - id: carrier_start_raw  # [284:316] slot in bits 0-24, flags above
        type: u4
        repeat: expr
        repeat-expr: 8
      - id: flags_word      # [316:320]
        type: u4
      - id: blocks          # [320:432]
        type: block
        repeat: expr
        repeat-expr: 2
      - id: carrier_status  # [432:544]
        type: words_16
        repeat: expr
        repeat-expr: 7
      - id: tail_words      # [544:] none, 1 or 35 words; zero on every record measured
        type: u4
        repeat: eos
  vac:
    doc: Version 0xac, 36 + 64 * N B.
    seq:
      - id: header_word         # [1:3] subframe bits 12-15, SFN bits 2-11
        type: u2
      - id: header_byte3        # [3] 0 or 1
        type: u1
      - id: block1_timer_a_raw  # [4:8] slot
        type: u4
      - id: block1_timer_b_raw  # [8:12] slot; F3-grounded as the STMR at the subframe
        type: u4
      - id: span_start_raw      # [12:16] slot << 2, two flag bits
        type: u4
      - id: span_end_raw        # [16:20] slot
        type: u4
      - id: span_flag_word      # [20:24]
        type: u4
      - id: flags_word          # [24:28]
        type: u4
      - id: block0_timer_a_raw  # [28:32] slot
        type: u4
      - id: count_word          # [32:36] N << 25 | a slot
        type: u4
      - id: carrier_config
        type: words_16
        repeat: expr
        repeat-expr: num_carriers
      - id: carrier_marks
        type: u4
        repeat: expr
        repeat-expr: num_carriers
      - id: carrier_timers
        type: timers_12
        repeat: expr
        repeat-expr: num_carriers
      - id: carrier_status
        type: words_16
        repeat: expr
        repeat-expr: num_carriers
      - id: carrier_start
        type: start_8
        repeat: expr
        repeat-expr: num_carriers
      - id: block0_carrier_ts_raw  # slot << 4 | carrier index
        type: u4
        repeat: expr
        repeat-expr: num_carriers
      - id: block1_carrier_ts_raw  # slot << 4 | carrier index
        type: u4
        repeat: expr
        repeat-expr: num_carriers
      - id: trailing            # empty on every committed fixture; surplus stays visible
        size-eos: true
    instances:
      num_carriers:
        value: '(count_word >> 25) & 0x7f'
      block0_timer_b_raw:
        value: 'count_word & 0x1ffffff'
  words_16:
    doc: One carrier's entry of carrier_config or carrier_status.
    seq:
      - id: word0           # +0 bits 0-3 index where in use; bit 4 of a config = enabled
        type: u4
      - id: word4           # +4
        type: u4
      - id: word8           # +8
        type: u4
      - id: word12          # +12
        type: u4
  timers_12:
    doc: One carrier's clock words.
    seq:
      - id: timer_a_raw     # +0 slot << 4 | carrier index, flag in bit 29
        type: u4
      - id: timer_b_raw     # +4 slot in bits 0-23, flags above
        type: u4
      - id: sf_bound_raw    # +8 slot: the subframe boundary (F3-grounded on 0xac)
        type: u4
  span:
    seq:
      - id: start_raw       # +0 slot << 2, two flag bits
        type: u4
      - id: end_raw         # +4 slot
        type: u4
      - id: flag_word       # +8
        type: u4
      - id: marks           # +12 0xff where unused
        type: u1
        repeat: expr
        repeat-expr: 16
  block:
    seq:
      - id: carrier_ts_raw  # +0 slot << 4 | carrier index
        type: u4
        repeat: expr
        repeat-expr: 8
      - id: timer_a_raw     # +32 slot
        type: u4
      - id: timer_b_raw     # +36 slot
        type: u4
      - id: marks           # +40 0xff where unused
        type: u1
        repeat: expr
        repeat-expr: 16
  start_8:
    seq:
      - id: carrier_idx     # +0 zero where the entry is not in use
        type: u4
      - id: start_raw       # +4 slot in bits 0-24, flags above
        type: u4
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x16: {f3: bound, verdict: ground, fixtures: 2}
  0x17: {f3: bound, verdict: ground, fixtures: 2}
  0x29: {f3: bound, verdict: inconclusive, fixtures: 2}
  0x65: {f3: bound, verdict: ground, fixtures: 3}
  0x79: {f3: bound, verdict: ground, fixtures: 2}
  0x7a: {f3: bound, verdict: ground, fixtures: 2}
  0xa3: {f3: bound, verdict: silent, fixtures: 3}
  0xa4: {f3: bound, verdict: silent, fixtures: 2}
  0xa5: {f3: bound, verdict: silent, fixtures: 2}
  0xa6: {f3: bound, verdict: ground, fixtures: 3}
  0xac: {f3: bound, verdict: ground, fixtures: 5}
