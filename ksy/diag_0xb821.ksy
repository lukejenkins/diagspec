# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB821 - NR5G RRC OTA Message. Layout only.
# Source of truth; do not hand-edit generated/.
#
# The second ENRICHMENT-SEAM code - the NR equivalent of LTE 0xB0C0, and
# the second UPER-boundary code. A versioned transport header wraps an opaque
# ASN.1/UPER-encoded NR-RRC PDU. The .ksy models the WHOLE layout - each
# version's header AND the raw msg_data byte-blob - but stops at the blob: the
# PER decode of that blob (channel_name lookup on (version, pdu_id), SIB1
# MCC/MNC/TAC/CellID, MIB, securityModeCommand, the SI container SIB2/4/5/9,
# MeasurementReport, measConfig, and the NCGI PLMN/NCI split of
# cell_global_id) is SEMANTICS and lives in diaggrok enrichment, out of the
# raw-field diff.
#
# cell_global_id is NOT always a usable NCGI, so do not split it blindly. When
# bits [27:0] are zero or a bit above 59 is set, it carries no identity: either a
# PLMN with NCI 0 (often left over from the last SIB1 read), or the TCL MW513U
# packing, PLMN << 36 ORed with NCI << 28, where the two overlap. diaggrok's
# decode_ncgi returns None for both.
#
# Per-version profile: `version` (u32@0) switches to one
# type per wire version diaggrok decodes, each reading its header SEQUENTIALLY
# at that version's widths, then msg_data and `trailing`. No offset selectors,
# no positional re-reads, no `_io`.
#
#   version  type  header  sfn_subfn field          SFN bits  subframe  NCGI  reserved
#   9        v9    24 B    u32 @13 (one u4 word)     16..25    3..6      -     -
#   12       v12   23 B    u24 @13 (u2 lo + u1 hi)   9..18     3..6      -     -
#   14       v14   23 B    u24 @13                   9..18     3..6      -     -
#   17       v17   31 B    u24 @21                   9..18     3..6      u8@9  -
#   19       v19   32 B    u24 @21                   9..18     3..6      u8@9  1 B @31
#   23       v23   35 B    u24 @21                   9..18     3..6      u8@9  4 B @31
#   26       v26   35 B    u24 @21                   9..18     3..6      u8@9  4 B @31
#   other    unknown_version (raw bytes kept; diaggrok returns None)
#
# v7 is NOT declared: diaggrok v28 undeclared it (no corpus capture carries
# byte0 0x07, so it could never be grounded) and returns None, so v7 lands in
# `unknown_version` here. Its old 24 B layout (= v9's) stays documented in the
# diaggrok parser docstring for re-admission.
#
# sfn_subfn, proven against the diag timestamp per version: SFN is 10
# bits at bit 16 of the 4-byte v9 word and at bit 9 of every 3-byte field;
# subframe is 4 bits at bit 3 on every version; on v26 918/1132 same-channel
# timestamp pairs fit within 1 ms. sfn_stamped is false when every bit from 0 up to
# the top of the SFN is zero (the firmware did not stamp the record). All three
# are value instances over `sfn_subfn_raw`, the whole field, which diaggrok
# exposes raw. On the 3-byte versions sfn_subfn_raw composes the u2 low
# half and the u1 high byte (< 2^24, inside the width rule).
#
# Structural validity (the diff seam): msg_data is `size: msg_length` and the
# record ends in `trailing: size-eos`. A record shorter than its version's
# header + msg_length is an EOF here, which is exactly where diaggrok returns
# None at its truncation gate; the old `_io.size` clamp to b'' is gone.
# Surplus bytes past the PDU land in `trailing`, which diaggrok v30 keeps as
# `trailing_raw`. The v23/v26 4-byte run between msg_length and msg_data is
# `reserved`, which diaggrok v30 keeps as `reserved_raw` (it read past it until
# v29; zero on every committed fixture). From diaggrok v31, v19 carries a
# 1-byte `reserved` there (zero on 602/602 corpus records, unnamed because no
# oracle labels it). The one divergence from diaggrok is
# an unknown version: parsed here as `unknown_version`, None there.
#
# Black-box re-derivation, from raw corpus bytes only (6,000+ records,
# all seven versions, 60+ captures): msg_length is the one u16 for which
# header size + value == record length on every record (@22 / 24 B on v9, @21 /
# 23 B on v12 and v14, @29 / 31 B on v17, @29 / 32 B on v19, @29 / 35 B on v23
# and v26; v19's extra byte @31 is 0 on 379/379). rrc_release is 15 on every
# SDX55 record, 16 on every SDX62 / SDX65 / R562L5 record and 17 on every SDX72
# record, the chipsets' 3GPP releases; rrc_version is the y.z of that release's
# spec version as two nibbles (0x90 on 15.9.0 and 16.9.0, 0x60 on 16.6.0,
# 0x31 on 16.3.1, 0x40 on 17.4.0, 0x80 on 17.8.0). bearer_id is 0xff only on the 4-byte
# broadcast PDU, 0 on common-channel PDUs and 1 / 2 only on dedicated ones.
# arfcn reads as real NR-ARFCNs (n41 / n25 / n71 / n5).
#
# Pinned: diaggrok's per-version offset tables (_HEADER_SIZE /
# _MSG_LEN_OFFSET / _PDU_ID_OFFSET / _SFN_SUBFN_OFFSET / _SIB_MASK_OFFSET /
# _SFN_SHIFT / _SUBFRAME_VERSIONS in parsers/diag_0xb821.py), pinned on 19
# committed records (12 real captures + the synthetic builder's records, every
# version; v19's two are synthetic, the captures carrying real cell identity)
# by tests/test_diag_0xb821_per_version.py.
meta:
  id: diag_0xb821
  title: DIAG log 0xB821 - NR5G RRC OTA message
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0:4] u32 - wire version; picks the header type
    type: u4
  - id: body
    type:
      switch-on: version
      cases:
        9: v9
        12: v12
        14: v14
        17: v17
        19: v19
        23: v23
        26: v26
        _: unknown_version
types:
  # v9 (SDX55 RM500Q, Rel-15): 24 B header, 4-byte sfn_subfn word.
  v9:
    seq:
      - id: rrc_release      # [4] u8 - 3GPP release: 15 SDX55, 16 SDX62/65, 17 SDX72
        type: u1
      - id: rrc_version      # [5] u8 - spec version nibbles y.z of <release>.y.z (0x90 = .9.0)
        type: u1
      - id: bearer_id        # [6] u8 - radio bearer: 0xff none (BCH), 0 common, 1 / 2 SRB1 / SRB2
        type: u1
      - id: pci              # [7:9] u16 - physical cell id
        type: u2
      - id: arfcn            # [9:13] u32 - NR-ARFCN
        type: u4
      - id: sfn_subfn_raw    # [13:17] u32 - SFN bits 16..25, subframe bits 3..6
        type: u4
      - id: pdu_id           # [17] u8 - the channel discriminator
        type: u1
      - id: sib_mask         # [18:22] u32
        type: u4
      - id: msg_length       # [22:24] u16 - declared PDU length
        type: u2
      - id: msg_data         # [24:24+msg_length] - the opaque ASN.1 PER PDU
        size: msg_length
      - id: trailing         # bytes past the PDU (diaggrok v30 trailing_raw)
        size-eos: true
    instances:
      sfn:
        value: '(sfn_subfn_raw >> 16) & 1023'
      subframe:
        value: '(sfn_subfn_raw >> 3) & 15'
      sfn_stamped:
        value: '(sfn_subfn_raw & 67108863) != 0'   # bits 0..25
  # v12 (SDX55 EM9190 / FT980M, Rel-15): 23 B header; sfn_subfn trimmed to 3 B.
  v12:
    seq:
      - id: rrc_release      # [4]
        type: u1
      - id: rrc_version      # [5]
        type: u1
      - id: bearer_id        # [6]
        type: u1
      - id: pci              # [7:9]
        type: u2
      - id: arfcn            # [9:13]
        type: u4
      - id: sfn_subfn_lo     # [13:15] u16 - low half of the u24 field
        type: u2
      - id: sfn_subfn_hi     # [15] u8 - top byte (bits 16..23; 19..23 unnamed)
        type: u1
      - id: pdu_id           # [16]
        type: u1
      - id: sib_mask         # [17:21]
        type: u4
      - id: msg_length       # [21:23]
        type: u2
      - id: msg_data         # [23:23+msg_length]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      sfn_subfn_raw:
        value: 'sfn_subfn_lo | (sfn_subfn_hi << 16)'
      sfn:
        value: '(sfn_subfn_raw >> 9) & 1023'
      subframe:
        value: '(sfn_subfn_raw >> 3) & 15'
      sfn_stamped:
        value: '(sfn_subfn_raw & 524287) != 0'     # bits 0..18
  # v14 (SDX62 RM520N, Rel-16): v12's layout.
  v14:
    seq:
      - id: rrc_release      # [4]
        type: u1
      - id: rrc_version      # [5]
        type: u1
      - id: bearer_id        # [6]
        type: u1
      - id: pci              # [7:9]
        type: u2
      - id: arfcn            # [9:13]
        type: u4
      - id: sfn_subfn_lo     # [13:15]
        type: u2
      - id: sfn_subfn_hi     # [15]
        type: u1
      - id: pdu_id           # [16]
        type: u1
      - id: sib_mask         # [17:21]
        type: u4
      - id: msg_length       # [21:23]
        type: u2
      - id: msg_data         # [23:23+msg_length]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      sfn_subfn_raw:
        value: 'sfn_subfn_lo | (sfn_subfn_hi << 16)'
      sfn:
        value: '(sfn_subfn_raw >> 9) & 1023'
      subframe:
        value: '(sfn_subfn_raw >> 3) & 15'
      sfn_stamped:
        value: '(sfn_subfn_raw & 524287) != 0'
  # v17 (SDX62 RM520N, Rel-16): 31 B header; the 8-byte NCGI is inserted at [9].
  v17:
    seq:
      - id: rrc_release      # [4]
        type: u1
      - id: rrc_version      # [5]
        type: u1
      - id: bearer_id        # [6]
        type: u1
      - id: pci              # [7:9]
        type: u2
      - id: cell_global_id   # [9:17] u64 - 60-bit NCGI (PLMN/NCI split is enrichment)
        type: u8
      - id: arfcn            # [17:21]
        type: u4
      - id: sfn_subfn_lo     # [21:23]
        type: u2
      - id: sfn_subfn_hi     # [23]
        type: u1
      - id: pdu_id           # [24]
        type: u1
      - id: sib_mask         # [25:29]
        type: u4
      - id: msg_length       # [29:31]
        type: u2
      - id: msg_data         # [31:31+msg_length]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      sfn_subfn_raw:
        value: 'sfn_subfn_lo | (sfn_subfn_hi << 16)'
      sfn:
        value: '(sfn_subfn_raw >> 9) & 1023'
      subframe:
        value: '(sfn_subfn_raw >> 3) & 15'
      sfn_stamped:
        value: '(sfn_subfn_raw & 524287) != 0'
  # v19 (0x13, SDX62 Orbic R562L5): v17's fields, then 1 reserved byte
  # before the PDU (32 B header). 32 + msg_length == len on 602/602 records.
  v19:
    seq:
      - id: rrc_release      # [4]
        type: u1
      - id: rrc_version      # [5]
        type: u1
      - id: bearer_id        # [6]
        type: u1
      - id: pci              # [7:9]
        type: u2
      - id: cell_global_id   # [9:17]
        type: u8
      - id: arfcn            # [17:21]
        type: u4
      - id: sfn_subfn_lo     # [21:23]
        type: u2
      - id: sfn_subfn_hi     # [23]
        type: u1
      - id: pdu_id           # [24]
        type: u1
      - id: sib_mask         # [25:29]
        type: u4
      - id: msg_length       # [29:31]
        type: u2
      - id: reserved         # [31] - diaggrok v31 reserved_raw; zero on every record
        size: 1
      - id: msg_data         # [32:32+msg_length]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      sfn_subfn_raw:
        value: 'sfn_subfn_lo | (sfn_subfn_hi << 16)'
      sfn:
        value: '(sfn_subfn_raw >> 9) & 1023'
      subframe:
        value: '(sfn_subfn_raw >> 3) & 15'
      sfn_stamped:
        value: '(sfn_subfn_raw & 524287) != 0'
  # v23 (0x17, SDX72 T99W640): v17's fields, then 4 reserved bytes before the
  # PDU (35 B header). Differs from v26 only in the enrichment channel map.
  v23:
    seq:
      - id: rrc_release      # [4]
        type: u1
      - id: rrc_version      # [5]
        type: u1
      - id: bearer_id        # [6]
        type: u1
      - id: pci              # [7:9]
        type: u2
      - id: cell_global_id   # [9:17]
        type: u8
      - id: arfcn            # [17:21]
        type: u4
      - id: sfn_subfn_lo     # [21:23]
        type: u2
      - id: sfn_subfn_hi     # [23]
        type: u1
      - id: pdu_id           # [24]
        type: u1
      - id: sib_mask         # [25:29]
        type: u4
      - id: msg_length       # [29:31]
        type: u2
      - id: reserved         # [31:35] - diaggrok v30 reserved_raw; zero on every fixture
        size: 4
      - id: msg_data         # [35:35+msg_length]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      sfn_subfn_raw:
        value: 'sfn_subfn_lo | (sfn_subfn_hi << 16)'
      sfn:
        value: '(sfn_subfn_raw >> 9) & 1023'
      subframe:
        value: '(sfn_subfn_raw >> 3) & 15'
      sfn_stamped:
        value: '(sfn_subfn_raw & 524287) != 0'
  # v26 (0x1a, SDX72 RG650V, Rel-17): v23's layout, subframe included.
  v26:
    seq:
      - id: rrc_release      # [4]
        type: u1
      - id: rrc_version      # [5]
        type: u1
      - id: bearer_id        # [6]
        type: u1
      - id: pci              # [7:9]
        type: u2
      - id: cell_global_id   # [9:17]
        type: u8
      - id: arfcn            # [17:21]
        type: u4
      - id: sfn_subfn_lo     # [21:23]
        type: u2
      - id: sfn_subfn_hi     # [23]
        type: u1
      - id: pdu_id           # [24]
        type: u1
      - id: sib_mask         # [25:29]
        type: u4
      - id: msg_length       # [29:31]
        type: u2
      - id: reserved         # [31:35]
        size: 4
      - id: msg_data         # [35:35+msg_length]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      sfn_subfn_raw:
        value: 'sfn_subfn_lo | (sfn_subfn_hi << 16)'
      sfn:
        value: '(sfn_subfn_raw >> 9) & 1023'
      subframe:
        value: '(sfn_subfn_raw >> 3) & 15'
      sfn_stamped:
        value: '(sfn_subfn_raw & 524287) != 0'
  # Any other version, v7 included: the bytes are kept, diaggrok returns None.
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x09: {f3: bound, verdict: ground, fixtures: 4}
  0x0c: {f3: bound, verdict: ground, fixtures: 4}
  0x0e: {f3: bound, verdict: ground, fixtures: 1}
  0x11: {f3: bound, verdict: ground, fixtures: 4}
  0x13: {f3: bound, verdict: corroborate, fixtures: 2}
  0x17: {f3: bound, verdict: ground, fixtures: 2}
  0x1a: {f3: bound, verdict: ground, fixtures: 2}
