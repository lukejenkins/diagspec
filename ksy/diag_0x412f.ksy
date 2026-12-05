# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x412F - WCDMA Signalling Message.
# LOG_WCDMA_SIGNALING_MSG_C. Layout only. Source of truth; do not hand-edit
# generated/.
#
# A 4-byte transport header and one opaque WCDMA RRC PDU (3GPP TS 25.331):
#   [0]          channel_type  RRCLOG_SIG_* logical channel, NOT a version:
#                              0 UL_CCCH, 1 UL_DCCH, 2 DL_CCCH, 3 DL_DCCH,
#                              4 DL_BCCH_BCH, 5 DL_BCCH_FACH, 6 DL_PCCH,
#                              7 DL_MCCH, 8 DL_MSCH, 9 EXTENSION_SIB,
#                              10 SIB_CONTAINER (diaggrok's _CHANNEL_NAMES)
#   [1]          radio_bearer  u8
#   [2:4]        length        u16 LE (the GSM/GPRS siblings use u8)
#   [4:4+length] msg           the RRC PDU, UPER; its ASN.1 decode is enrichment
#   [4+length:]  trailing      empty on every well-formed record
#
# VERSION-LESS (parser version_less=True): byte 0 is the channel, so
# this is the profile's flat single-layout root, no switch-on: version. A
# second wire layout, if a capture ever shows one, converts it to the switch
# shape.
#
# GROUNDING: spec-derived only. The corpus holds 0 records of this code (3,578
# sidecars; the fleet is 4G/5G), so F3 and 0x60 are ABSENT and no capture
# confirms the header. The layout is the diaggrok parser's, from the DIAG
# protocol reference notes; fixtures are the diaggrok test's
# synthetic payloads (enrichment/py/diag_0x412f_fixture.py).
#
# RAW_FIELDS (the equivalence registry): channel_type, radio_bearer, length, msg,
# trailing. ENRICHMENT PUNT (out of the diff): the RRC PDU's ASN.1 decode
# (UL/DL-CCCH, DCCH, BCCH, PCCH message per channel_type), and diaggrok's
# derived channel_type_name / is_uplink (table lookups) and payload_size.
#
# DIVERGENCE FROM diaggrok, deliberate and pinned
# (tests/test_diag_0x412f_per_version.py): a record shorter than 4 + length is
# None in diaggrok and a parse error here (the sized msg read runs out).
meta:
  id: diag_0x412f
  title: DIAG log 0x412F - WCDMA signalling message
  license: Apache-2.0
  endian: le
seq:
  - id: channel_type
    type: u1
  - id: radio_bearer
    type: u1
  - id: length
    type: u2
  - id: msg
    size: length
  - id: trailing
    size-eos: true
