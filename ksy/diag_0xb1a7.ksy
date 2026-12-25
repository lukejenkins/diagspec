# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB1A7 - LTE ML1 timestamped event ring-buffer flush.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: `version` -> `v10` or
# `unknown_version` (bytes kept; diaggrok declines). No pos: instances, no _io,
# no _parent. One version byte, v0x10, on all 422,918 corpus records (482
# captures, MDM9200 through SDX72). v10 is a 16-byte header, then num_entries
# entries, each read as an entry_size-byte sized substream, then `trailing`:
#
#     payload_size == 16 + num_entries * entry_size       (the SIZE LAW)
#     (first_idx + num_entries - 1) % 200 == last_idx     (the RING LAW)
#
# The size law is STRUCTURAL here: a record shorter than its header claims is a
# parse error (diaggrok: None), a longer one leaves bytes in `trailing` (diaggrok:
# None), and an entry_size below the 8-byte entry head cannot hold its head
# (diaggrok: None). The ring law is content, not layout: pinned by the tests.
#
# The header and entry `sclk_timestamp`s are the 32.768 kHz sleep clock.
# `sfn_subframe` is SFN*10+subframe (0..10239, 0xFFFF = no LTE timing),
# F3-grounded against lte_ml1_sm_idle.c:1532 "current subfn" (240/240).
#
# ENTRY FORMS. Each entry is the common 8-byte head, then a body chosen by the
# entry size, which is the layout discriminator (NOT entry_marker, NOT the
# chipset: EG95 and EG25-G are both MDM9x07-class yet emit 32 B vs 36 B
# entries). The stride comes in as the `entry_size` param (the profile refuses
# _parent). The entry type is passed down too, because only a type-2 entry
# carries a cell, so `cell` switches on it (2 -> the family's cell type, any
# other type -> `opaque`):
#
#     entry_size  body       tag       pci       earfcn     cell type
#     28          family28   -         u2 @12    u2 @14     cell_u16
#     32 / 40     family32   u2 @8     u2 @16    u4 @20     cell_u32
#     36          family36   u2 @12    u2 @20    u4 @24     cell_u32 (+ word_8 @8)
#     any other   opaque     (e.g. the 364..404 B type-0x13 snapshot: head only)
#
# (offsets are entry-relative). `tag` is read on every entry of its family, as
# diaggrok does. The 28 B EARFCN is u16 ON THE WIRE: the u16 after it is non-zero
# in 143/535 corpus type-2 entries, so a u32 read would swallow it. The u32 reads
# carry band-66 EARFCN 66786. Every byte is a named seq field: the runs diaggrok
# does not name (the 36 B word @8, the gap before pci, the 2 B between a u32
# family's pci and earfcn, the tail after earfcn, a non-cell entry's body) are
# raw.
#
# LENGTH-ONLY EXEMPTION, the 0xB8B5 shape: the Orbic R562L5 (SDX62)
# variable type-0x13 snapshot is NOT modelled. Its header says num_entries 1,
# entry_size 404 (law: 420 B), but its length is
#     132 + 404 * (u8@128 + u8@129 + u8@130 + u8@131)
# (diaggrok v4: a 116 B snapshot head, sum(counts) x 8 B items at 132, then zero
# padding). It is told apart from a size-law 404 B snapshot by LENGTH ALONE:
# measured on the committed fixtures, the law form (T99W640, 1) and the variable
# form (R562L5, 4) agree on every header byte and on entry type 0x13 / marker
# 0x1b, and the T99W640 record is itself consistent with counts (3,0,0,0) +
# three 8 B items + zero padding. The profile has no end-of-stream test. So a
# k >= 1 snapshot parses here as the law form (entries[0] = [16:420], `opaque`)
# with the zero padding past 420 in a non-empty `trailing`, and the k = 0 form
# (132 B) is a parse error. tests/test_diag_0xb1a7_per_version.py pins
# diaggrok's snapshot_counts / snapshot_items / single entry to the bytes,
# written out independently, and confines the disagreement to that form at
# every cut of every fixture.
#
# DIFF SEAM. Header scalars, the per-entry head and `tag` diff three-way, one
# registry Variant per entry body type. diaggrok's `body_raw` (data[16:]) and
# per-entry `body_raw` (entry[8:]) are overlapping views, pinned as the
# concatenation of these seq fields. `pci` / `earfcn` exist only on type-2
# entries, so they are cross-checked by entry index (generated Python and C++)
# in the per-version test. data_density / payload_size are aggregates.
meta:
  id: diag_0xb1a7
  title: DIAG log 0xB1A7 - LTE ML1 timestamped event ring-buffer flush
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] 0x10, corpus-invariant
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x10: v10
        _: unknown_version
types:
  v10:
    seq:
      - id: header_marker      # [1] 0x01, corpus-invariant
        type: u1
      - id: num_entries        # [2]
        type: u1
      - id: first_idx          # [3] ring slot of entries[0], 0..199
        type: u1
      - id: last_idx           # [4] ring slot of the last entry, 0..199
        type: u1
      - id: header_reserved    # [5:10] all-zero across the corpus, exposed raw
        size: 5
      - id: entry_size         # [10:12] stride
        type: u2
      - id: sclk_timestamp     # [12:16] 32.768 kHz sleep-clock time of the flush
        type: u4
      - id: entries            # [16:16+num_entries*entry_size]
        type: entry(entry_size)
        size: entry_size
        repeat: expr
        repeat-expr: num_entries
      - id: trailing           # empty on every size-law record; the R562L5 padding lands here
        size-eos: true
  entry:
    params:
      - id: entry_size
        type: u2
    seq:
      - id: entry_type         # [0]
        type: u1
      - id: entry_marker       # [1] per-firmware-lineage constant
        type: u1
      - id: sfn_subframe       # [2:4] SFN*10+subframe; 0xFFFF = no timing
        type: u2
      - id: sclk_timestamp     # [4:8] 32.768 kHz sleep clock
        type: u4
      - id: body               # [8:entry_size]
        type:
          switch-on: entry_size
          cases:
            28: family28(entry_type)
            32: family32(entry_type)
            36: family36(entry_type)
            40: family32(entry_type)
            _: opaque
  family28:
    doc: 28 B entries (MDM9200). No tag.
    params:
      - id: entry_type
        type: u1
    seq:
      - id: cell               # [8:28]
        type:
          switch-on: entry_type
          cases:
            2: cell_u16
            _: opaque
  family32:
    doc: 32 B and 40 B entries (MDM9x07 .. SDX62). Tag @8.
    params:
      - id: entry_type
        type: u1
    seq:
      - id: tag                # [8:10] behaves like an ML1 message id (not decoded)
        type: u2
      - id: cell               # [10:]
        type:
          switch-on: entry_type
          cases:
            2: cell_u32
            _: opaque
  family36:
    doc: 36 B entries (EG25-G, LE910C4). A 4 B word @8, tag @12.
    params:
      - id: entry_type
        type: u1
    seq:
      - id: word_8             # [8:12] the 36 B-lineage word (not decoded)
        size: 4
      - id: tag                # [12:14]
        type: u2
      - id: cell               # [14:]
        type:
          switch-on: entry_type
          cases:
            2: cell_u32
            _: opaque
  cell_u16:
    doc: A 28 B type-2 entry's cell, from entry offset 8.
    seq:
      - id: gap                # [8:12] raw
        size: 4
      - id: pci                # [12:14] 0xFFFF = no cell attached
        type: u2
      - id: earfcn             # [14:16] pre-EARFCN-extension width, on the wire
        type: u2
      - id: tail               # [16:28] raw
        size-eos: true
  cell_u32:
    doc: A 32 / 36 / 40 B type-2 entry's cell, from just after the tag.
    seq:
      - id: gap                # 6 B raw ([10:16] or [14:20])
        size: 6
      - id: pci                # 0xFFFF = no cell attached
        type: u2
      - id: pre_earfcn         # 2 B raw ([18:20] or [22:24])
        size: 2
      - id: earfcn             # u32: band-66 EARFCN 66786 needs it
        type: u4
      - id: tail               # raw, to the end of the entry
        size-eos: true
  opaque:
    seq:
      - id: raw
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x10: {f3: bound, verdict: ground, fixtures: 10}
