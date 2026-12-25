# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB192 - LTE ML1 Idle-Mode Neighbor Cell Measurement.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: no pos: instances, no _io,
# no _parent, no member access, no `[]`. THE SUBPACKET-ENVELOPE CODE: a 4-byte
# outer frame, then `num_subpackets` self-describing subpackets, each
# `sp_id (u1) sp_ver (u1) sp_size (u2)` + a body of sp_size - 4 bytes (sp_size
# COUNTS its own 4-byte header, so the next subpacket starts at +sp_size), then
# `trailing`. Every byte is a named seq field.
#
# VERSION PIN. byte[0] is the DIAG log version, 0x01 on every corpus
# record (128,808 sidecar records over 1,313 captures), and `switch-on: version`
# lists 0x01 only: the frame after it (num_subpackets, counter, the subpackets
# and `trailing`) is the `v01` type, and any other byte 0 is `unknown_version`
# with every byte kept. diaggrok declines any other value, and the carved
# observation leg keeps its own explicit byte-0 gate ahead of the parse (tests/
# test_diag_0xb192_observation_slice.py pins it), then reads through a checked
# cast to `v01`.
#
# SUBPACKETS. Each body is a sized substream, present only when sp_size >= 4
# (a smaller size cannot hold its own header; diaggrok's walk stops there),
# switched on the (sp_id, sp_ver) pair straight to one type per layout, with
# sp_size passed down as a param (the profile refuses _parent and _io):
#
#     key     sp_id  sp_ver  type              carrier header
#     0x1a01  26     1       request_v1        earfcn u2, num_cells_flag u2
#     26      26     other   request_modern    earfcn_raw u4, num_cells_flag u2, reserved u2
#     0x1b02  27     2       response_v2       earfcn u2, num_cells u2
#     27      27     other   response_modern   earfcn_raw u4, num_cells u2, reserved u2
#     _       other          opaque            (bytes kept; diaggrok skips an id it does not know)
#
# ⚠️ Request and response number their versions INDEPENDENTLY: the MC7700 /
# MDM9200 4-byte-header form is request ver 1 but response ver 2.
# Observed: request 1 (MDM9200) / 2 (everything else); response 2 (MDM9200) /
# 4 (MDM9207, SDX24, SDX55) / 56 (SDX62). 4 and 56 are byte-identical: the
# version byte tracks the firmware build, not the layout (an RM520N-GL emits 4
# on A01A08 and 56 on A03A0x). So each id's dispatch is binary with the id
# itself as the open case, as diaggrok's `_RESP_VER_MDM9200` dispatch is: a
# future modern build decodes instead of being rejected. A modern earfcn_raw
# carries the EARFCN in its low 18 bits (band 66 needs more than 16); `earfcn`
# is that mask, and bits 18+ are zero on every fixture.
#
# CELL COUNTS, computed from the sp_size param exactly as diaggrok computes
# them from the body length, so the spec agrees with diaggrok on both sides of
# every count rule (no length-only divergence):
#   * response: `n_cells` = min(num_cells, whole 52 B cells that fit), the
#     reference parser's `co + 52 > len(sp) -> break`. A body shorter than its
#     carrier header is a parse error, where diaggrok returns None too.
#   * request: the whole 16 B records that fit after the header,
#     (len - hdr) // 16, as diaggrok derives it; the request never fails a
#     parse (diaggrok's request parse is best-effort). The header is an
#     optional struct present when it fits, so a body shorter than its header
#     keeps its bytes in `trailing` with no header and no cells (diaggrok: no
#     request cells, request_earfcn None).
# Anything past the decoded cells (a remainder, or cells beyond num_cells) is
# that carrier's `trailing`, so every byte stays a named seq field. No committed
# record reaches either rule: 9 / 9 bodies are exactly header + count x stride,
# and the request's own count (num_cells_flag low 5 bits, bit 5 = meas-enable;
# the same word on both versions, 0x22 = 2 cells on the MC7700) == the
# length-derived count == the response num_cells; diaggrok v23's corpus pass
# saw 0 num_cells / entries mismatches over 8,890 records. diaggrok also trims
# the request list to the response num_cells, a cross-subpacket rule
# (enrichment, a no-op on every fixture). And diaggrok tolerates a malformed
# subpacket AFTER the response (its walk breaks); the spec reads every claimed
# subpacket, so that is a refusal here (the slice test's over-claimed-count
# control). tests/test_diag_0xb192_per_version.py pins all of it at every cut
# of every payload and every subpacket body.
#
# F3 GROUNDING (lte_ml1_md.c, MC7700 / MC7411 / LM960 / T77W595 captures):
# "Ngbr meas req (earfcn, pci) cp %d num tx %d ttl_ref_time ant0 %d ant1 %d
# ftl_off %d" is the request cell. timing0 / timing1 are ttl_ref_time ant0 /
# ant1 (equal in every print and every record; the response cell echoes both
# at +40 / +44). The request cell's pci_raw bits 9+ are NON-ZERO on every
# record (0x8 << 9 on MDM9200 / MDM9207 / SDX24 / SDX55, 0x4 << 9 on SDX62), a
# placement consistent with cp + num_tx packed after the PCI (num tx 2 at bit 10
# is 0x4 << 9; one bit higher is 0x8 << 9). That is a lead, not a decode:
# diaggrok v25 exposes the whole word as `pci_raw`. No calibrated dBm exists in
# this packet: the per-cell words are AGC-flattened energy accumulators,
# so diaggrok reports rsrp / rsrq as None and nothing here is scaled.
#
# DIFF SEAM. Every fixture walks (request, response), so the registry diffs
# subpackets[0] and subpackets[1] by position (equivalence.resolve_path), one
# Variant per layout pair: `legacy` (request_v1 + response_v2) and `modern`
# (request_modern + response_modern, sp_ver 4 and 56). Every named field
# diffs, both cell lists included (by index against diaggrok's request_cells /
# entries). The reserved runs (both modern headers' `reserved`, earfcn_raw
# bits 18+, response cell reserved0/1/2 and pci_raw bits 9+, request cell
# `reserved`), the subpacket headers and every `trailing` are pinned by the
# per-version test instead, as is the seq concatenation == the payload.
#
# Grounded byte-for-byte against diaggrok (parsers/diag_0xb192.py, v25) over
# the 6 committed lte_ml1_neighbor_b192_*.bin captures plus the 3 LV55 SDX55
# records in lte_ml1_neighbor_b192_lv55_sdx55_qcrsrp_truth.json.
meta:
  id: diag_0xb192
  title: DIAG log 0xB192 - LTE ML1 idle-mode neighbour cell measurement
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] outer DIAG log version; corpus-invariant 0x01
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        _: unknown_version
types:
  v01:
    doc: The outer v0x01 record. The rest of the frame, the subpackets, then `trailing`.
    seq:
      # --- outer frame [1:4] ----------------------------------------------------
      - id: num_subpackets     # [1] 2 on every fixture: request (26), then response (27)
        type: u1
      - id: counter            # [2:4] per-capture config/instance marker (NOT an SFN)
        type: u2
      - id: subpackets
        type: subpacket
        repeat: expr
        repeat-expr: num_subpackets
      - id: trailing           # after the walk; empty on every fixture (diaggrok ignores it)
        size-eos: true

  unknown_version:
    doc: An outer version other than 0x01. Every byte kept, undecoded.
    seq:
      - id: raw
        size-eos: true

  subpacket:
    seq:
      - id: sp_id          # 26 = request / config, 27 = response / measurement
        type: u1
      - id: sp_ver         # per-id numbering (request 1 pairs with response 2)
        type: u1
      - id: sp_size        # INCLUSIVE of these 4 header bytes
        type: u2
      - id: body           # [4:sp_size]
        size: sp_size - 4
        if: sp_size >= 4
        type:
          switch-on: 'sp_id == 26 and sp_ver == 1 ? 0x1a01 : (sp_id == 27 and sp_ver == 2 ? 0x1b02 : (sp_id == 27 and sp_ver == 1 ? 0x1b01 : sp_id))'
          cases:
            0x1a01: request_v1(sp_size)          # MDM9200 4-byte header
            26: request_modern(sp_size)          # ver 2 / any other but 1
            0x1b01: response_v1(sp_size)         # MDM9600 4-byte header, 40 B cells
            0x1b02: response_v2(sp_size)         # MDM9200 4-byte header
            27: response_modern(sp_size)         # ver 4 / 56 / any other but 1 / 2
            _: opaque

  # --- response subpacket (id=27) ---------------------------------------------
  response_v1:
    doc: MDM9600 (Pantech UML290) response (sp_ver 1), 4-byte carrier header, 40 B cells.
    params:
      - id: sp_size
        type: u2
    seq:
      - id: earfcn         # [0:2] u16 on the wire
        type: u2
      - id: num_cells      # [2:4] the claimed count
        type: u2
      - id: cells          # [4:4+40*n_cells]
        type: packed_cell
        repeat: expr
        repeat-expr: n_cells
      - id: trailing       # past the decoded cells; empty on every record
        size-eos: true
    instances:
      cells_fit:           # whole 40 B cells in the sp_size - 4 byte body
        value: 'sp_size >= 8 ? (sp_size - 8) / 40 : 0'
      n_cells:
        value: 'num_cells < cells_fit ? num_cells : cells_fit'
  response_v2:
    doc: MC7700 / MDM9200 response (sp_ver 2), 4-byte carrier header.
    params:
      - id: sp_size
        type: u2
    seq:
      - id: earfcn         # [0:2] u16 on the wire
        type: u2
      - id: num_cells      # [2:4] the claimed count
        type: u2
      - id: cells          # [4:4+52*n_cells]
        type: response_cell
        repeat: expr
        repeat-expr: n_cells
      - id: trailing       # past the decoded cells; empty on every fixture
        size-eos: true
    instances:
      cells_fit:           # whole 52 B cells in the sp_size - 4 byte body
        value: 'sp_size >= 8 ? (sp_size - 8) / 52 : 0'
      n_cells:             # diaggrok: stop at the first cell that does not fit
        value: 'num_cells < cells_fit ? num_cells : cells_fit'
  response_modern:
    doc: Response sp_ver 4 / 56 / any other but 1 / 2, 8-byte carrier header.
    params:
      - id: sp_size
        type: u2
    seq:
      - id: earfcn_raw     # [0:4] EARFCN in the low 18 bits; bits 18+ zero on every fixture
        type: u4
      - id: num_cells      # [4:6] the claimed count
        type: u2
      - id: reserved       # [6:8] zero on every fixture
        type: u2
      - id: cells          # [8:8+52*n_cells]
        type: response_cell
        repeat: expr
        repeat-expr: n_cells
      - id: trailing       # past the decoded cells; empty on every fixture
        size-eos: true
    instances:
      earfcn:
        value: earfcn_raw & 0x3ffff
      cells_fit:
        value: 'sp_size >= 12 ? (sp_size - 12) / 52 : 0'
      n_cells:
        value: 'num_cells < cells_fit ? num_cells : cells_fit'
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
  # 52-byte per-cell record, the same on every version but 1. Every word is a raw integer:
  # the energy accumulators carry no capture-stable energy->dBm law.
  response_cell:
    seq:
      - id: pci_raw        # [0:4] PCI in the low 9 bits; bits 9+ zero on every fixture
        type: u4
      - id: energy0        # [4:8] per-Rx integrated energy
        type: u4
      - id: energy1        # [8:12] per-Rx integrated energy (RSRP-tracking pair)
        type: u4
      - id: energy2        # [12:16] integrated energy
        type: u4
      - id: energy_wide0   # [16:20] wide-scale accumulator
        type: u4
      - id: energy_wide1   # [20:24] wide-scale accumulator
        type: u4
      - id: meas_index     # [24:26] small index/counter, NOT RSRP
        type: u2
      - id: reserved0      # [26:28] zero on every fixture
        type: u2
      - id: energy_filt    # [28:32] filtered energy
        type: u4
      - id: reserved1      # [32:36] zero on every fixture
        type: u4
      - id: aux0           # [36:38] semantics unresolved
        type: u2
      - id: aux1           # [38:40] semantics unresolved
        type: u2
      - id: timing0        # [40:44] the request's ttl_ref_time ant0, echoed
        type: u4
      - id: timing1        # [44:48] the request's ttl_ref_time ant1, echoed (== timing0 so far)
        type: u4
      - id: reserved2      # [48:52] zero on every fixture
        type: u4
    instances:
      pci:
        value: pci_raw & 0x1ff

  # --- request subpacket (id=26) ----------------------------------------------
  # The same neighbour set as the response: each request cell's PCI matches the
  # response cell at the same index, and its ttl_ref_time pair is what the
  # response cell echoes at +40 / +44.
  request_v1:
    doc: MC7700 / MDM9200 request (sp_ver 1), 4-byte carrier header.
    params:
      - id: sp_size
        type: u2
    seq:
      - id: hdr            # [0:4], when the body holds it
        type: request_hdr_v1
        if: sp_size >= 8
      - id: cells          # whole 16 B records after the header
        type: request_cell
        repeat: expr
        repeat-expr: 'sp_size >= 8 ? (sp_size - 8) / 16 : 0'
      - id: trailing       # a remainder, or a body shorter than its header; empty on every fixture
        size-eos: true
  request_modern:
    doc: Request sp_ver 2 / any other but 1, 8-byte carrier header.
    params:
      - id: sp_size
        type: u2
    seq:
      - id: hdr            # [0:8], when the body holds it
        type: request_hdr_modern
        if: sp_size >= 12
      - id: cells
        type: request_cell
        repeat: expr
        repeat-expr: 'sp_size >= 12 ? (sp_size - 12) / 16 : 0'
      - id: trailing
        size-eos: true
  request_hdr_v1:
    seq:
      - id: earfcn         # [0:2] u16 on the wire
        type: u2
      - id: num_cells_flag # [2:4] low 5 bits = count, bit 5 = meas-enable
        type: u2
  request_hdr_modern:
    seq:
      - id: earfcn_raw     # [0:4] EARFCN in the low 18 bits; bits 18+ zero on every fixture
        type: u4
      - id: num_cells_flag # [4:6] low 5 bits = count, bit 5 = meas-enable
        type: u2
      - id: reserved       # [6:8] zero on every fixture
        type: u2
    instances:
      earfcn:
        value: earfcn_raw & 0x3ffff
  request_cell:
    seq:
      - id: pci_raw        # [0:4] PCI in the low 9 bits; bits 9+ per-cell flags (live)
        type: u4
      - id: timing0        # [4:8] ttl_ref_time ant0 (F3)
        type: u4
      - id: timing1        # [8:12] ttl_ref_time ant1 (F3)
        type: u4
      - id: reserved       # [12:16] zero on every fixture
        type: u4
    instances:
      pci:
        value: pci_raw & 0x1ff

  opaque:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 10}
