# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB0EE - LOG_LTE_NAS_EMM_STATE_LOG_C. Layout only.
# Source of truth; do NOT hand-edit generated/.
#
# The TS 24.301 §5.1.3 EMM state-machine position, the registered PLMN and the
# UE's current GUTI, emitted on every EMM state / substate change. byte[0]
# `version` is the Layer-1 gate: v0x02 is the only version on the wire (11,029
# records / 502 captures, every one 19 B; sidecar census), so the
# switch has one case plus the required `unknown_version`.
#
# Byte map (v0x02, 19 B):
#   [0] version  [1] emm_state  [2:4] emm_substate (u16; byte 3 zero corpus-wide)
#   [4:7] plmn (TBCD, ff ff ff = none)  [7] guti_valid  [8] guti_ue_id_type
#   [9:12] guti_plmn (TBCD)  [12:14] mme_group_id (LE)  [14] mme_code
#   [15:19] m_tmsi (LE)
# MMEGI and M-TMSI are stored LITTLE-endian although the wire GUTI IE is
# big-endian (pinned 4/4 against the NAS OTA EPS mobile identity).
#
# RAW_FIELDS: every field. diaggrok nulls the GUTI ints when guti_valid != 1 or
# guti_ue_id_type != 6, so the harness diffs them only in the `guti` variant
# (fixtures with a valid GUTI); in the `no_guti` variant the per-version test
# pins bytes 8..18 to the 0xFF fill instead.
#
# ENRICHMENT PUNT: the state / substate names, the TBCD -> MCC/MNC decode of
# both PLMNs and the None-ing of an absent GUTI are diaggrok semantics, out of
# the layout.
meta:
  id: diag_0xb0ee
  title: DIAG log 0xB0EE - LTE NAS EMM state
  license: Apache-2.0
  endian: le
seq:
  - id: version                 # [0] Layer-1 gate, 0x02 corpus-wide
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x02: v02
        _: unknown_version
types:
  v02:
    doc: 19 B record (version byte + 18 B), the sole wire version.
    seq:
      - id: emm_state           # [1] TS 24.301 EMM state (0..6)
        type: u1
      - id: emm_substate        # [2:4] state-dependent substate; byte 3 is 0x00 on all 11,029 records
        type: u2
      - id: plmn                # [4:7] registered PLMN, TBCD; ff ff ff = none
        size: 3
      - id: guti_valid          # [7] 0 / 1
        type: u1
      - id: guti_ue_id_type     # [8] 6 (GUTI) when valid, 0xFF fill otherwise
        type: u1
      - id: guti_plmn           # [9:12] GUTI PLMN, TBCD wire order; 0xFF fill when invalid
        size: 3
      - id: mme_group_id        # [12:14] MMEGI, little-endian
        type: u2
      - id: mme_code            # [14] MMEC
        type: u1
      - id: m_tmsi              # [15:19] M-TMSI, little-endian
        type: u4
      - id: trailing            # empty on every 19 B record; surplus stays visible
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x02: {f3: bound, verdict: ground, fixtures: 5}
