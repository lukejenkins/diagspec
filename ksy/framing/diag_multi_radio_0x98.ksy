# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x98 DIAG_MULTI_RADIO_CMD_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# IF YOU READ ONE FRAMING DIAGRAM, READ THIS ONE. 0x98 is the wrapper
# that silently reduces a naive parser to 0% coverage.
#
#   +------+----------+-----+---------+--------------------------------+
#   | 0x98 | radio_id | pad | tx_mask | complete inner DIAG frame      |
#   |  1   |    1     |  2  |    4    | opcode + body, NO CRC          |
#   +------+----------+-----+---------+--------------------------------+
#   0      1          2     4         8
#
# THE FAILURE MODE
# ----------------
# On SDX72-class parts (Quectel RG650V, SDX72 5G Advanced) a
# `diag_mdlog` capture contains ZERO bare 0x10 frames. Every log record
# is wrapped. A parser that recognizes only 0x10 decodes NOTHING and
# reports the capture as empty rather than as unsupported - which is far
# worse, because "empty" reads as "the modem was quiet".
#
# CHIPSET CLASS DOES NOT PREDICT THE FRAMING
# ------------------------------------------
# This is not an SDX72 or 5G-NR-only construct. SDX20 LTE-only parts wrap
# SELECTIVELY: on a Telit LM960 32.01.110
# the LTE Layer 2 codes - RLC / MAC / PDCP, code ranges 0xB0xx-0xB1xx -
# arrive over 0x98 while GNSS, LTE PHY and higher-layer LTE arrive bare
# 0x10, in the SAME capture.
#
# The mechanism explains the split: when the kernel diag driver hands a
# record to a per-RAT subsystem demuxer, that demuxer wraps it with a
# radio_id and a tx_mask identifying the producing radio. So the framing
# is a property of the ROUTING PATH, not of the silicon generation. Any
# reader must handle both unconditionally; sniffing the chipset and
# picking one is a bug.
#
# THE WRAPPER CARRIES A MIX, NOT JUST LOG
# ---------------------------------------
# A CFW-3212 capture showed inner 0x10 = 5611, inner 0x79 = 396, inner
# 0x99 = 48. An F3 extractor that classifies only TOP-LEVEL opcodes
# therefore drops the wrapped F3 silently. diaggrok tallies
# `inner_0x98_opcodes` for exactly this reason - a top-level census
# understates F3.
#
# 0x80 IS NOT THIS. The byte at offset 8 of a 0x80 SUBSYS_CMD_VER_2_F
# frame happens to be 0x10, which looks like an inner LOG_F opcode and is
# not - it is a fixed inner-segment marker followed by a frame counter
# and a QShrink4 header. diaggrok deliberately keeps 0x80 out of
# _MULTI_RADIO_WRAPPER_OFFSET. Unwrapping it the same way yields
# confident nonsense.
#
# Source of truth: diaggrok's hdlc.py
# (_MULTI_RADIO_WRAPPER_OFFSET, _process_frame).
meta:
  id: diag_multi_radio_0x98
  title: DIAG - 0x98 multi-radio routing wrapper
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x98]
  - id: radio_id
    doc: Identifies which radio / subsystem produced the inner frame.
    type: u1
  - id: pad
    doc: Observed zero.
    size: 2
  - id: tx_mask
    doc: Transmit / route mask for the producing radio.
    type: u4
  - id: inner
    doc: |
      A complete inner DIAG frame, opcode byte first. It carries NO CRC of
      its own - the outer frame's CRC covers the whole thing.
    type: inner_frame
    size-eos: true
types:
  inner_frame:
    seq:
      - id: opcode
        doc: |
          Modelled as the full opcode enum rather than asserted to be
          0x10, because the wrapper genuinely carries a mix.
        type: u1
        enum: diag_opcode
      - id: body
        doc: |
          Inner payload. For log_f this is pending_msgs / outer_len /
          inner_len / log_code / ts64 / payload - see diag_log_f.ksy.
        size-eos: true
enums:
  diag_opcode:
    0x10: log_f
    0x79: ext_msg_f
    0x99: qsr4_ext_msg_terse_f
    0x9d: qsh_trace_payload_f
    0x9e: secure_log_f
