# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB195 - LTE ML1 Connected-Mode Neighbor Cell Measurement.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: no pos: instances, no _io,
# no _parent, no member access. `version` -> `v01` or `unknown_version` (bytes
# kept; diaggrok declines). v01 is the 4-byte outer frame, then `num_subpackets`
# self-describing (id, ver, size) subpackets, then `trailing`. A subpacket's
# size is INCLUSIVE of its own 4-byte header, and its body is read as a sized
# substream switched on (id, ver), with `sp_ver` and `sp_size` passed down as
# params (the profile refuses _parent):
#
#     key       sp_id  sp_ver           body type       header   record   observed on
#     0x1e02    30     2                request_hdr8    8 B      16 B     MDM9625 (T77W595)
#     0x1e02    30     1                request_hdr8    8 B      16 B     MDM9600 (UML290, C525), C505, EM7355
#     30        30     any other        request_hdr12   12 B     16 B     sp.v3 / v40 / v56
#     0x1f01    31     1                response_hdr4_packed  4 B  40 B    MDM9600 (UML290)
#     0x1f03    31     2                response_hdr4   4 B      52 B     C525, C505, EM7355
#     0x1f03    31     3                response_hdr4   4 B      52 B     MDM9625 (T77W595)
#     31        31     any other        response_hdr8   8 B      52 B     sp.v4 / v40 / v56 / v57
#     _         other                   opaque          -        -        (none in the corpus)
#
# ⛔ THE LAYOUT KEY IS THE **SUBPACKET** VERSION, NOT THE OUTER BYTE. Byte[0] is
# the outer DIAG log version, corpus-invariant 0x01. The response subpacket is
# id=31 (the request is id=30), and its own `sp_ver` picks the carrier header
# (diaggrok's dispatch: sp.v1 / v2 / v3 -> 4 B, anything else -> 8 B, with
# field_invariants making an unseen version loud). Request and response number
# their versions independently: request sp.v2 pairs with response sp.v3, and
# request sp.v1 with response sp.v1 or sp.v2.
#
# The walk order is (30, 31) on every corpus record (202+ records; every
# committed fixture), so the registry addresses the request as subpackets[0] and
# the response as subpackets[1]. diaggrok stops at the first id=31 subpacket and
# never looks past it; this spec reads all `num_subpackets` subpackets. So a
# record that over-claims `num_subpackets` is a parse error here where diaggrok
# decodes it (pinned in tests/test_diag_0xb195_observation_slice.py as the one
# known leg divergence: native declines, it never fabricates).
#
# RESPONSE. num_cells is the low 7 bits of the num_cells word in diaggrok v8:
# bits 0-6 equal the body-derived count on 100% of corpus records (v4 867, v40 213, v56
# 770, v57 2,843), bits 7-15 are a separate, unresolved field. diaggrok clamps
# the count to the whole 52 B cells the body holds, and so does this spec: the
# clamp is computed from the `sp_size` param (the substream is sp_size - 4
# bytes), not from _io, so it is the same number in every target. No committed
# fixture reaches the clamp (claimed == fit and no remainder on 6 / 6); the
# per-version test reaches it on synthetic edits of real records. Bytes past the
# decoded cells (an under-claimed count, a remainder) land in `trailing`, which
# diaggrok v9 exposes as `response_trailing`. A body shorter than its carrier
# header is a parse error here and None in diaggrok.
#
# REQUEST, diaggrok v9, from a star audit. diaggrok v8 walked past the
# request subpacket and the outer counter, both live. v9 exposes them: the header
# verbatim (raw: +0 is the carrier EARFCN on the 12 B form and the low 5 bits of
# the count word are the cell count, but no F3 print labels it), then every whole
# 16 B per-neighbour record (pci word, timing0 == the response cell's +40,
# timing1, reserved), then `trailing`. The record count is what fits, as diaggrok
# reads it, so the request never fails a parse; a body shorter than its header
# is all header.
#
# A subpacket with sp_size < 4 has no body here (`if: sp_size >= 4`); diaggrok
# refuses the record when it walks one. The carved leg mirrors diaggrok's walk
# and declines it (enrichment/cpp/diag_0xb195_observation.cpp).
#
# DIFF SEAM. One registry Variant per response sp_ver with a fixture (v3, v4,
# v40, v56, v57). Each diffs the outer counter, the request (sp_ver, header,
# every record field, trailing) and the response (sp_ver, earfcn,
# num_cells_word, sf_counter on the 8 B header, num_cells, every cell field
# diaggrok names, trailing). The cell's reserved runs (+26, +32, +48) and the
# +44 duplicate of +40 are not exposed by diaggrok: zero / equal on all 12
# fixture response cells, pinned by the per-version test, as are the earfcn word's high
# bits (zero) and the framing bytes (num_subpackets, sp_id, sp_size).
#
# EG25-G (MDM9207) EVIDENCE: an EG25-G (EG25GGBR07A08M2G)
# capture, 46 records, invariantly
# subpackets [(30, ver=3, 32), (31, ver=4, 64)]. 0xB195 is CONNECTED-mode only:
# it stays silent without a SIM.
#
# ENERGY WORDS. The 52 B cell is byte-identical to 0xB192's. The old dBm/dB
# readings of +24 / +36 / +38 were REFUTED in diaggrok v6: +24 is
# meas_index, a counter; the energy words are AGC-flattened accumulators.
# So diaggrok reports rsrp / rsrq as None and exposes the raw words, which this
# spec names.
meta:
  id: diag_0xb195
  title: DIAG log 0xB195 - LTE ML1 connected-mode neighbour cell measurement
  license: Apache-2.0
  endian: le
seq:
  - id: version             # [0] outer DIAG log version; corpus-invariant 0x01
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        _: unknown_version
types:
  v01:
    seq:
      - id: num_subpackets  # [1] 2 on every corpus record: request(30), response(31)
        type: u1
      - id: counter         # [2:4] live; diaggrok v9 `counter`
        type: u2
      - id: subpackets
        type: subpacket
        repeat: expr
        repeat-expr: num_subpackets
      - id: trailing        # past the last subpacket; empty on every fixture
        size-eos: true
  subpacket:
    seq:
      - id: sp_id           # 30 = request/config, 31 = response/measurement
        type: u1
      - id: sp_ver
        type: u1
      - id: sp_size         # INCLUSIVE of these 4 header bytes
        type: u2
      - id: body
        size: sp_size - 4
        if: sp_size >= 4
        type:
          switch-on: 'sp_id == 30 and (sp_ver == 1 or sp_ver == 2) ? 0x1e02 : (sp_id == 31 and (sp_ver == 2 or sp_ver == 3) ? 0x1f03 : (sp_id == 31 and sp_ver == 1 ? 0x1f01 : sp_id))'
          cases:
            0x1e02: request_hdr8(sp_size)
            30: request_hdr12(sp_size)
            0x1f01: response_hdr4_packed(sp_size)
            0x1f03: response_hdr4(sp_size)
            31: response_hdr8(sp_size)
            _: opaque
  request_hdr8:
    doc: Request sp.v1 / v2 (MDM9600 / MDM9625). 8 B header, then 16 B per-neighbour records.
    params:
      - id: sp_size
        type: u2
    seq:
      - id: header          # [0:8] raw; diaggrok v9 request_header
        size: 'sp_size >= 12 ? 8 : (sp_size >= 4 ? sp_size - 4 : 0)'
      - id: cells
        type: request_cell
        repeat: expr
        repeat-expr: 'sp_size >= 12 ? (sp_size - 12) / 16 : 0'
      - id: trailing        # past the last whole record; diaggrok request_trailing
        size-eos: true
  request_hdr12:
    doc: Request sp.v3 / v40 / v56 (and any version but 1 / 2). 12 B header, then 16 B records.
    params:
      - id: sp_size
        type: u2
    seq:
      - id: header          # [0:12] raw; +0 echoes the carrier EARFCN
        size: 'sp_size >= 16 ? 12 : (sp_size >= 4 ? sp_size - 4 : 0)'
      - id: cells
        type: request_cell
        repeat: expr
        repeat-expr: 'sp_size >= 16 ? (sp_size - 16) / 16 : 0'
      - id: trailing
        size-eos: true
  request_cell:
    seq:
      - id: pci_raw         # [0:4] PCI in the low 9 bits; bits 9-31 live, unresolved
        type: u4
      - id: timing0         # [4:8] == the response cell's +40
        type: u4
      - id: timing1         # [8:12] == timing0 on every fixture
        type: u4
      - id: reserved        # [12:16] zero on every fixture
        type: u4
    instances:
      pci:
        value: pci_raw & 0x1ff
      pci_flags:
        value: pci_raw >> 9
  response_hdr4_packed:
    doc: Response sp.v1 (MDM9600). earfcn u16 @0, num_cells word @2, then 40 B cells.
    params:
      - id: sp_size
        type: u2
    seq:
      - id: earfcn          # [0:2]
        type: u2
      - id: num_cells_word  # [2:4] bits 0-4 = the cell count; bits 5-6 live flags
        type: u2
      - id: cells
        type: packed_cell
        repeat: expr
        repeat-expr: num_cells
      - id: trailing        # past the decoded cells; diaggrok response_trailing
        size-eos: true
    instances:
      cells_claimed:
        value: num_cells_word & 0x1f
      cells_fit:            # whole 40 B cells in the sp_size - 4 byte body
        value: 'sp_size >= 8 ? (sp_size - 8) / 40 : 0'
      num_cells:
        value: 'cells_claimed < cells_fit ? cells_claimed : cells_fit'
  response_hdr4:
    doc: Response sp.v2 / v3. earfcn u16 @0, num_cells word @2, then 52 B cells.
    params:
      - id: sp_size
        type: u2
    seq:
      - id: earfcn          # [0:2]
        type: u2
      - id: num_cells_word  # [2:4] bits 0-4 = the cell count; bits 5-6 live on sp.v2
        type: u2
      - id: cells
        type: response_cell
        repeat: expr
        repeat-expr: num_cells
      - id: trailing        # past the decoded cells; diaggrok response_trailing
        size-eos: true
    instances:
      cells_claimed:
        value: num_cells_word & 0x1f
      cells_fit:            # whole 52 B cells in the sp_size - 4 byte body
        value: 'sp_size >= 8 ? (sp_size - 8) / 52 : 0'
      num_cells:
        value: 'cells_claimed < cells_fit ? cells_claimed : cells_fit'
  response_hdr8:
    doc: Response sp.v4 / v40 / v56 / v57 (any version but 1 / 2 / 3). 8 B carrier header, then 52 B cells.
    params:
      - id: sp_size
        type: u2
    seq:
      - id: earfcn_raw      # [0:4] EARFCN in the low 18 bits; high bits zero on every fixture
        type: u4
      - id: num_cells_word  # [4:6] bits 0-6 = the cell count; bits 7-15 live on v40 / v56 / v57
        type: u2
      - id: sf_counter      # [6:8] CANDIDATE subframe counter (0 on sp.v4)
        type: u2
      - id: cells
        type: response_cell
        repeat: expr
        repeat-expr: num_cells
      - id: trailing
        size-eos: true
    instances:
      earfcn:
        value: earfcn_raw & 0x3ffff
      cells_claimed:
        value: num_cells_word & 0x7f
      cells_fit:
        value: 'sp_size >= 12 ? (sp_size - 12) / 52 : 0'
      num_cells:
        value: 'cells_claimed < cells_fit ? cells_claimed : cells_fit'
  # The MDM9600's 40-byte cell: four packed measurement words instead of the
  # energy accumulators. +8 bits 0..10 equal the larger of +4 bits 0..10 and
  # +4 bits 11..21 on every idle cell; no scale is claimed.
  packed_cell:
    seq:
      - id: pci_raw        # [0:4] PCI in the low 9 bits; bits 9+ zero on every record
        type: u4
      - id: word_4         # [4:8] raw
        type: u4
      - id: word_8         # [8:12] raw
        type: u4
      - id: word_12        # [12:16] raw
        type: u4
      - id: word_16        # [16:20] raw
        type: u4
      - id: reserved0      # [20:24] zero on every record
        type: u4
      - id: aux0           # [24:26] semantics unresolved
        type: u2
      - id: aux1           # [26:28] semantics unresolved
        type: u2
      - id: timing0        # [28:32] the request's timing0, echoed
        type: u4
      - id: timing1        # [32:36] == timing0 on every record
        type: u4
      - id: reserved1      # [36:40] zero on every record
        type: u4
    instances:
      pci:
        value: pci_raw & 0x1ff
      pci_flags:
        value: pci_raw >> 9
  response_cell:
    seq:
      - id: pci_raw         # [0:4] PCI in the low 9 bits; bit 25 live on sp.v57
        type: u4
      - id: energy0         # [4:8] per-Rx integrated energy
        type: u4
      - id: energy1         # [8:12] per-Rx integrated energy (RSRP-tracking pair)
        type: u4
      - id: energy2         # [12:16] integrated energy
        type: u4
      - id: energy_wide0    # [16:20] wide-scale accumulator
        type: u4
      - id: energy_wide1    # [20:24] wide-scale accumulator
        type: u4
      - id: meas_index      # [24:26] small index/counter, NOT RSRP
        type: u2
      - id: reserved0       # [26:28] zero on every fixture
        type: u2
      - id: energy_filt     # [28:32] filtered energy
        type: u4
      - id: reserved1       # [32:36] zero on every fixture
        type: u4
      - id: aux0            # [36:38] semantics unresolved (was mislabelled rsrq_rx0)
        type: u2
      - id: aux1            # [38:40] semantics unresolved (was mislabelled rsrq_rx1)
        type: u2
      - id: timing0         # [40:44] request-echoed timing; diaggrok `timing`
        type: u4
      - id: timing1         # [44:48] == timing0 on every fixture
        type: u4
      - id: reserved2       # [48:52] zero on every fixture
        type: u4
    instances:
      pci:
        value: pci_raw & 0x1ff
      pci_flags:
        value: pci_raw >> 9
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
  0x01: {f3: bound, verdict: ground, fixtures: 8}
