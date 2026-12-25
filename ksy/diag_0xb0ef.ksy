# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB0EF - LTE NAS EMM USIM card mode.
# Layout only. Source of truth; do not hand-edit generated/.
#
# LOG_LTE_NAS_EMM_USIM_CARD_MODE: the snapshot NAS/EMM logs when it caches the
# subscription's USIM files at SIM bring-up. The IMSI, then a byte-exact copy of
# EF_EPSLOCI (3GPP TS 31.102 §4.2.91): the stored GUTI, the last visited
# registered TAI and the EPS update status. diaggrok parse_0xb0ef v2.
#
# Wire layout (29 B fixed, version 1; big-endian inside the identity octets):
#   [0]      u1    version            == 1 (diaggrok's byte-0 gate)
#   [1]      u1    card_mode          constant corpus-wide; role unverified
#   [2]      u1    flag_2             two values, constant per SIM; role unknown
#   [3:11]   8 B   imsi_raw           TS 24.008 §10.5.1.4 BCD IMSI value
#   --- EF_EPSLOCI, 18 B ---
#   [11]     u1    guti_ie_len        GUTI IE length (0x0B), 0xFF when not read
#   [12]     u1    guti_id_octet      TS 24.301 §9.9.3.12 octet 3: filler b8-5,
#                                     odd/even b4, type of identity b3-1 (6 = GUTI)
#   [13:16]  3 B   guti_plmn_raw      TS 24.008 §10.5.1.3 TBCD PLMN
#   [16:18]  u2be  mme_group_id_raw
#   [18]     u1    mme_code_raw
#   [19:23]  u4be  m_tmsi_raw
#   [23:26]  3 B   tai_plmn_raw       last visited registered TAI, TBCD PLMN
#   [26:28]  u2be  tac_raw            0xFFFE = deleted (TS 31.102)
#   [28]     u1    eps_update_status  0 UPDATED, 1 NOT UPDATED, 2 ROAMING NOT ALLOWED
#
# Every byte is a named sequential field, so the record closes at exactly 29 B
# and all 13 fields are in the four-way diff. The names of the identity fields
# end in `_raw` because they are the wire octets diaggrok v2 surfaces next to
# its decoded view. An audit of this spec found that [11] was never
# read, and that the decoded view's None paths hid the octets of a sentinel,
# an absent file and a refused decode alike.
#
# ENRICHMENT PUNT (out of the diff): the BCD IMSI digits (diaggrok `imsi`), the
# TBCD PLMN digits (`tai_mcc` / `tai_mnc`, and the GUTI dict's `mcc` / `mnc`),
# the GUTI dict itself (`guti`, None unless the id octet says GUTI and the body
# is not all 0xFF), the 0xFF-sentinel flags (`epsloci_present`, `tac_deleted`),
# the gated `tac` (None when EPSLOCI is absent; `tac_raw` is the wire value),
# the status name, and payload_size (== len, a whole-payload aggregate, the
# 0x1d20 data_density rule). The guti_id_octet split below is three value
# instances; diaggrok has no separate attrs for them, so they are layout-only.
#
# PER-VERSION PROFILE (docs/ksy-profile.md): one version, so one case. The root
# is `version` + a `body` switched on it, as in the sibling NAS codes 0xB0E1 /
# 0xB0EE, and `_: unknown_version` keeps any other version's bytes instead of
# reading them as v0x01 (diaggrok declines them). Paths are `body.<field>`.
#
# PII: the spec models the IMSI, GUTI and TAI in full. Every committed fixture
# is synthetic (test PLMN 001/01, enrichment/py/diag_0xb0ef_fixture.py).
meta:
  id: diag_0xb0ef
  title: DIAG log 0xB0EF - LTE NAS EMM USIM card mode
  license: Apache-2.0
  endian: be
seq:
  - id: version          # [0] u8 - record version (== 1)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        _: unknown_version
types:
  v01:
    doc: |
      IMSI + EF_EPSLOCI, 28 B after the version byte. Offsets below are
      record offsets.
    seq:
      - id: card_mode          # [1] u8, raw (role unverified)
        type: u1
      - id: flag_2             # [2] u8, raw (per-SIM, role unknown)
        type: u1
      - id: imsi_raw           # [3:11] BCD IMSI value (no length octet)
        size: 8
      - id: guti_ie_len        # [11] EF_EPSLOCI octet 1: GUTI IE length
        type: u1
      - id: guti_id_octet      # [12] filler | odd/even | type of identity
        type: u1
      - id: guti_plmn_raw      # [13:16] GUTI PLMN, TBCD
        size: 3
      - id: mme_group_id_raw   # [16:18] MMEGI
        type: u2
      - id: mme_code_raw       # [18] MMEC
        type: u1
      - id: m_tmsi_raw         # [19:23] M-TMSI
        type: u4
      - id: tai_plmn_raw       # [23:26] TAI PLMN, TBCD
        size: 3
      - id: tac_raw            # [26:28] TAC, 0xFFFE deleted
        type: u2
      - id: eps_update_status  # [28] EPS update status
        type: u1
      - id: trailing           # [29:] empty on every record; diaggrok's size
        size-eos: true         # gate is exact (29 B), so a long one declines there
    instances:
      guti_id_type:
        value: guti_id_octet & 0x07
      guti_odd_even:
        value: (guti_id_octet >> 3) & 0x01
      guti_filler:
        value: (guti_id_octet >> 4) & 0x0f
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 9}
