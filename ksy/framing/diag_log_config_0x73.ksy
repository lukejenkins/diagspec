# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x73 DIAG_LOG_CONFIG_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# THIS IS THE OPCODE THAT MAKES A CAPTURE NON-EMPTY
# --------------------------------------------------
# Nothing flows until you arm a mask. A modem that has not been sent a
# 0x73 SET_MASK emits no 0x10 LOG_F frames at all, and the most common
# first-capture failure is a multi-megabyte file containing zero log records
# because this handshake never happened.
#
# The handshake is two steps:
#
#   1. RETRIEVE_ID_RANGES  ->  the modem answers with 16 u32s: the
#      INCLUSIVE LAST ITEM of each of the 16 log TYPES (equipment ids), so
#      a type answering v holds v + 1 codes, items 0..v.
#   2. SET_MASK, once per non-empty type  ->  a bitmask with one bit per
#      code in that type. Bit i of byte i/8, LSB first.
#
# A DIAG log code is `(equipment_id << 12) | item`: the top 4 bits pick
# the type (the index into the RETRIEVE_ID_RANGES answer), the low 12
# bits pick the bit within that type's mask.
#
# DIRECTION IS A PARAMETER, NOT SOMETHING YOU CAN SNIFF
# -----------------------------------------------------
# Request and response differ by exactly one u32: the response inserts
# `status` after `operation`, the request does not have it. So a SET_MASK
# request and its response are the same shape 4 bytes apart, and NOTHING
# in the bytes distinguishes them. Hence `is_response` is a parameter you
# must supply - a capture knows which direction it recorded; the frame
# does not.
#
#   ksdump/ksv:  the parameter is positional, e.g.
#                DiagLogConfig0x73(True, KaitaiStream(...))
#
# WHERE THIS LAYOUT COMES FROM
# ----------------------------
# Both directions are grounded, from opposite ends:
#
#   REQUESTS  - diaggulp builds them and this repo sends them
#               for real. The `build_log_config_*_request` helpers there
#               are the write-side source of truth, and
#               tests/test_framing_ksy.py parses their exact output.
#   RESPONSES - 293 CRC-verified frames across 11 corpus captures. Every
#               single one satisfies the length invariants below:
#                 op 0 (unnamed - see enum) 12 bytes    12/12
#                 op 1 (RETRIEVE_ID_RANGES) 76 bytes  242/242
#                 op 3 (SET_MASK)  20 + ceil(num_items/8)  39/39
#               No mismatches - so the derived shape is not a guess.
#
# Sources of truth: diaggulp (`_build_all_logs_mask`,
# `_build_narrow_mask`, `_narrow_mask_bytes`) and diagmunge's
# transport.py (the `_send_recv` framing).
meta:
  id: diag_log_config_0x73
  title: DIAG - 0x73 LOG_CONFIG_F (the log-mask arming handshake)
  license: Apache-2.0
  endian: le
params:
  - id: is_response
    doc: |
      True for a modem -> host response, false for a host -> modem
      request. The ONLY difference is the presence of `status`, and the
      bytes cannot tell you which you have.
    type: bool
seq:
  - id: opcode
    contents: [0x73]
  - id: pad
    doc: |
      Three zero bytes. Not alignment padding that a reader may skip -
      they are part of the wire layout, and `operation` starts at frame
      offset 4 because of them.
    size: 3
  - id: operation
    type: u4
    enum: log_config_op
  - id: status
    doc: Response only. 0 = success; anything else means the mask was rejected.
    type: u4
    enum: log_config_status
    if: is_response
  - id: num_items_per_type
    doc: |
      RETRIEVE_ID_RANGES response: the INCLUSIVE LAST ITEM of each of the
      16 log types, indexed by equipment id - NOT a count. A type
      answering v holds items 0..v, so a SET_MASK covering it needs
      num_items = v + 1. (The firmware's log_last_item_tbl; the MC7750 mask
      check rejects only item > v, and stored values end in 0x..FF, never
      0x..00.) The field id keeps its historical name. A zero entry means
      that type is absent on this build and must be SKIPPED - sending
      SET_MASK for it is how you get a spurious failure. Fixed 16 entries,
      which is why this response is always exactly 76 bytes.
    type: u4
    repeat: expr
    repeat-expr: 16
    if: 'is_response and operation == log_config_op::retrieve_id_ranges'
  - id: set_mask
    doc: |
      SET_MASK, both directions - the response echoes the request's type,
      count and mask verbatim after `status`.
    type: set_mask_body
    if: 'operation == log_config_op::set_mask'
  - id: rest
    doc: |
      Everything not modelled above: the operations this repo neither
      sends nor has observed a response to. Empty for every corpus frame
      and for every request the shipping tooling builds.
    size-eos: true
types:
  set_mask_body:
    seq:
      - id: log_type
        doc: |
          Equipment id, 0..15 - the index into a RETRIEVE_ID_RANGES answer,
          and the top 4 bits of every log code this mask can enable.
        type: u4
      - id: num_items
        doc: |
          Number of codes the mask covers: the RETRIEVE_ID_RANGES value
          for this type PLUS ONE (that value is the inclusive last item).
          Sizes the mask. The response echoes it verbatim: an
          EG25-G accepted, echoed and stored num_items = v + 9 without
          clipping, so the echo proves only what was sent, not what the
          build considers valid.
        type: u4
      - id: mask
        doc: |
          One bit per code: item i is bit (i % 8) of byte (i / 8), LSB
          first. All-ones is the "subscribe to everything" mask
          (`_build_all_logs_mask`); a sparse mask is the narrow-capture
          form (`_narrow_mask_bytes`) that keeps a validation
          capture from drowning in GNSS records.
        size: (num_items + 7) / 8
    instances:
      mask_len_expected:
        doc: |
          The byte count `num_items` implies. Equals `mask.size` for all
          39 corpus SET_MASK frames; a reader comparing them detects a
          truncated frame.
        value: (num_items + 7) / 8
enums:
  # ONLY the operations this repo can name from evidence. Kaitai leaves an
  # unlisted value as a bare number, which is the honest rendering for the
  # rest of the opcode's sub-command space. Operation 0 IS observed - 12
  # corpus responses, all 12 bytes, all status 0 - but nothing here
  # establishes what it asks for, so it stays unnamed rather than
  # acquiring a plausible-sounding label.
  log_config_op:
    1: retrieve_id_ranges     # diaggulp LOG_CFG_RETRIEVE_RANGES
    3: set_mask               # diaggulp LOG_CFG_SET_MASK
  log_config_status:
    # Only success is grounded (LOG_CFG_SUCCESS = 0, and every corpus
    # response carries it). Non-zero means the modem rejected the mask -
    # on MDM9607 that is the SPC-unlock gate.
    0: success
