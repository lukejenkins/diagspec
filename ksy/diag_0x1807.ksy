# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1807 - GNSS position-engine multiplexed measurement log.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: byte[0] `version` selects
# a `record` behind `switch-on`, byte[2] `subtype` selects one of four FORMS
# behind a second `switch-on`, every byte is a sequential seq field, and there
# are no pos: instances. (The log constant says LTE ML1; diaggrok v5 grounds the
# subsystem as the GNSS position engine: the records' GPS time is the exact
# GPS ms-of-week argument of co-emitted nf_navsolution / ple_proc F3.)
#
# --- DISPATCH: what diaggrok's parse_0x1807 does, read sequentially ---
# diaggrok gates byte[0] on its enum {01,03,04,05,06,09,0a,0b}, dispatches on
# byte[2], and declines a (version, subtype, size) outside its table (see the
# divergence note below). The version changes one thing in this layout, the
# subtype-1 header length (59 B on 0x04, 48 B on every other version). So every
# enum version maps to the same `record`, which takes `version` as a param and
# passes it to `large_type1`. Versions outside the enum land in
# `unknown_version` and subtypes outside {1,2,3,4} in `unknown_subtype`, both
# keeping their bytes, where diaggrok declines. The corpus (3,626,034 records)
# pairs (version, subtype) as below; the spec does not restrict the pairing,
# it only lays the bytes out. v05 medium is the one pairing with no committed
# fixture.
#
#   subtype form          sizes (B)            versions
#   4       heartbeat     40                   01, 0b
#   3       medium        248 / 284 / 368      03, 04, 05, 0b
#   1       large_type1   2021 / 2708 / 2828   04 (59 B header), 05, 0b
#   2       fine_type2    1767 .. 3095         05, 06, 09, 0a, 0b
#
#   [0] version  [1] subtag (0x03 MDM9x30, else 0x04)  [2] subtype
#   [3:5] valid_len (the live data ends at 13 + valid_len; 4 on medium)  -- the
#   record prefix, every form
#
#   heartbeat   [5:9] tick_ms (GPS ms-of-week)  [9:13] reserved_9
#               [13:21] sys_time_a  [21:24] marker_a  [24:32] sys_time_b
#               [32:36] marker_b  [36:40] hb_trailer_f (f32)  [40:] trailing
#   medium      [5:13] ts0_gps_ms  [13:17] local_ms_ctr  [17:19] gps_week
#               [19:23] gps_ms_of_week  [23:27] medium_word_23  [27:31] medium_b27_raw
#               [31] medium_fmt_b31  [32] medium_fmt_b32  [33:] body_raw (f32 lanes
#               + tail; receiver ECEF position, 3 x f64 at record byte 176 /
#               212 / 292 by size)
#   large_type1 [5:13] ts0  [13:21] ts1  [21:29] ts2 (_gps_ms)  [29] phase_flag
#               [30] fmt_b30  [31] fw_fmt_flag  [32:hdr] hdr_tail_raw
#               (16 B; 27 B on v04)  [hdr:] rows_raw (a fixed block
#               to byte 713, then rows: u8 id, receiver ECEF position 3 x f64,
#               f32 lanes)
#   fine_type2  [5:13] ts0  [13:21] ts1  [21:29] ts2  [29:] cells_raw
#               (a fixed block to byte 155 / 158 / 300 / 279 / 313 on v05 /
#               06 / 09 / 0a / 0b, then 26 B cells, one per satellite signal)
#
# --- THE DIAGGROK GAP THIS LAYOUT CLOSED (the ⭐ rule: a layout exists to improve the diaggrok parser) ---
# diaggrok v5's docstring said "every payload byte is represented", but read
# sequentially three spans were on no dataclass field: subtype-3 [17:33],
# subtype-1 [30] and [32:hdr], heartbeat [9:13]. diaggrok v6 surfaces the live
# ones. Corpus walk (604 sessions, 3,626,034 records; numbers in the commit):
#   * subtype-3 [17:33] is all zero (4,216 of 602,156 records) or populated:
#     [17:19] gps_week / [19:23] gps_ms_of_week are the GPS time again, as week
#     + ms-of-week (gps_week * 604800000 + gps_ms_of_week == ts0_gps_ms on
#     597,937 records); [23:27] medium_word_23 (u32, unlabelled); [27:31]
#     medium_b27_raw, zero on v03 / v04 / v05 and 01 00 00 00 on 1,166 of
#     19,103 v0b records (the committed _b27set fixture is one); [31]
#     medium_fmt_b31; [32] medium_fmt_b32.
#   * subtype-1 [30] fmt_b30 and [32:hdr] hdr_tail_raw (raw, unlabelled).
#   * heartbeat [9:13] is zero on all 137,560 corpus heartbeats: modelled here
#     as reserved_9 and pinned zero, not exposed.
#
# --- DIFF SEAM (the equivalence registry) ---
# One Variant per (version, subtype) profile with a committed fixture (13),
# each diffing the record prefix plus its form's fields through
# `body.<prefix field>` / `body.form.<field>` paths (equivalence.resolve_path);
# one C++ dump per form.
#
# --- DELIBERATE DIVERGENCE FROM DIAGGROK (pinned in the per-version test) ---
# diaggrok also declines a record whose length is not attested for its (version,
# subtype): heartbeat 40; medium 248 (v03) / 284 (v04) / 368 (v05, v0b); large
# 2021 (v04) / 2708, 2828 (v05) / 2828 (v0b); fine 1767 (v05) / 1900 (v06) / 2614
# (v09) / 2593, 2905 (v0a) / 2939, 3095 (v0b). It also declines a large or fine
# record whose 13 + valid_len is past the end. That is a table, not a structure: the spec
# accepts any record holding its form's fixed fields (heartbeat 40 B, medium
# 33 B, large 48 / 59 B, fine 29 B), so it refuses only where diaggrok declines.
#
# --- ENRICHMENT PUNTS (layout here, out of the diff) ---
# The measurement arrays are diaggrok's nested decode of one raw tail each:
# subtype-1 `pre_rows_raw` ([48:149] on the 2828 B records, else empty) +
# `meas_rows` (u8 row_flag + f32 lanes; stride 109 on v04, 133 at 2708 B, 141 at
# 2828 B; count from the length) + `array_trailer` (empty) = rows_raw; subtype-2
# `preamble` + 26 B `fine_cells` (cells END-aligned, so the split needs the
# length) = cells_raw; subtype-3 `medium_body` f32 lanes + `medium_tail` =
# body_raw. The per-version test pins each concatenation. payload_size (= len),
# num_populated and valid_entries are whole-record aggregates (the 0x1d20 data_density rule).
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x1807.py)
# over the 18 committed real lte_ml1_1807_*.bin captures (all 8 versions, all 4
# subtypes). The large and medium records carry the receiver position (row byte 1;
# record byte 176 / 212 / 292), so those captures are not for a public tree.
meta:
  id: diag_0x1807
  title: DIAG log 0x1807 - GNSS position-engine multiplexed measurement log
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] format enum {01,03,04,05,06,09,0a,0b}
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: record(version)
        0x03: record(version)
        0x04: record(version)
        0x05: record(version)
        0x06: record(version)
        0x09: record(version)
        0x0a: record(version)
        0x0b: record(version)
        _: unknown_version
types:
  record:
    doc: The record prefix every form shares, then the form selected by subtype.
    params:
      - id: version        # the root version byte; only large_type1 reads it
        type: u1
    seq:
      - id: subtag         # [1] minor header tag: 0x03 on MDM9x30, 0x04 elsewhere
        type: u1
      - id: subtype        # [2] the form discriminator {1,2,3,4}
        type: u1
      - id: valid_len      # [3:5] live data ends at 13 + this (27 heartbeat); const 4 on medium
        type: u2
      - id: form
        type:
          switch-on: subtype
          cases:
            1: large_type1(version)
            2: fine_type2
            3: medium
            4: heartbeat
            _: unknown_subtype
  heartbeat:
    doc: subtype 4, 40 B. No GPS-time header; its own fixed fields.
    seq:
      - id: tick_ms        # [5:9] GPS ms-of-week, +1000 per record
        type: u4
      - id: reserved_9     # [9:13] zero on all 137,560 corpus heartbeats (not on the dataclass)
        size: 4
      - id: sys_time_a     # [13:21]
        type: u8
      - id: marker_a       # [21:24] raw, varies in ~14.5% of records
        size: 3
      - id: sys_time_b     # [24:32] == sys_time_a in ~99.7% of records
        type: u8
      - id: marker_b       # [32:36] raw
        size: 4
      - id: hb_trailer_f   # [36:40] f32 trailing word
        type: f4
      - id: trailing       # [40:] diaggrok declines a longer heartbeat
        size-eos: true
  medium:
    doc: subtype 3 (248 / 284 / 368 B). GPS-time header, then the f32 body.
    seq:
      - id: ts0_gps_ms     # [5:13] GPS time, ms since 1980-01-06
        type: u8
      - id: local_ms_ctr   # [13:17] local +1000 per record ms counter
        type: u4
      - id: gps_week       # [17:19] ts0_gps_ms // 604800000 (diaggrok v6)
        type: u2
      - id: gps_ms_of_week # [19:23] ts0_gps_ms % 604800000 (diaggrok v6)
        type: u4
      - id: medium_word_23 # [23:27] u32, local_ms_ctr's magnitude, unlabelled (diaggrok v6)
        type: u4
      - id: medium_b27_raw # [27:31] raw; 01 00 00 00 on some SDX62/65 records (diaggrok v6)
        size: 4
      - id: medium_fmt_b31 # [31] (diaggrok v6)
        type: u1
      - id: medium_fmt_b32 # [32] per-capture constant (diaggrok v6)
        type: u1
      - id: body_raw       # [33:] diaggrok medium_body (f32 lanes) + medium_tail
        size-eos: true
  large_type1:
    doc: subtype 1. GPS-time header, the fmt bytes, then count x stride rows.
    params:
      - id: version
        type: u1
    seq:
      - id: ts0_gps_ms     # [5:13] newest GPS time
        type: u8
      - id: ts1_gps_ms     # [13:21] oldest
        type: u8
      - id: ts2_gps_ms     # [21:29] middle
        type: u8
      - id: phase_flag     # [29] 0x01 when ts0 > ts2, 0x03 when ts0 == ts2
        type: u1
      - id: fmt_b30        # [30] (diaggrok v6)
        type: u1
      - id: fw_fmt_flag    # [31] 0x01, or 0x0a on some em9190 / rm520ngl firmware
        type: u1
      - id: hdr_tail_raw   # [32:hdr] the header's rest, raw (diaggrok v6); hdr 59 on v04, else 48
        size: 'version == 4 ? 27 : 16'
      - id: rows_raw       # [hdr:] diaggrok pre_rows_raw + meas_rows + array_trailer
        size-eos: true
  fine_type2:
    doc: subtype 2. GPS-time header, then the END-aligned 26 B cell lattice.
    seq:
      - id: ts0_gps_ms     # [5:13]
        type: u8
      - id: ts1_gps_ms     # [13:21]
        type: u8
      - id: ts2_gps_ms     # [21:29]
        type: u8
      - id: cells_raw      # [29:] diaggrok preamble + fine_cells
        size-eos: true
  unknown_subtype:
    seq:
      - id: raw
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 4}
  0x03: {f3: bound, verdict: ground, fixtures: 1}
  0x04: {f3: bound, verdict: ground, fixtures: 2}
  0x05: {f3: bound, verdict: ground, fixtures: 2}
  0x06: {f3: bound, verdict: ground, fixtures: 1}
  0x09: {f3: bound, verdict: ground, fixtures: 1}
  0x0a: {f3: bound, verdict: ground, fixtures: 1}
  0x0b: {f3: bound, verdict: ground, fixtures: 6}
