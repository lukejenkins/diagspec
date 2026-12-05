# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x512F - GSM RR Signalling Message.
# Layout only. Source of truth; do not hand-edit generated/.
#
# A 3-byte header and one GSM RR L3 block:
#   [0] channel          0x81 BCCH (System Information), 0x83 CCCH (Paging,
#                        Immediate Assignment). NOT a version: the parser is
#                        version_less and the same modem emits both, because it
#                        is logging two channels.
#   [1] rr_message_type  the RR message type; equals the type octet inside L3
#   [2] l3_length        len(record) - 3, the self-describing length gate
#   [3:] L3 block        L2 pseudo length, skip indicator | PD, type, IEs
#                        (TS 44.018 §9.1 / §10)
# Measured on 700/700 corpus records: the length gate holds on all;
# the L3 dissects clean in stock tshark gsm_a_ccch on 102/102 distinct bodies.
#
# PER-VERSION PROFILE. There is no version byte, so the
# record is read SEQUENTIALLY on the discriminators diaggrok dispatches on, one
# type per branch, instead of the old `l3.`-reaching, if:-gated instances:
#   channel + l3_length -> l3 (sized by l3_length):
#     0x81 / 0x83, and l3_length >= 3  -> l3_block(l3_length)
#     anything else                    -> undecoded_l3 (raw)
#   l3_block reads the three L3 header octets, then body_kind picks the body:
#     pseudo-length tag != '01' or PD != 6  -> not_rr (raw)
#     SI3 (0x1B) with its 16 fixed octets    -> si3
#     SI4 (0x1C) with its 10 fixed octets    -> si4
#     any other RR message, or a short SI3 / SI4 -> rr_other (raw)
#   trailing: whatever follows l3_length octets of L3.
# That is parse_0x512f's own dispatch: the known-channel and three-octet gates
# (decode_ccch_block), the '01' / PD 6 RR gate, then the message type, where a
# body shorter than the octets _msg_si3 (16) / _msg_si4 (10) index raises
# IndexError -> body_error and every field of it is None. The block length comes
# down as a parameter (the profile refuses _io and _parent).
#
# DIVERGENCES FROM diaggrok, deliberate and pinned
# (tests/test_diag_0x512f_per_version.py):
#   * A record whose byte [2] disagrees with its length: diaggrok returns None.
#     Here a short one is a parse error (the sized l3 read runs out) and a long
#     one parses with a non-empty `trailing`. So "accepted" means: parsed AND
#     trailing is empty, pinned against diaggrok at every cut of every fixture.
#   * On a decoded channel whose block fails the RR gate, the three L3 header
#     octets are still read here (they are bytes, under the channel's framing);
#     diaggrok leaves l2_pseudo_length / skip_indicator / protocol_discriminator
#     None. The body is not_rr exactly when diaggrok's are None.
#
# SYSTEM INFORMATION TYPE 3 (0x1B) is modelled past the L3 header because it
# is the one message the Kismet decode path emits from
# (observation._gsm_si3_observation): Cell Identity u16 BE, then the Location
# Area Identification (TS 24.008 §10.5.1.3) as a 3-octet TBCD PLMN + LAC u16 BE.
# SI4 (0x1C) is modelled too, for its LAI alone: diaggrok promotes SI4's LAC,
# so the layout mirror must carry it, though nothing native emits from SI4.
# The PLMN is modelled as its SIX raw TBCD nibbles, in wire order. Turning them
# into the MCC/MNC digit strings (MNC digit 3 == 0xF -> a 2-digit MNC) is
# formatting = ENRICHMENT, done by the native observation leg and out of the
# diff. The fixed IEs after the LAI are named octet runs (control channel
# description, cell options, cell selection, RACH control): their bit fields
# are diaggrok's `message` dict, i.e. decode. Every other message body (SI1/2/
# 2bis/2quater/13, Paging, IA) is an opaque byte run: their CSN.1 rest octets
# and range-coded ARFCN lists are decode, not layout, and nothing native
# consumes them.
#
# RAW_FIELDS (the equivalence registry, one Variant per branch): channel,
# rr_message_type, l3_length on every record; l3.l2_pseudo_length,
# l3.skip_indicator, l3.protocol_discriminator on RR blocks; l3.body.cell_identity
# + l3.body.lac on si3; l3.body.lac on si4. The PLMN nibbles and the L3
# message_type have no integer counterpart in diaggrok (mcc / mnc strings,
# message_name), so the per-version test pins them to those instead.
meta:
  id: diag_0x512f
  title: DIAG log 0x512F - GSM RR signalling message
  license: Apache-2.0
  endian: be
seq:
  - id: channel
    type: u1
  - id: rr_message_type
    type: u1
  - id: l3_length
    type: u1
  - id: l3
    size: l3_length
    type:
      switch-on: 'l3_length >= 3 ? channel : 0'
      cases:
        0x81: l3_block(l3_length)   # BCCH
        0x83: l3_block(l3_length)   # CCCH
        _: undecoded_l3
  - id: trailing                    # empty on every record diaggrok accepts
    size-eos: true
types:
  l3_block:
    doc: |
      One downlink BCCH/CCCH L3 block that starts with the L2 pseudo length
      octet (TS 44.018 §10.5.2.19), as _gsm_rr_l3.decode_ccch_block reads it.
    params:
      - id: l3_length               # the block's own length (header byte [2])
        type: u1
    seq:
      - id: l2_pseudo_length        # octet 1 bits 8-3
        type: b6
      - id: pseudo_length_tag       # octet 1 bits 2-1: '01' on every RR block
        type: b2
      - id: skip_indicator          # high nibble of octet 2
        type: b4
      - id: protocol_discriminator  # low nibble; 6 = RR management
        type: b4
      - id: message_type            # octet 3 (diaggrok: message_name)
        type: u1
      - id: body
        size-eos: true
        type:
          switch-on: body_kind
          cases:
            0x1b: si3
            0x1c: si4
            0x100: not_rr
            _: rr_other
    instances:
      is_rr:
        value: pseudo_length_tag == 1 and protocol_discriminator == 6
      # 0x1B / 0x1C only when the body holds the fixed octets _msg_si3 (16) /
      # _msg_si4 (10) index; 0x100 (no message type) when the RR gate fails.
      body_kind:
        value: >-
          (not is_rr) ? 0x100
          : ((((message_type == 0x1b) and (l3_length >= 19))
              or ((message_type == 0x1c) and (l3_length >= 13)))
             ? message_type : 0)
  si3:
    doc: System Information Type 3 (TS 44.018 §9.1.35), its 16 fixed octets.
    seq:
      - id: cell_identity           # TS 24.008 §10.5.1.1, u16 BE
        type: u2
      # LAI PLMN, TBCD, high nibble first within each octet (b4 is big-endian):
      #   octet 1: MCC digit 2 | MCC digit 1
      #   octet 2: MNC digit 3 | MCC digit 3   (MNC digit 3 == 0xF: 2-digit MNC)
      #   octet 3: MNC digit 2 | MNC digit 1
      - id: mcc_digit2
        type: b4
      - id: mcc_digit1
        type: b4
      - id: mnc_digit3
        type: b4
      - id: mcc_digit3
        type: b4
      - id: mnc_digit2
        type: b4
      - id: mnc_digit1
        type: b4
      - id: lac                     # u16 BE
        type: u2
      - id: control_channel_description   # §10.5.2.11 (decode: enrichment)
        size: 3
      - id: cell_options            # §10.5.2.3, BCCH form (decode: enrichment)
        type: u1
      - id: cell_selection          # §10.5.2.4 (decode: enrichment)
        size: 2
      - id: rach_control            # §10.5.2.29 (decode: enrichment)
        size: 3
      - id: rest_octets             # §10.5.2.34, CSN.1 (decode: enrichment)
        size-eos: true
  si4:
    doc: |
      System Information Type 4 (TS 44.018 §9.1.36): the LAI first (no Cell
      Identity), then cell selection and RACH control. diaggrok promotes its
      LAC, as for SI3; the native leg emits nothing from it (a LAI with no CI
      is not an identity).
    seq:
      - id: mcc_digit2
        type: b4
      - id: mcc_digit1
        type: b4
      - id: mnc_digit3
        type: b4
      - id: mcc_digit3
        type: b4
      - id: mnc_digit2
        type: b4
      - id: mnc_digit1
        type: b4
      - id: lac
        type: u2
      - id: cell_selection          # §10.5.2.4 (decode: enrichment)
        size: 2
      - id: rach_control            # §10.5.2.29 (decode: enrichment)
        size: 3
      # The optional CBCH Channel Description (TV, IEI 0x64) and CBCH Mobile
      # Allocation (TLV, IEI 0x72), then the SI4 rest octets. An optional IE is
      # told apart by its IEI and the octets left, so the walk is enrichment.
      - id: rest
        size-eos: true
  not_rr:
    doc: |
      A block on a decoded channel that fails the RR gate (pseudo-length tag
      not '01', or PD not 6). diaggrok decodes nothing past the header.
    seq:
      - id: raw
        size-eos: true
  rr_other:
    doc: |
      Every other RR message (SI1/2/2bis/2quater/13, Paging, Immediate
      Assignment, ...), and an SI3 / SI4 too short for its fixed octets
      (diaggrok's body_error). Opaque: CSN.1 and range-coded lists are decode.
    seq:
      - id: raw
        size-eos: true
  undecoded_l3:
    doc: |
      A channel other than BCCH / CCCH, or an L3 block under three octets.
      diaggrok keeps the header and l3_raw only.
    seq:
      - id: raw
        size-eos: true
