# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB13E - LTE LL1 per-carrier, per-subframe timing log.
# Registry name LOG_LTE_LL1_PUCCH_POWER_CONTROL_REPORT; the content fits the
# alias LOG_LTE_LL1_USLEEP_INFORMATION better. Layout only. Source of truth;
# do NOT hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: one type per LAYOUT REGIME behind
# `switch-on: version`, every byte a named sequential field, no pos:
# instances. Every version is a 4 B header and N entries, one per subframe:
#
#   [0]    version
#   [1]    b4 num_entries (N, 1..10), b4 carrier_idx (0..4)
#   [2:4]  reserved_2, zero on every record measured
#   [4:]   N x entry
#
# byte[0] selects the entry layout:
#
#   * 0x6b -> v6b, 36 B entry (MDM9x50: EP06-A, MiFi 7730L).
#   * 0x7a -> v7a, 40 B entry (MDM9x50: EM7511, EM7565, LM960). No clock slot.
#   * 0x8e -> v8e, 44 B entry (SDX24: EM160R-GL, EM120R-GL, T99W175).
#   * 0xa2, 0xa3, 0xa4, 0xa9 -> va, 40 B entry (SDX55, SDX62 / SDX65, and
#     the two SDX72 forms).
#
# Every entry starts with sf_word (u16: bits 0-9 SFN, bits 10-13 subframe,
# bits 14-15 flags), word2 (u16) and word4 (u32). ts_ref is a 19.2 MHz
# 24-bit counter (the STMR): at entry +12 on v6b / v8e, +8 on va. The rest of
# each entry is tail_words, a run of u32 words. On live va and v8e records
# several of them carry the same clock earlier in the subframe; no firmware
# print names them, so they stay raw.
#
# Each of the seven versions is a registered Variant, so every version's
# fixtures are diffed. Any other version lands in `unknown_version` with its
# bytes kept (diaggrok declines it).
#
# RAW_FIELDS (per version): version, num_entries, carrier_idx, reserved_2, and
# per entry sf_word, word2, word4, word8 (v6b / v8e), ts_ref (not v7a) and
# tail_words. That is every byte of the record: the per-version test rebuilds
# the payload from them.
#
# EVERY BYTE IS A NAMED SEQ FIELD, and that is what found the gap. diaggrok v6
# decoded only the SFN / subframe / flags of sf_word and the ts_ref slot; word2,
# word4, word8 and the tail words were reachable only inside an opaque per-entry
# raw blob, and reserved_2 only inside body_raw. word2 and word4 are live on
# every version. diaggrok v7 exposes them all as wire words, and they are in
# the diff.
#
# F3 verdicts: v0x6b / v0x7a / v0xa4 / v0xa9 GROUND for the SFN and
# subframe of sf_word (firmware prints of the absolute subframe), and v0xa9
# for ts_ref (the PDCCH interrupt print's curr_stmr reads the same clock).
# v0x8e / v0xa2 / v0xa3 SILENT. No print labels word2, word4, word8 or a tail
# word, so they are raw words here, not named fields. 0x60: SILENT on v0xa2
# (RM500Q-AE, 58 event ids) and v0xa9 (FX4200, 9 ids): no LTE LL1 event in
# either stream. Not checked on the other five versions.
#
# ENRICHMENT, out of the diff: sfn / subframe / flags (masks of sf_word; diaggrok
# sets sfn and subframe to None when subframe > 9), ts_ref with 0 read as None,
# config_word and data_density (diaggrok summaries over the whole record),
# body_raw and payload_size.
#
# Record length: diaggrok returns None unless the record is exactly
# 4 + stride * N with N >= 1. A short record is a parse error here; a long one
# keeps its surplus in `trailing` (empty on every committed fixture).
#
# Fixtures (diaggrok's tests/data/diag_0xb13e_*.hex, real records): v0x6b
# EP06-A n2, v0x7a EM7511 n10, v0x8e EM160R-GL n10, v0xa2 SIM8202G-M2 n2,
# v0xa3 RM520N-GL n2 (idle) and n2 (live clock slots), v0xa4 T99W640 n2, v0xa9
# FX4200 n2.
meta:
  id: diag_0xb13e
  title: DIAG log 0xB13E - LTE LL1 per-carrier, per-subframe timing log
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x6b: v6b
        0x7a: v7a
        0x8e: v8e
        0xa2: va
        0xa3: va
        0xa4: va
        0xa9: va
        _: unknown_version
types:
  v6b:
    doc: Version 0x6b, 4 + 36 * N B.
    seq:
      - id: num_entries     # [1] bits 4-7
        type: b4
      - id: carrier_idx     # [1] bits 0-3
        type: b4
      - id: reserved_2      # [2:4] zero on every record measured
        type: u2
      - id: entries
        type: entry_v6b
        repeat: expr
        repeat-expr: num_entries
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  v7a:
    doc: Version 0x7a, 4 + 40 * N B.
    seq:
      - id: num_entries     # [1] bits 4-7
        type: b4
      - id: carrier_idx     # [1] bits 0-3
        type: b4
      - id: reserved_2      # [2:4] zero on every record measured
        type: u2
      - id: entries
        type: entry_v7a
        repeat: expr
        repeat-expr: num_entries
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  v8e:
    doc: Version 0x8e, 4 + 44 * N B.
    seq:
      - id: num_entries     # [1] bits 4-7
        type: b4
      - id: carrier_idx     # [1] bits 0-3
        type: b4
      - id: reserved_2      # [2:4] zero on every record measured
        type: u2
      - id: entries
        type: entry_v8e
        repeat: expr
        repeat-expr: num_entries
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  va:
    doc: Versions 0xa2, 0xa3, 0xa4 and 0xa9, 4 + 40 * N B.
    seq:
      - id: num_entries     # [1] bits 4-7
        type: b4
      - id: carrier_idx     # [1] bits 0-3
        type: b4
      - id: reserved_2      # [2:4] zero on every record measured
        type: u2
      - id: entries
        type: entry_va
        repeat: expr
        repeat-expr: num_entries
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  entry_v6b:
    doc: One subframe, 36 B (v0x6b).
    seq:
      - id: sf_word         # +0 bits 0-9 SFN, 10-13 subframe, 14-15 flags (enrichment masks)
        type: u2
      - id: word2           # +2 unlabeled
        type: u2
      - id: word4           # +4 unlabeled (1 on the fixture)
        type: u4
      - id: word8           # +8 unlabeled
        type: u4
      - id: ts_ref          # +12 19.2 MHz 24-bit counter
        type: u4
      - id: tail_words      # +16..+36 unlabeled
        type: u4
        repeat: expr
        repeat-expr: 5
  entry_v7a:
    doc: One subframe, 40 B (v0x7a). No clock slot.
    seq:
      - id: sf_word         # +0 bits 0-9 SFN, 10-13 subframe, 14-15 flags (enrichment masks)
        type: u2
      - id: word2           # +2 unlabeled (0x0010 on the fixture)
        type: u2
      - id: word4           # +4 unlabeled (2 or 3 on the fixture)
        type: u4
      - id: tail_words      # +8..+40 unlabeled
        type: u4
        repeat: expr
        repeat-expr: 8
  entry_v8e:
    doc: One subframe, 44 B (v0x8e).
    seq:
      - id: sf_word         # +0 bits 0-9 SFN, 10-13 subframe, 14-15 flags (enrichment masks)
        type: u2
      - id: word2           # +2 unlabeled
        type: u2
      - id: word4           # +4 unlabeled
        type: u4
      - id: word8           # +8 unlabeled
        type: u4
      - id: ts_ref          # +12 19.2 MHz 24-bit counter
        type: u4
      - id: tail_words      # +16..+44 unlabeled; +20 / +24 carry the same clock
        type: u4
        repeat: expr
        repeat-expr: 7
  entry_va:
    doc: One subframe, 40 B (v0xa2 / v0xa3 / v0xa4 / v0xa9).
    seq:
      - id: sf_word         # +0 bits 0-9 SFN, 10-13 subframe, 14-15 flags (enrichment masks)
        type: u2
      - id: word2           # +2 unlabeled
        type: u2
      - id: word4           # +4 unlabeled
        type: u4
      - id: ts_ref          # +8 19.2 MHz 24-bit counter (the STMR on v0xa9)
        type: u4
      - id: tail_words      # +12..+40 unlabeled; on live records more of the same clock
        type: u4
        repeat: expr
        repeat-expr: 7
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x6b: {f3: bound, verdict: ground, fixtures: 1}
  0x7a: {f3: bound, verdict: ground, fixtures: 1}
  0x8e: {f3: bound, verdict: ground, fixtures: 1}
  0xa2: {f3: bound, verdict: silent, fixtures: 1}
  0xa3: {f3: bound, verdict: silent, fixtures: 2}
  0xa4: {f3: bound, verdict: ground, fixtures: 1}
  0xa9: {f3: bound, verdict: ground, fixtures: 1}
