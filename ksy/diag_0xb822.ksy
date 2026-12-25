# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB822 - LOG_NR5G_RRC_MIB_INFO. One record per decoded
# NR PBCH/MIB: the cell it came from (PCI, NR-ARFCN), the SFN, and the
# TS 38.331 MIB fields packed into one u16. Layout only. Source of truth; do
# NOT hand-edit generated/.
#
# Per-version profile (docs/ksy-profile.md): one type per wire version behind
# `switch-on: version`. The on-wire header is (u16 minor, u16 major); diaggrok's
# `version` is the minor, whose high byte is 0 on every record, so byte[0] is
# the Layer-1 gate and byte[1] is the first body field (`version_minor_hi`):
#
#   * 0x03 -> v03: 14 B, major 0, SDX55 (RM500Q, LV55, EM9190, SIM8202G, RXM-G1)
#   * 0x00 -> v00: 15 B, major 2, SDX62/65/72 (RM520N, RG520N, EM9291, T99W640)
#
# Any other minor lands in `unknown_version` with its bytes kept (diaggrok
# declines it). diaggrok also declines a known minor whose (major, size) is not
# the version's own; the spec parses that shape and keeps a long record's
# surplus in `trailing` (empty on every committed fixture). Sidecar census
# (6,872 records / 292 captures, 0 mixed-version): every v0x03 record is 14 B
# with major 0, every v0x00 record 15 B with major 2.
#
# EVERY BYTE IS A NAMED SEQ FIELD. The two packed words are u2 seq fields and
# their bit fields are mask-and-shift value instances (the 0xB133 / 0xB114
# idiom): the LE-word bit fields cross byte boundaries (k_SSB is bits 10-14,
# sfn bits 0-9), which MSB-first `bN` fields cannot express under the profile.
#
#   sfn_word  b0-9 sfn | b10-14 reserved | b15 not_barred
#   mib_word  b0-3 searchSpaceZero | b4-7 controlResourceSetZero
#             b8 dmrs-TypeA-Position (1 = pos3) | b9 flag_b9 (raw)
#             v03: b10-13 ssb-SubcarrierOffset, b14 subCarrierSpacingCommon,
#                  b15 reserved
#             v00: b10-14 k_SSB (5-bit FR1), b15 subCarrierSpacingCommon
#
# The reserved bits are value instances too (sfn_reserved_b10_14, and
# mib_reserved_b15 on v03), so the per-version test can pin them zero: the
# sidecar histograms put byte 11 in {0x00, 0x80..0x83} on both versions and
# v03 byte 13 below 0x80 on all 2,802 records.
#
# RAW_FIELDS (in the diff): version, version_major, pci, nr_arfcn, sfn_word,
# mib_word, sfn, search_space_zero, coreset_zero, flag_b9,
# ssb_subcarrier_offset; v00 also k_ssb and unknown_14. version_minor_hi is
# not a diaggrok field (diaggrok reads the minor as one u16 and declines it
# unless byte[1] is 0), so it is pinned zero by the per-version test instead.
#
# OUT of the diff (pinned in tests/test_diag_0xb822_per_version.py instead):
# not_barred, dmrs_type_a_pos3 and scs_common_hi are Python bools in diaggrok,
# so their repr never equals a u1 bit; the spec exposes each as an int bit
# instance (not_barred_bit, dmrs_type_a_pos3_bit, scs_common_bit). The
# scs_common string / kHz and the dmrs "pos2"/"pos3" label are diaggrok
# enrichment (the kHz needs the FR1/FR2 ARFCN boundary).
meta:
  id: diag_0xb822
  title: DIAG log 0xB822 - NR5G RRC MIB info
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 gate: release minor, low byte (0x03 / 0x00)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x03: v03
        0x00: v00
        _: unknown_version
types:
  v03:
    doc: 14 B SDX55 record (version byte + 13 B), header (minor 3, major 0).
    seq:
      - id: version_minor_hi    # [1] minor high byte, 0 on every record
        type: u1
      - id: version_major       # [2:4] 0
        type: u2
      - id: pci                 # [4:6] physical cell id 0..1007
        type: u2
      - id: nr_arfcn            # [6:10] global-raster NR-ARFCN
        type: u4
      - id: sfn_word            # [10:12] sfn | reserved | not_barred
        type: u2
      - id: mib_word            # [12:14] packed MIB fields
        type: u2
      - id: trailing            # [14] surplus past 14 B (diaggrok declines it)
        size-eos: true
    instances:
      sfn:
        value: sfn_word & 0x3ff
      sfn_reserved_b10_14:
        value: (sfn_word >> 10) & 0x1f
      not_barred_bit:
        value: sfn_word >> 15
      search_space_zero:
        value: mib_word & 0xf
      coreset_zero:
        value: (mib_word >> 4) & 0xf
      dmrs_type_a_pos3_bit:
        value: (mib_word >> 8) & 1
      flag_b9:
        value: (mib_word >> 9) & 1
      ssb_subcarrier_offset:
        value: (mib_word >> 10) & 0xf
      scs_common_bit:
        value: (mib_word >> 14) & 1
      mib_reserved_b15:
        value: mib_word >> 15
  v00:
    doc: 15 B SDX62+ record (version byte + 14 B), header (minor 0, major 2).
    seq:
      - id: version_minor_hi    # [1] minor high byte, 0 on every record
        type: u1
      - id: version_major       # [2:4] 2
        type: u2
      - id: pci                 # [4:6] physical cell id 0..1007
        type: u2
      - id: nr_arfcn            # [6:10] global-raster NR-ARFCN
        type: u4
      - id: sfn_word            # [10:12] sfn | reserved | not_barred
        type: u2
      - id: mib_word            # [12:14] packed MIB fields (5-bit k_SSB)
        type: u2
      - id: unknown_14          # [14] raw; always even, varies per record on one cell, no oracle
        type: u1
      - id: trailing            # [15] surplus past 15 B (diaggrok declines it)
        size-eos: true
    instances:
      sfn:
        value: sfn_word & 0x3ff
      sfn_reserved_b10_14:
        value: (sfn_word >> 10) & 0x1f
      not_barred_bit:
        value: sfn_word >> 15
      search_space_zero:
        value: mib_word & 0xf
      coreset_zero:
        value: (mib_word >> 4) & 0xf
      dmrs_type_a_pos3_bit:
        value: (mib_word >> 8) & 1
      flag_b9:
        value: (mib_word >> 9) & 1
      ssb_subcarrier_offset:
        value: (mib_word >> 10) & 0xf
      k_ssb:
        value: (mib_word >> 10) & 0x1f
      scs_common_bit:
        value: mib_word >> 15
  unknown_version:
    doc: A minor this spec does not model; diaggrok declines it. Bytes kept.
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: silent, fixtures: 4}
  0x03: {f3: bound, verdict: ground, fixtures: 2}
