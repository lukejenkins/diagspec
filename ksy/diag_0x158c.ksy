# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x158C - GNSS per-constellation RF signal statistics
# (LOG_GNSS_RF_STATS). Layout only. Source of truth; do not
# hand-edit generated/.
#
# A FIXED-STRUCT code (the 0x1476 idiom): diaggrok's `_RF_STATS_FMT`
# (`<BBBBBBBBBiiII16sB7s`) is a flat 49-byte little-endian record emitted once
# per (constellation, band) slot. Every field is at a compile-time-fixed
# offset - no dispatch, no instances, no arrays. diaggrok returns ONE
# Diag0x158C dataclass, so the whole exposed scalar set diffs through the
# single harness field_map.
#
# SIGNEDNESS (the diff hinges on it): metric_a/metric_b are struct `i` (s4) -
# metric_a carries a -56 inactive-band sentinel, so they MUST be s4, not u4.
# metric_c/metric_d are struct `I` (u4). version/sub_version/seq_num/flags are
# u1 (need `(int)` in the C++ dump so they print as numbers, not chars).
#
# RAW_FIELDS (9) = the diaggrok-diffed on-wire fields: version, sub_version,
# seq_num, metric_a, metric_b, metric_c, metric_d, reserved2, flags. The eight
# scalars are pure ints (NO floats -> immune to the 0x1480 C++->json.loads NaN/inf
# hazard); reserved2 is a 16-byte array diffed as list[int] (`_norm(bytes)`).
#
# ⭐ reserved2 IS the point of the probe: the Kaitai layout audit caught
# diaggrok unpacking [25:41] into a throwaway `_zeros` and DISCARDING it, even
# though it carries four live LE u32 on MC7455/MDM9x30 (0x607c/0xa785/0x7943/
# 0x91f0 in the committed mc7455 fixture; all-zero on modern silicon). The audit
# DROVE THE DIAGGROK FIX (parser v6: `reserved2` bytes field + to_dict hex), and
# the region is now MODELLED here as a named field + brought into the 3-way diff
# so the formerly-lost data is verified. Semantics TBD (likely a legacy second
# metric quartet) - a raw byte field, not interpreted, to avoid over-claiming.
#
# ENRICHMENT PUNT (semantics, out of the raw-field diff):
#   - constellation: a seq_num -> name TABLE lookup (_SEQ_CONSTELLATION). A
#     table lookup is enrichment, not layout (the 0x1d20 cells[] family rule).
#     The seq->name map is also chipset-dependent (MC7455 MDM9x30 uses a
#     different encoding), reinforcing that it is semantics the .ksy must not
#     bake in.
#   - active: a DERIVED boolean (metric_a != -56 sentinel), not an on-wire
#     field.
#   - log_time: supplied by the DIAG framing layer, not the 49B payload.
#
# RESERVED REGIONS still out of the diff (modelled for offset closure, no
# diaggrok attr): reserved0 [2:5], reserved1 [6:9], reserved3a [42:45] and
# reserved3b [46:49] - zero on every corpus record. (reserved2 USED to be here;
# it is now exposed + diffed, per the audit above.)
#
# BYTE 45. The old `reserved3` [42:49] hid one live byte. The corpus
# sidecars put byte 45 non-zero on 521,651 of 8,524,506 v0x01 records, and a
# record walk shows it equals flags & 1 (flags 0x01 / 0x03 -> 1, 0x02 -> 0). F3's
# VADC conversion print names the four metrics but no field that varies with
# it, and no 0x60 event is ADC-related, so it is `aux_b45_raw`: raw, not named.
# diaggrok exposes it under the same name, and it is in the diff.
#
# VERSION PIN. `switch-on: version` lists 0x01 only: diaggrok's gate,
# and 8,526,520 of 8,526,521 sidecar records. The other one is a 1-byte "0x04"
# record in a capture the scanner flags as polluted, a misframe and not a wire
# version. Any other byte 0 parses as `unknown_version` with its bytes kept.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x158c.py::
# parse_0x158c) over the two committed cross-generation .bin fixtures
# (em7511/MDM9250 GPS + mc7455/MDM9x30 GPS). The byte map closes exactly at 49.
meta:
  id: diag_0x158c
  title: DIAG log 0x158C - GNSS per-constellation RF statistics
  license: Apache-2.0
  endian: le
seq:
  - id: version       # [0]  u1  envelope version - invariant 0x01 (1.09M records)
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
      - id: sub_version   # [1]  u1  sub-version - invariant 0x01
        type: u1
      - id: reserved0     # [2:5]  3 discarded bytes
        size: 3
      - id: seq_num       # [5]  u1  constellation/band slot index (1=GPS, 4=Galileo, ...)
        type: u1
      - id: reserved1     # [6:9]  3 discarded bytes
        size: 3
      - id: metric_a      # [9:13]  s4  primary RF measurement (-56 = inactive-band sentinel)
        type: s4
      - id: metric_b      # [13:17] s4  secondary RF measurement
        type: s4
      - id: metric_c      # [17:21] u4  ~= metric_b x 28.61 (fixed-point RF accumulator ratio)
        type: u4
      - id: metric_d      # [21:25] u4  ~= metric_b x 0.441
        type: u4
      - id: reserved2     # [25:41] 16 bytes - EXPOSED + diffed: 0 on modern
        size: 16          #   silicon, 4x live LE u32 on MC7455/MDM9x30. diaggrok v6
                          #   now surfaces this (was discarded); semantics TBD.
      - id: flags         # [41] u1  state-dependent {0x01, 0x02, 0x03} - NOT invariant
        type: u1
      - id: reserved3a    # [42:45] 3 bytes, zero corpus-wide
        size: 3
      - id: aux_b45_raw   # [45] u1  RAW, live: equals flags & 1; F3 silent
        type: u1
      - id: reserved3b    # [46:49] 3 bytes, zero corpus-wide
        size: 3
  unknown_version:
    seq:
      - id: raw
        size-eos: true
