# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x158C - PMIC ADC conversion result (LOG_XO_ADC).
# Layout only. Source of truth; do not hand-edit generated/.
#
# A FIXED-STRUCT code (the 0x1476 idiom): one flat 49-byte little-endian record
# per ADC conversion. Every field is at a fixed offset - no dispatch past the
# version, no instances, no arrays. diaggrok (`_RECORD_FMT`) returns ONE
# Diag0x158C dataclass, so the whole record diffs through the harness field_map.
#
# NAMES. Until diaggrok v8 the fields carried a GNSS reading (seq_num, metric_a
# to metric_d, reserved2). The firmware's VADC conversion print names the result
# block, and the 16 bytes at +25 are the converter's four calibration reference
# codes: `percent` follows from `adc_code` and the first two exactly. See
# diaggrok parsers/diag_0x158c.py for the evidence.
#
# SIGNEDNESS (the diff hinges on it): physical and percent are s4. physical is
# negative on real records (-56 at the end of a thermistor table), so it MUST be
# s4. The rest are u4.
#
# WIDTHS. adc_channel, flags and cal_present were read as u1 followed by three
# zero bytes. They are u4 here and in diaggrok v8; the values are the same.
#
# RAW_FIELDS (13) = every field but the 3 zero bytes at +2. All are integers, so
# the 0x1480 C++->json.loads NaN/inf hazard does not apply. log_time comes from
# the DIAG framing layer, not the payload.
#
# VERSION PIN. `switch-on: version` lists 0x01 only: diaggrok's gate,
# and 8,526,520 of 8,526,521 sidecar records. The other one is a 1-byte "0x04"
# record in a capture the scanner flags as polluted, a misframe and not a wire
# version. Any other byte 0 parses as `unknown_version` with its bytes kept.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x158c.py::
# parse_0x158c) over the two committed cross-generation .bin fixtures (em7511:
# newer converter, no calibration block; mc7455: older converter, calibration
# block present). The byte map closes exactly at 49.
meta:
  id: diag_0x158c
  title: DIAG log 0x158C - PMIC ADC conversion result
  license: Apache-2.0
  endian: le
seq:
  - id: version       # [0]  u1  envelope version - invariant 0x01
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        _: unknown_version
types:
  v01:
    doc: The 49 B VADC record (incl. the version byte).
    seq:
      - id: sub_version       # [1]  u1  invariant 0x01
        type: u1
      - id: reserved0         # [2:5]  3 bytes, zero corpus-wide
        size: 3
      - id: adc_channel       # [5:9]  u4  ADC channel index, build-specific
        type: u4
      - id: physical          # [9:13]  s4  channel's own unit (degrees C, scaled C, mV)
        type: s4
      - id: percent           # [13:17] s4  fraction of full scale, x 65535
        type: s4
      - id: microvolts        # [17:21] u4  input voltage
        type: u4
      - id: adc_code          # [21:25] u4  raw converter code
        type: u4
      - id: ref_gnd_code      # [25:29] u4  calibration code for ground (0 = no block)
        type: u4
      - id: ref_vdd_code      # [29:33] u4  calibration code for full scale
        type: u4
      - id: ref_625mv_code    # [33:37] u4  calibration code for 0.625 V
        type: u4
      - id: ref_1250mv_code   # [37:41] u4  calibration code for 1.25 V
        type: u4
      - id: flags             # [41:45] u4  bit 0 = calibration block present; rest open
        type: u4
      - id: cal_present       # [45:49] u4  equals flags bit 0
        type: u4
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: confirm, fixtures: 3}
