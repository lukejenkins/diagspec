# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB133 - LTE LL1 Doppler-estimation accumulator, one 32 B record
# per (subframe, carrier). The vendor log viewer lists the code as
# RESERVED. Layout only. Source of truth; do NOT hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: byte[0] `version` is the
# Layer-1 gate. The two on-wire versions share ONE layout regime, so both cases
# point at `v79_va1`:
#
#   * 0x79 - MDM9250 / SDX24 / SDX12 (EM7565, EM7511, MC7411, EM160R-GL, FM101-GL)
#   * 0xA1 - SDX55 / SDX62 (RM520N-GL, RM500Q, EM9291, EM9190, LV55, m2000, ...)
#
# 13.47M records in 491 sidecars, every one of them 32 B on both versions (the
# ~30 other sizes are lone HDLC misframes; diaggrok accepts exactly 32 B). Any
# other byte-0 value lands in `unknown_version` with its bytes kept.
#
# HEADER. diaggrok reads +0 as one LE u32 bitfield: version bits 0-7, subframe
# 8-11, SFN 12-21, hdr_bits22_29 22-29, carrier_idx 30-31. SFN and
# hdr_bits22_29 cross byte boundaries, which the profile's bit rule forbids
# (bN <= 8, MSB-first, never crossing a byte). So header bytes 1-3 are raw u1
# seq fields and the four fields are value instances (the 0xB114 / 0xB176
# idiom), all far inside the shared i32 domain:
#   subframe      = hdr_b1 & 0xF                        (bits 8-11)
#   sfn           = (hdr_b2 & 0x3F) << 4 | hdr_b1 >> 4  (bits 12-21)
#   hdr_bits22_29 = (hdr_b3 & 0x3F) << 2 | hdr_b2 >> 6  (bits 22-29)
#   carrier_idx   = hdr_b3 >> 6                         (bits 30-31)
# Not bN seq fields with arithmetic on them: ksc's C++ reads bN as uint64_t and
# types the composition int32_t, where our emitter's is int64_t, so the
# optional ksc cross-check (test_ours_equals_ksc) refuses the API. u1 math is
# int32_t in both.
#
# BODY. The three 48-bit accumulators are each read as their two native wire
# words, a u32 low word and a u16 high word (the 0x1526 rcvr_time_lo/hi
# precedent): a composed 48-bit value lies outside the profile's [-2^31, 2^31)
# width domain. diaggrok exposes matching acc_*_lo / acc_*_hi wire-word
# properties; its composed acc_a / acc_b / acc_xcorr are the canonical decode.
#
# THE AUDIT FINDING (diaggrok v4). diaggrok v3 masked bytes 24-29 to 46 bits
# before keeping anything, so bits 46-47 (the top two bits of byte 29) were
# never surfaced. The sidecars show byte 29 is only ever 0x00 or 0x3F (the sign
# extension of a 46-bit value) on all 13.47M records, so nothing was lost so
# far, but a firmware that set them would have decoded silently wrong. diaggrok
# v4 keeps the unmasked word as acc_xcorr_raw, and acc_xcorr_hi here is that raw
# u16 with bits 46-47 included, so the diff now covers them.
#
# RAW_FIELDS (every byte of the record): version, subframe, sfn,
# hdr_bits22_29, carrier_idx, status, accum_count, word6, acc_a_lo/hi, s16_14,
# acc_b_lo/hi, word22, acc_xcorr_lo/hi, tail.
#
# ENRICHMENT PUNT (out of the diff): diaggrok's accum_valid (status bit 3, a
# CANDIDATE semantic flag), the composed / sign-extended acc_a, acc_b,
# acc_xcorr, and payload_size. Accumulator meanings are CANDIDATE.
#
# F3: v0x79 GROUNDED (lte_LL1_doppler_est_algo.c Doppler DMS / Doppler Init,
# EM7565); v0xa1 SILENT (no LL1 Doppler site in 24 F3-bearing SDX55/62
# captures); 0x60 absent (event_defs.h has no Doppler event).
#
# Record length: a short record is a parse error here; a long one keeps its
# surplus in `trailing` where diaggrok declines (its size gate is exactly 32 B).
meta:
  id: diag_0xb133
  title: DIAG log 0xB133 - LTE LL1 Doppler-estimation accumulator
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 gate: 0x79 / 0xA1 (header bits 0-7)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x79: v79_va1
        0xa1: v79_va1
        _: unknown_version
types:
  v79_va1:
    doc: 32 B Doppler accumulator record (version byte + 31 B), shared by v0x79 and v0xA1.
    seq:
      - id: hdr_b1              # [1] header bits 8-15: subframe (lo nibble) | SFN bits 0-3 (hi nibble)
        type: u1
      - id: hdr_b2              # [2] header bits 16-23: SFN bits 4-9 (lo 6) | hdr_bits22_29 bits 0-1 (hi 2)
        type: u1
      - id: hdr_b3              # [3] header bits 24-31: hdr_bits22_29 bits 2-7 (lo 6) | carrier_idx (hi 2)
        type: u1
      - id: status              # [4] raw; bit 3 = accum_valid CANDIDATE (enrichment)
        type: u1
      - id: accum_count         # [5] samples accumulated since the last Doppler init
        type: u1
      - id: word6               # [6] raw u16, {0,1} in the corpus
        type: u2
      - id: acc_a_lo            # [8] acc_a u48 low word
        type: u4
      - id: acc_a_hi            # [12] acc_a u48 high word
        type: u2
      - id: s16_14              # [14] raw small signed value
        type: s2
      - id: acc_b_lo            # [16] acc_b u48 low word
        type: u4
      - id: acc_b_hi            # [20] acc_b u48 high word
        type: u2
      - id: word22              # [22] raw u16
        type: u2
      - id: acc_xcorr_lo        # [24] acc_xcorr wire word low 32 bits
        type: u4
      - id: acc_xcorr_hi        # [28] raw u16: bits 32-45 of the s46, plus bits 46-47 (always 0)
        type: u2
      - id: tail                # [30] raw u16, always 0 in the corpus
        type: u2
      - id: trailing            # [32] surplus past 32 B (empty on every real record)
        size-eos: true
    instances:
      subframe:
        value: hdr_b1 & 0xf
      sfn:
        value: (hdr_b2 & 0x3f) << 4 | hdr_b1 >> 4
      hdr_bits22_29:
        value: (hdr_b3 & 0x3f) << 2 | hdr_b2 >> 6
      carrier_idx:
        value: hdr_b3 >> 6
  unknown_version:
    doc: A version this spec does not model; diaggrok declines it. Bytes kept.
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x79: {f3: bound, verdict: ground, fixtures: 2}
  0xa1: {f3: bound, verdict: silent, fixtures: 2}
