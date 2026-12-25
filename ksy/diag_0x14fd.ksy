# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x14FD - GNSS data report: Terrestrial Location Engine (TLE)
# serving-cell records. Layout only. Source of truth; do NOT hand-edit
# generated/.
#
# Per-version profile, see docs/ksy-profile.md: byte[0] `version` selects one
# of THREE layouts that share only the log code (diaggrok parsers/diag_0x14fd.py
# carries the full grounding for every named field):
#
#   * version=0x01 -> 194 B MDM9615 (Sierra EM7355) ancestor of v0x03: three more
#     single-byte cuts. Identity is byte-identical; the cell position sits at 84,
#     the aux lat/lon quartet (v0x08's order and encoding, first populated here)
#     at 152, the aux time at 174.
#   * version=0x08 -> 218 B serving-cell record (SDX20 / MDM9x07 / MDM9x30 era):
#     cell identity, a GPS-time <-> slow-clock anchor, the cell's LEARNED
#     (cell-database) position, two auxiliary positions and an aux time.
#   * version=0x03 -> 197 B MDM9625 ancestor of v0x08: the same record with three
#     cuts (2 + 8 + 11 B). Identity is byte-identical; the cell position and the
#     aux time sit 2 / 10 B earlier.
#   * version=0x0a -> 391 B (SDX55..SDX72) / 390 B (SDX24, SDX50M): the GNSS fix
#     handed to the TLE, tagged with its serving cell. A different struct.
#
# v0x08, v0x03 and v0x01 share `cell_head` ([1:38]: state, MCC/MNC/TAC, RAT, cell id
# and the RAT-specific [30:38], an in-bytes switch on `rat`: 3 LTE pci/earfcn
# u32 pair, 1 GSM arfcn/bsic/band, anything else raw), `cell_pos` (20 B) and
# `aux_time` (7 B).
#
# EVERY BYTE IS A NAMED SEQ FIELD. Runs diaggrok does not name are `raw_<off>`
# (absolute payload offset), surfaced raw by diaggrok v8 in its `raw` dict and in
# the diff: F3 confirms the TLE subsystem on every version but carries no
# per-field label for them (an F3 grep: velocity-unc / reliability
# silent), so they stay un-named (the 0x1807 marker_a/marker_b rule). Before v8,
# diaggrok held them only in `body_raw`, which to_dict() never emitted: v0x08
# raw_51 (a signed +/-0.5 ms residual), raw_38 / raw_78 / raw_173 / raw_209 and
# v0x0a raw_69 / raw_77 / raw_87 are live on the committed fixtures. The two
# runs that are zero corpus-wide (cell_head reserved_16, v0x0a reserved_13) are
# `reserved_*`, pinned zero by tests/test_diag_0x14fd_per_version.py.
#
# LENGTH-ONLY DIVERGENCE (v0x0a 390 B vs 391 B): the 390 B form drops one byte
# at [112:114], so everything after it sits 1 B earlier (the 02 01 marker is at
# [113:115] instead of [114:116], the tail word at [382:] instead of [383:]).
# Corpus walk: 19/19 non-empty 390 B and 3,627/3,627 non-empty
# 391 B records. On an all-zero no-fix record nothing in the bytes tells the two
# apart, so no in-bytes switch exists: [0:112] is modelled (identical in both)
# and the rest is one raw `tail_112` (the 0x1874 v11 type-6 precedent). The
# per-version test pins that the fork is confined to `tail_112`.
#
# ENRICHMENT PUNT (modelled, out of RAW_FIELDS): v0x0a speed_mps / heading_rad /
# leap_seconds - diaggrok exposes them only when their fix_valid_mask bit is set
# (None otherwise), a semantic gate; the per-version test pins "None iff the bit
# is clear, else equal". Lat/lon scaling (v0x08 / v0x03 i32 * 180|360 / 2^32),
# the *_valid flags and the per-RAT to_dict() selection are diaggrok-side.
meta:
  id: diag_0x14fd
  title: DIAG log 0x14FD - GNSS Terrestrial Location Engine serving-cell report
  license: Apache-2.0
  endian: le
seq:
  - id: version           # [0] Layer-1 gate: 0x08 (218 B) / 0x03 (197 B) / 0x01 (194 B) / 0x0a (390|391 B)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x08: v08
        0x03: v03
        0x01: v01
        0x0a: v0a
        _: unknown_version
types:
  cell_head:
    doc: "[1:38] of v0x08, v0x03 and v0x01 - byte-identical in all three."
    seq:
      - id: state             # [1] RF/session-state discriminator (0x05 / 0x02 / 0x01 / 0x03)
        type: u1
      - id: byte2             # [2] unknown; copied at v0x08 [40] / v0x03 [38]
        type: u1
      - id: byte3             # [3] 0x00
        type: u1
      - id: mcc               # [4:6]
        type: u2
      - id: mnc               # [6:8]
        type: u2
      - id: tac_lac           # [8:10] TAC (LTE) / LAC (GSM)
        type: u2
      - id: rat               # [10] 1 = GSM, 3 = LTE; selects rat_body
        type: u1
      - id: raw_11            # [11] 0x07 in every corpus record (raw)
        size: 1
      - id: cell_id           # [12:16] ECI (LTE) / cell id (GSM)
        type: u4
      - id: reserved_16       # [16:26] zero corpus-wide
        size: 10
      - id: raw_26            # [26:30] u32 == 220 in every record (raw)
        size: 4
      - id: rat_body          # [30:38]
        type:
          switch-on: rat
          cases:
            3: lte_cell
            1: gsm_cell
            _: rat_raw
  lte_cell:
    seq:
      - id: pci               # [30:34]
        type: u4
      - id: earfcn            # [34:38] u32: Band-66/71 values exceed 65535
        type: u4
  gsm_cell:
    seq:
      - id: arfcn             # [30:32]
        type: u2
      - id: bsic              # [32]
        type: u1
      - id: gsm_band          # [33]
        type: u1
      - id: raw_34            # [34:38] not decoded on GSM records
        size: 4
  rat_raw:
    seq:
      - id: raw_30            # [30:38] unrecognised RAT: kept, not guessed
        size: 8
  cell_pos:
    doc: Serving-cell position from the TLM cell database (v0x08 [88:108], v0x03 [86:106], v0x01 [84:104]).
    seq:
      - id: lat_raw           # +0 i32, LSB = 180 / 2^32 deg (diaggrok cell_lat_deg)
        type: s4
      - id: lon_raw           # +4 i32, LSB = 360 / 2^32 deg (diaggrok cell_lon_deg)
        type: s4
      - id: alt_m             # +8
        type: s2
      - id: raw_10            # +10 uncertainty-like, not a function of the printed Punc alone (raw)
        size: 3
      - id: time_type         # +13 1 = GPS ms-of-week, 2 = modem ms tick, 0 = no time
        type: u1
      - id: time_ms           # +14
        type: u4
      - id: gps_week          # +18
        type: u2
  aux_time:
    doc: Aux time (v0x08 [187:194], v0x03 [177:184], v0x01 [174:181]).
    seq:
      - id: time_type         # +0 1 = GPS ms-of-week, 2 = modem ms tick
        type: u1
      - id: time_ms           # +1
        type: u4
      - id: gps_week          # +5
        type: u2
  v08:
    doc: 218 B serving-cell record (version byte + 217 B).
    seq:
      - id: head              # [1:38]
        type: cell_head
      - id: raw_38            # [38:45] [38] live, [40] = byte2, [42] 0x04|0x44, [43:45] small u16 | 0xffff
        size: 7
      - id: time_anchor_gps_ms      # [45:49]
        type: u4
      - id: time_anchor_gps_week    # [49:51]
        type: u2
      - id: raw_51            # [51:55] i32-shaped, within +/-500,000 when the anchor is valid (raw)
        size: 4
      - id: time_anchor_unc_ns      # [55:59]
        type: u4
      - id: raw_59            # [59:74]
        size: 15
      - id: time_anchor_slow_clock  # [74:78] 32.768 kHz tick count
        type: u4
      - id: raw_78            # [78:88]
        size: 10
      - id: cell_pos          # [88:108]
        type: cell_pos
      - id: raw_108           # [108:157] incl. a byte2 copy at [112] (99.9 %)
        size: 49
      - id: aux1_lat_raw      # [157:161] i32, cell_pos encoding
        type: s4
      - id: aux2_lat_raw      # [161:165]
        type: s4
      - id: aux1_lon_raw      # [165:169]
        type: s4
      - id: aux2_lon_raw      # [169:173]
        type: s4
      - id: raw_173           # [173:187]
        size: 14
      - id: aux_time          # [187:194]
        type: aux_time
      - id: raw_194           # [194:207] [196:198] 0xffff, [198] live
        size: 13
      - id: aux_tac_lac       # [207:209] == tac_lac in 56,206 / 56,221
        type: u2
      - id: raw_209           # [209:218] [209] == 1 iff state 0x05; [212:214] 0xffff
        size: 9
      - id: trailing          # empty on every corpus record; diaggrok accepts a longer payload
        size-eos: true
  v03:
    doc: 197 B MDM9625 record (version byte + 196 B).
    seq:
      - id: head              # [1:38]
        type: cell_head
      - id: raw_38            # [38:43] [38] = byte2, [40] 0x04, [41:43] 0xffff
        size: 5
      - id: raw_43            # [43:84] Block A at v0x08 -2: zero in every record, offsets unverified
        size: 41
      - id: raw_84            # [84:86] 0x0001 with a cell position, 0xffff without
        size: 2
      - id: cell_pos          # [86:106]
        type: cell_pos
      - id: raw_106           # [106:173] holds the 8 B cut; aux lat/lon slots never populated
        size: 67
      - id: raw_173           # [173:177] v0x08 [183:187]
        size: 4
      - id: aux_time          # [177:184]
        type: aux_time
      - id: raw_184           # [184:197] [186:188] 0xffff
        size: 13
      - id: trailing          # empty on every corpus record
        size-eos: true
  v01:
    doc: 194 B MDM9615 record (version byte + 193 B), diaggrok v9.
    seq:
      - id: head              # [1:38]
        type: cell_head
      - id: raw_38            # [38:42] [38] = byte2, [39] 0, [40:42] 0xffff (v0x03's 0x04 byte is cut)
        size: 4
      - id: raw_42            # [42:82] Block A: zero in every record, offsets unverified (one cut inside)
        size: 40
      - id: raw_82            # [82:84] u16 1 / 2 / 4, a function of byte2 (v0x03 [84:86])
        size: 2
      - id: cell_pos          # [84:104]
        type: cell_pos
      - id: raw_104           # [104:152] [108] = byte2 copy, [110:112] 0xffff
        size: 48
      - id: aux1_lat_raw      # [152:156] i32, cell_pos encoding; == the cell position when populated
        type: s4
      - id: aux2_lat_raw      # [156:160]
        type: s4
      - id: aux1_lon_raw      # [160:164]
        type: s4
      - id: aux2_lon_raw      # [164:168]
        type: s4
      - id: raw_168           # [168:174] [168] == 1 iff the aux slots are populated
        size: 6
      - id: aux_time          # [174:181]
        type: aux_time
      - id: raw_181           # [181:194] [183:185] 0xffff, [185] 9 with aux else 1
        size: 13
      - id: trailing          # empty on every corpus record
        size-eos: true
  v0a:
    doc: 391 B / 390 B fix-tagged serving-cell record (version byte + 390 | 389 B).
    seq:
      - id: state             # [1]
        type: u1
      - id: mcc               # [2:4] (diaggrok byte2 / byte3 are its two bytes)
        type: u2
      - id: mnc               # [4:6]
        type: u2
      - id: tac_lac           # [6:8]
        type: u2
      - id: cell_id           # [8:12] ECI
        type: u4
      - id: raw_12            # [12] 0x04 in every record (the RAT byte of event 1947)
        size: 1
      - id: reserved_13       # [13:35] zero corpus-wide
        size: 22
      - id: pci               # [35:37]
        type: u2
      - id: raw_37            # [37:39] == tac_lac (raw copy)
        size: 2
      - id: earfcn            # [39:43]
        type: u4
      - id: latitude_deg      # [43:47]
        type: f4
      - id: longitude_deg     # [47:51]
        type: f4
      - id: altitude_m        # [51:55]
        type: f4
      - id: hor_unc_m         # [55:59]
        type: f4
      - id: vert_unc_m        # [59:63]
        type: f4
      - id: fix_valid_mask    # [63] bit0 position, bit1 velocity, bit2 time/leap
        type: u1
      - id: raw_64            # [64]
        size: 1
      - id: speed_mps         # [65:69] f32 (enrichment: diaggrok exposes it iff bit1)
        type: f4
      - id: raw_69            # [69:73] speed-unc-shaped f32 (raw)
        size: 4
      - id: heading_rad       # [73:77] f32 (enrichment: iff bit1)
        type: f4
      - id: raw_77            # [77:81] heading-unc-shaped f32 (raw)
        size: 4
      - id: fix_gps_week      # [81:83]
        type: u2
      - id: fix_gps_ms        # [83:87]
        type: u4
      - id: raw_87            # [87:89] 0/2/3/4 reliability-shaped pair (raw)
        size: 2
      - id: contrib_pct       # [89:103] per-source % split; sums to 100 iff position-valid
        size: 14
      - id: leap_seconds      # [103] (enrichment: iff bit2)
        type: u1
      - id: raw_104           # [104:112] [105] == 1 with bit2; [106:112] copy of fix_gps_ms / _week
        size: 8
      - id: tail_112          # [112:] 279 B (391 B form) / 278 B (390 B form): the length-only fork
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 2}
  0x03: {f3: bound, verdict: ground, fixtures: 2}
  0x08: {f3: bound, verdict: ground, fixtures: 2}
  0x0a: {f3: bound, verdict: ground, fixtures: 4}
