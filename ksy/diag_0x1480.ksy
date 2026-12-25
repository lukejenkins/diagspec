# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1480 - LOG_GNSS_GLONASS_MEASUREMENT_REPORT.
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# GLONASS per-SV measurement report - the constellation sibling of the GPS-L1
# 0x1477 and the SV-aggregate 0x1544 (WiGLE `gnss-quality`). byte[0]
# `version` is a Layer-1 gate: corpus-invariant 0x00 across every observed
# chipset (MDM9207, MDM9607, MDM9650, SDX20, SDX20 V2, SDX55) - an effectively
# unversioned format stable since the MDM9x07 era (73,453 records). SDX72
# (Inseego FX4200) emits 0x02 with the SAME layout (3,383 records), so no
# `switch-on` is needed. The
# layout is a fixed 29-byte header followed by an `sv_count`-driven array of
# fixed 70-byte per-SV blocks (`repeat: expr`, the 0x1d20 stride-array idiom but
# with an explicit on-wire count instead of `repeat: eos`).
#
# RAW_FIELDS (9) = the header scalars diaggrok's `Diag0x1480` exposes raw: the
# five integer fields (version, f_count, glonass_cycle_number, glonass_days,
# milliseconds) PLUS the four raw IEEE-754 clock floats (time_bias,
# clock_time_unc, clock_freq_bias, clock_freq_unc). These are RAW in the
# dataclass - no scaling - so they diff 3-way (the 0x1476 raw-float precedent:
# the C++ dumper prints at precision(17)+showpoint, json.loads rebuilds the
# identical f64 that diaggrok's `struct.unpack('<f')` and Kaitai `f4le` produce).
# All four are finite across every committed fixture, including the SDX55/MDM9207
# no-fix records whose `clock_time_unc` carries a large ~3.15e18 sentinel (a
# finite float - it round-trips at precision(17), so it stays in the diff).
#
# ENRICHMENT SEAM (the 0x1d20 cells[] rule): the per-SV `svs[]` array is MODELLED
# below for correct offsets/completeness but is OUT of the raw-field diff - it is
# a nested per-entry decode AND its exposed values are semantic transforms of the
# wire (diaggrok scales carrier_noise -> cno_db = raw*0.01, and azimuth/elevation
# radians -> az_deg/el_deg = rad*180/pi). diaggrok also DROPS all-zero SV slots
# (`sv_id==0 and observation_state==0`) so `len(svs) != sv_count`; the .ksy reads
# the full `sv_count` blocks (pure layout). `sv_count` (byte[28]) is read to drive
# the array but diaggrok exposes no matching raw attr, so it is not in RAW_FIELDS.
# Verdict: enrichment-seam.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x1480.py::
# parse_0x1480) over the 7 committed cross-generation gnss_1480_*.bin fixtures
# (EG18-NA SDX20 V2, EG25-G MDM9207 header-only, EM7511 MDM9250, EP06-A MDM9607,
# FN980m SDX55, LM960 SDX20, RM500Q SDX55 header-only) - two header-only records
# exercise the sv_count==0 empty-array path.
#
# Version gate: `switch-on: version` lists the two checked versions,
# 0x00 and 0x02, which share one layout (`v00_v02`). They are diaggrok's gate
# and the whole corpus, 288,581 records in 1,263 captures; 0x02 is SDX72
# FX4200, F3-grounded in the parser. Any other byte 0 is `unknown_version`,
# which keeps every byte undecoded rather than reading it as this layout.
meta:
  id: diag_0x1480
  title: DIAG log 0x1480 - GNSS GLONASS measurement report
  license: Apache-2.0
  endian: le
seq:
  # --- fixed 29-byte header (diaggrok `_GLO_MEAS_HDR_FMT` = '<BIBHIffffB') ---
  - id: version                 # [0]   u8  Layer-1 gate, 0x00 (or 0x02 on SDX72), one layout
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x00: v00_v02
        0x02: v00_v02
        _: unknown_version
types:
  v00_v02:
    doc: One layout for v0x00 and v0x02 (header after the version byte + svs).
    seq:
      - id: f_count                 # [1:5] u32 frame / measurement counter
        type: u4
      - id: glonass_cycle_number    # [5]   u8  GLONASS four-year cycle number (N4)
        type: u1
      - id: glonass_days            # [6:8] u16 day within the four-year cycle (NT)
        type: u2
      - id: milliseconds            # [8:12] u32 ms into the GLONASS day (UTC(SU) base)
        type: u4
      - id: time_bias               # [12:16] f32 receiver clock time bias
        type: f4
      - id: clock_time_unc          # [16:20] f32 clock time uncertainty
        type: f4
      - id: clock_freq_bias         # [20:24] f32 clock frequency bias
        type: f4
      - id: clock_freq_unc          # [24:28] f32 clock frequency uncertainty
        type: f4
      - id: sv_count                # [28] u8 number of per-SV blocks that follow
        type: u1
      # --- sv_count x 70-byte per-SV blocks (ENRICHMENT: nested + scaled, out of diff)
      - id: svs
        type: glo_sv
        repeat: expr
        repeat-expr: sv_count
  glo_sv:
    # 70-byte GLONASS per-SV measurement block
    # (diaggrok `_GLO_SV_FMT` = '<BbBBBBBHhBHIffffIBIffiHffBI').
    seq:
      - id: sv_id                       # [0]  u8 GLONASS SV id (numbering is
                                        #      chipset-dependent, +64 offset on
                                        #      SDX20-class - a semantic, not layout)
        type: u1
      - id: frequency_index             # [1]  s8 GLONASS FDMA frequency slot (-7..+6)
        type: s1
      - id: observation_state           # [2]  u8 tracking state machine
        type: u1
      - id: observations                # [3]  u8 total measurements taken
        type: u1
      - id: good_observations           # [4]  u8 measurements accepted by filter
        type: u1
      - id: hamming_error_count         # [5]  u8 nav-message Hamming decode errors
        type: u1
      - id: filter_stages               # [6]  u8 Kalman filter stage bitmask
        type: u1
      - id: carrier_noise               # [7:9] u16 C/N0 (raw; enrichment *0.01 dB-Hz)
        type: u2
      - id: latency                     # [9:11] s16 measurement latency (ms)
        type: s2
      - id: predetect_interval          # [11] u8 coherent pre-detection integration
        type: u1
      - id: postdetections              # [12:14] u16 non-coherent post-detection count
        type: u2
      - id: unfiltered_meas_integral    # [14:18] u32 raw pseudorange integer ms
        type: u4
      - id: unfiltered_meas_fraction    # [18:22] f32 raw pseudorange fractional ms
        type: f4
      - id: unfiltered_time_unc         # [22:26] f32 pseudorange time uncertainty (ms)
        type: f4
      - id: unfiltered_speed            # [26:30] f32 raw Doppler / speed (m/s)
        type: f4
      - id: unfiltered_speed_unc        # [30:34] f32 raw speed uncertainty (m/s)
        type: f4
      - id: measurement_status          # [34:38] u32 per-measurement status bitmask
        type: u4
      - id: misc_status                 # [38] u8 additional status bits
        type: u1
      - id: multipath_estimate          # [39:43] u32 multipath error estimate
        type: u4
      - id: azimuth                     # [43:47] f32 radians (enrichment *180/pi -> deg)
        type: f4
      - id: elevation                   # [47:51] f32 radians (enrichment *180/pi -> deg)
        type: f4
      - id: carrier_phase_integral      # [51:55] s32 raw carrier phase integer part
        type: s4
      - id: carrier_phase_fraction      # [55:57] u16 raw carrier phase fractional part
        type: u2
      - id: fine_speed                  # [57:61] f32 filtered speed (m/s)
        type: f4
      - id: fine_speed_unc              # [61:65] f32 filtered speed uncertainty (m/s)
        type: f4
      - id: cycle_slip_count            # [65] u8 carrier phase cycle slip counter
        type: u1
      - id: pad                         # [66:70] u32 struct alignment padding (~0)
        type: u4
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: confirm, fixtures: 7}
  0x02: {f3: bound, verdict: ground, fixtures: 2}
