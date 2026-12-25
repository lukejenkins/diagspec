# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB30A - per-subframe LTE LL1 timing record. Layout
# only. Source of truth; do NOT hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: one type per wire version
# behind `switch-on: version`, no pos: instances. Each version has exactly one
# record size, and diaggrok declines any other pairing:
#
#   * 0x8e -> v8e (28 B; SDX20 / SDX55 / SDX62 / SDX65 builds, most of the corpus)
#   * 0x8f -> v8f (28 B; Orbic R562L5 and TCL MW513U, both SDX62)
#   * 0x90 -> v90 (56 B; SDX72: Foxconn T99W640, Inseego FX4200)
#   * anything else -> unknown_version (bytes kept; diaggrok declines).
#
# v8f and v90 share the 27 B sf_head (bytes 1..27):
#   [1]      record_counter u1, steps by 1 per record (about one per ms)
#   [2:4]    hdr_raw, not named
#   [4:8]    config_word u4 (its high u16 is 0x2EE0 on most records)
#   [8:10]   sf_word u2: SFN*10 + subframe when 1..10239; 0 = not filled
#   [10:16]  mid_raw, not named
#   [16:20]  timer_xo24 (timer_lo u2 + timer_hi u1), the low 24 bits of the
#            19.2 MHz XO timer, then timer_flags u1
#   [20:28]  aux_raw, not named; [25:28] is zero on every v8f record
# v90 adds:
#   [28:32]  tail_raw, not named. Where it is live it pairs with [25:28]:
#            [29] is [25] shifted left one bit, the u16 at [30] is the u16 at
#            [26] shifted right one bit, and [28] is zero.
#   [32:56]  reserved_32, zero on every corpus record
#
# v8e has no subframe word:
#   [1] record_counter, [2:4] hdr_raw, [4:8] config_word, [8:12] mid_raw,
#   [12:16] timer_xo24 + timer_flags, [16:28] aux_raw.
#
# F3 grounds sf_word and timer_xo24 on all three versions (subframe-IRQ and
# XO-timestamp prints, joined record by record). F3 carries no label for the
# raw regions, so they stay raw.
#
# EVERY BYTE IS A NAMED SEQ FIELD.
#
# RAW_FIELDS: version, then record_counter, hdr_raw, config_word, mid_raw,
# timer_xo24, timer_flags, aux_raw on every version; sf_word on v8f / v90;
# tail_raw on v90.
#
# ENRICHMENT PUNT: diaggrok's sfn / subframe (sf_word split, None outside
# 1..10239), data_density, payload_size and body_raw are derived or
# passthrough views, out of the diff. reserved_32 is pinned zero by the
# per-version test.
#
# Record length: diaggrok returns None unless the record is exactly its
# version's size. A short record is a parse error here; a long one keeps its
# surplus in `trailing` (empty on every committed fixture).
meta:
  id: diag_0xb30a
  title: DIAG log 0xB30A - LTE LL1 per-subframe timing record
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x8e: v8e
        0x8f: v8f
        0x90: v90
        _: unknown_version
types:
  v8e:
    doc: 28 B record, no subframe word; the XO timer sits at [12].
    seq:
      - id: record_counter   # [1]
        type: u1
      - id: hdr_raw          # [2:4] not named
        size: 2
      - id: config_word      # [4:8]
        type: u4
      - id: mid_raw          # [8:12] not named
        size: 4
      - id: timer_lo         # [12:14] low u16 of the u24 XO timer
        type: u2
      - id: timer_hi         # [14] high byte of the u24 XO timer
        type: u1
      - id: timer_flags      # [15]
        type: u1
      - id: aux_raw          # [16:28] not named
        size: 12
      - id: trailing         # empty on every committed fixture; surplus stays visible
        size-eos: true
    instances:
      timer_xo24:
        value: 'timer_lo | (timer_hi << 16)'
  sf_head:
    doc: Bytes 1..27 shared by v8f and v90.
    seq:
      - id: record_counter   # [1]
        type: u1
      - id: hdr_raw          # [2:4] not named
        size: 2
      - id: config_word      # [4:8]
        type: u4
      - id: sf_word          # [8:10] SFN*10 + subframe; 0 = not filled
        type: u2
      - id: mid_raw          # [10:16] not named
        size: 6
      - id: timer_lo         # [16:18] low u16 of the u24 XO timer
        type: u2
      - id: timer_hi         # [18] high byte of the u24 XO timer
        type: u1
      - id: timer_flags      # [19]
        type: u1
      - id: aux_raw          # [20:28] not named
        size: 8
    instances:
      timer_xo24:
        value: 'timer_lo | (timer_hi << 16)'
  v8f:
    doc: 28 B record, the sf_head alone.
    seq:
      - id: head
        type: sf_head
      - id: trailing         # empty on every committed fixture; surplus stays visible
        size-eos: true
  v90:
    doc: 56 B record, the sf_head plus a 4 B tail and 24 zero bytes.
    seq:
      - id: head
        type: sf_head
      - id: tail_raw         # [28:32] not named; pairs with [25:28] where live
        size: 4
      - id: reserved_32      # [32:56] zero on every corpus record
        size: 24
      - id: trailing         # empty on every committed fixture; surplus stays visible
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x8e: {f3: bound, verdict: ground, fixtures: 2}
  0x8f: {f3: bound, verdict: ground, fixtures: 5}
  0x90: {f3: bound, verdict: ground, fixtures: 3}
