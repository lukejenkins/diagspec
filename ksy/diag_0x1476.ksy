# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1476 - GNSS Position Report (LOG_GNSS_POSITION_REPORT_C).
# Layout only. Source of truth; do not hand-edit generated/.
#
# PER-VERSION: `version` switches to one type per wire
# layout. diaggrok's parse_0x1476 has five offset regimes, and every one of them
# carries the SAME 68-byte fix block (`fix_block` below: tow, the GLONASS time
# triplet, a u32 counter, lat, lon, then alt / heading / velocity / sigmas) right
# after a u16 `gps_week`. Only the base B (the gps_week offset) differs:
#
#   type          versions                 B   bytes before gps_week
#   ---------------------------------------------------------------------------
#   v02 pos_fmt   v2, word_19 == 0         23  _POS_FMT header + fake_align
#   v02 mdm9600   v2, word_19 != 0         19  _POS_FMT minus fake_align
#   v07_v08_v0a   v7, v8, v10              23  _POS_FMT header + fake_align
#   compact(n)    v4/v6 (13), v11 (17),    19 / 23 / 24   f_count + pos_source
#                 v12 (18)                                 + an n-byte gap
#   v0d           v13                      32  f_count + pos_source + 26 B gap
#   v15           v21                      32  as v0d; the v24-size float block
#   v18_v1a       v24, v26, v30            32  as v0d; SV counts elsewhere
#
# The flat spec resolved B in `fix_*` instances (`pos: fix_base + 17`), which the
# profile refuses; a type per regime reads the same bytes sequentially, so the
# carved gps_fix leg (enrichment/cpp/diag_0x1476_gpsfix.cpp) now takes
# (gps_week, fix_block) from whichever type the switch built.
#
# ⛔ THE v2 FORK IS DECIDED BY A BYTE, NOT BY THE LENGTH. diaggrok dispatches v2
# on (version, len): 797 B is the MDM9600 / SWI9200X gpsOne layout, which has
# no `fake_align`, so its gps_week sits at 19; anything else takes _POS_FMT. The
# profile has no `_io.size`, so v02 reads the u16 at 19 and switches on it:
# zero is _POS_FMT's `fake_align` pad, non-zero is MDM9600's gps_week. That is
# diaggrok's own constraint (its MDM9600 path raises on week 0, except on the
# empty pos_source 0 report below), and the
# _POS_FMT pad is zero on every v7 / v8 / v10 corpus record (the same struct).
# The two residues are confined and tested (tests/test_diag_0x1476_per_version.py):
# a 797 B v2 with week 0 parses as pos_fmt here and is refused by diaggrok and
# by the C++ leg, and a non-797 B v2 with a non-zero pad (no corpus record has
# one; no 291 B v2 is attested at all) parses as mdm9600 here.
# Real 797 B records with week 0 exist (3, MC7700 and EM7355): empty reports,
# pos_source 0 and zero throughout [19:56], so pos_fmt and mdm9600 read the same
# zero week, clock and position. diaggrok returns them; the C++ leg refuses.
# gps_week 0xFFFF in mdm9600 = no GPS time yet: gps_tow_ms is then not a time of
# week (it can exceed 604800000), and the position is not a fix.
#
# Fixtures are REAL records only: every type is diffed over committed
# captured payloads (diaggrok's gnss_1476_*.bin test data), the operator's
# position PII-scrubbed by a fixture-position scrubber. The
# v2 pos_fmt type has no real record anywhere in the corpus, so it is modelled
# and NOT diffed; see the registry's 0x1476 block.
#
# Raw, not diffed field by field (enrichment or data-dependent): the v13+ DOP
# triple (diaggrok scans for pdop^2 == hdop^2 + vdop^2, `_find_dop_offset`), the
# MDM9600 DOP zeroing and its zero-terminated SV array, and the v10 trailer
# (per-SV residuals, intermediate block, secondary SV block). Each of those
# regions is a named byte field, so every byte is on a field.
meta:
  id: diag_0x1476
  title: DIAG log 0x1476 - GNSS position report
  license: Apache-2.0
  endian: le
seq:
  - id: version
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x00: v00
        0x02: v02
        0x04: compact(13)
        0x06: compact(13)
        0x07: v07_v08_v0a
        0x08: v07_v08_v0a
        0x0a: v07_v08_v0a
        0x0b: compact(17)
        0x0c: compact(18)
        0x0d: v0d
        0x15: v15
        0x18: v18_v1a
        0x1a: v18_v1a
        0x1e: v18_v1a
        _: unknown_version
types:
  # The shared fix block: everything from the time-of-week to vel_sigma_u, 68 B.
  # Starts 2 bytes after the version's gps_week offset B.
  fix_block:
    seq:
      - id: gps_tow_ms        # [B+2]  GPS time-of-week, ms
        type: u4
      - id: glo_four_year     # [B+6]  GLONASS 4-year cycle
        type: u1
      - id: glo_days          # [B+7]  GLONASS day within the cycle
        type: u2
      - id: glo_tow_ms        # [B+9]  GLONASS time of day, ms
        type: u4
      - id: pos_count         # [B+13] u32 counter (the _POS_FMT name)
        type: u4
      - id: lat_rad           # [B+17] latitude, radians
        type: f8
      - id: lon_rad           # [B+25] longitude, radians
        type: f8
      - id: alt_m             # [B+33] altitude, m (WGS84 HAE)
        type: f4
      - id: heading_rad
        type: f4
      - id: heading_unc_rad
        type: f4
      - id: vel_e
        type: f4
      - id: vel_n
        type: f4
      - id: vel_u
        type: f4
      - id: vel_sigma_e
        type: f4
      - id: vel_sigma_n
        type: f4
      - id: vel_sigma_u       # [B+65..B+69)
        type: f4

  # _POS_FMT [248:291]: 37 bytes, then the six SV counts. _POS_FMT names the 37
  # bytes ellipse_confidence (u1), ellipse_angle / semi_major / semi_minor /
  # pos_sigma_vertical (f4), horiz / vert_reliability (u1), reserved2 (u2),
  # gnss_heading_rad / _unc_rad (f4), sensor_data_mask / sensor_aid_mask (u4).
  # Those names do not hold on real records: the v8 and v10 fixtures carry the
  # 1617161.75 / 6000.0 / -999.0 sentinels in different slots. So the block is
  # one raw field, as diaggrok exposes it (`ellipse_sensor_raw`, v26).
  pos_tail:
    seq:
      - id: ellipse_sensor_block  # [248:285]
        size: 37
      - id: num_gps_svs       # [285]
        type: u1
      - id: total_gps_svs
        type: u1
      - id: num_glo_svs
        type: u1
      - id: total_glo_svs
        type: u1
      - id: num_bds_svs
        type: u1
      - id: total_bds_svs     # [290]
        type: u1

  # v0 (Pantech UML290 / MDM9600, 777 B; diaggrok v30): the MDM9600
  # header with gps_week in place at 19, then the trailer raw. Every v0 record
  # in the corpus is a no-fix seed report (gps_week 0xFFFF; lat/lon the CCAT
  # seed or 0 / 0, per the firmware's mc_celldb F3), so the trailer holds only
  # defaults and its layout is not v2's: it is one raw field (v0_trailer_raw).
  v00:
    seq:
      - id: f_count           # [1:5]
        type: u4
      - id: pos_source        # [5]  4 on every v0 record
        type: u1
      - id: reserved1         # [6:10]
        type: u4
      - id: pos_vel_flag      # [10:12]
        type: u2
      - id: pos_vel_flag2     # [12:16]
        type: u4
      - id: failure_code      # [16]
        type: u1
      - id: fix_events        # [17:19]
        type: u2
      - id: gps_week          # [19:21] 0xFFFF = no time solution
        type: u2
      - id: gps_tow_ms        # [21:25]
        type: u4
      - id: glo_four_year     # [25]
        type: u1
      - id: glo_days          # [26:28]
        type: u2
      - id: glo_tow_ms        # [28:32]
        type: u4
      - id: pos_count         # [32:36] reports since boot
        type: u4
      - id: lat_rad           # [36:44]
        type: f8
      - id: lon_rad           # [44:52]
        type: f8
      - id: alt_m             # [52:56]
        type: f4
      - id: trailer           # [56:777] raw (diaggrok v0_trailer_raw)
        size-eos: true

  # v2. [1:19] is the _POS_FMT header, then the u16 at 19 picks the layout.
  v02:
    seq:
      - id: f_count           # [1:5]
        type: u4
      - id: pos_source        # [5]  0 none, 1 WLS, 2 Kalman, 4 DB, 8 combined
        type: u1
      - id: reserved1         # [6:10]
        type: u4
      - id: pos_vel_flag      # [10:12]
        type: u2
      - id: pos_vel_flag2     # [12:16]
        type: u4
      - id: failure_code      # [16]
        type: u1
      - id: fix_events        # [17:19]
        type: u2
      - id: word_19           # [19:21] _POS_FMT fake_align (low half) / MDM9600 gps_week
        type: u2
      - id: form
        type:
          switch-on: word_19
          cases:
            0: pos_fmt
            _: mdm9600(word_19)

  # v2 _POS_FMT from byte 21 (the 291 B struct; any longer record keeps the rest).
  pos_fmt:
    seq:
      - id: fake_align_hi     # [21:23] high half of the u32 fake_align pad
        type: u2
      - id: gps_week          # [23:25]
        type: u2
      - id: fix
        type: fix_block       # [25:92]
      - id: clock_block       # [92:236] float lanes 9..44 (clock / ggtb / align)
        size: 144
      - id: pdop              # [236]
        type: f4
      - id: hdop
        type: f4
      - id: vdop
        type: f4
      - id: tail
        type: pos_tail        # [248:291]
      - id: trailing
        size-eos: true

  # v2 MDM9600 / SWI9200X from byte 21: the gps_week arrived as word_19.
  mdm9600:
    params:
      - id: gps_week
        type: u2
    seq:
      - id: fix
        type: fix_block       # [21:88]
      - id: uncertainty_block # [88:144] undecoded (diaggrok: the uncertainty gap)
        size: 56
      - id: pdop              # [144] diaggrok keeps the triple only when
        type: f4              #   pdop^2 == hdop^2 + vdop^2 holds (enrichment)
      - id: hdop
        type: f4
      - id: vdop              # [152:156]
        type: f4
      - id: pre_sv_block      # [156:198] undecoded; byte 196 is NOT a count
        size: 42
      - id: sv_slots          # [198:] 20 B per-SV slots, u16 PRN first, zero-
        size-eos: true        #   terminated (diaggrok walks them: enrichment)

  # v7 (MC7455 / EM7455), v8 (EP06A), v10 (SDX20 V2): the _POS_FMT layout, with
  # the DOP triple 8 bytes EARLIER than _POS_FMT's (pdop^2 == hdop^2 + vdop^2 at
  # @228 on 100 % of real-fix records, 0 % at @236; diaggrok v26 reads it there
  # at every length).
  v07_v08_v0a:
    seq:
      - id: f_count
        type: u4
      - id: pos_source
        type: u1
      - id: reserved1
        type: u4
      - id: pos_vel_flag
        type: u2
      - id: pos_vel_flag2
        type: u4
      - id: failure_code
        type: u1
      - id: fix_events
        type: u2
      - id: fake_align        # [19:23]
        type: u4
      - id: gps_week          # [23:25]
        type: u2
      - id: fix
        type: fix_block       # [25:92]
      - id: clock_block       # [92:228] float lanes 9..42
        size: 136
      - id: pdop              # [228]
        type: f4
      - id: hdop              # [232]
        type: f4
      - id: vdop              # [236] (_POS_FMT's `pdop` slot)
        type: f4
      - id: post_dop_block    # [240:248] undecoded (_POS_FMT's hdop / vdop slots)
        size: 8
      - id: tail
        type: pos_tail        # [248:291] the SV counts do not shift
      - id: trailing          # v10: the decoded trailer (enrichment); v7 / v8: undecoded
        size-eos: true

  # v4 / v6 / v11 / v12 compact header: f_count, pos_source, a gap of `gap_len`
  # bytes, then gps_week at B = 6 + gap_len. diaggrok locates no DOP or SV
  # count past the fix block.
  compact:
    params:
      - id: gap_len
        type: u1
    seq:
      - id: f_count
        type: u4
      - id: pos_source
        type: u1
      - id: hdr_gap           # [6:B] undecoded
        size: gap_len
      - id: gps_week          # [B]
        type: u2
      - id: fix
        type: fix_block
      - id: rest
        size-eos: true

  # v13 (SDX55, 2477 B): 65-byte header, SV counts at 358..363.
  v0d:
    seq:
      - id: f_count
        type: u4
      - id: pos_source
        type: u1
      - id: hdr_gap           # [6:32] undecoded
        size: 26
      - id: gps_week          # [32]
        type: u2
      - id: fix
        type: fix_block       # [34:101]
      - id: float_block       # [101:358] incl. the DOP triple diaggrok locates
        size: 257             #   by its identity (enrichment)
      - id: num_gps_svs       # [358]
        type: u1
      - id: total_gps_svs
        type: u1
      - id: num_glo_svs
        type: u1
      - id: total_glo_svs
        type: u1
      - id: num_bds_svs
        type: u1
      - id: total_bds_svs     # [363]
        type: u1
      - id: rest
        size-eos: true

  # v21 (SDX65 Inseego M3100, SDX62 RM520N-GL A08; 647 + 30n B). Split from v13
  # when the first REAL v21 record was diffed: its DOP
  # triple sits at 461 (pdop^2 = hdop^2 + vdop^2), inside a v24-size 104-float
  # block [65:481], so v13's SV-count bytes 358..363 are float bytes on v21.
  # Where v21 keeps its counts is not grounded; the tail is one raw field.
  v15:
    seq:
      - id: f_count
        type: u4
      - id: pos_source
        type: u1
      - id: hdr_gap           # [6:32] undecoded
        size: 26
      - id: gps_week          # [32]
        type: u2
      - id: fix
        type: fix_block       # [34:101]
      - id: float_block       # [101:481] incl. the DOP triple @461 (enrichment)
        size: 380
      - id: tail              # [481:647] raw (live: 481..535, 565..617)
        size: 166
      - id: sv_slots          # [647:] N x 30 B per-SV entries
        size-eos: true

  # v24 (SDX62 / SDX65 / SDX72), v26 (T99W640) and v30 (FX4200 SDX72): the v13
  # header and fix block,
  # a 104-float block, and SV counts at 565 / 567 / 599 / 601 / 611. The bytes
  # between and after the counts are live on real records (FX3100 v24: a third
  # count per constellation at c+6 = 571 / 605 / 617; EM9291 v24 603 / 605;
  # T99W640 v26 605), so each gap is a raw field diaggrok exposes as-is (v28).
  # F3 (gps_common.c 'PosReport1476: TotalBCN') matches no byte: no names.
  v18_v1a:
    seq:
      - id: f_count
        type: u4
      - id: pos_source
        type: u1
      - id: hdr_gap           # [6:32] undecoded
        size: 26
      - id: gps_week          # [32]
        type: u2
      - id: fix
        type: fix_block       # [34:101]
      - id: float_block       # [101:565] incl. the DOP triple (enrichment)
        size: 464
      - id: num_gps_svs       # [565]
        type: u1
      - id: pad_566
        type: u1
      - id: total_gps_svs     # [567]
        type: u1
      - id: block_568         # [568:599]
        size: 31
      - id: num_glo_svs       # [599]
        type: u1
      - id: pad_600
        type: u1
      - id: total_glo_svs     # [601]
        type: u1
      - id: block_602         # [602:611]
        size: 9
      - id: num_bds_svs       # [611] (diaggrok has no BDS total on v24)
        type: u1
      - id: block_612         # [612:1215] raw: live on every real v24 / v26
        size: 603             #   fixture (FX3100: counts at 613 / 617)
      - id: sv_slots          # [1215:] N x 30 B per-SV entries (diaggrok
        size-eos: true        #   _SV30_BASE; walked: enrichment)

  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: ground, fixtures: 2}
  0x02: {f3: bound, verdict: ground, fixtures: 1}
  0x04: {f3: bound, verdict: ground, fixtures: 1}
  0x06: {f3: bound, verdict: ground, fixtures: 1}
  0x07: {f3: bound, verdict: ground, fixtures: 1}
  0x08: {f3: bound, verdict: ground, fixtures: 1}
  0x0a: {f3: bound, verdict: ground, fixtures: 2}
  0x0b: {f3: bound, verdict: ground, fixtures: 1}
  0x0c: {f3: bound, verdict: ground, fixtures: 1}
  0x0d: {f3: bound, verdict: ground, fixtures: 1}
  0x15: {f3: bound, verdict: ground, fixtures: 1}
  0x18: {f3: bound, verdict: ground, fixtures: 3}
  0x1a: {f3: bound, verdict: ground, fixtures: 1}
  0x1e: {f3: bound, verdict: ground, fixtures: 2}
