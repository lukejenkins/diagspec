# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x14DE - LOG_GNSS_OEMDRE_MEASUREMENT_REPORT.
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# OEM DRE multi-constellation raw measurement report: one record per
# (constellation, band) slot per 1 Hz epoch (seq_num 1..seq_max), a fixed
# 95-byte header then an array of per-SV slots.
#
# VERSION GATE: byte[0] = 0x02 on every one of 408,539 corpus records (356
# captures). One wire version, TWO slot layouts:
#   * 1839 B = 95 + 16 x 109 B slots (SDX20 / SDX20 V2 / MDM9607)
#   * 2783 B = 95 + 24 x 112 B slots (SDX55)
# diaggrok picks the layout by record LENGTH, which the profile cannot read.
# The layouts are told apart IN-BYTES by byte[1] (diaggrok `reason`): 0x00 on
# every 109 B-slot record and 0x01 on every 112 B-slot record (sidecars: 0x01 on
# 209,110 records = the 2783 B count exactly; a walk of 243 records over five
# modems: no crossover). The `slots` switch reads it; the per-version test pins
# where byte[1] and the length could disagree.
#
# RAW_FIELDS = version + all 33 v02 header scalars (incl. reason, sv_count,
# the two raw u64 / f32 clocks). gps_time_bias / gps_clock_time_unc are f4;
# diaggrok read them as u32 until parser v8.
#
# ENRICHMENT PUNT: the per-SV `svs` array is modelled (both strides, pure
# layout) but OUT of the diff, the 0x1480 svs[] rule: diaggrok drops all-zero
# slots, so its list does not align with the wire slots, and the exposed values
# are transforms (cno_db, az/el degrees, prn, constellation). The per-version
# test cross-checks every populated slot field-for-field instead.
meta:
  id: diag_0x14de
  title: DIAG log 0x14DE - GNSS OEM DRE measurement report
  license: Apache-2.0
  endian: le
seq:
  - id: version                    # [0] Layer-1 gate: 0x02 (the only version observed)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x02: v02
        _: unknown_version
types:
  v02:
    doc: 95 B header (incl. version) then the slot array, layout by byte[1].
    seq:
      - id: reason                 # [1]  u8  0x00 -> 109 B slots, 0x01 -> 112 B slots
        type: u1
      - id: sv_count               # [2]  u8  populated slots
        type: u1
      - id: seq_num                # [3]  u8  (constellation, band) slot index
        type: u1
      - id: seq_max                # [4]  u8
        type: u1
      - id: rf_loss                # [5:7]   u16
        type: u2
      - id: system_rtc_valid       # [7]  u8
        type: u1
      - id: f_count                # [8:12]  u32 1 kHz frame count (F3 FC)
        type: u4
      - id: clock_resets           # [12:16] u32
        type: u4
      - id: system_rtc_time        # [16:24] u64
        type: u8
      - id: gps_leap_seconds       # [24] u8
        type: u1
      - id: gps_leap_seconds_unc   # [25] u8
        type: u1
      - id: gps_to_glo_bias_ms     # [26:30] f32
        type: f4
      - id: gps_to_glo_bias_ms_unc # [30:34] f32
        type: f4
      - id: gps_week               # [34:36] u16 per-constellation system-time week (F3 Wk)
        type: u2
      - id: gps_milliseconds       # [36:40] u32 ms of week (F3 Ms)
        type: u4
      - id: gps_time_bias          # [40:44] f32 clock bias, ms (F3 ClkBiasMs)
        type: f4
      - id: gps_clock_time_unc     # [44:48] f32 clock time unc, ns (F3 TMs x 1e6)
        type: f4
      - id: gps_clock_source       # [48] u8 (F3 Src)
        type: u1
      - id: glo_clock_source       # [49] u8
        type: u1
      - id: glo_year               # [50] u8
        type: u1
      - id: glo_day                # [51:53] u16
        type: u2
      - id: glo_milliseconds       # [53:57] u32
        type: u4
      - id: glo_time_bias          # [57:61] f32
        type: f4
      - id: glo_clock_time_unc     # [61:65] f32
        type: f4
      - id: clock_freq_bias        # [65:69] f32 m/s (F3 FreqBias)
        type: f4
      - id: clock_freq_unc         # [69:73] f32 m/s (F3 FreqUnc)
        type: f4
      - id: frequency_source       # [73] u8
        type: u1
      - id: cdma_clock_info_0      # [74:78] u32
        type: u4
      - id: cdma_clock_info_1      # [78:82] u32
        type: u4
      - id: cdma_clock_info_2      # [82:86] u32
        type: u4
      - id: cdma_clock_info_3      # [86:90] u32
        type: u4
      - id: cdma_clock_info_4      # [90:94] u32
        type: u4
      - id: source                 # [94] u8
        type: u1
      - id: slots
        type:
          switch-on: reason
          cases:
            0: slots_109
            1: slots_112
            _: slots_unknown
  slots_109:
    doc: Whole 109 B slots to the end (1839 B records carry 16).
    seq:
      - id: svs
        type: sv_109
        repeat: eos
  slots_112:
    doc: The fixed 24 x 112 B slots, then any surplus (empty on every fixture).
    seq:
      - id: svs
        type: sv_112
        repeat: expr
        repeat-expr: 24
      - id: trailing
        size-eos: true
  slots_unknown:
    seq:
      - id: raw
        size-eos: true
  sv_109:
    seq:
      - id: sv_id                     # [0:2]   u16 per-constellation encoding
        type: u2
      - id: glo_frequency_index       # [2]     s8
        type: s1
      - id: observation_state         # [3:7]   u32
        type: u4
      - id: observations              # [7]
        type: u1
      - id: good_observations         # [8]
        type: u1
      - id: filter_stages             # [9]
        type: u1
      - id: predetect_interval        # [10]
        type: u1
      - id: cycle_slip_count          # [11]
        type: u1
      - id: postdetections            # [12:14] u16
        type: u2
      - id: measurement_status        # [14:18] u32
        type: u4
      - id: measurement_status2       # [18:22] u32
        type: u4
      - id: carrier_noise             # [22:24] u16 C/N0 (enrichment x0.01 dB-Hz)
        type: u2
      - id: rf_loss                   # [24:26] u16
        type: u2
      - id: latency                   # [26:28] s16
        type: s2
      - id: filtered_meas_fraction    # [28:32] f32
        type: f4
      - id: filtered_meas_integral    # [32:36] u32 SV transmit ms
        type: u4
      - id: filtered_time_unc         # [36:40] f32
        type: f4
      - id: filtered_speed            # [40:44] f32
        type: f4
      - id: filtered_speed_unc        # [44:48] f32
        type: f4
      - id: unfiltered_meas_fraction  # [48:52] f32
        type: f4
      - id: unfiltered_meas_integral  # [52:56] u32
        type: u4
      - id: unfiltered_time_unc       # [56:60] f32
        type: f4
      - id: unfiltered_speed          # [60:64] f32
        type: f4
      - id: unfiltered_speed_unc      # [64:68] f32
        type: f4
      - id: multipath_estimate_valid  # [68]
        type: u1
      - id: multipath_estimate        # [69:73] u32
        type: u4
      - id: direction_valid           # [73] the byte before azimuth
        type: u1
      - id: azimuth                   # [74:78] f32 rad
        type: f4
      - id: elevation                 # [78:82] f32 rad
        type: f4
      - id: doppler_acceleration      # [82:86] f32
        type: f4
      - id: fine_speed                # [86:90] f32
        type: f4
      - id: fine_speed_unc            # [90:94] f32
        type: f4
      - id: carrier_phase             # [94:102] u64
        type: u8
      - id: f_count                   # [102:106] u32
        type: u4
      - id: parity_error_count        # [106:108] u16
        type: u2
      - id: good_parity               # [108]
        type: u1
  sv_112:
    doc: The 109 B slot plus 3 bytes between multipath_estimate and direction_valid.
    seq:
      - id: sv_id                     # [0:2]
        type: u2
      - id: glo_frequency_index       # [2]
        type: s1
      - id: observation_state         # [3:7]
        type: u4
      - id: observations              # [7]
        type: u1
      - id: good_observations         # [8]
        type: u1
      - id: filter_stages             # [9]
        type: u1
      - id: predetect_interval        # [10]
        type: u1
      - id: cycle_slip_count          # [11]
        type: u1
      - id: postdetections            # [12:14]
        type: u2
      - id: measurement_status        # [14:18]
        type: u4
      - id: measurement_status2       # [18:22]
        type: u4
      - id: carrier_noise             # [22:24]
        type: u2
      - id: rf_loss                   # [24:26]
        type: u2
      - id: latency                   # [26:28]
        type: s2
      - id: filtered_meas_fraction    # [28:32]
        type: f4
      - id: filtered_meas_integral    # [32:36]
        type: u4
      - id: filtered_time_unc         # [36:40]
        type: f4
      - id: filtered_speed            # [40:44]
        type: f4
      - id: filtered_speed_unc        # [44:48]
        type: f4
      - id: unfiltered_meas_fraction  # [48:52]
        type: f4
      - id: unfiltered_meas_integral  # [52:56]
        type: u4
      - id: unfiltered_time_unc       # [56:60]
        type: f4
      - id: unfiltered_speed          # [60:64]
        type: f4
      - id: unfiltered_speed_unc      # [64:68]
        type: f4
      - id: multipath_estimate_valid  # [68]
        type: u1
      - id: multipath_estimate        # [69:73]
        type: u4
      - id: reserved_v2               # [73:76] 00 00 00 on every populated slot seen; F3 silent
        size: 3
      - id: direction_valid           # [76] the byte before azimuth, as in sv_109
        type: u1
      - id: azimuth                   # [77:81]
        type: f4
      - id: elevation                 # [81:85]
        type: f4
      - id: doppler_acceleration      # [85:89]
        type: f4
      - id: fine_speed                # [89:93]
        type: f4
      - id: fine_speed_unc            # [93:97]
        type: f4
      - id: carrier_phase             # [97:105]
        type: u8
      - id: f_count                   # [105:109]
        type: u4
      - id: parity_error_count        # [109:111]
        type: u2
      - id: good_parity               # [111]
        type: u1
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x02: {f3: bound, verdict: ground, fixtures: 3}
