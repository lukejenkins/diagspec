# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB97F - NR5G ML1 Measurement Database Update.
# Layout only. Source of truth; do not hand-edit generated/.
#
# The one NR-ML1 measurement code in the AT+DIAG Kismet-PoC set, the
# RM500Q's unique NR decode leg, and the source of the carved NR cell_observation
# leg, enrichment/cpp/diag_0xb97f_observation.cpp. Its diaggrok parser,
# parsers/diag_0xb97f.py, walks a record header, then one block per active
# component carrier (CC): a 12-B identity, a 20/28-B meas header, then the CC's
# cells, each a 16-B prefix plus its beam block(s).
#
# PER-VERSION, per docs/ksy-profile.md. `version` (u16@0,
# the parser's key) switches to one type per wire version. Each version's fields
# are plain sequential reads, so the flat spec's `pos:` instances and its
# `is_v7 ? .. : ..` offset selectors are gone. The per-CC / per-cell / per-beam
# walk is nested counted lists, one CC type and one cell type per geometry:
#
#   ver  silicon / modem          body   rec_hdr  CC id order        cc_meas  cell (one beam)  more beams
#   ---  ----------------------   -----  -------  -----------------  -------  ---------------  ----------
#   0x07 SDX55 RM500Q-AE          v07    16 B     num_cells @+4      20       cell_60  (16+44) none
#   0x09 SDX62 RM520N-GL          v09    20 B     num_cells @+5      20       cell_60  (16+44) none
#   0x0A SDX72 T99W640            v0a    20 B     num_cells @+5      20       cell_100 (16+84) none
#   0x00 SDX72 RG650V-NA (sub=3)  v00    20 B     num_cells @+5      28       cell_v00 (16+84) +84 B each
#   else                          unknown_version (raw; diaggrok returns None)
#
# v07 is THE outlier: the earliest NR-ML1 generation here packs a 16-byte record
# header with NO counter word, so config sits at @4 where the others keep their
# `counter`, and its CC identity holds num_cells at +4 with the companion byte at
# +5 (the others swap them). As separate types, each version simply reads its
# own order; nothing is computed from the version.
#
# DIFF SEAM. Every byte is a named seq field, and every one diaggrok surfaces is
# in the three-way diff (the equivalence registry, one Variant per version, through
# `body.<path>` paths): the header scalars (counter on v09/v0a/v00, where it is
# on the wire), num_cc, every carrier's identity + meas header (meas_tail as a
# byte list) and every cell's prefix + beam_words. diaggrok's names over those
# bytes are views, pinned by tests/test_diag_0xb97f_per_version.py rather than
# diffed: the CC0 backward-compat properties (nr_arfcn / serving_pci / num_cells /
# num_cells_companion / meas_tail == carriers[0].*), serving_rsrp_c/d and
# rx_beam_a/b (words of meas_tail), the named Nr5gBeam (words of beam_words),
# v7's synthesized counter (0, not on the wire), and trailing_bytes /
# trailing_raw (the spec's `trailing` / `slack`). Enrichment, out of the diff:
# the /128 dBm|dB scales + band gates, the PCI-matched is_serving, the serving
# SSB index (a version-dependent flags nibble) and ssb_periodicity_ms.
#
# ⭐ AUDIT: diaggrok's raw view covered every byte
# of an accepted record EXCEPT the non-truncation slack, which it counted
# (trailing_bytes) and dropped. diaggrok v17 surfaces it as `trailing_raw`, so
# the spec's `trailing` (v07/v09/v0a) diffs against it. The only attested slack
# is the v0 84-B all-zero beam slot (1/88 corpus records, one fixture).
#
# STRUCTURAL VALIDITY = diaggrok's acceptance. A declared CC, cell prefix or beam
# block past the end is EOF here and None in diaggrok. A zero-beam cell (the 16-B
# final cell of the v9 2cc / trunc220B captures) reads no beam words. On v00 the
# slack must be whole 84-B slots (`repeat: eos` of `beam_slot`, so a partial slot
# is EOF), which is diaggrok's `trailing % 84 -> None`. Elsewhere any slack is
# accepted, as in diaggrok. The test pins acceptance == diaggrok at every cut of
# every fixture. Three documented divergences remain, none reachable by a cut:
#   1. num_cc outside 1..12. diaggrok refuses it as implausible (a sanity gate,
#      not layout); the spec reads that many carriers (0 -> none, the rest is
#      `trailing`). The carved leg keeps the gate.
#   2. An unknown version parses as `unknown_version` here; diaggrok returns None.
#      The carved leg refuses it by body type.
#   3. A v00 cell claiming more than 1025 beams reads only 1025 beams' worth of
#      words (21525). The profile's width rule refuses `num_beams * 21` on a bare
#      u4, so the count is narrowed by a `<= 1024` ternary guard with that
#      constant past it. This is exact on every DIAG log payload: a log record's
#      length is a u16, so a payload can never hold the 86 KB that 1025 beams
#      need, and both sides refuse such a record as an overrun. Only a synthetic
#      payload of 86 KB or more can tell them apart (pinned by the test).
#
# BEAM STRIDE. A v00 cell reporting N > 1 beams carries N 84-B beam blocks:
# its stride is 100 + 84 * (N - 1). On v07/v09/v0a a cell with any N >= 1
# is one beam's stride (diaggrok _BEAM_EXTRA 0). That 0 is observation, not
# knowledge: num_beams > 1 has only been seen on v0. If a v7/v9/v0A record ever
# reports more and stops consuming exactly, revisit cell_60 / cell_100 here AND
# _BEAM_EXTRA in diaggrok.
#
# Grounding: parsers/diag_0xb97f.py, byte-for-byte over the 16 committed
# real captures: v07 rm500q_sdx55 168B; v09 rm520ngl_sdx62 x7 (112/160/172 x2/
# 220/232/292 B, incl. the two zero-beam tails and two AT+QSCAN witnesses);
# v0a t99w640_sdx72 x4 (152 x2/252/384 B); v00
# rg650vna_sdx72 x4 (2000, 2200, 2284 with a num_beams=2 cell, 2284
# closing on the 84-B zero slot). Field names and their grounding are the
# parser's; this file only says where the bytes are.
meta:
  id: diag_0xb97f
  title: DIAG log 0xB97F - NR5G ML1 measurement database update
  license: Apache-2.0
  endian: le
seq:
  - id: version             # [0:2] u16 - THE version key (0x00 / 0x07 / 0x09 / 0x0A)
    type: u2
  - id: body
    type:
      switch-on: version
      cases:
        0x07: v07
        0x09: v09
        0x0a: v0a
        0x00: v00
        _: unknown_version
types:
  # --- v0x07: SDX55 (RM500Q-AE), 16-B record header, no counter word ----------
  v07:
    seq:
      - id: sub_version     # [2:4] u16 - 2
        type: u2
      - id: config_word     # [4:8] u32; low byte = num_cc, next byte = SSB period (ms)
        type: u4
      - id: frame_number    # [8:12]
        type: u4
      - id: timing_offset   # [12:16]
        type: s4
      - id: carriers
        type: cc_v07
        repeat: expr
        repeat-expr: num_cc
      - id: trailing        # non-truncation slack (diaggrok trailing_raw); empty on the fixture
        size-eos: true
    instances:
      num_cc:               # key: config's low byte is the CC count, not a constant
        value: config_word & 0xff
  # --- v0x09: SDX62 (RM520N-GL), 20-B record header ---------------------------
  v09:
    seq:
      - id: sub_version     # [2:4] u16 - 2
        type: u2
      - id: counter         # [4:8] u32 (v7 has no such word; diaggrok gives it 0 there)
        type: u4
      - id: config_word     # [8:12]
        type: u4
      - id: frame_number    # [12:16]
        type: u4
      - id: timing_offset   # [16:20]
        type: s4
      - id: carriers
        type: cc_v09
        repeat: expr
        repeat-expr: num_cc
      - id: trailing        # non-truncation slack (diaggrok trailing_raw); empty on every fixture
        size-eos: true
    instances:
      num_cc:
        value: config_word & 0xff
  # --- v0x0A: SDX72 (T99W640), 20-B header, 100-B one-beam cells ---------------
  v0a:
    seq:
      - id: sub_version     # [2:4] u16 - 2
        type: u2
      - id: counter         # [4:8]
        type: u4
      - id: config_word     # [8:12]
        type: u4
      - id: frame_number    # [12:16]
        type: u4
      - id: timing_offset   # [16:20]
        type: s4
      - id: carriers
        type: cc_v0a
        repeat: expr
        repeat-expr: num_cc
      - id: trailing        # non-truncation slack (diaggrok trailing_raw); empty on every fixture
        size-eos: true
    instances:
      num_cc:
        value: config_word & 0xff
  # --- v0x00: SDX72 (RG650V-NA, sub_version 3), 28-B meas header, multi-beam ---
  v00:
    seq:
      - id: sub_version     # [2:4] u16 - 3
        type: u2
      - id: counter         # [4:8]
        type: u4
      - id: config_word     # [8:12]
        type: u4
      - id: frame_number    # [12:16]
        type: u4
      - id: timing_offset   # [16:20]
        type: s4
      - id: carriers
        type: cc_v00
        repeat: expr
        repeat-expr: num_cc
      # Slack on v0 must be whole allocated-but-unpopulated beam slots; a partial
      # slot is EOF here and None in diaggrok (`trailing % 84`). One 84-B all-zero
      # slot on the zerotail fixture (== diaggrok trailing_raw).
      - id: slack
        type: beam_slot
        repeat: eos
    instances:
      num_cc:
        value: config_word & 0xff
  beam_slot:
    seq:
      - id: raw             # 84 B: one v0 beam block's size
        size: 84

  # --- CC blocks: 12-B identity, the meas header, then num_cells cells --------
  # Identity: nr_arfcn u32 (shared by the CC's cells), the [4:6] pair (num_cells
  # and the companion byte, version-ordered), serving_pci u16 (0xFFFF = no
  # serving cell), flags u32. Meas header: two serving RSRP words (/128 dBm
  # enrichment), then meas_tail, the rest of
  # the header kept raw. diaggrok's rx_beam_a/b (two u16, 0xFFFF = NA) are
  # meas_tail[0:4] on cc_meas 20, and on v0 serving_rsrp_c/d are meas_tail[0:8]
  # with rx_beam_a/b at [8:12]. meas_tail is the NA sentinel run
  # `ff ff ff ff | ff ff 00 00 | ff ff ff ff` on every fixture (v0 prepends 8
  # zero bytes).
  cc_v07:
    seq:
      - id: nr_arfcn        # [0:4]
        type: u4
      - id: num_cells       # [4] - v7 order
        type: u1
      - id: num_cells_companion   # [5] RAW, F3-silent (v7: serving cell's index; 0xFF = none)
        type: u1
      - id: serving_pci     # [6:8]
        type: u2
      - id: flags           # [8:12] serving SSB index in bits[3:0] (0xF = NA)
        type: u4
      - id: serving_rsrp_raw     # [12:16] s32
        type: s4
      - id: serving_rsrp_b_raw   # [16:20] s32 - a second RSRP, never an RSRQ
        type: s4
      - id: meas_tail       # [20:32] 12 B
        size: 12
      - id: cells
        type: cell_60
        repeat: expr
        repeat-expr: num_cells
  cc_v09:
    seq:
      - id: nr_arfcn        # [0:4]
        type: u4
      - id: num_cells_companion   # [4] RAW, F3-silent (v9: a presence flag, 0 / 0xFF)
        type: u1
      - id: num_cells       # [5]
        type: u1
      - id: serving_pci     # [6:8]
        type: u2
      - id: flags           # [8:12] serving SSB index in bits[3:0] (0xF = NA)
        type: u4
      - id: serving_rsrp_raw     # [12:16]
        type: s4
      - id: serving_rsrp_b_raw   # [16:20]
        type: s4
      - id: meas_tail       # [20:32] 12 B
        size: 12
      - id: cells
        type: cell_60
        repeat: expr
        repeat-expr: num_cells
  cc_v0a:
    seq:
      - id: nr_arfcn        # [0:4]
        type: u4
      - id: num_cells_companion   # [4] RAW, F3-silent
        type: u1
      - id: num_cells       # [5]
        type: u1
      - id: serving_pci     # [6:8]
        type: u2
      - id: flags           # [8:12] serving SSB index in bits[11:8] (0xF = NA)
        type: u4
      - id: serving_rsrp_raw     # [12:16]
        type: s4
      - id: serving_rsrp_b_raw   # [16:20]
        type: s4
      - id: meas_tail       # [20:32] 12 B
        size: 12
      - id: cells
        type: cell_100
        repeat: expr
        repeat-expr: num_cells
  cc_v00:
    seq:
      - id: nr_arfcn        # [0:4]
        type: u4
      - id: num_cells_companion   # [4] RAW, F3-silent
        type: u1
      - id: num_cells       # [5]
        type: u1
      - id: serving_pci     # [6:8]
        type: u2
      - id: flags           # [8:12] serving SSB index in bits[11:8] (0xF = NA)
        type: u4
      - id: serving_rsrp_raw     # [12:16]
        type: s4
      - id: serving_rsrp_b_raw   # [16:20]
        type: s4
      - id: meas_tail       # [20:40] 20 B: serving_rsrp_c/d, rx_beam_a/b, fill
        size: 20
      - id: cells
        type: cell_v00
        repeat: expr
        repeat-expr: num_cells

  # --- cells: the 16-B prefix (same offsets on every version), then beams ------
  # pci u16, pbch_sfn u16 (0..1023, NOT an SSB index), num_beams u32,
  # rsrp_raw / rsrq_raw s32 (/128 enrichment). beam_words is the beam block(s)
  # as wire-typed s32 words, diaggrok's raw surface; its named Nr5gBeam is a view
  # of the first beam's words (v9_44 layout on cell_60, v0_84 on the others). A
  # num_beams == 0 cell is the prefix alone.
  cell_60:                  # v07 / v09: one 44-B beam
    seq:
      - id: pci
        type: u2
      - id: pbch_sfn
        type: u2
      - id: num_beams
        type: u4
      - id: rsrp_raw
        type: s4
      - id: rsrq_raw
        type: s4
      - id: beam_words
        type: s4
        repeat: expr
        repeat-expr: 'num_beams == 0 ? 0 : 11'
  cell_100:                 # v0a: one 84-B beam (_BEAM_EXTRA 0 by observation)
    seq:
      - id: pci
        type: u2
      - id: pbch_sfn
        type: u2
      - id: num_beams
        type: u4
      - id: rsrp_raw
        type: s4
      - id: rsrq_raw
        type: s4
      - id: beam_words
        type: s4
        repeat: expr
        repeat-expr: 'num_beams == 0 ? 0 : 21'
  cell_v00:                 # v00: num_beams 84-B beams
    seq:
      - id: pci
        type: u2
      - id: pbch_sfn
        type: u2
      - id: num_beams
        type: u4
      - id: rsrp_raw
        type: s4
      - id: rsrq_raw
        type: s4
      # 21 words per beam. The `<= 1024` guard narrows the u4 for the profile's
      # width rule; past it the count is an overrun (divergence 3 above).
      - id: beam_words
        type: s4
        repeat: expr
        repeat-expr: 'num_beams <= 1024 ? num_beams * 21 : 21525'

  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: ground, fixtures: 4}
  0x07: {f3: bound, verdict: ground, fixtures: 1}
  0x09: {f3: bound, verdict: ground, fixtures: 7}
  0x0a: {f3: bound, verdict: ground, fixtures: 4}
