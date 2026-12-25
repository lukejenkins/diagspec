# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1C8F - GNSS Client-API Location Report
# (LOG_GNSS_CLIENT_API_LOCATION_REPORT). Layout only. Source of truth;
# do not hand-edit generated/.
#
# The VERY-MATURE FIXED-STRUCT code - the T3-AT-validated successor to 0x1476,
# and the LARGEST clean fixed struct in the probe (2240 B vs 0x1476's 291 B).
# diaggrok's parse_0x1c8f, v4, is a FULL DECODE: every byte of the
# 2240-byte v=0x0A payload is assigned a named field, reverse-engineered from
# 8,061 records / 26 RM520N-GL captures and cross-validated against AT+QGPSLOC=2
# (hdop/msl-alt/nsat/lat/lon 100% on 1,735 joins) and the in-record 0x1476
# stream (lat/lon/alt r=1.0000000). So unlike 0x1476 (which discarded most of
# its struct), nearly EVERY scalar here is a diffed RAW_FIELD.
#
# PER-VERSION PROFILE: byte[0] `version`
# selects one type per wire layout behind `switch-on: version`:
#
#   * 0x0A -> v0a, 2240 B (RM520N-GL SDX62, atfwd_daemon client)
#   * 0x12 -> v12, 2287 B (Inseego FX4200 SDX72, location_client_api_testapp)
#   * anything else -> unknown_version, bytes kept (diaggrok declines)
#
# The spec was once flat (one version). diaggrok learned v0x12, the
# harness's unfiltered fixture glob then fed the two v0x12
# fixtures to the v0x0a layout, and the equivalence suite went red on main.
# v12 is v0a byte for byte through 0x81D; the pad after n_svs_used_in_fix is
# 3 B instead of 1, so every tail field sits 2 B later, and 0x8C2..0x8EE (45 B)
# is new. Each type is flat and sequential (no instances), reserved gaps are
# sized byte arrays, and each closes exactly at its size, then `trailing`
# (size-eos, empty on every fixture; diaggrok's gate is exact-size).
#
# v12 DIFFERS IN INTERPRETATION, NOT ONLY OFFSET: diaggrok v5 reads 0x001 as a
# u16 location_flags (v0a: motion_fix_state + the 0x07 gate byte) and 0x03D as
# a u32 info_flags_raw bitmask (v0a keeps the f32 velocity_solution_marker view
# for compatibility). Those bytes therefore carry different field names per type.
#
# ⭐ AUDIT: u8 @0x892 on v12 is live and diaggrok v5 dropped it inside a
# zero run; it is now `u8_0x892`, raw (diaggrok v6). Corpus census, 20 FX4200
# captures / 3,056 v12 records: 0 on the 1,128 GNSS fixes, 1 on the 1,922
# coarse positions, 2 on the 6 no-position reports. The same census found the
# BeiDou used-SV mask @0xAD, inside a run modelled as reserved until GNSS fixes
# were captured (diaggrok v7 `beidou_svs_used_mask`; it equals the SV table's
# BeiDou entries on 1,128 / 1,128 fixes). Every other v12 reserved run is zero
# and every v12 constant holds on 3,056 / 3,056; u32_0x119 / u32_0x11d are 0 on
# the 6 empty reports, so they are named by offset, not as constants. The v0a constants diaggrok v5 started exposing (tech_mask @0x3B,
# u32_0x41, pos_tech_mask @0xC9, u8_after_ff @0x889) are now named and diffed.
#
# FLOAT BLOCK DIFFED 3-WAY (the 0x1476 precedent): the f64 lat/lon/ellipsoidal-
# alt triplet + the wide f32 block (speed/heading/uncertainties/DOP quintet/
# NEU velocity + velocity uncertainties + the ellipse) are raw IEEE-754 layout
# fields. The C++ dump prints them at precision(17)+showpoint so an integral f32
# (e.g. heading_deg=0 when stationary) emits "0.0000..." (a JSON float) not "0"
# (a JSON int); json.loads then reconstructs the identical f64 that diaggrok's
# unpack('<f'/'<d') and Kaitai's f4/f8 produce. lat/lon here are REAL captured
# coordinates (not the 0x1476 synthetic clean-decimals), but precision(17)
# round-trips ANY double bit-for-bit, so real fractional values diff exactly.
#
# WIDE INTEGERS READ WHOLE (the 0x1874 lesson, avoiding the 0x1526 trap): the
# u64 timestamp/masks/clocks (utc_timestamp_ms, the four used-SV masks,
# time_since_boot_ns, qtimer_ticks_19p2mhz, report/clock/engine ns) are each a
# single u8 field SELECTION - ksc keeps uint64_t in the C++ leg. diaggrok reads
# each as one unpack('<Q') (or int.from_bytes for the 8-byte timestamp), never a
# composed (hi<<32)|lo, so there is NO ksc arithmetic-width int32 truncation.
#
# ENRICHMENT PUNTS (out of RAW_FIELDS):
#  * sv_signals[176] (0x139, 10 B each: {u32 signal_mask, u32 sv_system, u16
#    sv_id}) - a nested per-entry decode (the 0x1d20 cells[] rule). Modelled
#    here as a typed sub-struct + repeat: expr (full 176-slot capacity, so the
#    fixed 1760-byte region is consumed exactly and the sequential offsets stay
#    aligned), but the array is not a scalar the single field_map can diff.
#  * loc_client_name / loc_client_instance - diaggrok NUL-scans + ASCII-decodes
#    the char[16] at 0x867 and parses the atfwd_daemon<NNN> instance id (a
#    terminator scan + string decode + int-parse = semantics, the 0x1384
#    nmea_sentence rule). The raw 16 name bytes are modelled as loc_client_name_raw
#    for offset but have no scalar diaggrok attr.
#  * nmea_fragments - a regex scan over the residue window (semantics).
#  * used_prns()/payload_size - derived/whole-record aggregate (0x1d20 rule).
#
# name_buffer_residue (0x877, 16 B) IS diffed: diaggrok exposes it verbatim as
# raw bytes (uninitialised heap residue, a documented privacy leak), so it is a
# pure fixed-offset byte-array layout field -> in RAW_FIELDS (compared as an int
# list via the harness _norm(bytes)->list[int]).
#
# The const/marker/pad/reserved slots (const_0x07, u32_0x119, u32_0x11d,
# stale_pad_byte, time_unc_dup, pad_822, const_1_0x82b/0x82f (v12 u32_0x82d /
# u32_0x831), const_0xff, const_2, and the reserved_* gaps)
# are MODELLED for correct offsets but have no diaggrok scalar attr, so they are
# simply not in the diff (the 0x1476 discarded-slot pattern).
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x1c8f.py::
# parse_0x1c8f) over the 3 committed real RM520N-GL 2240 B captures (v0a) and
# the 2 committed FX4200 2287 B captures (v12).
meta:
  id: diag_0x1c8f
  title: DIAG log 0x1C8F - GNSS client-API location report
  license: Apache-2.0
  endian: le
seq:
  - id: version                 # [0x000] u8 wire version: 0x0A (2240 B) / 0x12 (2287 B)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x0a: v0a
        0x12: v12
        _: unknown_version
types:
  v0a:
    doc: 2240 B (RM520N-GL SDX62). The layout the spec modelled while it was flat.
    seq:
      # ===== record + time header =====
      - id: motion_fix_state        # [0x001] u8  {0x33 vel-invalid, 0x77 stationary, 0xFF moving}
        type: u1
      - id: const_0x07              # [0x002] u8  = 0x07 (Layer-1 gate; diaggrok-discarded)
        type: u1
      - id: utc_timestamp_ms        # [0x003] u64 UTC ms since Unix epoch (GPS-derived)
        type: u8
      # ===== position (packed f64 triplet, unaligned) =====
      - id: latitude_deg            # [0x00B] f64 WGS84 degrees
        type: f8
      - id: longitude_deg           # [0x013] f64 WGS84 degrees
        type: f8
      - id: altitude_ellipsoid_m    # [0x01B] f64 height above WGS84 ellipsoid
        type: f8
      # ===== motion + horizontal accuracy =====
      - id: speed_2d_mps            # [0x023] f32 horizontal speed
        type: f4
      - id: heading_deg             # [0x027] f32 course over ground (0..360)
        type: f4
      - id: horizontal_unc_m        # [0x02B] f32
        type: f4
      - id: vertical_unc_m          # [0x02F] f32
        type: f4
      - id: speed_unc_mps           # [0x033] f32
        type: f4
      - id: heading_unc_deg         # [0x037] f32
        type: f4
      # ===== small constant/marker block =====
      - id: tech_mask               # [0x03B] u16 = 1 on every v0x0a record (diaggrok v5 tech_mask, CANDIDATE)
        type: u2
      - id: velocity_solution_marker # [0x03D] f32 4.88e-4 normally; 3.68e-4 on vel-invalid
        type: f4
      - id: u32_0x41                # [0x041] u32 = 6 on v0x0a (diaggrok v5 u32_0x41, raw)
        type: u4
      # ===== altitude MSL + DOPs + declination =====
      - id: altitude_msl_m          # [0x045] f32 height above mean sea level
        type: f4
      - id: pdop                    # [0x049] f32 position DOP
        type: f4
      - id: hdop                    # [0x04D] f32 horizontal DOP
        type: f4
      - id: vdop                    # [0x051] f32 vertical DOP
        type: f4
      - id: gdop                    # [0x055] f32 geometric DOP
        type: f4
      - id: tdop                    # [0x059] f32 time DOP
        type: f4
      - id: magnetic_deviation_deg  # [0x05D] f32 magnetic declination, degrees east
        type: f4
      # ===== fix reliability + uncertainty ellipse =====
      - id: horizontal_reliability  # [0x061] u32 enum {2,3,4}
        type: u4
      - id: vertical_reliability    # [0x065] u32 enum {2,3,4}
        type: u4
      - id: horiz_unc_semi_major_m  # [0x069] f32
        type: f4
      - id: horiz_unc_semi_minor_m  # [0x06D] f32
        type: f4
      - id: horiz_unc_azimuth_deg   # [0x071] f32 ellipse major-axis azimuth (5.625 deg quantised)
        type: f4
      - id: horiz_unc_north_m       # [0x075] f32 (firmware deg-as-rad quirk)
        type: f4
      - id: horiz_unc_east_m        # [0x079] f32 (firmware deg-as-rad quirk)
        type: f4
      # ===== velocity (NEU) + velocity uncertainty (NEU) =====
      - id: vel_north_mps           # [0x07D] f32
        type: f4
      - id: vel_east_mps            # [0x081] f32
        type: f4
      - id: vel_up_mps              # [0x085] f32
        type: f4
      - id: vel_unc_north_mps       # [0x089] f32
        type: f4
      - id: vel_unc_east_mps        # [0x08D] f32
        type: f4
      - id: vel_unc_up_mps          # [0x091] f32
        type: f4
      # ===== SVs-used bitmasks (four packed u64) =====
      - id: gps_svs_used_mask       # [0x095] u64 bit i <=> GPS PRN (i+1) used
        type: u8
      - id: glonass_svs_used_mask   # [0x09D] u64 bit i <=> GLONASS slot (i+1) used
        type: u8
      - id: galileo_svs_used_mask   # [0x0A5] u64 bit i <=> Galileo E(i+1) used
        type: u8
      - id: beidou_svs_used_mask    # [0x0AD] u64 bit i <=> BeiDou C(i+1) used (0 on every v0x0a record)
        type: u8
      - id: reserved_bds_qzss_navic # [0x0B5:0x0C9] reserved (0)
        size: 20
      - id: pos_tech_mask           # [0x0C9] u32 == tech_mask (diaggrok v5 pos_tech_mask, CANDIDATE)
        type: u4
      - id: reserved_0xcd           # [0x0CD:0x119] reserved (0)
        size: 76
      - id: u32_0x119               # [0x119] u32 = 1 on v0x0a (diaggrok-discarded)
        type: u4
      - id: u32_0x11d               # [0x11D] u32 = 0x0F on v0x0a (diaggrok-discarded)
        type: u4
      # ===== week/tow + clock-bias =====
      - id: gps_week                # [0x121] u16 raw (mod-1024 when time unresolved)
        type: u2
      - id: gps_tow_ms              # [0x123] u32 GPS time-of-week (ms)
        type: u4
      - id: receiver_clock_bias_ms  # [0x127] f32
        type: f4
      - id: time_unc               # [0x12B] f32 time uncertainty (== copy at 0x81A)
        type: f4
      - id: reserved_0x12f          # [0x12F:0x137] reserved (0)
        size: 8
      # ===== SV/signal used-in-fix table =====
      - id: stale_pad_byte          # [0x137] u8 uninitialised (diaggrok-discarded)
        type: u1
      - id: n_sv_signal_entries     # [0x138] u8 count of populated table entries
        type: u1
      - id: sv_signals              # [0x139] sv_signal[176], 10 B each (packed)
        type: sv_signal
        repeat: expr
        repeat-expr: 176
      # ===== time / clock status block =====
      - id: gps_utc_leap_s          # [0x819] u8 = 18
        type: u1
      - id: time_unc_dup            # [0x81A] f32 == time_unc (diaggrok-discarded)
        type: f4
      - id: n_svs_used_in_fix       # [0x81E] u32 unique SVs used in fix
        type: u4
      - id: pad_822                 # [0x822] u8 (0; diaggrok-discarded)
        type: u1
      - id: time_since_boot_ns      # [0x823] u64 ~1 GHz monotonic ns since boot
        type: u8
      - id: const_1_0x82b           # [0x82B] u32 = 1 (diaggrok-discarded)
        type: u4
      - id: const_1_0x82f           # [0x82F] u32 = 1 (diaggrok-discarded)
        type: u4
      - id: time_week_confidence    # [0x833] f32 [0.01..0.99]
        type: f4
      - id: reserved_0x837          # [0x837:0x857] reserved (0)
        size: 32
      - id: qtimer_ticks_19p2mhz    # [0x857] u64 19.2 MHz QTimer since power-on
        type: u8
      - id: reserved_0x85f          # [0x85F:0x867] reserved (0)
        size: 8
      # ===== LOC client name + report tail =====
      - id: loc_client_name_raw     # [0x867:0x877] char[16] atfwd_daemon<NNN>+NUL (decoded -> enrichment)
        size: 16
      - id: name_buffer_residue     # [0x877:0x887] char[16] uninitialised heap residue (diffed raw)
        size: 16
      - id: report_class_flag       # [0x887] u8 {0 provisional, 1 steady-state}
        type: u1
      - id: const_0xff              # [0x888] u8 = 0xFF (diaggrok-discarded)
        type: u1
      - id: u8_after_ff             # [0x889] u8 = 0 on v0x0a (diaggrok v5 u8_after_ff, raw)
        type: u1
      - id: reserved_0x88a          # [0x88A:0x8A4] reserved (0)
        size: 26
      - id: report_monotonic_ns     # [0x8A4] u64 monotonic ns latched at report assembly
        type: u8
      - id: clock_unc_ns            # [0x8AC] u64 clock uncertainty ns
        type: u8
      - id: engine_start_monotonic_ns # [0x8B4] u64 GNSS session key (monotonic ns at engine start)
        type: u8
      - id: const_2                 # [0x8BC] u32 = 2 (diaggrok-discarded); closes the record at 0x8C0 = 2240
        type: u4
      - id: trailing                # empty on every committed fixture (diaggrok's gate is exact 2240 B)
        size-eos: true
  v12:
    doc: |
      2287 B (Inseego FX4200 SDX72, HLA-2.27.1_App-1.079.6). [1:0x81E] is the
      v0x0a layout byte for byte; the 3 B pad after n_svs_used_in_fix (v0x0a: 1 B)
      shifts every tail field 2 B later, and 0x8C2..0x8EE is new.
    seq:
      # ===== record + time header =====
      - id: location_flags          # [0x001] u16 validity bitmask: 0x4F77 GNSS fix / 0x4F73 coarse position / 0x4600 no position (v0x0a: motion_fix_state + 0x07)
        type: u2
      - id: utc_timestamp_ms        # [0x003] u64 UTC ms since Unix epoch
        type: u8
      # ===== position (packed f64 triplet, unaligned) =====
      - id: latitude_deg            # [0x00B] f64 WGS84 degrees
        type: f8
      - id: longitude_deg           # [0x013] f64 WGS84 degrees
        type: f8
      - id: altitude_ellipsoid_m    # [0x01B] f64 height above WGS84 ellipsoid
        type: f8
      # ===== motion + horizontal accuracy =====
      - id: speed_2d_mps            # [0x023] f32
        type: f4
      - id: heading_deg             # [0x027] f32
        type: f4
      - id: horizontal_unc_m        # [0x02B] f32
        type: f4
      - id: vertical_unc_m          # [0x02F] f32
        type: f4
      - id: speed_unc_mps           # [0x033] f32
        type: f4
      - id: heading_unc_deg         # [0x037] f32
        type: f4
      # ===== technology / info flags =====
      - id: tech_mask               # [0x03B] u16 bitmask: 1 GNSS fix / 2 or 0x802 coarse position / 0 no position (CANDIDATE)
        type: u2
      - id: info_flags_raw          # [0x03D] u32 bitmask (v0x0a reads these bytes as an f32 marker)
        type: u4
      - id: u32_0x41                # [0x041] u32 0xC06 GNSS fix / 0xC04 coarse position / 4 no position (raw)
        type: u4
      # ===== altitude MSL + DOPs + declination =====
      - id: altitude_msl_m          # [0x045] f32
        type: f4
      - id: pdop                    # [0x049] f32
        type: f4
      - id: hdop                    # [0x04D] f32
        type: f4
      - id: vdop                    # [0x051] f32
        type: f4
      - id: gdop                    # [0x055] f32
        type: f4
      - id: tdop                    # [0x059] f32
        type: f4
      - id: magnetic_deviation_deg  # [0x05D] f32
        type: f4
      # ===== fix reliability + uncertainty ellipse =====
      - id: horizontal_reliability  # [0x061] u32 {0, 3, 4}
        type: u4
      - id: vertical_reliability    # [0x065] u32 {0, 3, 4}
        type: u4
      - id: horiz_unc_semi_major_m  # [0x069] f32
        type: f4
      - id: horiz_unc_semi_minor_m  # [0x06D] f32
        type: f4
      - id: horiz_unc_azimuth_deg   # [0x071] f32
        type: f4
      - id: horiz_unc_north_m       # [0x075] f32
        type: f4
      - id: horiz_unc_east_m        # [0x079] f32
        type: f4
      # ===== velocity (NEU) + velocity uncertainty (NEU) =====
      - id: vel_north_mps           # [0x07D] f32
        type: f4
      - id: vel_east_mps            # [0x081] f32
        type: f4
      - id: vel_up_mps              # [0x085] f32
        type: f4
      - id: vel_unc_north_mps       # [0x089] f32
        type: f4
      - id: vel_unc_east_mps        # [0x08D] f32
        type: f4
      - id: vel_unc_up_mps          # [0x091] f32
        type: f4
      # ===== SVs-used bitmasks =====
      - id: gps_svs_used_mask       # [0x095] u64
        type: u8
      - id: glonass_svs_used_mask   # [0x09D] u64
        type: u8
      - id: galileo_svs_used_mask   # [0x0A5] u64
        type: u8
      - id: beidou_svs_used_mask    # [0x0AD] u64 bit i <=> BeiDou sv_id 201+i used (diaggrok v7; live on GNSS fixes)
        type: u8
      - id: reserved_bds_qzss_navic # [0x0B5:0x0C9] reserved (0)
        size: 20
      - id: pos_tech_mask           # [0x0C9] u32 == tech_mask (CANDIDATE)
        type: u4
      - id: reserved_0xcd           # [0x0CD:0x119] reserved (0)
        size: 76
      - id: u32_0x119               # [0x119] u32 1 populated / 0 no position (diaggrok-discarded)
        type: u4
      - id: u32_0x11d               # [0x11D] u32 0x0F populated / 0 no position (diaggrok-discarded)
        type: u4
      # ===== week/tow + clock-bias =====
      - id: gps_week                # [0x121] u16
        type: u2
      - id: gps_tow_ms              # [0x123] u32
        type: u4
      - id: receiver_clock_bias_ms  # [0x127] f32
        type: f4
      - id: time_unc                # [0x12B] f32 (== copy at 0x81A)
        type: f4
      - id: reserved_0x12f          # [0x12F:0x137] reserved (0)
        size: 8
      # ===== SV/signal used-in-fix table =====
      - id: stale_pad_byte          # [0x137] u8 (diaggrok-discarded)
        type: u1
      - id: n_sv_signal_entries     # [0x138] u8 (19..36 on GNSS fixes, 0 otherwise)
        type: u1
      - id: sv_signals              # [0x139] sv_signal[176], 10 B each
        type: sv_signal
        repeat: expr
        repeat-expr: 176
      # ===== time / clock status block =====
      - id: gps_utc_leap_s          # [0x819] u8
        type: u1
      - id: time_unc_dup            # [0x81A] f32 == time_unc (diaggrok-discarded)
        type: f4
      - id: n_svs_used_in_fix       # [0x81E] u32 == distinct SVs in sv_signals (0 without a GNSS fix)
        type: u4
      - id: pad_822                 # [0x822:0x825] 3 zero bytes (v0x0a: 1) - the +2 tail shift
        size: 3
      - id: time_since_boot_ns      # [0x825] u64
        type: u8
      - id: u32_0x82d               # [0x82D] u32 = 1 (v0x0a const_1_0x82b; diaggrok-discarded)
        type: u4
      - id: u32_0x831               # [0x831] u32 = 1 (v0x0a const_1_0x82f; diaggrok-discarded)
        type: u4
      - id: time_week_confidence    # [0x835] f32 (== the client dump's conformityIndex; CANDIDATE)
        type: f4
      - id: reserved_0x839          # [0x839:0x859] reserved (0)
        size: 32
      - id: qtimer_ticks_19p2mhz    # [0x859] u64
        type: u8
      - id: reserved_0x861          # [0x861:0x869] reserved (0)
        size: 8
      # ===== LOC client name + report tail =====
      - id: loc_client_name_raw     # [0x869:0x889] char[32] location_client_api_testapp<NNNN>+NUL (decoded -> enrichment)
        size: 32
      - id: report_class_flag       # [0x889] u8
        type: u1
      - id: const_0xff              # [0x88A] u8 = 0xFF (diaggrok-discarded)
        type: u1
      - id: u8_after_ff             # [0x88B] u8 = 0x0E (diaggrok u8_after_ff, raw)
        type: u1
      - id: reserved_0x88c          # [0x88C:0x892] reserved (0)
        size: 6
      - id: u8_0x892                # [0x892] u8 raw: 0 GNSS fix / 1 coarse position / 2 no position (diaggrok v6 u8_0x892)
        type: u1
      - id: reserved_0x893          # [0x893:0x8A6] reserved (0)
        size: 19
      - id: report_monotonic_ns     # [0x8A6] u64 (== the client dump's elapsedRealTimeNs)
        type: u8
      - id: clock_unc_ns            # [0x8AE] u64 (== elapsedRealTimeUncNs)
        type: u8
      - id: engine_start_monotonic_ns # [0x8B6] u64
        type: u8
      - id: const_2                 # [0x8BE] u32 = 2 (diaggrok-discarded)
        type: u4
      - id: v12_extension           # [0x8C2:0x8EF] 45 B raw (diaggrok v12_extension); closes at 2287
        size: 45
      - id: trailing                # empty on every committed fixture (diaggrok's gate is exact 2287 B)
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true
  sv_signal:
    # One (SV, signal) entry from the used-in-fix table at 0x139. Packed 10 B.
    # Entries beyond n_sv_signal_entries are zero-filled through 0x818. Nested
    # per-entry decode -> enrichment (the 0x1d20 cells[] rule), not in the diff.
    seq:
      - id: signal_mask         # u32 single-bit {0x01 GPS L1CA, 0x08 GPS L5, 0x10 GLO G1, 0x40 GAL E1, 0x80 GAL E5a, 0x10000 BDS B1I, 0x20000 BDS B1C, 0x200000 BDS B2a}
        type: u4
      - id: sv_system           # u32 {1 GPS, 2 Galileo, 5 GLONASS, 6 BeiDou}
        type: u4
      - id: sv_id               # u16 unified GNSS SV number
        type: u2

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x0a: {f3: bound, verdict: ground, fixtures: 3}
  0x12: {f3: bound, verdict: ground, fixtures: 3}
