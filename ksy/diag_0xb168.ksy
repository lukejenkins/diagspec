# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB168 - LTE ML1 RACH MSG2 (Random Access Response) report.
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# One record per RAR the UE accepts (MSG2 of the RACH, after a 0xB167 MSG1).
# Per-version profile, docs/ksy-profile.md: byte[0] `version` selects
# one of TWO 12 B layouts that carry the same three RAR quantities (TC-RNTI,
# absolute timing advance, RAR SFN/subframe) at different offsets:
#
#   * version=0x18 -> SDX20 onward (LM960, EM120R, RM500Q, RM520N-GL, LV55,
#     EM9291, ...): a u32 RAR word @4 packing tc_rnti in bits 10-25, then the
#     RAR timing u16 @8 and the timing advance u16 @10.
#   * version=0x01 -> MDM9x07 / MDM9x30 (EG25-G, MC7455): RAR timing u16 @4,
#     timing advance u16 @6, a raw byte @8, tc_rnti u16 @9 (unaligned), a raw
#     byte @11.
#
# Any other version lands in `unknown_version` with its bytes kept (diaggrok
# declines it).
#
# EVERY BYTE IS A NAMED SEQ FIELD, in wire order, so the 12 B of every corpus
# record are tiled exactly. RAW_FIELDS (the equivalence registry), one Variant per
# version, are the fields diaggrok v3 already exposes:
#   v18: hdr_raw (3 B), rar_word_raw (u4), rar_sfn, rar_subframe, timing_advance
#   v01: hdr_raw (3 B), rar_sfn, rar_subframe, timing_advance, byte8_raw,
#        tc_rnti, tail_raw (1 B)
# rar_sfn / rar_subframe are value instances slicing the rar_timing_raw u2
# (sfn bits 0-9, subframe bits 12-15); a u2 slice is inside the profile's
# width rule. Bits 10-11 of that word are 0 on every corpus record; diaggrok
# does not name them and neither does this diff (the per-version test pins
# them at 0 on the fixtures).
#
# ENRICHMENT PUNT (out of the diff): diaggrok's slices of the v18 u32 RAR word,
# tc_rnti = (rar_word >> 10) & 0xFFFF, contention_based = bit 3,
# word_flags_raw = bits 0-9, word_hi_raw = bits 26-31. They cannot be value
# instances: the width rule puts a u4 outside the shared [-2^31, 2^31) domain,
# and a byte-crossing bN run is refused (profile § Bit fields). The diff covers
# the whole word as rar_word_raw; the per-version test checks every slice
# against it on every fixture.
#
# F3: tc_rnti and timing_advance are F3-labeled on both versions
# (v18 `lte_mac_rach.c tmp_rnti` + `ULM apply ta`; v01 `lte_ml1_dlm_schd.c
# Temp(16bit)` + legacy TA hash). F3 is silent on hdr_raw, byte8_raw,
# tail_raw and rar_word bits 0-9 / 26-31, so those stay raw, not named.
#
# Record length: every corpus record is exactly 12 B, and no field is modelled
# past byte 12. A short record is a parse error here (diaggrok returns None).
meta:
  id: diag_0xb168
  title: DIAG log 0xB168 - LTE ML1 RACH Msg2 (random access response)
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] Layer-1 version gate: 0x18 / 0x01 (both 12 B)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x18: v18
        0x01: v01
        _: unknown_version
types:
  v18:
    doc: 12 B SDX20-onward record (version byte + 11 B).
    seq:
      - id: hdr_raw          # [1:4] raw firmware scratch, no oracle
        size: 3
      - id: rar_word_raw     # [4:8] bits 0-9 flags (bit 3 contention_based), 10-25 tc_rnti, 26-31 raw
        type: u4
      - id: rar_timing_raw   # [8:10] sfn bits 0-9, bits 10-11 zero, subframe bits 12-15
        type: u2
      - id: timing_advance   # [10:12] RAR absolute TA command (TS 36.321 6.1.3.3), 0..1282
        type: u2
    instances:
      rar_sfn:
        value: rar_timing_raw & 0x3ff
      rar_subframe:
        value: (rar_timing_raw >> 12) & 0xf
  v01:
    doc: 12 B MDM9x07 / MDM9x30 record (version byte + 11 B).
    seq:
      - id: hdr_raw          # [1:4] raw firmware scratch, no oracle
        size: 3
      - id: rar_timing_raw   # [4:6] sfn bits 0-9, bits 10-11 zero, subframe bits 12-15
        type: u2
      - id: timing_advance   # [6:8] RAR absolute TA command, 0..1282
        type: u2
      - id: byte8_raw        # [8] raw (0x43 corpus-wide), no oracle
        type: u1
      - id: tc_rnti          # [9:11] Temporary C-RNTI granted by the RAR (unaligned)
        type: u2
      - id: tail_raw         # [11] raw, no oracle; bytes to match diaggrok's tail_raw
        size: 1
    instances:
      rar_sfn:
        value: rar_timing_raw & 0x3ff
      rar_subframe:
        value: (rar_timing_raw >> 12) & 0xf
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 2}
  0x18: {f3: bound, verdict: ground, fixtures: 3}
