# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xb114 - LTE LL1 serving-cell frame timing. Layout only.
# Source of truth; do not hand-edit generated/.
#
# First per-version pilot of the profile, docs/ksy-profile.md: one
# type per wire version behind `switch-on: version`, no pos: instances, no _io.
# The deku emitter reproduces this shape as a version-keyed enum.
#
# Facts are from the diaggrok parser, diag_0xb114.py: every version is
# <header> + num_records x <record>, num_records = u32@0 bits 8..12. All six
# versions are modelled:
#   v0x01  MDM9x07 / 9x15   12 B header + 3 B records  (0..20; 0 = header-only)
#   v0x2B  MDM9x30 (MC7455, EM7455)   12 B header + 28 B records
#   v0x65  MDM9250 (EP06-A)           12 B header + 44 B records
#   v0x7A  SDX20 / MDM9250 (LM960, EM7565)      16 B header +  8 B records
#   v0x8D  SDX24 (EM120R, SC200E)     16 B header + 48 B records
#   v0xA1  SDX55 and later            16 B header + 48 B records (2..20)
# Any other version lands in `unknown_version` with its bytes kept.
#
# v0x2B/65/7A/8D share v0x01's 12 B header (v0x7A/8D add ts_counter @12) and
# its packed u24 adjustment word at record @0; byte 3 of the record is
# rec_flags (diaggrok reads it; 0 on every v0x2B/65/7A fixture, 3 on every
# v0x8D one - confirmed by a "raw view complete" audit).
# The per-version words after it are named by observed behaviour only, exactly
# as diaggrok names them (timer0/1, pair_a*/b*, ts_ticks, s32_tail, zero*).
#
# diaggrok also rejects a size that is not header + stride * num_records exactly.
# That is a validity gate, not layout: this spec reads num_records records and
# ignores nothing a valid record carries.
meta:
  id: diag_0xb114
  title: DIAG log 0xB114 - LTE LL1 serving-cell frame timing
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
        0x2b: v2b
        0x65: v65
        0x7a: v7a
        0x8d: v8d
        0xa1: va1
        _: unknown_version
types:
  v01:
    doc: 12 B header (incl. the version byte) + num_records x 3 B records.
    seq:
      - id: hdr_b1          # u32@0 bits 8..15: num_records (0..4), sub_fn bits 0..2 (5..7)
        type: u1
      - id: hdr_w2          # u32@0 bits 16..31: sub_fn bit 3 (0), sys_fn (1..10), hdr_hi5 (11..15)
        type: u2
      - id: timing0_word    # u32@4: frame_timing0 (bits 0..18) + hi13; also config_word
        type: u4
      - id: timing1_word    # u32@8: frame_timing1 (bits 0..18) + hi13
        type: u4
      - id: records
        type: record_v01
        repeat: expr
        repeat-expr: num_records
    instances:
      num_records:
        value: hdr_b1 & 0x1f
      sub_fn:
        value: (hdr_b1 >> 5) | ((hdr_w2 & 1) << 3)
      sys_fn:
        value: (hdr_w2 >> 1) & 0x3ff
      hdr_hi5:
        value: hdr_w2 >> 11
      config_word:
        value: timing0_word
      frame_timing0:
        value: timing0_word & 0x7ffff
      frame_timing0_hi13:
        value: timing0_word >> 19
      frame_timing1:
        value: timing1_word & 0x7ffff
      frame_timing1_hi13:
        value: timing1_word >> 19
  record_v01:
    doc: |
      One subframe. A little-endian u24 of three signed channels:
      adj0 = s11 bits 0..10, adj1 = s5 bits 11..15, adj2 = s8 bits 16..23.
      Kaitai bN reads MSB-first, so the LE bit-fields are a raw u2 plus a
      sign-extending value instance each (profile: bits rule).
    seq:
      - id: adj_lo
        type: u2
      - id: adj2
        type: s1
    instances:
      adj0:
        value: '(adj_lo & 0x7ff) >= 0x400 ? (adj_lo & 0x7ff) - 0x800 : adj_lo & 0x7ff'
      adj1:
        value: '(adj_lo >> 11) >= 0x10 ? (adj_lo >> 11) - 0x20 : adj_lo >> 11'
  v2b:
    doc: 12 B header + num_records x 28 B records (MDM9x30 MC7455 / EM7455).
    seq:
      - id: hdr_b1          # u32@0 bits 8..15: num_records (0..4), sub_fn bits 0..2 (5..7)
        type: u1
      - id: hdr_w2          # u32@0 bits 16..31: sub_fn bit 3 (0), sys_fn (1..10), hdr_hi5 (11..15)
        type: u2
      - id: timing0_word    # u32@4: frame_timing0 (bits 0..18) + hi13; also config_word
        type: u4
      - id: timing1_word    # u32@8: frame_timing1 (bits 0..18) + hi13
        type: u4
      - id: records
        type: record_v2b
        repeat: expr
        repeat-expr: num_records
    instances:
      num_records:
        value: hdr_b1 & 0x1f
      sub_fn:
        value: (hdr_b1 >> 5) | ((hdr_w2 & 1) << 3)
      sys_fn:
        value: (hdr_w2 >> 1) & 0x3ff
      hdr_hi5:
        value: hdr_w2 >> 11
      config_word:
        value: timing0_word
      frame_timing0:
        value: timing0_word & 0x7ffff
      frame_timing0_hi13:
        value: timing0_word >> 19
      frame_timing1:
        value: timing1_word & 0x7ffff
      frame_timing1_hi13:
        value: timing1_word >> 19
  record_v2b:
    doc: One subframe, 28 B. Field names follow diaggrok (observed behaviour only).
    seq:
      - id: adj_lo          # u24 LE @0 bits 0..15: adj0 (s11), adj1 (s5)
        type: u2
      - id: adj2            # @2 s8
        type: s1
      - id: rec_flags       # @3
        type: u1
      - id: timer0          # @4
        type: u4
      - id: timer1          # @8
        type: u4
      - id: pair_a0         # @12
        type: u2
      - id: pair_a1         # @14
        type: u2
      - id: pair_b0         # @16
        type: u2
      - id: pair_b1         # @18
        type: u2
      - id: ts_ticks        # @20
        type: u4
      - id: s32_tail        # @24
        type: s4
    instances:
      adj0:
        value: '(adj_lo & 0x7ff) >= 0x400 ? (adj_lo & 0x7ff) - 0x800 : adj_lo & 0x7ff'
      adj1:
        value: '(adj_lo >> 11) >= 0x10 ? (adj_lo >> 11) - 0x20 : adj_lo >> 11'
  v65:
    doc: 12 B header + num_records x 44 B records (MDM9250 EP06-A).
    seq:
      - id: hdr_b1          # u32@0 bits 8..15: num_records (0..4), sub_fn bits 0..2 (5..7)
        type: u1
      - id: hdr_w2          # u32@0 bits 16..31: sub_fn bit 3 (0), sys_fn (1..10), hdr_hi5 (11..15)
        type: u2
      - id: timing0_word    # u32@4: frame_timing0 (bits 0..18) + hi13; also config_word
        type: u4
      - id: timing1_word    # u32@8: frame_timing1 (bits 0..18) + hi13
        type: u4
      - id: records
        type: record_v65
        repeat: expr
        repeat-expr: num_records
    instances:
      num_records:
        value: hdr_b1 & 0x1f
      sub_fn:
        value: (hdr_b1 >> 5) | ((hdr_w2 & 1) << 3)
      sys_fn:
        value: (hdr_w2 >> 1) & 0x3ff
      hdr_hi5:
        value: hdr_w2 >> 11
      config_word:
        value: timing0_word
      frame_timing0:
        value: timing0_word & 0x7ffff
      frame_timing0_hi13:
        value: timing0_word >> 19
      frame_timing1:
        value: timing1_word & 0x7ffff
      frame_timing1_hi13:
        value: timing1_word >> 19
  record_v65:
    doc: One subframe, 44 B. Field names follow diaggrok (observed behaviour only).
    seq:
      - id: adj_lo          # u24 LE @0 bits 0..15: adj0 (s11), adj1 (s5)
        type: u2
      - id: adj2            # @2 s8
        type: s1
      - id: rec_flags       # @3
        type: u1
      - id: timer0          # @4
        type: u4
      - id: timer1          # @8
        type: u4
      - id: zero12          # @12
        type: u4
      - id: zero16          # @16
        type: u4
      - id: pair_a0         # @20
        type: u2
      - id: pair_a1         # @22
        type: u2
      - id: zero24          # @24
        type: u4
      - id: pair_b0         # @28
        type: u2
      - id: pair_b1         # @30
        type: u2
      - id: zero32          # @32
        type: u4
      - id: ts_ticks        # @36
        type: u4
      - id: s32_tail        # @40
        type: s4
    instances:
      adj0:
        value: '(adj_lo & 0x7ff) >= 0x400 ? (adj_lo & 0x7ff) - 0x800 : adj_lo & 0x7ff'
      adj1:
        value: '(adj_lo >> 11) >= 0x10 ? (adj_lo >> 11) - 0x20 : adj_lo >> 11'
  v7a:
    doc: 16 B header (ts_counter @12) + num_records x 8 B records (SDX20 LM960 / EM7565).
    seq:
      - id: hdr_b1          # u32@0 bits 8..15: num_records (0..4), sub_fn bits 0..2 (5..7)
        type: u1
      - id: hdr_w2          # u32@0 bits 16..31: sub_fn bit 3 (0), sys_fn (1..10), hdr_hi5 (11..15)
        type: u2
      - id: timing0_word    # u32@4: frame_timing0 (bits 0..18) + hi13; also config_word
        type: u4
      - id: timing1_word    # u32@8: frame_timing1 (bits 0..18) + hi13
        type: u4
      - id: ts_counter      # u32@12 (16 B header versions only)
        type: u4
      - id: records
        type: record_v7a
        repeat: expr
        repeat-expr: num_records
    instances:
      num_records:
        value: hdr_b1 & 0x1f
      sub_fn:
        value: (hdr_b1 >> 5) | ((hdr_w2 & 1) << 3)
      sys_fn:
        value: (hdr_w2 >> 1) & 0x3ff
      hdr_hi5:
        value: hdr_w2 >> 11
      config_word:
        value: timing0_word
      frame_timing0:
        value: timing0_word & 0x7ffff
      frame_timing0_hi13:
        value: timing0_word >> 19
      frame_timing1:
        value: timing1_word & 0x7ffff
      frame_timing1_hi13:
        value: timing1_word >> 19
  record_v7a:
    doc: One subframe, 8 B. Field names follow diaggrok (observed behaviour only).
    seq:
      - id: adj_lo          # u24 LE @0 bits 0..15: adj0 (s11), adj1 (s5)
        type: u2
      - id: adj2            # @2 s8
        type: s1
      - id: rec_flags       # @3
        type: u1
      - id: pair_b0         # @4
        type: u2
      - id: zero6           # @6
        type: u2
    instances:
      adj0:
        value: '(adj_lo & 0x7ff) >= 0x400 ? (adj_lo & 0x7ff) - 0x800 : adj_lo & 0x7ff'
      adj1:
        value: '(adj_lo >> 11) >= 0x10 ? (adj_lo >> 11) - 0x20 : adj_lo >> 11'
  v8d:
    doc: 16 B header (ts_counter @12) + num_records x 48 B records (SDX24 EM120R / SC200E).
    seq:
      - id: hdr_b1          # u32@0 bits 8..15: num_records (0..4), sub_fn bits 0..2 (5..7)
        type: u1
      - id: hdr_w2          # u32@0 bits 16..31: sub_fn bit 3 (0), sys_fn (1..10), hdr_hi5 (11..15)
        type: u2
      - id: timing0_word    # u32@4: frame_timing0 (bits 0..18) + hi13; also config_word
        type: u4
      - id: timing1_word    # u32@8: frame_timing1 (bits 0..18) + hi13
        type: u4
      - id: ts_counter      # u32@12 (16 B header versions only)
        type: u4
      - id: records
        type: record_v8d
        repeat: expr
        repeat-expr: num_records
    instances:
      num_records:
        value: hdr_b1 & 0x1f
      sub_fn:
        value: (hdr_b1 >> 5) | ((hdr_w2 & 1) << 3)
      sys_fn:
        value: (hdr_w2 >> 1) & 0x3ff
      hdr_hi5:
        value: hdr_w2 >> 11
      config_word:
        value: timing0_word
      frame_timing0:
        value: timing0_word & 0x7ffff
      frame_timing0_hi13:
        value: timing0_word >> 19
      frame_timing1:
        value: timing1_word & 0x7ffff
      frame_timing1_hi13:
        value: timing1_word >> 19
  record_v8d:
    doc: One subframe, 48 B. Field names follow diaggrok (observed behaviour only).
    seq:
      - id: adj_lo          # u24 LE @0 bits 0..15: adj0 (s11), adj1 (s5)
        type: u2
      - id: adj2            # @2 s8
        type: s1
      - id: rec_flags       # @3
        type: u1
      - id: xo_ticks        # @4
        type: u4
      - id: w8              # @8
        type: u4
      - id: zero12          # @12
        type: u4
      - id: s32_16          # @16
        type: s4
      - id: s32_20          # @20
        type: s4
      - id: w24             # @24
        type: u4
      - id: w28             # @28
        type: u4
      - id: w32             # @32
        type: u4
      - id: zero36          # @36
        type: u4
      - id: zero40          # @40
        type: u4
      - id: zero44          # @44
        type: u4
    instances:
      adj0:
        value: '(adj_lo & 0x7ff) >= 0x400 ? (adj_lo & 0x7ff) - 0x800 : adj_lo & 0x7ff'
      adj1:
        value: '(adj_lo >> 11) >= 0x10 ? (adj_lo >> 11) - 0x20 : adj_lo >> 11'
  va1:
    doc: |
      16 B header (incl. the version byte) + num_records x 48 B records. v0xA1
      carries (sys_fn, sub_fn) per record; diaggrok's log-level sys_fn / sub_fn
      are the first record's, which is enrichment, not layout.
    seq:
      - id: hdr_b1          # u32@0 bits 8..15: num_records (0..4), hdr_b1_hi3 (5..7)
        type: u1
      - id: hdr_s16         # u32@0 bits 16..31, signed; semantics unpinned
        type: s2
      - id: config_word     # u32@4 = frame_timing0 (lo u16) | frame_timing1 (hi u16)
        type: u4
      - id: ts_counter
        type: u4
      - id: ts_counter_b
        type: u4
      - id: records
        type: record_va1
        repeat: expr
        repeat-expr: num_records
    instances:
      num_records:
        value: hdr_b1 & 0x1f
      hdr_b1_hi3:
        value: hdr_b1 >> 5
      frame_timing0:
        value: config_word & 0xffff
      frame_timing1:
        value: config_word >> 16
  record_va1:
    doc: |
      One subframe, 48 B. Bits 14..15 of fn_word are 0 on all 80,453 R500L5
      records and every corpus record diaggrok walked, so they are not
      exposed. The w* / s32_* / zero* words are named by observed behaviour only.
    seq:
      - id: fn_word         # sys_fn bits 0..9, sub_fn bits 10..13
        type: u2
      - id: adj0
        type: s2
      - id: adj1
        type: s2
      - id: adj2
        type: s2
      - id: rec_flags
        type: u4
      - id: xo_ticks        # +19,200 per subframe: the 19.2 MHz XO clock
        type: u4
      - id: w8
        type: u4
      - id: s32_16
        type: s4
      - id: s32_20
        type: s4
      - id: w24
        type: u4
      - id: w28
        type: u4
      - id: w32
        type: u4
      - id: zero40
        type: u4
      - id: zero44
        type: u4
    instances:
      sys_fn:
        value: fn_word & 0x3ff
      sub_fn:
        value: (fn_word >> 10) & 0xf
  unknown_version:
    doc: A version this spec does not model; its bytes are kept.
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 6}
  0x2b: {f3: bound, verdict: ground, fixtures: 5}
  0x65: {f3: bound, verdict: absent, fixtures: 4}
  0x7a: {f3: bound, verdict: ground, fixtures: 4}
  0x8d: {f3: bound, verdict: ground, fixtures: 6}
  0xa1: {f3: bound, verdict: ground, fixtures: 7}
