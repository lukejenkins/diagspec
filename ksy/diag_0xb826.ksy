# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB826 - NR5G RRC Supported CA Combos. Layout only.
# Source of truth; do NOT hand-edit generated/.
#
# Not a UPER UE-capability blob: the modem's internal RF band-combination
# table, dumped as a paginated array of C structs (<= 100 combos per record).
#
#   [0]      version         byte[0] Layer-1 gate (switch-on below)
#   [1:4]    reserved_1      0x000000 on all 6,129 corpus records (every version)
#   [4:6]    total_combos    size of the whole table
#   [6:8]    start_index     index of this page's first combo (0, 100, 200 ...)
#   [8:10]   num_combos      combos in this page
#   [10]     table_kind      raw (3 EN-DC, 4 NR-CA, 1 mixed, 5 NR-only, 0 on v07/v09/v0a)
#   [11:]    num_combos x combo, then (v0d / v0e / v11) a num_combos-byte trailer
#
# Per-version profile (docs/ksy-profile.md): one type per layout regime behind
# `switch-on: version`. Five regimes over six wire versions, built from three
# combo heads and three band entries:
#
#   version     regime   combo head (band count)          entry  trailer
#   0x07        v07      4 B  (head[0] >> 1) & 0xF         10 B   no
#   0x09 0x0a   v09_v0a  13 B (head[3] >> 3) & 0xF         8 B    no
#   0x0d        v0d      13 B (head[3] >> 3) & 0xF         8 B    yes
#   0x0e        v0e      29 B (head[3] >> 3) & 0xF         8 B    yes
#   0x11        v11      29 B (head[3] >> 3) & 0xF         9 B    yes
#
# v0e (Orbic R562L5, diaggrok v10) is a hybrid of known parts: v11's 29 B head
# with v0d's 8 B entry and trailer. diaggrok v9 dropped all 24 corpus v0e
# records; the per-version audit of this spec admitted it (findings.md).
#
# EVERY BYTE IS A NAMED SEQ FIELD. The band count is a 4-bit field inside a
# head byte, so that byte is split into its bit runs (each run ends
# byte-aligned); the head bytes around it are raw. 8 B / 9 B entries (v09 v0a
# v0d v0e v11) split entry[1] / entry[2] into the grounded flags (band bit 8,
# NR RAT, DL bandwidth class, UL) and raw unlabelled bits; v07's 10 B entry is
# a u16 band plus 8 raw bytes (its flag encoding is unresolved).
#
# RAW_FIELDS (diffed against diaggrok, the equivalence registry): the page header
# scalars, the trailer, combos[].num_bands, and per band the raw values
# diaggrok also exposes raw - the u16 band (v07), band_lo where diaggrok's band
# is exactly entry[0] (v0d, v11), and the UL bit (as a bool, every flagged
# regime).
#
# ENRICHMENT PUNT (modelled, out of the diff, pinned by
# tests/test_diag_0xb826_per_version.py): diaggrok's composed 9-bit band on
# v09 / v0a / v0e (band_lo | band_hi << 8), its rat string ("NR" / "LTE" from
# is_nr) and its dl_bw_class letter (from the 5-bit class code), plus the
# head_raw / entry_raw byte strings, which equal the concatenated seq fields.
#
# Record length: diaggrok returns None when the page ends before num_combos
# combos (+ trailer); that is a parse error here. Surplus bytes after the
# structure stay in `trailing` (empty on every fixture), where diaggrok reports
# layout_ok = False.
meta:
  id: diag_0xb826
  title: DIAG log 0xB826 - NR5G RRC supported CA band combinations
  license: Apache-2.0
  endian: le
seq:
  - id: version
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x07: v07
        0x09: v09_v0a
        0x0a: v09_v0a
        0x0d: v0d
        0x0e: v0e
        0x11: v11
        _: unknown_version
types:
  v07:
    doc: SDX55 page (RXM-G1, RM500Q-AE, LV55, T99W175, M2000); 4 B heads, 10 B entries.
    seq:
      - id: reserved_1
        size: 3
      - id: total_combos
        type: u2
      - id: start_index
        type: u2
      - id: num_combos
        type: u2
      - id: table_kind
        type: u1
      - id: combos
        type: combo_h4_e10
        repeat: expr
        repeat-expr: num_combos
      - id: trailing
        size-eos: true
  v09_v0a:
    doc: Inseego M3100 / RM520N-GL R01 (v09) and TCL MW513U (v0a) page; 13 B heads, 8 B entries, no trailer.
    seq:
      - id: reserved_1
        size: 3
      - id: total_combos
        type: u2
      - id: start_index
        type: u2
      - id: num_combos
        type: u2
      - id: table_kind
        type: u1
      - id: combos
        type: combo_h13_e8
        repeat: expr
        repeat-expr: num_combos
      - id: trailing
        size-eos: true
  v0d:
    doc: SDX6x page (RM520N-GL, EM9291, T99W373 ...); 13 B heads, 8 B entries, trailer.
    seq:
      - id: reserved_1
        size: 3
      - id: total_combos
        type: u2
      - id: start_index
        type: u2
      - id: num_combos
        type: u2
      - id: table_kind
        type: u1
      - id: combos
        type: combo_h13_e8
        repeat: expr
        repeat-expr: num_combos
      - id: trailer
        size: num_combos
      - id: trailing
        size-eos: true
  v0e:
    doc: Orbic R562L5 (SDX62) page; 29 B heads, 8 B entries, trailer.
    seq:
      - id: reserved_1
        size: 3
      - id: total_combos
        type: u2
      - id: start_index
        type: u2
      - id: num_combos
        type: u2
      - id: table_kind
        type: u1
      - id: combos
        type: combo_h29_e8
        repeat: expr
        repeat-expr: num_combos
      - id: trailer
        size: num_combos
      - id: trailing
        size-eos: true
  v11:
    doc: Foxconn T99W640 (SDX72) page; 29 B heads, 9 B entries, trailer.
    seq:
      - id: reserved_1
        size: 3
      - id: total_combos
        type: u2
      - id: start_index
        type: u2
      - id: num_combos
        type: u2
      - id: table_kind
        type: u1
      - id: combos
        type: combo_h29_e9
        repeat: expr
        repeat-expr: num_combos
      - id: trailer
        size: num_combos
      - id: trailing
        size-eos: true
  combo_h4_e10:
    doc: v07 combo, 4 B head; head[0] bits 4-1 are the band count.
    seq:
      - id: head0_hi3_raw
        type: b3
      - id: num_bands
        type: b4
      - id: head0_lo1_raw
        type: b1
      - id: head_1_3_raw
        size: 3
      - id: bands
        type: band_e10
        repeat: expr
        repeat-expr: num_bands
  combo_h13_e8:
    doc: v09 / v0a / v0d combo, 13 B head; head[3] bits 6-3 are the band count.
    seq:
      - id: head_0_2_raw
        size: 3
      - id: head3_hi1_raw
        type: b1
      - id: num_bands
        type: b4
      - id: head3_lo3_raw
        type: b3
      - id: head_4_12_raw
        size: 9
      - id: bands
        type: band_e8
        repeat: expr
        repeat-expr: num_bands
  combo_h29_e8:
    doc: v0e combo, 29 B head (v11's), 8 B entries (v0d's).
    seq:
      - id: head_0_2_raw
        size: 3
      - id: head3_hi1_raw
        type: b1
      - id: num_bands
        type: b4
      - id: head3_lo3_raw
        type: b3
      - id: head_4_28_raw
        size: 25
      - id: bands
        type: band_e8
        repeat: expr
        repeat-expr: num_bands
  combo_h29_e9:
    doc: v11 combo, 29 B head; head[7:9] and head[11:13] are 24 8e on every T99W640 combo.
    seq:
      - id: head_0_2_raw
        size: 3
      - id: head3_hi1_raw
        type: b1
      - id: num_bands
        type: b4
      - id: head3_lo3_raw
        type: b3
      - id: head_4_28_raw
        size: 25
      - id: bands
        type: band_e9
        repeat: expr
        repeat-expr: num_bands
  band_e10:
    doc: v07 band entry; the band is a u16 (n257-n261 exceed 255), the flags are unresolved.
    seq:
      - id: band
        type: u2
      - id: entry_2_9_raw
        size: 8
  band_e8:
    doc: 8 B band entry (v09 v0a v0d v0e).
    seq:
      - id: band_lo
        type: u1
      - id: entry1_b7_raw      # entry[1] bit 7: live, unlabelled
        type: b1
      - id: dl_bw_class        # entry[1] bits 6-2: 1 = A ... (F3 rfm_scouting "dl_bw_class 1" on band 71 / 41)
        type: b5
      - id: is_nr              # entry[1] bit 1: 1 = NR, 0 = LTE
        type: b1
      - id: band_hi            # entry[1] bit 0: band bit 8 on v09 / v0a / v0e (FR2), 0 on v0d
        type: b1
      - id: entry2_b7_raw      # entry[2] bit 7: unlabelled
        type: b1
      - id: ul                 # entry[2] bit 6: UL configured on this carrier
        type: b1
      - id: entry2_lo6_raw     # entry[2] bits 5-0: unlabelled
        type: b6
      - id: entry_3_7_raw
        size: 5
  band_e9:
    doc: 9 B band entry (v11); band_e8 plus one more raw byte.
    seq:
      - id: band_lo
        type: u1
      - id: entry1_b7_raw
        type: b1
      - id: dl_bw_class
        type: b5
      - id: is_nr
        type: b1
      - id: band_hi            # 0 on every v11 record (no FR2 on the T99W640 table)
        type: b1
      - id: entry2_b7_raw
        type: b1
      - id: ul
        type: b1
      - id: entry2_lo6_raw
        type: b6
      - id: entry_3_8_raw
        size: 6
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x07: {f3: bound, verdict: ground, fixtures: 1}
  0x09: {f3: bound, verdict: inconclusive, fixtures: 4}
  0x0a: {f3: bound, verdict: ground, fixtures: 5}
  0x0d: {f3: bound, verdict: co-emit, fixtures: 2}
  0x0e: {f3: bound, verdict: ground, fixtures: 4}
  0x11: {f3: bound, verdict: n/a, fixtures: 2}
