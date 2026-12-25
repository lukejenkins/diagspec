# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB12E - LTE LL1 PBCH Decoding Results. One record is
# one batch of frequency-offset hypotheses inside a PBCH decode attempt, with a
# 12-entry per-hypothesis metric table. Layout only. Source of truth; do NOT
# hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: one type per LAYOUT REGIME
# behind `switch-on: version`, every byte a named sequential field, no pos:
# instances. byte[0] `version` selects one of three fixed-size layouts:
#
#   * 0x02, 0x65 -> v02_v65, 184 B (MDM9x07 / 9x30 / 9x50-class, Bandluxe).
#   * 0x03 -> v03, 280 B (Sierra EM7355, MDM9x15; diaggrok v5). The
#     184 B header byte for byte, but each hypothesis entry is 12 B
#     (hypothesis_v03: the 4 B entry + metric_b, aux_a, pad_b, aux_b, pad_c),
#     so the table spans 8-151 and trailer_unk sits at 152, tail_raw 153-279.
#   * 0x79, 0x8e -> v79_v8e, 188 B (SDX24 / SDX55 / SDX6x-class). Same fields;
#     the gap after pci_word is 3 B instead of 1, and hdr_unk_b plus one more
#     gap byte sit before the table, which moves it from offset 8 to 12.
#
# Each of the five versions is a registered Variant (the equivalence registry), so
# every version's fixtures are diffed, not only one per regime. Any other
# version lands in `unknown_version` with its bytes kept (diaggrok declines it).
#
# RAW_FIELDS (per version): version, pci_word, hdr_gap_a_raw, freq_offset,
# hdr_unk_a, hdr_unk_b (188 B only), hdr_gap_b_raw, the table as
# hypotheses[].idx_raw / .metric / .pad, trailer_unk, tail_raw. That is every
# byte of the record: the per-version test rebuilds the payload from them.
#
# EVERY BYTE IS A NAMED SEQ FIELD, and that is what found the gap (the
# every-byte-named star rule). diaggrok v3 read past byte 3 and byte 7 (184 B) and
# bytes 3-5 and 10-11 (188 B), calling them "(0 on corpus)". Sidecar offset
# histograms over 276,547 records say byte 3 is 0x01 on 7,004
# v0x02 records, all from Bandluxe C505 / C525; the other gap bytes are zero
# on every record. diaggrok v4 surfaces both runs raw (hdr_gap_a_raw,
# hdr_gap_b_raw) and they are in the diff.
#
# F3 verdict: v0x02 LABELED for the PCI only
# (lte_ml1_bplmn_int.c:1485 EXEC_ACTION_PBCH <earfcn>, <pci>); v0x65 / v0x79 /
# v0x8e SILENT. 0x60: v0x02 silent, the others absent. F3 names no gap byte,
# no trailer byte and no tail byte, so those are raw bytes here, not named
# fields. pci_word stays one u16: its bit split (pci / freq_batch / attempt)
# is diaggrok's reading, and on Bandluxe bits 9-12 behave as one index.
#
# ENRICHMENT, out of the diff: pci, freq_batch and attempt (masks of
# pci_word); hyp_idx and pass_flag_candidate (masks of idx_raw).
#
# Record length: diaggrok returns None unless the record is EXACTLY 184 / 188
# B. A short record is a parse error here; a long one keeps its surplus in
# `trailing` (empty on every committed fixture) where diaggrok declines.
#
# Fixtures (diaggrok's tests/data/diag_0xb12e_v0x*.hex, real records):
# v0x02 Franklin T9 + two Bandluxe C505 (byte 3 = 0x01, live tail), v0x03
# EM7355 flag + noflag, v0x65 MC7411 + FM101-GL (hdr_unk_a = 1), v0x79 LM960,
# v0x8e SIM8202G-M2.
#
# v0x03 pad_c is a 3 B run here (Kaitai has no u3); diaggrok reads it as an
# int, so it is out of the diff and cross-checked in the per-version test.
meta:
  id: diag_0xb12e
  title: DIAG log 0xB12E - LTE LL1 PBCH decoding results
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x02: v02_v65
        0x03: v03
        0x65: v02_v65
        0x79: v79_v8e
        0x8e: v79_v8e
        _: unknown_version
types:
  v02_v65:
    doc: 184 B record (version byte + 183 B). Versions 0x02 and 0x65.
    seq:
      - id: pci_word        # [1:3] bits 0-8 PCI; the rest is diaggrok's split (enrichment)
        type: u2
      - id: hdr_gap_a_raw   # [3] unlabeled; 0x01 on Bandluxe v0x02, else 0x00
        size: 1
      - id: freq_offset     # [4:6] signed frequency offset of this hypothesis
        type: s2
      - id: hdr_unk_a       # [6] unlabeled (0..2)
        type: u1
      - id: hdr_gap_b_raw   # [7] unlabeled; 0x00 on all 70,105 records measured
        size: 1
      - id: hypotheses      # [8:56] 12 x 4 B
        type: hypothesis
        repeat: expr
        repeat-expr: 12
      - id: trailer_unk     # [56] unlabeled
        type: u1
      - id: tail_raw        # [57:184] unlabeled; zero on the T9, dense on Bandluxe
        size: 127
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  v03:
    doc: 280 B record (version byte + 279 B). Version 0x03 (Sierra EM7355, MDM9x15).
    seq:
      - id: pci_word        # [1:3] bits 0-8 PCI (F3 lte_ml1_cdb.c:1766, 34/38); rest is enrichment
        type: u2
      - id: hdr_gap_a_raw   # [3] live: a 40 ms (PBCH TTI) counter, CANDIDATE (diaggrok v5)
        size: 1
      - id: freq_offset     # [4:6] signed, grid -1600..+1600 in 400s
        type: s2
      - id: hdr_unk_a       # [6] unlabeled (0 on corpus)
        type: u1
      - id: hdr_gap_b_raw   # [7] unlabeled (0 on corpus)
        size: 1
      - id: hypotheses      # [8:152] 12 x 12 B
        type: hypothesis_v03
        repeat: expr
        repeat-expr: 12
      - id: trailer_unk     # [152] unlabeled
        type: u1
      - id: tail_raw        # [153:280] unlabeled. Read from [152] (trailer_unk is the
                            # low byte of word 0), [152:280] is 32 LE u32, each with a
                            # zero top byte on both committed fixtures
        size: 127
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  v79_v8e:
    doc: 188 B record (version byte + 187 B). Versions 0x79 and 0x8e.
    seq:
      - id: pci_word        # [1:3] bits 0-8 PCI; the rest is diaggrok's split (enrichment)
        type: u2
      - id: hdr_gap_a_raw   # [3:6] unlabeled; 0x000000 on all 206,442 records measured
        size: 3
      - id: freq_offset     # [6:8] signed frequency offset of this hypothesis
        type: s2
      - id: hdr_unk_a       # [8] unlabeled (0..2)
        type: u1
      - id: hdr_unk_b       # [9] unlabeled (50..62)
        type: u1
      - id: hdr_gap_b_raw   # [10:12] unlabeled; 0x0000 on all 206,442 records measured
        size: 2
      - id: hypotheses      # [12:60] 12 x 4 B
        type: hypothesis
        repeat: expr
        repeat-expr: 12
      - id: trailer_unk     # [60] unlabeled (1..7)
        type: u1
      - id: tail_raw        # [61:188] unlabeled
        size: 127
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  hypothesis:
    doc: One PBCH blind-decode hypothesis (4 B), shared by both regimes.
    seq:
      - id: idx_raw         # bits 0-3 hyp_idx, bit 4 pass-flag candidate (enrichment)
        type: u1
      - id: metric          # unlabeled per-hypothesis metric
        type: u2
      - id: pad             # 0x00 on every record measured
        type: u1
  hypothesis_v03:
    doc: One v0x03 PBCH hypothesis (12 B) - the 4 B entry plus 8 v0x03-only bytes.
    seq:
      - id: idx_raw         # +0 bits 0-3 hyp_idx, bit 4 pass-flag candidate (enrichment)
        type: u1
      - id: metric          # +1 unlabeled per-hypothesis metric
        type: u2
      - id: pad             # +3 0x00 on every record measured
        type: u1
      - id: metric_b        # +4 unlabeled; & 0x7FFF tracks metric (r = 0.97), bit 15 ~half
        type: u2
      - id: aux_a           # +6 unlabeled (18..60)
        type: u1
      - id: pad_b           # +7
        type: u1
      - id: aux_b           # +8 unlabeled (0..45)
        type: u1
      - id: pad_c           # +9 3 B; diaggrok's u24 pad_c (out of the diff)
        size: 3
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x02: {f3: bound, verdict: ground, fixtures: 3}
  0x03: {f3: bound, verdict: ground, fixtures: 2}
  0x65: {f3: bound, verdict: ground, fixtures: 2}
  0x79: {f3: bound, verdict: ground, fixtures: 1}
  0x8e: {f3: bound, verdict: silent, fixtures: 1}
