# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB0C0 - LTE RRC OTA Message. Layout only.
# Source of truth; do not hand-edit generated/.
#
# THE ENRICHMENT-SEAM CODE. The payload is a versioned transport
# header wrapping an opaque ASN.1/UPER RRC PDU. The .ksy models the WHOLE
# layout - each version's header AND the raw msg_data byte-blob - but stops at
# the blob: the PER decode of that blob (SIB1 MCC/MNC/TAC/CellID,
# dedicatedInfoNAS, measConfig, MeasurementReport, SIB2..24) is SEMANTICS and
# lives in diaggrok's enrichment, out of the raw-field diff, as is the
# per-version channel_type -> channel_name enum.
#
# Per-version profile (docs/ksy-profile.md): `version`
# (byte[0]) switches to one type per header LAYOUT, every byte of which is a
# sequential seq field, then msg_data (`size: msg_length`) and `trailing`
# (`size-eos`). No offset selectors, no positional re-reads, no `_io`.
#
#   version(s)        type        header  pci    earfcn  sfn_subfn  ct   sib_mask  msg_length  PDU
#   0x14 (20)         v20         19 B    u2@4   u4@6    u2@10      @12  u4@13     u2@17       @19
#   0x01 0x02         narrow      13 B    u2@4   u2@6    u2@8       @10  -         u2@11       @13
#   0x06 0x07         narrow_rb   17 B    u2@4   u2@6    u2@8       @10  u4@11     u2@15       @17
#   0x09 0x0c 0x0d
#   0x0e 0x0f         wide        19 B    u2@4   u4@6    u2@10      @12  u4@13     u2@17       @19
#   0x18 (24)         wide_rb     19 B    u2@4   u4@6    u2@10      @12  u4@13     u2@17       @19
#   0x1a 0x1b         bearer      21 B    u2@6   u4@8    u2@12      @14  u4@15     u2@19       @21
#   0x1e (30)         bearer_pad  24 B    u2@6   u4@8    u2@12      @14  u4@15     u2@19       @24 (3 B pad @21)
#   other             unknown_version (raw bytes kept; diaggrok returns None)
#
# WHAT THE MIGRATION SETTLED. The flat spec reproduced diaggrok's LENGTH-PROBE:
# a u32 sib_mask precedes msg_length iff the u16 at the length slot differs
# from the remaining byte count (a stream-size test the profile refuses). The
# corpus walk for this migration (tools: scratch b0c0_mask_walk over every
# 0xB0C0-bearing capture, ~48k records, 12 versions) shows the presence is a
# property of the VERSION, not of the data: v0x02 (MDM9600 MC7700) never has
# the mask (msg_length == remaining on every record), every other non-v20
# version always has it, and no record hits the probe's collision (mask low
# u16 == 4 + msg_length), where the probe would have read the mask as the
# length and emitted a garbage PDU. So each type reads its mask (or not)
# unconditionally. diaggrok v35 reads the mask the same way (the probe is
# gone), so acceptance is equal at every cut: a record shorter than its
# version's header + msg_length (+ pad) is an EOF here and None there.
#
# Header bytes [1:6]. byte[1] is the LTE RRC release and
# byte[2] the LTE RRC ASN.1 version, packed as two nibbles, on EVERY version
# (v20 0x30 -> 14.3.0, v15 0x21 -> 13.2.1, v27 0x10 -> 16.1.0); rrc_ver_major /
# rrc_ver_minor are its nibbles (value instances). Below v25, byte[3] is the
# radio bearer on every version (0 common/SRB0, 1 SRB1, 2 SRB2: 1/2 only on
# DL/UL-DCCH records, 0 on BCCH / PCCH / CCCH, corpus-wide). From v25 the
# header carries the NR RRC release triple too: byte[3] the NR release, byte[4]
# its packed version nibbles (equal to 0xB821's own on the same capture), and
# byte[5] the bearer. Each triple is constant within a firmware. v30's 3-byte
# pad is zero on 385/385 walked records and on 723/723 corpus records,
# pinned by tests/test_diag_0xb0c0_per_version.py.
#
# sfn / subfn are value instances over sfn_subfn (subfn(4b) | sfn(10b) |
# top 2 bits); the SFN is masked to 10 bits on EVERY version, first on v20,
# then fleet-wide. The mask is load-bearing on 111/196
# RM520N-GL B66 records, where the top bits are set. pdu_number is not a wire
# field on any version (diaggrok reports 0; pinned, not modelled).
#
# THE TOP 2 BITS ARE LIVE, NOT RESERVED (diaggrok v38).
# Until v38 the diff compared only sfn / subfn, the word's masked views, so
# bits 14-15 were in no leg: diaggrok and this spec masked them alike and the
# diff passed. The corpus sidecars put them non-zero on 11 of 12 wire versions
# (0x0E 90/90, 0x0C 522/571, 0x09 1437/1764, 0x0F 4983/6415, 0x1B
# 170,396/288,211; only 0x07 is all zero), taking all four values. diaggrok now
# keeps the whole word as sfn_subfn_raw, and the raw sfn_subfn is diffed on
# every Variant. Unnamed on purpose: F3 labels an H-SFN only in the ML1 eDRX
# scheduler, never in lte_rrc, and the co-temporal 0x60 events carry the
# 10-bit SFN, never this word or a 12-bit extension.
#
# Reviewed against diaggrok v44: no layout change since v41. v42 adds
# record fields decoded from the PDU (SIB10 / SIB11); v43 names v0x0c channels
# 12..15 and v44 names v0x02 channel 7 (UL-CCCH). All of it is enrichment.
# Reviewed against diaggrok v41: v41 adds wire version 0x01 on the
# narrow type (layout identical to v2; its channel enum is enrichment).
# Reviewed against diaggrok v38. v37 changed only
# the v9 / v13 channel-name maps, which are enrichment (enrichment_tables),
# so no layout changed; v38 is the sfn_subfn_raw exposure above.
meta:
  id: diag_0xb0c0
  title: DIAG log 0xB0C0 - LTE RRC OTA message
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] u8 - wire version; picks the header layout
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x14: v20
        0x01: narrow
        0x02: narrow
        0x06: narrow_rb
        0x07: narrow_rb
        0x09: wide
        0x0c: wide
        0x0d: wide
        0x0e: wide
        0x0f: wide
        0x18: wide_rb
        0x1a: bearer
        0x1b: bearer
        0x1e: bearer_pad
        _: unknown_version
types:
  # v20 (SDX20 LM960, MDM9607 EG25-G, SDX55 ...): the fixed 19 B header.
  # byte[2] is the packed LTE RRC version (0x30 = 14.3.0), not the channel,
  # and byte[3] the radio bearer.
  v20:
    seq:
      - id: rrc_release    # [1] u8 - RRC release number
        type: u1
      - id: rrc_ver        # [2] u8 - LTE RRC ASN.1 version, packed: major.minor nibbles
        type: u1
      - id: radio_bearer_id  # [3] u8 - 0 common/SRB0, 1 SRB1, 2 SRB2
        type: u1
      - id: pci            # [4:6] u16 - physical cell id
        type: u2
      - id: earfcn         # [6:10] u32, not u16 (band-66 66786)
        type: u4
      - id: sfn_subfn      # [10:12] u16 - subfn(4b) | sfn(10b) | top 2 bits (live, raw)
        type: u2
      - id: channel_type   # [12] u8 - v20 channel enum (name is enrichment)
        type: u1
      - id: sib_mask       # [13:17] u32 - SIB-presence bitmap, bit N = SIB N
        type: u4
      - id: msg_length     # [17:19] u16 - PDU byte count
        type: u2
      - id: msg_data       # [19:] the opaque ASN.1/UPER RRC PDU
        size: msg_length
      - id: trailing       # surplus past the PDU (empty on every fixture)
        size-eos: true
    instances:
      rrc_ver_major:
        value: 'rrc_ver >> 4'
      rrc_ver_minor:
        value: 'rrc_ver & 15'
      sfn:
        value: '(sfn_subfn >> 4) & 1023'
      subfn:
        value: 'sfn_subfn & 15'

  # v0x02 (MDM9600 MC7700 / MC7750): the narrow header, u16 earfcn, NO sib_mask - the
  # msg_length follows channel_type directly (corpus: msg_length == remaining
  # on every v2 record; diaggrok's probe never fired on one).
  # v0x01 (MDM9600 Pantech UML290) is the same layout: len - 13 ==
  # msg_length on 154/154 records; (pci, earfcn, sfn) == F3 lte_rrc_sib.c 42/42.
  narrow:
    seq:
      - id: rrc_release    # [1]
        type: u1
      - id: rrc_ver        # [2] u8 - LTE RRC ASN.1 version, packed: major.minor nibbles
        type: u1
      - id: radio_bearer_id  # [3] u8 - 0 common/SRB0, 1 SRB1, 2 SRB2
        type: u1
      - id: pci            # [4:6] u16
        type: u2
      - id: earfcn         # [6:8] u16 - the pre-v8 narrow EARFCN
        type: u2
      - id: sfn_subfn      # [8:10] u16
        type: u2
      - id: channel_type   # [10] u8 - per-version enum (diaggrok enrichment)
        type: u1
      - id: msg_length     # [11:13] u16
        type: u2
      - id: msg_data       # [13:]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      rrc_ver_major:
        value: 'rrc_ver >> 4'
      rrc_ver_minor:
        value: 'rrc_ver & 15'
      sfn:
        value: '(sfn_subfn >> 4) & 1023'
      subfn:
        value: 'sfn_subfn & 15'

  # v0x07 (MDM9625 Foxconn T77W595): the narrow header WITH the sib_mask
  # (93/93 + 84/84 corpus records: len - 17 == msg_length).
  # v0x06 (MDM9x15 Sierra EM7305) is the same layout:
  # a reporter-run identity-free census (diaggrok.census, 504 records) fit
  # len - 17 == u16@15 on 504/504 and the 13 B narrow shape on 0/504; the
  # bytes @12-14 (sib_mask's upper three) are constant, @11 varies.
  narrow_rb:
    seq:
      - id: rrc_release    # [1]
        type: u1
      - id: rrc_ver        # [2] u8 - LTE RRC ASN.1 version, packed: major.minor nibbles
        type: u1
      - id: radio_bearer_id  # [3] u8 - 0 common/SRB0, 1 SRB1, 2 SRB2
        type: u1
      - id: pci            # [4:6] u16
        type: u2
      - id: earfcn         # [6:8] u16
        type: u2
      - id: sfn_subfn      # [8:10] u16
        type: u2
      - id: channel_type   # [10] u8
        type: u1
      - id: sib_mask       # [11:15] u32
        type: u4
      - id: msg_length     # [15:17] u16
        type: u2
      - id: msg_data       # [17:]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      rrc_ver_major:
        value: 'rrc_ver >> 4'
      rrc_ver_minor:
        value: 'rrc_ver & 15'
      sfn:
        value: '(sfn_subfn >> 4) & 1023'
      subfn:
        value: 'sfn_subfn & 15'

  # v0x09 / 0x0c / 0x0d / 0x0e / 0x0f (MDM9230 / MDM9207 / MDM9x40 / R11e /
  # MDM9x50, SDX12): the wide header, u32 earfcn, sib_mask always present.
  wide:
    seq:
      - id: rrc_release    # [1]
        type: u1
      - id: rrc_ver        # [2] u8 - LTE RRC ASN.1 version, packed: major.minor nibbles
        type: u1
      - id: radio_bearer_id  # [3] u8 - 0 common/SRB0, 1 SRB1, 2 SRB2
        type: u1
      - id: pci            # [4:6] u16
        type: u2
      - id: earfcn         # [6:10] u32
        type: u4
      - id: sfn_subfn      # [10:12] u16
        type: u2
      - id: channel_type   # [12] u8 - per-version enum
        type: u1
      - id: sib_mask       # [13:17] u32
        type: u4
      - id: msg_length     # [17:19] u16
        type: u2
      - id: msg_data       # [19:]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      rrc_ver_major:
        value: 'rrc_ver >> 4'
      rrc_ver_minor:
        value: 'rrc_ver & 15'
      sfn:
        value: '(sfn_subfn >> 4) & 1023'
      subfn:
        value: 'sfn_subfn & 15'

  # v0x18 (24; SDX24 EM120R-GL / EM160R-GL): the wide header. Byte-identical to
  # `wide` now that byte[3] is the bearer on every version; kept as its
  # own type because the C++ enrichment leg dispatches on it.
  wide_rb:
    seq:
      - id: rrc_release    # [1]
        type: u1
      - id: rrc_ver        # [2] u8 - LTE RRC ASN.1 version, packed: major.minor nibbles
        type: u1
      - id: radio_bearer_id  # [3] u8 - 0 common/SRB0, 1 SRB1, 2 SRB2
        type: u1
      - id: pci            # [4:6] u16
        type: u2
      - id: earfcn         # [6:10] u32
        type: u4
      - id: sfn_subfn      # [10:12] u16
        type: u2
      - id: channel_type   # [12] u8
        type: u1
      - id: sib_mask       # [13:17] u32
        type: u4
      - id: msg_length     # [17:19] u16
        type: u2
      - id: msg_data       # [19:]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      rrc_ver_major:
        value: 'rrc_ver >> 4'
      rrc_ver_minor:
        value: 'rrc_ver & 15'
      sfn:
        value: '(sfn_subfn >> 4) & 1023'
      subfn:
        value: 'sfn_subfn & 15'

  # v0x1a / 0x1b (26 / 27; SDX55 RM500Q / M2000 / FN980, SDX62 RM520N-GL, SDX6x):
  # the bearer header: bytes [3:5] are the NR RRC release triple, byte[5]
  # the radio bearer; pci moves to [6:8].
  bearer:
    seq:
      - id: rrc_release    # [1]
        type: u1
      - id: rrc_ver        # [2] u8 - LTE RRC ASN.1 version, packed: major.minor nibbles
        type: u1
      - id: nr_rrc_release # [3] u8 - NR RRC release (== 0xB821's own, same chipset)
        type: u1
      - id: nr_rrc_ver     # [4] u8 - NR RRC ASN.1 version, packed: major.minor nibbles
        type: u1
      - id: radio_bearer_id  # [5] u8 - 0 common/SRB0, 1 SRB1, 2 SRB2
        type: u1
      - id: pci            # [6:8] u16
        type: u2
      - id: earfcn         # [8:12] u32
        type: u4
      - id: sfn_subfn      # [12:14] u16
        type: u2
      - id: channel_type   # [14] u8
        type: u1
      - id: sib_mask       # [15:19] u32
        type: u4
      - id: msg_length     # [19:21] u16
        type: u2
      - id: msg_data       # [21:]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      rrc_ver_major:
        value: 'rrc_ver >> 4'
      rrc_ver_minor:
        value: 'rrc_ver & 15'
      nr_rrc_ver_major:
        value: 'nr_rrc_ver >> 4'
      nr_rrc_ver_minor:
        value: 'nr_rrc_ver & 15'
      sfn:
        value: '(sfn_subfn >> 4) & 1023'
      subfn:
        value: 'sfn_subfn & 15'

  # v0x1e (30; SDX72 Foxconn T99W640): the bearer header plus a 3-byte zero
  # pad between msg_length and the PDU. The header is 24 B: the u16 at
  # [19:21] IS the exact PDU length on 723/723 corpus records; reading from
  # [21] prepended the pad and emptied every paging / broke every SIB1 decode.
  bearer_pad:
    seq:
      - id: rrc_release    # [1]
        type: u1
      - id: rrc_ver        # [2] u8 - LTE RRC ASN.1 version, packed: major.minor nibbles
        type: u1
      - id: nr_rrc_release # [3] u8 - NR RRC release (== 0xB821's own, same chipset)
        type: u1
      - id: nr_rrc_ver     # [4] u8 - NR RRC ASN.1 version, packed: major.minor nibbles
        type: u1
      - id: radio_bearer_id  # [5] u8
        type: u1
      - id: pci            # [6:8] u16
        type: u2
      - id: earfcn         # [8:12] u32
        type: u4
      - id: sfn_subfn      # [12:14] u16
        type: u2
      - id: channel_type   # [14] u8 - v30 enum == v26/v27 {3: BCCH-DL-SCH, 7: PCCH, 8..11: DL-CCCH/DL-DCCH/UL-CCCH/UL-DCCH}
        type: u1
      - id: sib_mask       # [15:19] u32
        type: u4
      - id: msg_length     # [19:21] u16 - the exact PDU length
        type: u2
      - id: pad            # [21:24] - zero on every corpus record (pinned)
        size: 3
      - id: msg_data       # [24:]
        size: msg_length
      - id: trailing
        size-eos: true
    instances:
      rrc_ver_major:
        value: 'rrc_ver >> 4'
      rrc_ver_minor:
        value: 'rrc_ver & 15'
      nr_rrc_ver_major:
        value: 'nr_rrc_ver >> 4'
      nr_rrc_ver_minor:
        value: 'nr_rrc_ver & 15'
      sfn:
        value: '(sfn_subfn >> 4) & 1023'
      subfn:
        value: 'sfn_subfn & 15'

  # Any other version byte: the bytes are kept, nothing is decoded (diaggrok
  # returns None for a version outside its allowlist; the carved legs refuse).
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 2}
  0x02: {f3: bound, verdict: ground, fixtures: 3}
  0x06: {f3: bound, verdict: ground, fixtures: 2}
  0x07: {f3: bound, verdict: ground, fixtures: 8}
  0x09: {f3: bound, verdict: ground, fixtures: 1}
  0x0c: {f3: bound, verdict: ground, fixtures: 1}
  0x0d: {f3: bound, verdict: ground, fixtures: 1}
  0x0e: {f3: bound, verdict: ground, fixtures: 1}
  0x0f: {f3: bound, verdict: ground, fixtures: 2}
  0x14: {f3: bound, verdict: ground, fixtures: 8}
  0x18: {f3: bound, verdict: ground, fixtures: 5}
  0x1a: {f3: bound, verdict: ground, fixtures: 1}
  0x1b: {f3: bound, verdict: ground, fixtures: 7}
  0x1e: {f3: bound, verdict: ground, fixtures: 5}
