# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB193 - LTE ML1 Serving Cell Measurement Response.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: the root header, then the one
# subpacket's header, then `body` = a sized substream of subpacket_size - 4 bytes
# switched on the SUBPACKET version, then `trailing`. No pos: instances, no _io,
# no _parent. Byte[5], the subpacket's own version, tracks the CHIPSET and is
# the dispatch key for the body.
#
# VERSION GATE. Byte[0] is the outer DIAG log
# version. `switch-on: version` lists the one checked version, 0x01: it is
# diaggrok's outer gate and the whole corpus (1,806,324 records in 1,578
# captures by the .scan.json sidecars, byte 0 == 0x01 on every one). The
# header, the subpacket switch and `trailing` are the `v01` type; any other
# byte 0 is `unknown_version`, which keeps every byte undecoded instead of
# reading it as this layout.
#
#   ver  silicon / modems            body type     carrier hdr   cells                          fixtures
#   ---  --------------------------  ------------  ------------  -----------------------------  --------
#   3    MDM9200 MC7700, C505        serving_v3    4 B, inline   none (serving cell inline)     3
#   6    MDM9625 T77W595             serving_v3    4 B, inline   none (serving cell inline)     3
#   18   MDM9207 EG25-G, MDM9230     serving_v18   8 B, inline   none (serving cell inline)     1
#   22   MDM9240 EP06-A              v22           8 B           4 fixed slots x 120 B (*)      1
#   35   MDM9x50 MC7411, EM75xx      v35           8 B           4 fixed slots x 124 B          2 (1 / 2 cells)
#   36   SDX20 LM960, EG18-NA        v36           8 B           4 fixed slots x 128 B          2 (1 / 2 cells)
#   40   SDX24 EM120R-GL, EM160R-GL  v40           8 B           4 fixed slots x 132 B          3 (1 / 2 cells)
#   41   SDX50M Inseego M1000        v41           8 B           4 fixed slots x 140 B (*)      1
#   48   SDX55 LV55, RM500Q, M2000   v48           12 B          num_cells x 140 B              3 (1 / 2 / 3 cells)
#   50   SDX55 FN980, EM9190         v50           8 B           num_cells x 164 B              1
#   56   SDX62 RM520N-GL, M3100      v50           8 B           num_cells x 164 B              1
#   59   SDX62 RM520N-GL, EM9291     v59           8 B           num_cells x 148 B              1
#   60   SDX72 T99W640               v60           8 B           (num_cells & 0x7) x 148 B      2
#   66   SDX72 Inseego FX4200        v66           8 B           (num_cells & 0x7) x 144 B      4
#   any  other                       carrier_only  8 B           none: the rest kept raw        0
#
# THE FIXED-SLOT FAMILY (diaggrok v40, the star finding of this migration). v22,
# v35, v36, v40 and v41 are each ONE record size whatever num_cells says, and
# that size is 16 + 4 x slot: four fixed slots, the unused ones zero-filled. The
# flat spec (and diaggrok up to v39) DERIVED the stride as (len - 8) / num_cells
# everywhere but v40, which on a 2-cell record reads cell[1] out of the zero
# tail. Measured: the EM7511 2-cell v35 record has its neighbour (PCI 236) in
# slot 1 at +124, the derived 248 read PCI 0; all 23 multi-cell v36 records of
# an LM960 drive capture have the drive's other cell in slot 1 at +128, the
# derived 256 read PCI 0 on 23 / 23. (*) v22 and v41 have no multi-cell record
# in the corpus; their 120 / 140 B slots follow from the same law (record size
# invariant, 480 = 4 x 120, 560 = 4 x 140, the single cell's last non-zero byte
# at +111 / +129 inside the slot). num_cells says how many slots are populated;
# a count above four is not a count (diaggrok ships the header and no cells).
#
# THE COUNT-DRIVEN VERSIONS (v48, v50 / v56, v59, v60, v66) are num_cells cells of a
# constant per-version size: every size class in diaggrok's corpus-attested
# payload_size set tiles exactly (v48 20 + n x 140 for n = 1..4; v59 16 + n x
# 148 for n = 1..4, v60 for n = 1, 2; v56 16 + n x 164 for n = 1, 2; v50 is
# single-cell; v66 16 + n x 144 for n = 1..3). v48 is the one 12 B carrier header;
# reading sp+8 decodes its antenna indices as "PCI 256". v60's count is
# the u16's bits 0..2; bit 3 is an unidentified flag (9 on 1,058 single-cell
# records), so `cell_count` masks it. diaggrok derives these strides as
# (len - base) / num_cells, which equals the constant on every record whose
# count matches its length. A count the body cannot hold is a parse error here.
#
# INLINE VERSIONS. v3 / v6 share one layout: EARFCN u16 @sp+0 (a u32
# read folds the PCI's low bit in: 67711 on an MDM9200 part) and PCI u16 @sp+2,
# then v6's x16 signal block. Its minimum is diaggrok's: 36 B, through the RSRQ
# word @sp+32. v18: EARFCN u32 low 18 bits @sp+0, PCI u32 low 9 bits @sp+4 (no
# num_cells field: 4338 on the EG25-G record is not a count); its signal block
# (@sp+24..+46) is optional in diaggrok, so it stays in `tail`.
#
# STRUCTURAL VALIDITY. `body` is bounded by the declared subpacket_size, which
# counts its own 4 B header: len == 4 + subpacket_size on every corpus record.
# A record shorter than it declares is a parse error (diaggrok: None, since v30);
# surplus past it lands in `trailing`. A num_subpackets == 0 record has no
# subpacket, so no body (`body_size` 0): every body type reads at least its 8 B
# carrier header, so it is a parse error (diaggrok: None, since v41). At every
# cut and a 1-byte extension of every committed fixture the spec parses exactly
# where diaggrok returns a record (tests/test_diag_0xb193_per_version.py).
# Since diaggrok v41 the four cases the migration had to document as
# divergences AGREE on all three legs (pinned there as test_agreement_*):
# (1) num_subpackets == 0 is refused; (2) a count-driven count the body cannot
# hold is refused (diaggrok used to divide the body by it); (3) a declared
# subpacket_size smaller than the body a version needs (a v48 body of 8..11 B,
# a fixed-slot body short of its four slots, a count-driven body short of its
# cells) is refused (diaggrok used to read to the end of the payload); (4)
# surplus after a multi-cell count-driven record is `trailing` and the cells
# stay where the CONSTANT stride puts them (diaggrok's derived stride grew).
#
# DIFF SEAM. `version`, the v01 header scalars (body.num_subpackets,
# body.counter, body.subpacket_id, body.subpacket_version, body.subpacket_size)
# and the subpacket body's earfcn (body.body.earfcn) diff on every subpacket
# version; num_cells on every cell-array version (v60: cell_count, diaggrok's
# masked count); valid_rx on v48. One registry Variant per subpacket version.
# diaggrok's num_cells on v3 / v6 / v18 is len(entries) after its pci <= 503
# gate, not a wire field. Its `entries` are a filtered list, so the per-cell
# fields are cross-checked by entry.cell_index (generated Python and C++), and
# its body_raw (data[8:]) is pinned as the concatenation of these seq fields.
# Names follow diaggrok's per-version constants; the scales, masks above the
# PCI's 9 bits, plausibility bands and single-cell signal gates are enrichment
# (enrichment/cpp/diag_0xb193_observation.cpp).
meta:
  id: diag_0xb193
  title: DIAG log 0xB193 - LTE ML1 serving cell measurement response
  license: Apache-2.0
  endian: le
seq:
  - id: version             # [0] outer DIAG log version; 0x01 on every corpus record
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        _: unknown_version
types:
  v01:
    doc: The outer v0x01 record. The subpacket header, its body, then `trailing`.
    seq:
      - id: num_subpackets  # [1] 1 on every observed record
        type: u1
      - id: counter         # [2:4] per-capture config/instance marker (not an SFN)
        type: u2
      - id: subpacket_id    # [4] 25
        type: u1
      - id: subpacket_version # [5] THE dispatch key (chipset-tracking)
        type: u1
      - id: subpacket_size  # [6:8] declared size, INCLUSIVE of this 4 B header
        type: u2
      - id: body            # [8:4+subpacket_size]
        size: body_size
        type:
          switch-on: subpacket_version
          cases:
            2: serving_v2
            3: serving_v3
            6: serving_v3
            18: serving_v18
            22: v22
            35: v35
            36: v36
            40: v40
            41: v41
            48: v48
            50: v50
            56: v50
            57: v50
            59: v59
            60: v60
            66: v66
            _: carrier_only
      - id: trailing        # empty on every corpus record
        size-eos: true
    instances:
      body_size:
        value: 'num_subpackets >= 1 and subpacket_size >= 4 ? subpacket_size - 4 : 0'
  unknown_version:
    doc: An outer version other than 0x01. Every byte kept, undecoded.
    seq:
      - id: raw
        size-eos: true
  serving_v2:
    doc: v2 (MDM9600). The 4 B carrier header, serving cell inline, its own signal scales.
    seq:
      - id: earfcn          # sp[0:2] u16 on the wire
        type: u2
      - id: pci             # sp[2:4] serving PCI
        type: u2
      - id: word_4          # sp[4:16] raw
        size: 12
      - id: rsrp_word       # sp[16:20] bits 0..10 RSRP, raw/16 - 141 dBm
        type: u4
      - id: rsrq_word       # sp[20:24] bits 0..8 RSRQ, raw/16 - 30 dB
        type: u4
      - id: rssi_word       # sp[24:28] bits 0..7 RSSI, raw/2 - 141 dBm
        type: u4
      - id: tail            # sp[28:] raw; 36 B on every record
        size-eos: true
  serving_v3:
    doc: v3 (MDM9200) and v6 (MDM9625). The 4 B carrier header, serving cell inline.
    seq:
      - id: earfcn          # sp[0:2] u16 on the wire
        type: u2
      - id: pci             # sp[2:4] serving PCI (bits 9..15 zero on every record)
        type: u2
      - id: word_4          # sp[4:16] raw
        size: 12
      - id: rsrp_rx0_word   # sp[16:20] bits 0..11 x16 RSRP rx0 (located, not surfaced)
        type: u4
      - id: rsrp_rx1_word   # sp[20:24] bits 0..11 x16 RSRP rx1 (located, not surfaced)
        type: u4
      - id: rsrp_word       # sp[24:28] bits 0..11 x16 best-Rx RSRP
        type: u4
      - id: word_28         # sp[28:32] raw
        size: 4
      - id: rsrq_word       # sp[32:36] bits 0..9 x16 RSRQ
        type: u4
      - id: tail            # sp[36:] the RSSI word @sp+36 when present; 40 B on every record
        size-eos: true
  serving_v18:
    doc: v18 (MDM9207 / MDM9230). An 8 B header holding the serving cell, no count.
    seq:
      - id: earfcn_raw      # sp[0:4] low 18 bits are the EARFCN
        type: u4
      - id: pci_raw         # sp[4:8] low 9 bits are the serving PCI
        type: u4
      - id: tail            # sp[8:] v6's signal block +8 (RSRP @sp+32, RSRQ @sp+40, RSSI @sp+44)
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
      pci:
        value: 'pci_raw & 0x1ff'
  v22:
    doc: v22 (MDM9240 EP06-A). Four fixed 120 B slots (inferred, see the header).
    seq:
      - id: earfcn_raw      # sp[0:4]
        type: u4
      - id: num_cells       # sp[4:6] populated slots
        type: u2
      - id: num_rx_antennas # sp[6:8]
        type: u2
      - id: slots           # sp[8:488]
        type: slot_v22
        size: 120
        repeat: expr
        repeat-expr: 4
      - id: trailing        # sp[488:], empty on every record
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
  v35:
    doc: v35 (MDM9x50 / SDX12). Four fixed 124 B slots.
    seq:
      - id: earfcn_raw
        type: u4
      - id: num_cells
        type: u2
      - id: num_rx_antennas
        type: u2
      - id: slots           # sp[8:504]
        type: slot_v35
        size: 124
        repeat: expr
        repeat-expr: 4
      - id: trailing
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
  v36:
    doc: v36 (SDX20). Four fixed 128 B slots.
    seq:
      - id: earfcn_raw
        type: u4
      - id: num_cells
        type: u2
      - id: num_rx_antennas
        type: u2
      - id: slots           # sp[8:520]
        type: slot_v36
        size: 128
        repeat: expr
        repeat-expr: 4
      - id: trailing
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
  v40:
    doc: v40 (SDX24). Four fixed 132 B slots.
    seq:
      - id: earfcn_raw
        type: u4
      - id: num_cells
        type: u2
      - id: num_rx_antennas
        type: u2
      - id: slots           # sp[8:536]
        type: slot_v40
        size: 132
        repeat: expr
        repeat-expr: 4
      - id: trailing
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
  v41:
    doc: v41 (SDX50M). Four fixed 140 B slots (inferred), v40's in-slot word layout.
    seq:
      - id: earfcn_raw
        type: u4
      - id: num_cells
        type: u2
      - id: num_rx_antennas
        type: u2
      - id: slots           # sp[8:568]
        type: slot_v40
        size: 140
        repeat: expr
        repeat-expr: 4
      - id: trailing
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
  v48:
    doc: v48 (SDX55). The one 12 B carrier header; num_cells cells of 140 B.
    seq:
      - id: earfcn_raw      # sp[0:4]
        type: u4
      - id: num_cells       # sp[4:6]
        type: u2
      - id: valid_rx        # sp[6:8] valid-Rx-antenna mask (0x3 = 2 Rx, 0xF = 4 Rx)
        type: u2
      - id: antenna_idx     # sp[8:12] raw (0001ffff on 2 Rx, 00010203 on 4 Rx)
        size: 4
      - id: cells           # sp[12:12+num_cells*140]
        type: cell_v48
        size: 140
        repeat: expr
        repeat-expr: num_cells
      - id: trailing        # empty on every record that tiles
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
  v50:
    doc: v50 (SDX55), v56 and v57 (SDX62). The v59 family's cell, 164 B.
    seq:
      - id: earfcn_raw
        type: u4
      - id: num_cells
        type: u2
      - id: num_rx_antennas
        type: u2
      - id: cells           # sp[8:8+num_cells*164]
        type: cell_v59
        size: 164
        repeat: expr
        repeat-expr: num_cells
      - id: trailing
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
  v59:
    doc: v59 (SDX62). The v59 family's cell, 148 B.
    seq:
      - id: earfcn_raw
        type: u4
      - id: num_cells
        type: u2
      - id: num_rx_antennas
        type: u2
      - id: cells           # sp[8:8+num_cells*148]
        type: cell_v59
        size: 148
        repeat: expr
        repeat-expr: num_cells
      - id: trailing
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
  v60:
    doc: v60 (SDX72). v59's 148 B cell; the count is the u16's bits 0..2.
    seq:
      - id: earfcn_raw
        type: u4
      - id: num_cells       # sp[4:6] bits 0..2 the count, bit 3 an unidentified flag
        type: u2
      - id: num_rx_antennas
        type: u2
      - id: cells           # sp[8:8+cell_count*148]
        type: cell_v59
        size: 148
        repeat: expr
        repeat-expr: cell_count
      - id: trailing
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
      cell_count:
        value: 'num_cells & 0x7'
  v66:
    doc: v66 (SDX72 FX4200). v60's geometry on a 144 B cell; same masked count.
    seq:
      - id: earfcn_raw
        type: u4
      - id: num_cells       # sp[4:6] bits 0..2 the count, bit 3 the v60 flag (9 on 557 records)
        type: u2
      - id: num_rx_antennas
        type: u2
      - id: cells           # sp[8:8+cell_count*144]
        type: cell_v59
        size: 144
        repeat: expr
        repeat-expr: cell_count
      - id: trailing
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
      cell_count:
        value: 'num_cells & 0x7'
  carrier_only:
    doc: An un-RE'd subpacket version. diaggrok reports the carrier header and no cells.
    seq:
      - id: earfcn_raw
        type: u4
      - id: num_cells
        type: u2
      - id: num_rx_antennas
        type: u2
      - id: raw             # sp[8:], kept
        size-eos: true
    instances:
      earfcn:
        value: 'earfcn_raw & 0x3ffff'
  slot_v22:
    doc: A v22 slot (v35's words, RSSI 4 B earlier).
    seq:
      - id: pci_word        # [0:4] low 9 bits are the PCI
        type: u4
      - id: gap_4           # [4:32] raw (x16 RSRP rx0 / rx1 @+20 / +24, not surfaced)
        size: 28
      - id: rsrp_word       # [32:36] bits 0..11 x16 best-Rx RSRP
        type: u4
      - id: gap_36          # [36:44] raw
        size: 8
      - id: rsrq_word       # [44:48] bits 0..9 x16 RSRQ
        type: u4
      - id: gap_48          # [48:52] raw
        size: 4
      - id: rssi_raw        # [52:54] bits 0..11 x16 RSSI
        type: u2
      - id: tail            # [54:120] raw
        size-eos: true
    instances:
      pci:
        value: 'pci_word & 0x1ff'
  slot_v35:
    doc: A v35 slot.
    seq:
      - id: pci_word        # [0:4]
        type: u4
      - id: gap_4           # [4:32] raw
        size: 28
      - id: rsrp_word       # [32:36] bits 0..11 x16 used-Rx RSRP
        type: u4
      - id: gap_36          # [36:44] raw
        size: 8
      - id: rsrq_word       # [44:48] bits 0..9 x16 RSRQ
        type: u4
      - id: gap_48          # [48:56] raw
        size: 8
      - id: rssi_raw        # [56:58] bits 0..11 x16 RSSI
        type: u2
      - id: tail            # [58:124] raw
        size-eos: true
    instances:
      pci:
        value: 'pci_word & 0x1ff'
  slot_v36:
    doc: A v36 slot. RSRP / RSRQ / RSSI are u16 slots.
    seq:
      - id: pci_word        # [0:4]
        type: u4
      - id: gap_4           # [4:20] raw
        size: 16
      - id: rsrp_raw        # [20:22] bits 0..11 x16 RSRP rx0 (the used chain)
        type: u2
      - id: gap_22          # [22:36] raw (rx1 @+24, not surfaced)
        size: 14
      - id: rsrq_raw        # [36:38] bits 0..9 x16 RSRQ
        type: u2
      - id: gap_38          # [38:56] raw
        size: 18
      - id: rssi_raw        # [56:58] bits 0..11 x16 RSSI
        type: u2
      - id: tail            # [58:128] raw
        size-eos: true
    instances:
      pci:
        value: 'pci_word & 0x1ff'
  slot_v40:
    doc: A v40 (132 B) or v41 (140 B) slot. v40's RSRQ is bits 20..31, v41's bits 0..9.
    seq:
      - id: pci_word        # [0:4]
        type: u4
      - id: gap_4           # [4:36] raw
        size: 32
      - id: rsrp_word       # [36:40] bits 0..11 x16 RSRP
        type: u4
      - id: gap_40          # [40:48] raw
        size: 8
      - id: rsrq_word       # [48:52] x16 RSRQ
        type: u4
      - id: gap_52          # [52:60] raw
        size: 8
      - id: rssi_word       # [60:64] bits 0..11 x16 RSSI
        type: u4
      - id: tail            # [64:] raw
        size-eos: true
    instances:
      pci:
        value: 'pci_word & 0x1ff'
  cell_v48:
    doc: A v48 cell, 140 B from sp+12.
    seq:
      - id: pci_word        # [0:4]
        type: u4
      - id: sfn_word        # [4:6] SFN bits 0..9, SubFN bits 10..13 (diaggrok's sfn / sub_fn are cells[0]'s)
        type: u2
      - id: gap_6           # [6:24] raw
        size: 18
      - id: rsrp_raw        # [24:26] x16 per-Rx RSRP (single-cell scale)
        type: u2
      - id: tail            # [26:140] raw
        size-eos: true
    instances:
      pci:
        value: 'pci_word & 0x1ff'
  cell_v59:
    doc: The v59 family's cell (v50 / v56 164 B, v59 / v60 148 B, v66 144 B).
    seq:
      - id: rx_mask         # [0:4] valid-RX-antenna mask (0x3 intra 2 Rx, 0xF inter 4 Rx)
        type: u4
      - id: antenna_idx     # [4:8] raw (ffff0100 / 03020100)
        size: 4
      - id: pci_word        # [8:12] bits 0..8 PCI, bit 15 the v59 primary flag
        type: u4
      - id: gap_12          # [12:44] raw
        size: 32
      - id: rsrp_word       # [44:48] bits 12..23 x16 combined RSRP
        type: u4
      - id: gap_48          # [48:56] raw
        size: 8
      - id: rsrq_word       # [56:60] bits 20..31 x16 RSRQ
        type: u4
      - id: tail            # [60:] raw
        size-eos: true
    instances:
      pci:
        value: 'pci_word & 0x1ff'

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 31}
