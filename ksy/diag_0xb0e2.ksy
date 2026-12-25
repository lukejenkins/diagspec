# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB0E2 - LTE NAS ESM plain OTA Incoming.
# Layout only. Source of truth; do not hand-edit generated/.
#
# ONE .ksy PER DIAG CODE: 0xB0E2/E3/EC/ED all route through diaggrok's
# SHARED wrapper-parser (_lte_nas_ota_helpers._parse_nas_ota -> LteNasOtaMsg),
# but each code keeps its OWN .ksy so a generated Py/C++ traces to exactly one
# log code, mirroring diaggrok's one-parser-module-per-code provenance
# (diag_0xb0e2.py etc.). The four files share this envelope layout by
# construction; they are NOT one shared file.
#
# The LTE-NAS peer of the NR-NAS 0xb808. A fixed 4-byte DIAG NAS wrapper wraps
# an opaque LTE NAS PDU (3GPP TS 24.301 §9); the .ksy models the wrapper AND the
# NAS envelope it dispatches on, down to and including the raw `nas_pdu`
# byte-blob, but stops there: the NAS message-type NAME lookups (Tables 9.8.1/
# 9.9) and the EMM body TLV walks are SEMANTICS -> diaggrok enrichment, out of
# the raw-field diff.
#
# Dispatch idiom (mirrors 0xb808's two-level marker dispatch, but on NIBBLES):
#   * `prot_disc` = low nibble of nas_pdu[0] selects the branch:
#       2 = ESM   -> [eps_bearer_id(hi nibble), pti(nas_pdu[1]), msg_type(nas_pdu[2])]
#       else (7 EMM / unknown) -> [sec_hdr_type(hi nibble), ...]
#   * `sec_hdr_type` (hi nibble of nas_pdu[0], EMM only) sub-dispatches:
#       12   = Service request short form -> ksi(nas_pdu[1] bits 7:5),
#              seq_num(nas_pdu[1] bits 4:0), short_mac_value(u16 BIG-ENDIAN)
#              @nas_pdu[2:4], msg_type is None (identified by sec_hdr_type alone).
#       else = plain (0) / protected (1-4) -> msg_type at nas_pdu[1].
# diaggrok leaves the fields of the branches not taken None (sec_hdr_type/ksi/
# seq_num/short_mac None on ESM; eps_bearer_id/pti None on EMM; msg_type None on
# the sec_hdr=12 service-request short form); here they exist only in their own
# branch type. `short_mac_value` is the single big-endian field (u16be) in an
# otherwise little-endian record - the NAS-MAC is MSB-first per TS 24.301
# §9.10.2.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/
# _lte_nas_ota_helpers.py::_parse_nas_ota) over the committed fixtures (see
# enrichment/py/diag_0xb0e2_fixture.py), which walk the ESM, EMM-plain, and
# EMM service-request short-form envelope branches.
#
# PER-VERSION PROFILE. The envelope is read
# SEQUENTIALLY, one type per branch, instead of an opaque `nas_pdu` blob plus
# `pos:` re-reads and if:-gated instances (which deku cannot express, and the
# profile refuses):
#   version (u8, gated to 1) -> v01: wrapper scalars, then nas_pdu[0] as two
#   nibbles (bit fields, MSB first): hdr_hi, prot_disc; then
#     prot_disc == 2  -> esm(eps_bearer_id = hdr_hi): pti, msg_type, esm_body
#     else (7 EMM / unknown) -> emm(sec_hdr_type = hdr_hi), then
#       sec_hdr_type == 12 -> emm_service_request: ksi (b3), seq_num (b5),
#                             short_mac_value (u16 BE), trailer
#       else               -> emm_msg: msg_type, emm_body
# The high nibble means eps_bearer_id on ESM and sec_hdr_type on EMM, and the
# branch is chosen by the low nibble read after it, so v01 reads both nibbles
# and passes the high one down as a type parameter (deku ctx; the profile
# refuses _parent). Each branch then names it as diaggrok does.
# This is diaggrok's own dispatch (_parse_nas_ota). `nas_pdu` left the spec: it
# is payload[4:], the concatenation of the branch fields, and
# tests/test_lte_nas_per_version.py pins diaggrok's nas_pdu to it. A record too
# short for its branch is a parse error here (diaggrok returns None); diaggrok
# ALSO declines a plain message whose IEs run past the end
# (nas_pdu_structurally_complete), a TLV-body check that is enrichment, so the
# spec accepts a strict superset, pinned exactly by the same test.
#
# Reviewed against diaggrok v9. v9 adds a derivation:
# each PCO (IEI 0x27) / ePCO (0x7B) value is also walked into its TS 24.008
# §10.5.6.3 containers {id, len, hex}, beside the unchanged *_hex. Those bytes
# sit inside esm_body, which this spec keeps raw, so no case changes.
# tests/test_lte_nas_per_version.py re-encodes every walked value from its
# containers, with the direction rule (network -> UE, 0023H / 0024H carry a
# 2-octet length), and requires it byte for byte inside the bytes this spec
# read. The set had no PCO-bearing record: a real downlink 0xC1 carrying one
# also carries the APN and the PDN address. Two synthetic records now walk PCO
# and ePCO, the second with the 2-octet 0023H / 0024H containers. They are
# copies of diaggrok's test_nas_l3_pco_640.py constants, and a test pins them
# equal.


meta:
  id: diag_0xb0e2
  title: DIAG log 0xB0E2 - LTE NAS ESM plain OTA incoming
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] u8 - DIAG NAS extended-header version (== 1)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        1: v01
        _: unknown_version
types:
  v01:
    seq:
      - id: rrc_rel          # [1]
        type: u1
      - id: rrc_ver_major    # [2]
        type: u1
      - id: rrc_ver_minor    # [3]
        type: u1
      - id: hdr_hi           # [4] hi nibble: eps_bearer_id (ESM) / sec_hdr_type (EMM)
        type: b4
      - id: prot_disc        # [4] lo nibble: protocol discriminator (2 ESM, 7 EMM)
        type: b4
      - id: nas
        type:
          switch-on: prot_disc
          cases:
            2: esm(hdr_hi)
            _: emm(hdr_hi)
  esm:
    doc: ESM (TS 24.301 §9.3.2) - nas_pdu[1:3], then the message body.
    params:
      - id: eps_bearer_id
        type: u1
    seq:
      - id: pti              # [5] procedure transaction identity
        type: u1
      - id: msg_type         # [6] ESM message type (its NAME is enrichment)
        type: u1
      - id: esm_body         # [7:] decoded in diaggrok enrichment
        size-eos: true
  emm:
    doc: EMM (or unknown PD) - the high nibble is the security header type.
    params:
      - id: sec_hdr_type
        type: u1
    seq:
      - id: msg
        type:
          switch-on: sec_hdr_type
          cases:
            12: emm_service_request
            _: emm_msg
  emm_service_request:
    doc: Service request short form (TS 24.301 §8.2.25) - no msg_type byte.
    seq:
      - id: ksi              # [5] bits 7:5
        type: b3
      - id: seq_num          # [5] bits 4:0
        type: b5
      - id: short_mac_value  # [6:8] short MAC, MSB first (TS 24.301 §9.10.2)
        type: u2be
      - id: trailer          # [8:] none on the wire so far; kept visible
        size-eos: true
  emm_msg:
    doc: Plain (0) or protected (1-4) EMM - nas_pdu[1] is read as msg_type, as diaggrok does.
    seq:
      - id: msg_type         # [5] EMM message type (its NAME is enrichment)
        type: u1
      - id: emm_body         # [6:] decoded in diaggrok enrichment
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 14}
