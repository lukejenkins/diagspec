# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x18AC - GNSS GTS time update (LOG_GNSS_GTS_TIME_UPDATE).
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# Identity: the code was long modelled as an "LTE ML1 inter-frequency
# measurement"; the per-record F3 join against the gts.c time-update print
# (parser v17) showed each record carries ONE time source's
# PREVIOUS and UPDATED GPS time. The legacy field names (meas_word,
# magic_a/magic_b, state_byte_19) are kept as diaggrok keeps them.
#
# Per-version profile, see docs/ksy-profile.md: byte[0] `version` selects
# one of TWO fixed-size layouts behind `switch-on: version`:
#   version 0x04 -> 119 B (SDX55+ / SDX62 / SDX65 / T99W640). 3 B outer header
#     (version, num_carriers, num_cells) + 2 x 58 B cells.
#   version 0x01 -> 70 B (SDX20 / MDM9x07 / MDM9150). 2 B outer header
#     (version, num_carriers = the GTS module source) + 2 x 34 B cells.
#   version 0x00 -> the SAME 70 B v01 layout (MDM9240 / Foxconn T77W676;
#     parser v19: byte-identical, gts.c:810 F3-joined on 5,409 records).
# Any other version lands in `unknown_version` with its bytes kept (diaggrok
# declines it). diaggrok also rejects a size that is not exactly 119 / 70; that
# is a validity gate, not layout - `trailing` keeps any surplus visible.
#
# Both cells share a GTS time-record prefix at intra +0..+11 (F3-grounded
# against gts.c on LM960 SDX20 348/348, RIS-9260 MDM9150 477/477, RM500Q SDX55
# 2036/2036 cells): valid flag, TSrc, u16 GPS week, u32 GPS ms-of-week, and
# the f32-LE sub-ms bias, read here as its LE u32 view `meas_word` (diaggrok's
# meas_raw; bias_ms is the f32 reinterpretation, an enrichment value). The
# profile reads each byte once, so the old `pos: 8` f4 re-read (meas_f32) is
# gone: the word is one u4 field and the per-version test reinterprets it.
#
# RAW_FIELDS (the three-way diff): version + the outer scalars (num_carriers;
# num_cells on v04 only). The 2-cell array is modelled as pure fixed-stride
# layout but stays OUT of the diff (the 0x1d20/0xb192 cells[] rule): diaggrok
# lists only the POPULATED cells (a v04 slot may be all-zero padding;
# a v01 cell[0] may be empty on the first update after boot), so the lists
# differ in length. tests/test_diag_0x18ac_allvers_cross_check.py matches
# cells by index and compares every named integer field on real fixtures of
# both versions.
#
# Raw-view audit (the "raw view complete" rule): diaggrok keeps every cell's
# 58 / 34 bytes verbatim in `raw` and names the grounded fields; the regions
# left as gaps here (v04 +12..+19, +21..+29 u64, +29..+58; v01 +29..+34) are
# unnamed in diaggrok too, by its own decision (no F3 label), not discarded.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x18ac.py::
# parse_0x18ac) over the committed real *_18ac_*.bin captures (5 v01, 3 v04).
meta:
  id: diag_0x18ac
  title: DIAG log 0x18AC - GNSS GTS time update
  license: Apache-2.0
  endian: le
seq:
  - id: version         # [0] 0x04 (119 B) or 0x01 / 0x00 (70 B) - dispatch key
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x04: v04
        0x01: v01
        0x00: v01
        _: unknown_version
types:
  v04:
    doc: 119 B record; 3 B outer header + 2 x 58 B cells (PREVIOUS, UPDATED).
    seq:
      - id: num_carriers  # [1] invariantly 1 on every v04 record (5 chipsets)
        type: u1
      - id: num_cells     # [2] observed {1, 2, 3, 0x16}; not the cell count (always 2)
        type: u1
      - id: cells
        type: cell_v4
        repeat: expr
        repeat-expr: 2
      - id: trailing      # empty on every committed fixture (diaggrok rejects != 119 B)
        size-eos: true
  v01:
    doc: 70 B record; 2 B outer header + 2 x 34 B cells (PREVIOUS, UPDATED).
    seq:
      - id: num_carriers  # [1] the GTS module source (F3 MSrc); observed 1..3
        type: u1
      - id: cells
        type: cell_v1
        repeat: expr
        repeat-expr: 2
      - id: trailing      # empty on every committed fixture (diaggrok rejects != 70 B)
        size-eos: true
  cell_v4:
    doc: |
      58 B GTS time cell (1+1+2+4+4+7+1+1+8+29). A populated slot carries
      magic_b == 0x01; an all-zero slot is padding. A "no GPS time
      yet" slot (T99W640 boot) is all-zero over +0..+19 with magic_b 0x01 and
      a non-zero u64 at +21 (parser v18).
    seq:
      - id: valid_flag      # [+0] 0x01 (0x00 on some populated cells)
        type: u1
      - id: tsrc            # [+1] GTS time-source id (F3 TSrc)
        type: u1
      - id: gps_week        # [+2:+4] u16 GPS week; its high byte is the legacy magic_a
        type: u2
      - id: gps_ms          # [+4:+8] u32 GPS ms-of-week (F3 OMs / UpMs)
        type: u4
      - id: meas_word       # [+8:+12] f32-LE sub-ms bias (F3 OBias / UpBias), LE u32 view
        type: u4
      - id: gap1            # [+12:+19] unnamed (raw in diaggrok)
        size: 7
      - id: state_byte_19   # [+19] cross-vendor enum {0x3e, 0x3f, 0x40}
        type: u1
      - id: magic_b         # [+20] 0x01 on every populated cell; 0x00 on padding
        type: u1
      - id: u64_21          # [+21:+29] non-zero on every accepted cell (latch count; not a QTimer reading)
        type: u8
      - id: tail            # [+29:+58] unnamed (raw in diaggrok)
        size: 29
    instances:
      magic_a:              # legacy name for the GPS-week high byte
        value: gps_week >> 8
      meas_high_byte:       # intra +11, the f32 sign+exponent byte (bimodal 0x3e / 0xbe)
        value: meas_word >> 24
  cell_v1:
    doc: |
      34 B GTS time cell (1+1+2+4+4+4+1+8+4+5). A populated cell carries
      entry_marker == 0x01 and magic_b == 0x01; cell[0] may be entirely zero
      on the first update of a time source after boot.
    seq:
      - id: entry_marker    # [+0] 0x01 on every populated cell
        type: u1
      - id: tsrc            # [+1] GTS time-source id (F3 TSrc)
        type: u1
      - id: gps_week        # [+2:+4] u16 GPS week; its high byte is the legacy magic_a
        type: u2
      - id: gps_ms          # [+4:+8] u32 GPS ms-of-week (F3 OMs / UpMs)
        type: u4
      - id: meas_word       # [+8:+12] f32-LE sub-ms bias (F3 OBias / UpBias), LE u32 view
        type: u4
      - id: tunc_word       # [+12:+16] f32-LE time uncertainty, ms (F3 Tunc), LE u32 view
        type: u4
      - id: magic_b         # [+16] 0x01 on every populated cell
        type: u1
      - id: qtimer_19m2     # [+17:+25] u64 QTimer count latched with the time, 19.2 MHz
        type: u8
      - id: aux_word        # [+25:+29] f32-LE CANDIDATE, populated for TSrc 1 only; LE u32 view
        type: u4
      - id: tail            # [+29:+34] unnamed (raw in diaggrok)
        size: 5
    instances:
      magic_a:
        value: gps_week >> 8
      meas_high_byte:
        value: meas_word >> 24
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: ground, fixtures: 3}
  0x01: {f3: bound, verdict: ground, fixtures: 7}
  0x04: {f3: bound, verdict: ground, fixtures: 3}
