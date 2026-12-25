# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1384 - GNSS NMEA-over-DIAG (LOG_CGPS_PDSM_EXT_STATUS_NMEA_REPORT_C).
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: one type per wire version
# behind `switch-on: version`, no pos: instances. byte[0] `version` selects one
# of TWO envelope layouts sharing this log code:
#   version 0x32 (v1, 208 B) - older Sierra shape (MC7455 / MC7700 /
#     EM7455). No fix_quality byte: client_id @[1:5], nmea_bitmap @[5:7],
#     nmea_length @[7], the 200 B NMEA body @[8:208].
#   version 0x02 (v2, 210 B) - every other chipset. v2 INSERTS two bytes
#     (fix_quality @[7] + a reserved zero @[8]) between the bitmap and the
#     length field, so nmea_length sits @[9] and the body @[10:210].
# The header prefix client_id / nmea_bitmap is identical across both versions;
# the inserted pair is the only layout difference. Any other version lands in
# `unknown_version` with its bytes kept (diaggrok declines it).
#
# The old flat spec read fix_quality as an `if: version != 0x32` positional
# instance (null on v1) and nmea_length through a `pos: version == 0x32 ? 7 : 9`
# ternary. Per version those are plain seq fields: v02 has fix_quality, v32 does
# not, and the registry diffs each version's own field set. diaggrok's
# `fix_quality = None` on v1 is pinned by tests/test_diag_0x1384_per_version.py.
#
# The NMEA body is a FIXED 200 B buffer on both versions (diaggrok: a record
# that does not hold the whole body is truncated and returns None; this spec
# raises). It is modelled as a sized byte array + `trailing` (size-eos), so a
# short record is a parse error and surplus bytes stay visible, instead of an
# end-of-stream test the profile has no form for. The body is a REUSED,
# non-zeroed firmware buffer: only nmea_length / the first CR, LF or NUL
# delimit the live sentence, and stale `$` characters follow it.
#
# ENRICHMENT PUNT: the sentence itself. diaggrok does NOT retain a fixed-offset
# raw body field - it SCANS for `$` from the body start (data.find), trims at
# the first CR/LF/NUL terminator, ASCII-decodes to `nmea_sentence`, splits off
# `nmea_talker`, then runs the full structured NMEA decode (GGA/RMC/GSV/GSA/
# VTG/GNS/GLL/DTM -> per-type dataclasses in `.parsed`). A terminator SCAN +
# string decode + sentence-field parse is all semantics, so it stays in
# diaggrok enrichment, out of the raw-field diff (the 0x1350 entries[] rule).
# The per-version test pins that `nmea_body` starts with the `$` of
# `nmea_sentence` on every committed fixture. client_id is firmware-baked
# vendor magic (0x0DA3/0x1389/0x2329/0xFFFFFFFF) - a plain u32 layout field,
# in the diff.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x1384.py::
# parse_0x1384) over the committed real nmea_*.bin captures (both versions;
# EG18-NA SDX20 V2, EG95-NA MDM9207, MC7455, MC7700, SimCom, RXM-G1).
meta:
  id: diag_0x1384
  title: DIAG log 0x1384 - GNSS PDSM extended-status NMEA report
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] envelope version {0x32 v1 / 0x02 v2} - dispatch key
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x32: v32
        0x02: v02
        _: unknown_version
types:
  v32:
    doc: 208 B envelope (version byte + 7 B header + 200 B NMEA body).
    seq:
      - id: client_id      # [1:5] u32 firmware-baked vendor magic (independent of version)
        type: u4
      - id: nmea_bitmap    # [5:7] u16 sentence-type selector bitmap
        type: u2
      - id: nmea_length    # [7] length of `$..*XX` + CRLF, inclusive
        type: u1
      - id: nmea_body      # [8:208] the fixed 200 B NMEA buffer (enrichment: see header)
        size: 200
      - id: trailing       # empty on every committed fixture; surplus stays visible
        size-eos: true
  v02:
    doc: 210 B envelope (version byte + 9 B header + 200 B NMEA body).
    seq:
      - id: client_id      # [1:5] u32 firmware-baked vendor magic (independent of version)
        type: u4
      - id: nmea_bitmap    # [5:7] u16 sentence-type selector bitmap (low 16 bits of the firmware nmea_type)
        type: u2
      - id: fix_quality    # [7] NMEA fix-quality enum 0..N (0 invalid, 1 GPS, 2 DGPS, 4 RTK, 5 float-RTK)
        type: u1
      - id: reserved       # [8] zero on every committed v2 fixture (diaggrok skips it)
        type: u1
      - id: nmea_length    # [9] length of `$..*XX` + CRLF, inclusive
        type: u1
      - id: nmea_body      # [10:210] the fixed 200 B NMEA buffer (enrichment: see header)
        size: 200
      - id: trailing       # empty on every committed fixture; surplus stays visible
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x02: {f3: bound, verdict: ground, fixtures: 12}
  0x32: {f3: bound, verdict: ground, fixtures: 4}
