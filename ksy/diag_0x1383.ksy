# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1383 - LOG_CGPS_PDSM_EXT_STATUS_POS_REPORT_C, the gpsOne PD
# layer's extended-status POSITION report. Layout only. Source of truth;
# do NOT hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: one type per wire version
# behind `switch-on: version`, every byte a named sequential field. byte[0]
# `version` selects one of FOUR fixed-size layouts:
#
#   * version=0x08 -> 150 B (MDM9x50 / SDX20 / SDX55 / SDX62 / SDX65; ~181k recs)
#   * version=0x07 -> 142 B (Foxconn T77W676, MDM9240; 326 recs / 4 captures)
#   * version=0x05 -> 141 B (MC7455, MDM9x30)
#   * version=0x32 -> 125 B (MC7700, MDM9200)
#
# All four share the same [1:87] block (`common` below: PDSM client_id, the
# IS-801 and pi/2^32 lat/lon, GPS time, IS-801 + metre uncertainties, altitude,
# heading, speed, GPS week / TOW, H/P/V DOP), grounded per version
# (NMEA GGA/GSA 301/301 on v0x32, F3 1:1 451/451 on v0x08, DOP algebra on all
# three). v0x08 then adds TDOP / GDOP (u32 x10 @87 / @91). Every version then
# carries the 8 B `utc_time` struct (hour, minute, sec x100, decimal ddmmyyyy
# date): [95:103] on v0x08, [87:95] on the others. Each version ends in its own
# raw `tail_raw`: [103:150] v0x08, [95:142] v0x07, [95:141] v0x05, [95:125] v0x32.
#
# v0x07 is the bridge layout: v0x08 = v0x07
# with T/GDOP inserted at [87] (v0x08's live tail words [103:107] / [138:142]
# are v0x07's [95:99] / [130:134] moved by 8); v0x05 = v0x07 less one byte in
# [98:130] (its live word is at [129:133]). Walk: 326/326 v0x07 records 142 B.
#
# UTC STRUCT (named; diaggrok v7 and earlier kept it inside `tail_raw`).
# It equals GPS week/TOW minus utc_leap_s on 260/260 time-bearing
# v0x07 records (<= 10 ms, centisecond truncation), 15/15 v0x05 (<= 100 ms),
# 6/6 v0x08 multigen, and every time-bearing fixture of all four versions. F3
# labels it: "locPd_FillTimestampUtc: time is invalid" fires 1:1 with v0x08
# records whose struct is all zero. diaggrok v8 exposes it (utc_hour /
# utc_minute / utc_sec_x100 / utc_date) and narrows tail_raw to follow it.
#
# RAW_FIELDS (every one diaggrok exposes; the equivalence registry): version, the 30
# `common` scalars + the 14 B `tail_61`, the 4 `utc` fields and `tail_raw` on
# every version, and tdop_x10 / gdop_x10 on v0x08. No enrichment punt among layout fields: the
# scaled forms (lat_deg, heading_deg, altitude_hae_m, the 0xFFFF / 0 / >=5000
# sentinel-None DOPs and uncertainties, utc_time_iso) are diaggrok to_dict() derivations, and
# body_reserved_zeros_ok / payload_size are whole-payload aggregates (the 0x1d20
# data_density rule), so the verdict is `clean`.
#
# RAW, NOT NAMED (the 0x1807 rule): `tail_61` and each `tail_raw` carry live
# bytes on the committed fixtures (e.g. tail_61 [62:66] and [66:70] vary by
# chipset; v0x08 [95:107] and [138:142] vary per record), but F3 is SILENT on
# them: the PD / TM sites that fire 1:1 with v0x08 records label only the time
# and velocity validity, and the co-cadenced 0x60 event 3204 labels no 0x1383
# field. They are therefore modelled as raw byte runs, not split into invented
# named words. The ⭐ audit found diaggrok kept them on the dataclass but
# dropped them from to_dict(); diaggrok v6 emits both as hex.
#
# Not in the bytes, so not here: the Layer-2 PDSM client_id whitelist
# (diaggrok returns None for an unlisted client) and diaggrok's exact-length
# gate. A short record is a parse error here; a long one keeps its surplus in
# `trailing`, empty on every committed fixture, where diaggrok declines.
# tests/test_diag_0x1383_per_version.py pins both.
meta:
  id: diag_0x1383
  title: DIAG log 0x1383 - GNSS PDSM extended-status position report
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x08 (150 B) / 0x07 (142 B) / 0x05 (141 B) / 0x32 (125 B)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x08: v08
        0x07: v07
        0x05: v05
        0x32: v32
        _: unknown_version
types:
  common:
    doc: '[1:87], byte-identical on all four versions.'
    seq:
      - id: client_id           # [1:5] PDSM client handle (3491 v05/v08, 9001 v32; 1001 / 5001 seen)
        type: u4
      - id: lat_is801           # [5:9] LSB 180/2^25 deg
        type: s4
      - id: lon_is801           # [9:13] LSB 180/2^25 deg
        type: s4
      - id: time_stamp_s        # [13:17] GPS s since 1980-01-06 (seed 980,862,337 + elapsed when invalid)
        type: u4
      - id: loc_unc_ang         # [17] CANDIDATE uncertainty-ellipse angle
        type: u1
      - id: loc_unc_a           # [18] IS-801 uncertainty index, along-axis (0x1F = unknown)
        type: u1
      - id: loc_unc_p           # [19] IS-801 uncertainty index, perpendicular
        type: u1
      - id: opt_field_mask      # [20] 0x01 alt, 0x02 velocity, 0x04 leap valid, 0x20 GPS time valid
        type: u1
      - id: altitude_raw        # [21:23] HAE metres + 500
        type: s2
      - id: heading_raw         # [23:25] LSB 360/1024 deg
        type: u2
      - id: velocity_hor_raw    # [25:27] LSB 0.25 m/s
        type: u2
      - id: byte_27             # [27] CANDIDATE fix_type (0 / 1)
        type: u1
      - id: velocity_ver_raw    # [28] CANDIDATE IS-801 0.5 m/s, signed
        type: s1
      - id: loc_unc_v           # [29] CANDIDATE IS-801 vertical-uncertainty index
        type: u1
      - id: byte_30             # [30] 0x02 on 98,951 / 98,995 v0x08 records, else 0x00; meaning open
        type: u1
      - id: byte_31             # [31] meaning open ({0x41, 0x43, 0xC1, 0x60})
        type: u1
      - id: byte_32             # [32] meaning open
        type: u1
      - id: byte_33             # [33] meaning open
        type: u1
      - id: utc_leap_s          # [34] GPS-UTC leap seconds, valid iff opt mask 0x04
        type: u1
      - id: lat_ext             # [35:39] LSB pi/2^32 rad (= 180/2^32 deg)
        type: s4
      - id: lon_ext             # [39:43] LSB pi/2^31 rad (= 180/2^31 deg)
        type: s4
      - id: ext_unc_a_m         # [43:45] along-axis uncertainty, metres (0xFFFF invalid)
        type: u2
      - id: ext_unc_p_m         # [45:47] perpendicular uncertainty, metres
        type: u2
      - id: speed_hor_cms       # [47:51] horizontal speed, cm/s
        type: s4
      - id: vel_ver_cms         # [51:55] CANDIDATE vertical velocity, cm/s
        type: s4
      - id: gps_tow_ms          # [55:59] GPS time of week, ms
        type: u4
      - id: gps_week            # [59:61] 0xFFFF invalid; legacy firmware 1024-week-rolled
        type: u2
      - id: tail_61             # [61:75] raw, meaning open; live on real records, [71:75] zero corpus-wide
        size: 14
      - id: hdop_x10            # [75:79] DOP x10; 0 = no fix, >= 5000 sentinel
        type: u4
      - id: pdop_x10            # [79:83]
        type: u4
      - id: vdop_x10            # [83:87]
        type: u4
  utc_time:
    doc: 8 B UTC time struct ([95:103] v0x08, [87:95] the others); all zero when the PD layer has no time.
    seq:
      - id: hour                # [+0] UTC hour
        type: u1
      - id: minute              # [+1] UTC minute
        type: u1
      - id: sec_x100            # [+2:+4] UTC seconds x 100
        type: u2
      - id: date                # [+4:+8] decimal ddmmyyyy (0x00B8D09A = 12112026 = 12 Nov 2026)
        type: u4
  v08:
    doc: 150 B MDM9x50 / SDX-class record (version byte + 149 B).
    seq:
      - id: common              # [1:87]
        type: common
      - id: tdop_x10            # [87:91] v0x08 only; GDOP^2 = PDOP^2 + TDOP^2
        type: u4
      - id: gdop_x10            # [91:95] v0x08 only
        type: u4
      - id: utc                 # [95:103]
        type: utc_time
      - id: tail_raw            # [103:150] raw, meaning open; [120:129] [134:138] [142:150] zero corpus-wide
        size: 47
      - id: trailing            # empty on every committed fixture; surplus stays visible
        size-eos: true
  v07:
    doc: 142 B Foxconn T77W676 (MDM9240) record (version byte + 141 B).
    seq:
      - id: common              # [1:87]
        type: common
      - id: utc                 # [87:95]
        type: utc_time
      - id: tail_raw            # [95:142] raw, meaning open; [98:105] [120:130] [134:142] zero on 326/326 walked
        size: 47
      - id: trailing            # empty on every committed fixture; surplus stays visible
        size-eos: true
  v05:
    doc: 141 B MC7455 (MDM9x30) record (version byte + 140 B).
    seq:
      - id: common              # [1:87]
        type: common
      - id: utc                 # [87:95]
        type: utc_time
      - id: tail_raw            # [95:141] raw, meaning open; [120:129] [134:138] zero corpus-wide
        size: 46
      - id: trailing            # empty on every committed fixture; surplus stays visible
        size-eos: true
  v32:
    doc: 125 B MC7700 (MDM9200) record (version byte + 124 B).
    seq:
      - id: common              # [1:87]
        type: common
      - id: utc                 # [87:95]
        type: utc_time
      - id: tail_raw            # [95:125] raw, meaning open
        size: 30
      - id: trailing            # empty on every committed fixture; surplus stays visible
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x05: {f3: bound, verdict: absent, fixtures: 1}
  0x07: {f3: bound, verdict: ground, fixtures: 2}
  0x08: {f3: bound, verdict: ground, fixtures: 7}
  0x32: {f3: bound, verdict: ground, fixtures: 2}
