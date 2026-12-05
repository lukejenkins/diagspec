# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x5226 - GPRS MAC Signalling Message.
# LOG_GPRS_MAC_SIGNALLING_MESSAGE_C. Layout only. Source of truth; do not
# hand-edit generated/.
#
# A 3-byte transport header and one opaque GPRS MAC/RLC control block
# (3GPP TS 44.060):
#   [0]            channel_type  the logical channel, NOT a version:
#                                0x03 PACCH_RRBP, 0x04 UL_PACCH,
#                                0x20 PACKET_CHANNEL_REQUEST, 0x83 DL_PACCH
#                                (diaggrok's _CHANNEL_NAMES)
#   [1]            message_type  u8, the MAC message type
#   [2]            length        u8 (the WCDMA sibling 0x412F uses u16 LE)
#   [3:3+length]   msg           the MAC PDU; its CSN.1 decode is enrichment
#   [3+length:]    trailing      empty on every well-formed record
#
# VERSION-LESS (parser version_less=True): byte 0 is the channel, so
# this is the profile's flat single-layout root, no switch-on: version. A
# second wire layout, if a capture ever shows one, converts it to the switch
# shape.
#
# GROUNDING: spec-derived only. The corpus holds 0 GENUINE records of this
# code. The one record ever indexed (R500L5 drive, 71 B, byte 0 = 0xBA) is a
# misframe phantom: its byte 2 = 0x48 (72) exceeds the 68 bytes
# that follow, so diaggrok's length gate rejects it. F3 in that capture
# carries no GMAC site and its 0x60 events are LTE / NR / GNSS only: both
# oracles ABSENT for this code. Fixtures are diaggrok's test payloads
# (enrichment/py/diag_0x5226_fixture.py).
#
# RAW_FIELDS (the equivalence registry): channel_type, message_type, length, msg,
# trailing. ENRICHMENT PUNT (out of the diff): the MAC PDU's CSN.1 decode
# (TS 44.060 §11), and diaggrok's derived channel_type_name (table lookup)
# and payload_size.
#
# DIVERGENCE FROM diaggrok, deliberate and pinned
# (tests/test_diag_0x5226_per_version.py): a record shorter than 3 + length
# is None in diaggrok and a parse error here (the sized msg read runs out).
meta:
  id: diag_0x5226
  title: DIAG log 0x5226 - GPRS MAC signalling message
  license: Apache-2.0
  endian: le
seq:
  - id: channel_type
    type: u1
  - id: message_type
    type: u1
  - id: length
    type: u1
  - id: msg
    size: length
  - id: trailing
    size-eos: true
