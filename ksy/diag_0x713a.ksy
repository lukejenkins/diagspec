# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x713A - UMTS NAS OTA Message.
# LOG_UMTS_NAS_OTA_MESSAGE_LOG_PACKET_C. Layout only. Source of truth; do not
# hand-edit generated/.
#
# A 5-byte transport header and one opaque UMTS NAS PDU (3GPP TS 24.008):
#   [0]          is_uplink  direction flag, 0 downlink / 1 uplink. NOT a version
#   [1:5]        length     u32 LE on the wire, read here as length_lo (u2)
#                           + length_hi (u2); see BOUNDED LENGTH below
#   [5:5+length] msg        the NAS PDU: MM / GMM / SM / CC / SMS / SS message
#   [5+length:]  trailing   empty on every well-formed record
#
# VERSION-LESS (parser version_less=True): byte 0 is the direction, so
# there is no switch-on: version. The one switch is on length_hi, below.
#
# BOUNDED LENGTH. A DIAG log record's own length field is 16-bit, so a payload
# is always under 65,536 bytes and a length above 0xFFFF can never be
# satisfied: diaggrok returns None for it (its len(data) < 5 + length gate).
# Read as one u4, `msg: size: length` let nine bytes of hostile input ask every
# generated reader for a ~4 GB allocation (the C++ runtime allocates before it
# checks what remains: the ksc check's dumper died out of memory on a fuzz
# payload). So the u32 is read as its two LE halves and the body switches on
# the high half (the profile's in-bytes switch, as 0xB800 / 0x1476):
#   length_hi == 0 -> pdu(length_lo): msg (length_lo bytes) + trailing
#   anything else  -> oversize: the remaining bytes kept raw, as unknown_version
# No reader is then asked for more than 65,535 bytes. diaggrok's `length` is
# length_lo on every record it accepts (length_hi is 0 there).
#
# GROUNDING: spec-derived from TS 24.007 / 24.008 and the header spec.
# The corpus holds ONE record of this code, a 187 B misframe hit in a capture
# the scanner flags `polluted`: 5 zero bytes (is_uplink 0, length 0) then 182
# bytes of trailing run. It grounds nothing about a real NAS record, but it is
# the case the `trailing` field exists for. F3 and 0x60 are SILENT on it (no
# UMTS NAS OTA label in F3; no EVENT_GPRS_SMGMM_MSG_SENT/RECEIVED in 0x60).
# Fixtures are the diaggrok test's synthetic payloads
# (enrichment/py/diag_0x713a_fixture.py).
#
# RAW_FIELDS (the equivalence registry): length_lo, body.msg, body.trailing.
# ENRICHMENT PUNT (out of the diff): the NAS PDU's TS 24.008 decode, and
# diaggrok's derived prot_disc (msg[0] & 0x0F), prot_disc_name (table lookup),
# msg_type (msg[1]) and payload_size. is_uplink is modelled here but diaggrok
# holds it as a bool, so it is out of the diff and pinned against the u1 by
# tests/test_diag_0x713a_per_version.py; length_hi has no diaggrok attribute
# and is pinned there to 0 on every accepted record.
#
# DIVERGENCES FROM diaggrok, deliberate and pinned
# (tests/test_diag_0x713a_per_version.py):
#   * a record shorter than 5 + length is None in diaggrok and a parse error
#     here (the sized msg read runs out);
#   * length_hi != 0 is None in diaggrok and parses here as `oversize`, keeping
#     its bytes;
#   * byte 0 outside {0, 1} is None in diaggrok (its misframe guard) and parses
#     here: legality of a value is semantics, not layout.
meta:
  id: diag_0x713a
  title: DIAG log 0x713A - UMTS NAS OTA message
  license: Apache-2.0
  endian: le
seq:
  - id: is_uplink
    type: u1
  - id: length_lo
    type: u2
  - id: length_hi
    type: u2
  - id: body
    type:
      switch-on: length_hi
      cases:
        0: pdu(length_lo)
        _: oversize
types:
  pdu:
    doc: A satisfiable record, length < 65,536 (length_hi == 0).
    params:
      - id: length
        type: u2
    seq:
      - id: msg
        size: length
      - id: trailing                # empty on every well-formed record
        size-eos: true
  oversize:
    doc: |
      length_hi != 0, a length no DIAG record can satisfy. diaggrok returns
      None; the bytes after the header are kept raw, unread.
    seq:
      - id: raw
        size-eos: true
