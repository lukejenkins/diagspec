# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB809 - NR MM5G protected NAS Outgoing.
# Layout only. Source of truth; do not hand-edit generated/.
#
# ONE .ksy PER DIAG CODE: 0xB809 shares the NR5G-NAS-OTA envelope with
# 0xB808 (both route through diaggrok's _parse_nr5g_nas_ota -> Nr5gNasOtaMsg),
# but keeps its OWN .ksy + fixture so a generated Py/C++ traces to exactly one
# log code, mirroring diaggrok's diag_0xb809.py provenance. The layout body
# below is byte-identical to the proven 0xB808 envelope (7-byte DIAG wrapper +
# the 5G NAS security envelope down to the opaque nas_pdu blob); see
# ksy/diag_0xb808.ksy for the full field-by-field rationale. Grounded against
# diaggrok's raw view over the committed fixtures (enrichment/py/diag_0xb809_fixture.py),
# which walk all three envelope branches (5GSM / plain 5GMM / protected 5GMM).
#
# PER-VERSION PROFILE. The envelope is read
# SEQUENTIALLY, one type per branch, instead of an opaque `nas_pdu` blob plus
# `pos:` re-reads into it (which deku cannot express, and the profile refuses):
#   version (u32, gated to 1) -> v01: wrapper scalars + epd, then
#     epd == 0x2e          -> sm5g:           pdu_session_id, pti, msg_type, sm_body
#     else (5GMM/unknown)  -> mm5g: sec_hdr_type, then
#       sec_hdr_type == 0  -> mm5g_plain:     msg_type, mm_body
#       else               -> mm5g_protected: mac (u32 BE), seq, inner
# This is diaggrok's own dispatch (_parse_nr5g_nas_ota), so a branch's fields
# exist only in its type where the flat spec read them as if:-gated nulls.
# `nas_pdu` left the spec: it is payload[7:], the concatenation of epd and the
# branch fields, and tests/test_nr5g_nas_per_version.py pins diaggrok's nas_pdu
# to it. A short record is now a parse error everywhere (diaggrok returns None).

meta:
  id: diag_0xb809
  title: DIAG log 0xB809 - NR5G NAS MM security-protected OTA outgoing
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0:4] u32 LE - DIAG NR-NAS wrapper version (== 1)
    type: u4
  - id: body
    type:
      switch-on: version
      cases:
        1: v01
        _: unknown_version
types:
  v01:
    seq:
      - id: rrc_rel          # [4] u8 - RRC release (0x0f = rel-15)
        type: u1
      - id: rrc_ver_major    # [5] u8
        type: u1
      - id: rrc_ver_minor    # [6] u8
        type: u1
      - id: epd              # [7] nas_pdu[0] - 5G extended protocol discriminator
        type: u1
      - id: nas
        type:
          switch-on: epd
          cases:
            0x2e: sm5g
            _: mm5g
  sm5g:
    doc: 5GSM header (TS 24.501 §9.6), nas_pdu[1:4], then the message body.
    seq:
      - id: pdu_session_id   # [8]
        type: u1
      - id: pti              # [9] procedure transaction identity
        type: u1
      - id: msg_type         # [10] 5GSM message type (its NAME is enrichment)
        type: u1
      - id: sm_body          # [11:] TLV body, decoded in diaggrok enrichment
        size-eos: true
  mm5g:
    doc: 5GMM (or unknown EPD) - nas_pdu[1] is the security header type.
    seq:
      - id: sec_hdr_type     # [8]
        type: u1
      - id: msg
        type:
          switch-on: sec_hdr_type
          cases:
            0: mm5g_plain
            _: mm5g_protected
  mm5g_plain:
    seq:
      - id: msg_type         # [9] 5GMM message type
        type: u1
      - id: mm_body          # [10:] TLV body, decoded in diaggrok enrichment
        size-eos: true
  mm5g_protected:
    doc: Security-protected 5GMM (TS 24.501 §9.1.1); msg_type is inside `inner`.
    seq:
      - id: mac              # [9:13] NAS-MAC, MSB first (TS 24.501 §9.8)
        type: u4be
      - id: seq              # [13] NAS sequence number
        type: u1
      - id: inner            # [14:] the protected inner NAS message
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 6}
