# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB0CD - LOG_LTE_RRC_SUPPORTED_CA_COMBOS,
# the modem's LTE RRC supported carrier-aggregation band-combination table.
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# Per-version profile (docs/ksy-profile.md): one type per wire version
# behind `switch-on: version`. byte[0] selects one of THREE layouts:
#
#   * 0x20 -> 3603 B, MDM9x50/SDX20 (Sierra EM7511/EM7565/MC7411, Telit LM960,
#     Quectel EM061K): version, num_combos, reserved, then a FIXED envelope of
#     100 combo slots x 6 CC slots x 6 B.
#   * 0x28 -> 4203 B, SDX55-class (RM500Q, Inseego M2000, Wistron LV55, Compal
#     RXM-G1, Foxconn T99W175): the same 100 x 6 envelope, 7 B CCs.
#   * 0x29 -> variable, SDX6x/SDX7x (RM520N-GL, EM9291, TCL MW513U): version,
#     num_combos, then num_combos LENGTH-PREFIXED slots (u1 cc_count +
#     cc_count x 7 B), then 100 - num_combos tail bytes, one per unpopulated
#     slot, with no CC bodies (zero on most records; non-zero, stale-CC-shaped,
#     on the T99W640 SDX72 n=3 123 B record), kept raw as `tail_bytes`.
#     No reserved byte. v0x29's CC is v0x28's with bytes 3 and 4 swapped
#     (comboCap whole-combo join, parser notes).
#
# EVERY BYTE IS A NAMED SEQ FIELD, including the whole 100-slot envelope.
# diaggrok reads only slots [0, num_combos) on v0x20/v0x28 and drops band-0 CCs
# and empty combos; this spec reads all of it, so the per-version test can pin
# what the filter throws away. A corpus walk shows that the slots PAST
# num_combos carry STALE MEMORY on v0x20 (pointer-shaped words in 3 of 8 walked
# records with num_combos < 100: EM7511, MC7411, EM061K) - not combo data, so
# diaggrok's num_combos bound is correct and the bytes stay raw here.
#
# Field names follow diaggrok. CC+3 on v0x20 keeps diaggrok's historical name
# `reserved_0x02` ({2,4}, not grounded); on v0x28 the same byte is the
# comboCap-grounded DL MIMO code (`mimo_dl_idx`), on v0x29 it moves to CC+4.
# CC+5 / CC+6 are the same bytes on v0x28 and v0x29 (domains {0,1,4} /
# {0,1,2,5}, same pairing); no F3 print names them (comboCap's `ul max ant` is
# 0 on every UL CC), so `mimo_ul_idx` / `modulation` are inherited labels,
# raw. On v0x20, CC+5 is `ul_enabled` raw ({0,1} on every walked record).
#
# Record length: diaggrok declines a v0x20 / v0x28 record that is not exactly
# 3603 / 4203 B, and a v0x29 record whose 100-slot walk does not land exactly
# on the end. Here a short record is a parse error and a long one keeps its
# surplus in `trailing` (empty on every committed fixture).
#
# RAW_FIELDS / enrichment: the header scalars are in the four-way diff. The CC
# arrays are layout here, but diaggrok exposes them FILTERED (num_combos bound,
# band != 0, non-empty combos), so they are cross-checked CC-for-CC in
# tests/test_diag_0xb0cd_per_version.py rather than diffed path-for-path. The
# bandwidth-class names and v0x29's derived `ul_enabled` are diaggrok
# enrichment.
meta:
  id: diag_0xb0cd
  title: DIAG log 0xB0CD - LTE RRC supported CA band combinations
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] Layer-1 version gate: 0x20 / 0x28 / 0x29
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x20: v20
        0x28: v28
        0x29: v29
        _: unknown_version
types:
  v20:
    doc: 3603 B MDM9x50/SDX20 record, 100 combo slots x 6 CCs x 6 B.
    seq:
      - id: num_combos       # [1] populated slots (diaggrok reads min(n, 100))
        type: u1
      - id: reserved         # [2] 0x00 on every corpus record
        type: u1
      - id: slots
        type: combo_v20
        repeat: expr
        repeat-expr: 100
      - id: trailing         # surplus past 3603 B (diaggrok declines it)
        size-eos: true
  combo_v20:
    seq:
      - id: ccs
        type: cc_v20
        repeat: expr
        repeat-expr: 6
  cc_v20:
    seq:
      - id: band             # [0:2] LTE band; 0 = empty CC slot
        type: u2
      - id: dl_bw_class      # [2] 1=A .. 6=F (36.101 Table 5.6A-1)
        type: u1
      - id: reserved_0x02    # [3] {2,4}; not grounded on v0x20
        type: u1
      - id: ul_bw_class      # [4] 0=none, 1=A ..
        type: u1
      - id: ul_enabled       # [5] raw; diaggrok bool()s it ({0,1} corpus)
        type: u1
  v28:
    doc: 4203 B SDX55-class record, 100 combo slots x 6 CCs x 7 B.
    seq:
      - id: num_combos       # [1]
        type: u1
      - id: reserved         # [2] 0x00 on every corpus record
        type: u1
      - id: slots
        type: combo_v28
        repeat: expr
        repeat-expr: 100
      - id: trailing         # surplus past 4203 B (diaggrok declines it)
        size-eos: true
  combo_v28:
    seq:
      - id: ccs
        type: cc_v28
        repeat: expr
        repeat-expr: 6
  cc_v28:
    seq:
      - id: band             # [0:2]
        type: u2
      - id: dl_bw_class      # [2]
        type: u1
      - id: mimo_dl_idx      # [3] DL MIMO code (diaggrok also `reserved_0x02`)
        type: u1
      - id: ul_bw_class      # [4]
        type: u1
      - id: mimo_ul_idx      # [5] raw {0,1,4}; diaggrok `ul_enabled` = bool()
        type: u1
      - id: cc_ext           # [6] raw {0,1,2,5}
        type: u1
  v29:
    doc: |
      Variable-size SDX6x/SDX7x record: num_combos length-prefixed combo slots,
      then one byte per unpopulated slot with no CC body. That tail is zero on
      most records; the T99W640 (SDX72) n=3 record's 97 B tail is non-zero and
      stale-CC-shaped, so it is kept raw.
    seq:
      - id: num_combos       # [1] n, the bodied slots
        type: u1
      - id: slots
        type: combo_v29
        repeat: expr
        repeat-expr: num_combos
      - id: tail_bytes       # 100 - n bytes, one per unpopulated slot (raw)
        size: 100 - num_combos
        if: num_combos <= 100
      - id: trailing         # surplus past the 100-slot envelope (diaggrok declines it)
        size-eos: true
  combo_v29:
    seq:
      - id: cc_count         # CCs in this slot; 0 = empty slot
        type: u1
      - id: ccs
        type: cc_v29
        repeat: expr
        repeat-expr: cc_count
  cc_v29:
    seq:
      - id: band             # [0:2]
        type: u2
      - id: dl_bw_class      # [2]
        type: u1
      - id: ul_bw_class      # [3] (v0x28's [4])
        type: u1
      - id: mimo_dl_idx      # [4] (v0x28's [3])
        type: u1
      - id: mimo_ul_idx      # [5]
        type: u1
      - id: modulation       # [6] same byte as v0x28 cc_ext (diaggrok sets both)
        type: u1
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x20: {f3: bound, verdict: ground, fixtures: 2}
  0x28: {f3: bound, verdict: ground, fixtures: 5}
  0x29: {f3: bound, verdict: ground, fixtures: 6}
