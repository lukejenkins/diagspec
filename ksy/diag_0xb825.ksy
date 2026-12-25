# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB825 - LOG_NR5G_RRC_CONFIGURATION_INFO, the NR5G RRC
# configuration snapshot. Layout only. Source of truth; do NOT
# hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: one type per wire version
# behind `switch-on: version`, every byte a named sequential field, no `pos:`
# instances. byte[0] is the release MINOR (diaggrok's `version`); it selects
# one of six attested layouts (parsers/diag_0xb825.py `_B825_LAYOUTS`):
#
#   version  type        major  counts @        list @  cell entry
#   0x00     sdx55_ssb   0x02   58 / 59 / 60    61      22 B (SSB slot)   EM9190, FT980m
#   0x0a     sdx55_ssb   0x00   58 / 59 / 60    61      22 B (SSB slot)   Inseego M2000
#   0x08     sdx55_v08   0x00   58 / 59 / 60    61      18 B (NO SSB)     RXM-G1, RM500Q-AE, LV55
#   0x03     sdx6x_v03   0x03   66 / 68 / 70    71      23 B (SSB slot)   RM520N-GL R01A08
#   0x04     sdx6x_v04   0x03   67 / 69 / 71    72      23 B (SSB slot)   RM520N-GL, EM9291, ...
#   0x06     sdx72_v06   0x03   67 / 69 / 71    72      25 B (SSB slot)   Foxconn T99W640
#
# v0x00 and v0x0a are one layout regime (identical byte map, different major),
# so they share `sdx55_ssb`. Any other byte[0] lands in `unknown_version` with
# its bytes kept (diaggrok declines it loudly; the v0x28 record is an HDLC
# misframe, not a version).
#
# ONE CELL-LIST GRAMMAR, every version: after the per-version header run come
# three u8 counts (bands, cells, blocks), then `n_bands` x 4 B band-list
# entries, `n_cells` x detail entries, `n_blocks` x 18 B blocks. The detail
# entry is `cell_ssb(trailer_len)` - serv_cell_index u8, pci u16, carrier DL
# u32, carrier UL u32, SSB NR-ARFCN u32, band u16, then a per-version raw
# trailer (5 / 6 / 8 B) - or `cell_nossb` on v0x08 (no SSB word, 5 B
# trailer). On the SDX6x / SDX72 versions each u8 count is followed by a byte
# that reads 0x00 on every corpus record - 1,589 SDX6x / SDX72 records, session
# 82e6 walk (`reserved_68` / `reserved_70`, and
# v0x03's `reserved_67` / `reserved_69`): modelled as diaggrok reads them (u8
# count + reserved byte) so a non-zero high byte would show up in the diff,
# not vanish into a u16.
#
# RAW_FIELDS (per Variant, the equivalence registry): version, major, the three
# counts, bands[] {band, b2_raw, b3_raw}, cells[] {serv_cell_index, pci,
# dl_word, ul_word, ssb_arfcn (SSB versions), band, trailer_raw}, blocks[] raw.
# bands[], the per-cell wire words dl_word / ul_word, trailer_raw and blocks[]
# are the ⭐ diaggrok v15 additions this spec surfaced (the every-byte-named ⭐ rule):
# before v15 the band list was reduced to a set for validation, the first
# entry's DL word was dropped whenever UL was absent, and the trailer / blocks
# lived only inside the opaque body_raw.
#
# ENRICHMENT / DIFF SEAM (modelled, out of RAW_FIELDS):
#   * nci_word (v03 / v04 / v06 @[4:8]) - diaggrok types `nci` on v04 / v06
#     only and None-s a zero word; the per-version test pins None <=> 0.
#   * diaggrok's carrier_arfcn_dl / carrier_arfcn_ul are the dl_word / ul_word
#     pair typed by the UL-absent rule (0 / 0x3333 = absent; first entry's DL
#     untyped when UL is absent) - a semantic gate; the raw words are diffed.
#   * diaggrok's arfcn_dl is ssb_arfcn (same word, legacy name), diffed under
#     the spec's name via the field map.
#   * version_hi / major_hi (bytes 1 / 3): 0x00 on every real record (the u16
#     release minor / major high halves); pinned zero by the per-version test.
#   * ncgi_word_raw @[8:12] (SDX6x / SDX72): high half 0x0130 marker, low half
#     cell-varying; the tracker keeps it raw. hdr_* runs: F3 is SILENT on them
#     (gts.c / tm_cm_iface_nonship.c label only PCI, SSB and the RF carrier),
#     so they are positional raw runs, not invented names (the 0x1807 rule).
#   * data_density / payload_size are whole-payload aggregates (0x1d20 rule).
#
# LENGTH-ONLY DIVERGENCE (documented shell, 0xB8B5 precedent): three
# enumerated SDX55 fixed-capacity profiles (M2000 v0x0a 105 B non-camped
# counts 0/0/1 and 65 B idle 0/0/0, FT980m v0x00 65 B idle 0/0/0) carry a
# stale one-band / one-cell slot the counts do not account for. The profile
# cannot read the record length, so the grammar reads sequentially and the
# surplus lands in `trailing` (4 zero bytes on the committed 65 B fixtures;
# live on 26 / 38 M2000 65 B records corpus-wide - stale bytes).
# On the 105 B non-camped shape the sequential block read lands on the stale
# slot [61:79] with [79:105] in `trailing`, whereas diaggrok reads blocks from
# the record's TAIL (len - 18 * n_blocks), where the firmware's fixed slot puts
# them. tests/test_diag_0xb825_per_version.py pins that divergence to exactly
# that shape; on every budget-closing record the two agree.
#
# diaggrok's other gates (pci <= 1007, 1 <= band <= 261, every detail band in
# the band list, length == budget) are semantics: a record they reject still
# parses here. The per-version test pins each one.
meta:
  id: diag_0xb825
  title: DIAG log 0xB825 - NR5G RRC configuration info
  license: Apache-2.0
  endian: le
seq:
  - id: version              # [0] release minor, the Layer-1 gate
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x00: sdx55_ssb
        0x0a: sdx55_ssb
        0x08: sdx55_v08
        0x03: sdx6x_v03
        0x04: sdx6x_v04
        0x06: sdx72_v06
        _: unknown_version
types:
  sdx55_ssb:
    doc: |
      v0x00 (major 0x02; Sierra EM9190, Telit FT980m) and v0x0a (major 0x00;
      Inseego M2000). Counts @58/59/60, list @61, 22 B detail entries with the
      SSB word and a 5 B trailer.
    seq:
      - id: version_hi         # [1] high byte of the u16 release minor; 0x00 on every real record
        type: u1
      - id: major              # [2] release major (diaggrok `major`)
        type: u1
      - id: major_hi           # [3] high byte of the u16 release major; 0x00
        type: u1
      - id: hdr_4_raw          # [4:8] small fixed header (`04 01 02 00`, `07 01 01 00` ...); F3 silent
        size: 4
      - id: hdr_8_57_raw       # [8:58] 50 B run; zero on idle, live bytes @29 / @33..37 / @38..57 on camped frames; F3 silent
        size: 50
      - id: n_bands            # [58] band-list entry count
        type: u1
      - id: n_cells            # [59] detail-entry count
        type: u1
      - id: n_blocks           # [60] trailing 18 B block count
        type: u1
      - id: bands              # [61:] n_bands x 4 B
        type: band_entry
        repeat: expr
        repeat-expr: n_bands
      - id: cells              # n_cells x 22 B
        type: cell_ssb(5)
        repeat: expr
        repeat-expr: n_cells
      - id: blocks             # n_blocks x 18 B
        type: block18
        repeat: expr
        repeat-expr: n_blocks
      - id: trailing           # stale-slot surplus on the fixed-capacity profiles; empty on a closing budget
        size-eos: true
  sdx55_v08:
    doc: |
      v0x08 (major 0x00; Compal RXM-G1, Quectel RM500Q-AE, Wistron LV55).
      Same header and counts as sdx55_ssb; the detail entry has NO SSB word
      (18 B: typed 13 B + 5 B trailer).
    seq:
      - id: version_hi         # [1] 0x00
        type: u1
      - id: major              # [2] release major
        type: u1
      - id: major_hi           # [3] 0x00
        type: u1
      - id: hdr_4_raw          # [4:8] `07 01 02 01` / `10 01 02 01`; F3 silent
        size: 4
      - id: hdr_8_57_raw       # [8:58] 50 B run; live @34..57 on camped frames; F3 silent
        size: 50
      - id: n_bands            # [58]
        type: u1
      - id: n_cells            # [59]
        type: u1
      - id: n_blocks           # [60]
        type: u1
      - id: bands              # [61:] n_bands x 4 B
        type: band_entry
        repeat: expr
        repeat-expr: n_bands
      - id: cells              # n_cells x 18 B (no SSB word)
        type: cell_nossb
        repeat: expr
        repeat-expr: n_cells
      - id: blocks             # n_blocks x 18 B
        type: block18
        repeat: expr
        repeat-expr: n_blocks
      - id: trailing
        size-eos: true
  sdx6x_v03:
    doc: |
      v0x03 (major 0x03; RM520N-GL on the older R01A08 train). The v0x04
      grammar one byte earlier: counts @66/68/70, list @71, 23 B detail.
    seq:
      - id: version_hi         # [1] 0x00
        type: u1
      - id: major              # [2] 0x03
        type: u1
      - id: major_hi           # [3] 0x00
        type: u1
      - id: nci_word           # [4:8] NR Cell Identity word; zero on the lone corpus record (diaggrok types nci on v04 / v06 only)
        type: u4
      - id: ncgi_word_raw      # [8:12] upper-NCGI word, 0x0130 high-half marker on the SDX6x family; tracker keeps it raw
        type: u4
      - id: hdr_12_65_raw      # [12:66] 54 B run: `02 01 01 00 01 ...` marker bytes, live @37 / @41..46 (`42 00 42 00`, EN-DC anchor CANDIDATE); F3 silent
        size: 54
      - id: n_bands            # [66]
        type: u1
      - id: reserved_67        # [67] 0x00 on the lone corpus record (u16 count high byte?)
        type: u1
      - id: n_cells            # [68]
        type: u1
      - id: reserved_69        # [69] 0x00
        type: u1
      - id: n_blocks           # [70]
        type: u1
      - id: bands              # [71:] n_bands x 4 B
        type: band_entry
        repeat: expr
        repeat-expr: n_bands
      - id: cells              # n_cells x 23 B
        type: cell_ssb(6)
        repeat: expr
        repeat-expr: n_cells
      - id: blocks             # n_blocks x 18 B
        type: block18
        repeat: expr
        repeat-expr: n_blocks
      - id: trailing
        size-eos: true
  sdx6x_v04:
    doc: |
      v0x04 (major 0x03; RM520N-GL R03A0x, EM9291, T99W373, CFW-3212 - 89.5 %
      of the corpus). Counts @67/69/71, list @72, 23 B detail entries.
    seq:
      - id: version_hi         # [1] 0x00
        type: u1
      - id: major              # [2] 0x03
        type: u1
      - id: major_hi           # [3] 0x00
        type: u1
      - id: nci_word           # [4:8] NR Cell Identity (== sibling 0xB823.nci); zero on idle camps -> diaggrok nci None
        type: u4
      - id: ncgi_word_raw      # [8:12] upper-NCGI word: 0x0130 high half, cell-varying low half; raw by tracker decision
        type: u4
      - id: hdr_12_66_raw      # [12:67] 55 B run: `04 01 02 01` / `02 01 02 01 02 01 01` marker bytes then zeros; F3 silent
        size: 55
      - id: n_bands            # [67]
        type: u1
      - id: reserved_68        # [68] 0x00 on all 1,515 corpus v04 records (pinned by the per-version test)
        type: u1
      - id: n_cells            # [69]
        type: u1
      - id: reserved_70        # [70] 0x00
        type: u1
      - id: n_blocks           # [71]
        type: u1
      - id: bands              # [72:] n_bands x 4 B
        type: band_entry
        repeat: expr
        repeat-expr: n_bands
      - id: cells              # n_cells x 23 B
        type: cell_ssb(6)
        repeat: expr
        repeat-expr: n_cells
      - id: blocks             # n_blocks x 18 B
        type: block18
        repeat: expr
        repeat-expr: n_blocks
      - id: trailing
        size-eos: true
  sdx72_v06:
    doc: |
      v0x06 (major 0x03; Foxconn T99W640, SDX72). The v0x04 byte map with a
      25 B detail entry (8 B trailer).
    seq:
      - id: version_hi         # [1] 0x00
        type: u1
      - id: major              # [2] 0x03
        type: u1
      - id: major_hi           # [3] 0x00
        type: u1
      - id: nci_word           # [4:8] NR Cell Identity (== co-captured 0xB823.nci on all 3 T99W640 captures)
        type: u4
      - id: ncgi_word_raw      # [8:12] upper-NCGI word, raw
        type: u4
      - id: hdr_12_66_raw      # [12:67] 55 B run, marker bytes then zeros; F3 silent
        size: 55
      - id: n_bands            # [67]
        type: u1
      - id: reserved_68        # [68] 0x00
        type: u1
      - id: n_cells            # [69]
        type: u1
      - id: reserved_70        # [70] 0x00
        type: u1
      - id: n_blocks           # [71]
        type: u1
      - id: bands              # [72:] n_bands x 4 B
        type: band_entry
        repeat: expr
        repeat-expr: n_bands
      - id: cells              # n_cells x 25 B
        type: cell_ssb(8)
        repeat: expr
        repeat-expr: n_cells
      - id: blocks             # n_blocks x 18 B
        type: block18
        repeat: expr
        repeat-expr: n_blocks
      - id: trailing
        size-eos: true
  band_entry:
    doc: |
      One 4 B band-list entry. band is the NR band number (0x29 = n41 ...);
      the two trailing bytes are raw: b2_raw reads 0x01 (0x03 on a v0x06
      two-cell band), b3_raw 0x01 / 0x00 (0x00 on 213 corpus entries - the
      non-PCell band of a two-band record - a PCell-flag CANDIDATE, not F3-named).
    seq:
      - id: band               # +0 u16 NR band number
        type: u2
      - id: b2_raw             # +2 raw
        type: u1
      - id: b3_raw             # +3 raw
        type: u1
  cell_ssb:
    doc: |
      One detail entry on the SSB-carrying versions (v00 / v0a / v03 / v04 /
      v06). The typed 17 B are the same on all five; the trailer length is the
      version's (5 / 6 / 8 B).
    params:
      - id: trailer_len
        type: u1
    seq:
      - id: serv_cell_index    # +0 serving-cell index (0 PCell / SpCell, 7 = EN-DC SCG cell)
        type: u1
      - id: pci                # +1 u16 NR physical cell id (<= 1007)
        type: u2
      - id: dl_word            # +3 u32 RF carrier-centre NR-ARFCN DL when the UL slot is populated; a near-SSB tune on a UL-absent first entry
        type: u4
      - id: ul_word            # +7 u32 RF carrier-centre NR-ARFCN UL; absent = 0 (SDX55 / SDX72, and 44 SDX6x cells) or 0x3333 (681 SDX6x cells)
        type: u4
      - id: ssb_arfcn          # +11 u32 SSB NR-ARFCN (diaggrok arfcn_dl)
        type: u4
      - id: band               # +15 u16 band, equal to a band-list entry
        type: u2
      - id: trailer_raw        # +17 per-cell trailer, raw (F3 silent): e.g. `01 0e 0e 01 04 02`
        size: trailer_len
  cell_nossb:
    doc: |
      One 18 B detail entry on v0x08: no SSB word, band directly after the
      UL word, 5 B raw trailer.
    seq:
      - id: serv_cell_index    # +0
        type: u1
      - id: pci                # +1 u16
        type: u2
      - id: dl_word            # +3 u32 RF carrier-centre NR-ARFCN DL
        type: u4
      - id: ul_word            # +7 u32 RF carrier-centre NR-ARFCN UL (0 = absent)
        type: u4
      - id: band               # +11 u16
        type: u2
      - id: trailer_raw        # +13 5 B raw trailer
        size: 5
  block18:
    doc: One of the n_blocks trailing 18 B blocks, raw (nothing labels them).
    seq:
      - id: raw
        size: 18
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: ground, fixtures: 4}
  0x03: {f3: bound, verdict: ground, fixtures: 1}
  0x04: {f3: bound, verdict: ground, fixtures: 8}
  0x06: {f3: bound, verdict: ground, fixtures: 5}
  0x08: {f3: bound, verdict: ground, fixtures: 3}
  0x0a: {f3: bound, verdict: ground, fixtures: 3}
