# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB808 - NR5G NAS 5GMM Security-Protected OTA Incoming.
# Layout only. Source of truth; do not hand-edit generated/.
#
# The third ENRICHMENT-SEAM code - the NR-NAS peer of the NR-RRC 0xb821.
# A fixed 7-byte DIAG wrapper wraps an opaque 5G NAS PDU (3GPP TS 24.501 §9);
# the .ksy models the wrapper AND the NAS SECURITY ENVELOPE it dispatches on,
# but stops there: the NAS message-type NAME lookups, the protected/ciphered
# inner message, and the deep TLV `nas_body` walks (registration accept,
# PDU-session accept, sec-mode command, cause codes, ...) are SEMANTICS and live
# in diaggrok enrichment, out of the raw-field diff. This file is the family's
# field-by-field rationale; its six siblings (0xB800/801/809/80A/80B/814) carry
# the same layout under their own meta/id, one file per code.
#
# The dispatch is not a `version` discriminant but a MARKER byte read from
# INSIDE the wrapped payload, two levels deep:
#   * `epd` (nas_pdu[0] = byte[7]) selects the branch:
#       0x2e = 5GSM   -> [epd, pdu_session_id, pti, msg_type, ...]
#       else (0x7e 5GMM / unknown) -> [epd, sec_hdr_type, ...]
#   * `sec_hdr_type` (nas_pdu[1] = byte[8], 5GMM only) sub-dispatches:
#       0     = plain 5GMM      -> msg_type at nas_pdu[2] = byte[9]
#       1-4   = security-protected -> mac(u32 BIG-ENDIAN)@nas_pdu[2:6], seq@[6],
#               msg_type is None (the type lives in the protected inner PDU).
# `mac` is the single big-endian field in an otherwise little-endian record -
# the NAS-MAC is MSB-first per TS 24.501 §9.8.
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
#
# INNER PLAINTEXT NAS HEADER, re-audited.
# Security header types 1 and 3 are INTEGRITY-ONLY: the inner NAS message is
# NOT ciphered, so its header is plaintext (types 2/4 ARE ciphered, the inner is
# opaque). The inner PDU is a full NAS message with its own EPD:
#   inner 5GMM (0x7e): [epd, sec_hdr_type(==0), msg_type, ...]  -> mt @ +2
#   inner 5GSM (0x2e): [epd, pdu_session_id, pti, msg_type, ...] -> mt @ +3
# diaggrok fills inner_epd / inner_sec_hdr_type / inner_msg_type only when the
# inner is long enough to reach a message type (>= 3 bytes, >= 4 on 5GSM) and
# otherwise ACCEPTS the record with them None. That is parse-if-it-fits: it
# needs an end-of-stream test, which the profile refuses (no `_io`), and a typed
# sequential read would refuse records diaggrok accepts. So the spec keeps the
# inner as the `inner` blob (as the six siblings do) and the inner header left
# the three-way diff: tests/test_nr5g_nas_per_version.py pins diaggrok's
# inner_* to inner[0] / inner[1] / inner[2 or 3] under diaggrok's own length
# rule, on every fixture plus the short-inner and inner-5GSM edge records.
#
# F3 GROUNDING for that header: `lte_nas_msg_parse.c:765`
# emits "SECURITY MODE COMMAND(SHDR = 3) decoding PASSED(1)/FAILED(0) = 1"
# (SHDR == sec_hdr_type observed at 3, carrying a SECURITY MODE COMMAND whose
# inner header decoded), and `msg_lib_parse_nas_hdr.c` emits "Integrity check
# passed" separately from "Message deciphered successfully", confirming that
# 1/3 are integrity-only (inner plaintext) and 2/4 ciphered. (F3 is silent on
# 5GMM per-field naming otherwise - all 41 `EPD` hits are coincidental `ePDG`
# SIP headers, and all `24.501` hits are `Tu 24.501205` GNSS floats from gts.c.)
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/
# _nr5g_nas_ota_helpers.py::_parse_nr5g_nas_ota) over the 6 committed fixtures
# (see enrichment/py/diag_0xb808_fixture.py), which walk all three envelope
# branches: protected 5GMM (the genuine 0xB808 wire shape), plain 5GMM, and 5GSM.

meta:
  id: diag_0xb808
  title: DIAG log 0xB808 - NR5G NAS MM security-protected OTA incoming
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
      # [14:] the protected inner NAS message. On integrity-only protection
      # (sec_hdr 1/3) its plaintext header is diaggrok's inner_*, pinned to
      # these bytes outside the diff (parse-if-it-fits, see the header).
      - id: inner
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 6}
