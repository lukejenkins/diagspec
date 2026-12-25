# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB368 - SDX72 NR5G / LTE serving-cell record with a 32-slot
# cell-history array. Layout only. Source of truth; do NOT hand-edit
# generated/.
#
# Per-version profile, see docs/ksy-profile.md: one type per wire version behind
# `switch-on: version`, no pos: instances. The version is a little-endian u32
# dword whose upper three bytes are zero on every corpus record; byte[0] is the
# switch key and `version_pad` keeps bytes [1:4]. Two fixed-size layouts:
#
#   * 0x3B -> v3b   1768 B (T99W640-class SDX72).
#       [0:28]    header: version, arfcn, pci, rat, band, word_14, word_18
#       [28:100]  prefix_raw (72 B; a static `04 02 | u16 | u32` x5 table
#                 sits at [60:100], unnamed by any oracle)
#       [100]     cell_count u1, [101:104] count_pad_raw
#       [104:1768] 32 x 52 B v3b_cell slots (104 + 32 * 52 == 1768)
#   * 0x3D -> v3d   2244 B (FX4200-class SDX72). The v3b header with an 8-byte
#                   Cell Global ID inserted after the version, so every header
#                   field moves +8.
#       [0:36]    header: version, cgi_raw (u64), arfcn, pci, rat, band,
#                 word_14, word_18
#       [36:84]   prefix_raw (48 B)
#       [84]      cell_count u1, [85:88] count_pad_raw
#       [88:1624] 32 x 48 B v3d_cell slots
#       [1624:2244] trailer_raw (620 B)
#   * anything else -> unknown_version (bytes kept; diaggrok declines).
#
# EVERY BYTE IS A NAMED SEQ FIELD. The array is modelled as its full 32 slots,
# because that is what the firmware writes: `cell_count` says how many slots are
# live, and the slots past it hold stale memory. Bounding the list by the count
# is a semantic step, so it stays in diaggrok (its `cells` is the first
# `cell_count` slots, empty when the count exceeds 32). The per-version test
# pins diaggrok's `cells` against this spec's slots.
#
# RAW_FIELDS: version, arfcn, pci, rat, band, word_14, word_18, prefix_raw,
# cell_count, count_pad_raw, and on v3d cgi_raw + trailer_raw.
#
# ENRICHMENT PUNT: the count-bounded `cells` list (above), diaggrok's
# `body_raw` (the concatenation of everything after the header, kept for
# compatibility), and the CGI split into PLMN / NCI / ECI by rat (derived).
# Entry words past the cell identity are named by their entry-relative hex
# offset: no F3 print labels them. One word orders the list: v3b word_28 is a
# stamp in the header word_18 timebase (largest on the newest entry) and v3d
# word_1c is an age (smallest on the newest entry), so diaggrok can name the
# newest slot of a full list. That index is derived, so it is not in the diff.
#
# Record length: diaggrok returns None unless the record is EXACTLY 1768 / 2244
# B for its version. A short record is a parse error here; a long one keeps its
# surplus in `trailing` (empty on every committed fixture).
meta:
  id: diag_0xb368
  title: DIAG log 0xB368 - SDX72 serving cell and cell-history array
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x3B (1768 B) / 0x3D (2244 B)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x3B: v3b
        0x3D: v3d
        _: unknown_version
types:
  v3b:
    doc: 1768 B T99W640-class record (version byte + 1767 B).
    seq:
      - id: version_pad           # [1:4] upper bytes of the version dword; zero corpus-wide
        size: 3
      - id: arfcn                 # [4:8] NR-ARFCN when rat == 2, EARFCN when rat == 1
        type: u4
      - id: pci                   # [8:12] physical cell id
        type: u4
      - id: rat                   # [12:16] 1 = LTE, 2 = NR5G
        type: u4
      - id: band                  # [16:20] band number
        type: u4
      - id: word_14               # [20:24] {0, 1}; semantics unknown
        type: u4
      - id: word_18               # [24:28] free-running counter
        type: u4
      - id: prefix_raw            # [28:100] not decoded; includes the static x5 table at [60:100]
        size: 72
      - id: cell_count            # [100] live slots in `cells`
        type: u1
      - id: count_pad_raw         # [101:104] not decoded; live
        size: 3
      - id: cells                 # [104:1768] all 32 slots; the first cell_count are live
        type: v3b_cell
        repeat: expr
        repeat-expr: 32
      - id: trailing              # empty on every committed fixture; surplus stays visible
        size-eos: true
  v3b_cell:
    doc: 52 B cell-history slot.
    seq:
      - id: idx                   # [+0] equals the slot number on live slots
        type: u4
      - id: arfcn                 # [+4] same encoding as the header
        type: u4
      - id: pci                   # [+8]
        type: u4
      - id: rat                   # [+12]
        type: u4
      - id: band                  # [+16]
        type: u4
      - id: word_14               # [+20]
        type: u4
      - id: word_18               # [+24]
        type: u4
      - id: word_1c               # [+28] 0x7FFF7FFF on every live corpus entry
        type: u4
      - id: word_20               # [+32]
        type: u4
      - id: word_24               # [+36]
        type: u4
      - id: word_28               # [+40] stamp in the header word_18 timebase; largest on the newest entry
        type: u4
      - id: word_2c               # [+44] zero on every live corpus entry
        type: u4
      - id: word_30               # [+48]
        type: u4
  v3d:
    doc: 2244 B FX4200-class record (version byte + 2243 B).
    seq:
      - id: version_pad           # [1:4] upper bytes of the version dword; zero corpus-wide
        size: 3
      - id: cgi_raw               # [4:12] Cell Global ID: PLMN (TBCD) << w | cell id, w by rat
        type: u8
      - id: arfcn                 # [12:16]
        type: u4
      - id: pci                   # [16:20]
        type: u4
      - id: rat                   # [20:24] 1 = LTE, 2 = NR5G
        type: u4
      - id: band                  # [24:28]
        type: u4
      - id: word_14               # [28:32] bit pattern, semantics unknown
        type: u4
      - id: word_18               # [32:36] free-running counter
        type: u4
      - id: prefix_raw            # [36:84] not decoded
        size: 48
      - id: cell_count            # [84] live slots in `cells`
        type: u1
      - id: count_pad_raw         # [85:88] not decoded; live
        size: 3
      - id: cells                 # [88:1624] all 32 slots; the first cell_count are live
        type: v3d_cell
        repeat: expr
        repeat-expr: 32
      - id: trailer_raw           # [1624:2244] not decoded
        size: 620
      - id: trailing              # empty on every committed fixture; surplus stays visible
        size-eos: true
  v3d_cell:
    doc: 48 B cell-history slot.
    seq:
      - id: cgi_raw               # [+0] same packing as the header cgi_raw
        type: u8
      - id: arfcn                 # [+8]
        type: u4
      - id: pci                   # [+12]
        type: u4
      - id: rat                   # [+16]
        type: u4
      - id: band                  # [+20]
        type: u4
      - id: word_18               # [+24]
        type: u4
      - id: word_1c               # [+28] age; smallest on the newest entry
        type: u4
      - id: word_20               # [+32] signed; negative on the fixtures
        type: s4
      - id: word_24               # [+36]
        type: u4
      - id: word_28               # [+40]
        type: u4
      - id: word_2c               # [+44]
        type: u4
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x3b: {f3: bound, verdict: ground, fixtures: 2}
  0x3d: {f3: bound, verdict: ground, fixtures: 2}
