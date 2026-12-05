# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x79 DIAG_EXT_MSG_F. PLAINTEXT F3.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# WHAT F3 IS
# ----------
# The modem emits TWO co-temporal serializations of the same
# internally computed quantities, over the same transport, on the same
# clock:
#
#   * BINARY LOG PACKETS (0x10, log codes 0x1xxx / 0xBxxx / ...) - the
#     machine serialization the per-code .ksy tier reverses byte by byte.
#   * F3 DEBUG MESSAGES - the HUMAN serialization the firmware authors
#     wrote, i.e. their own MSG_HIGH("rsrp = %d", x) calls.
#
# That makes F3 a Rosetta Stone. An F3 print like `new meas rsrpx16 = %d`
# hands you the scaling, the units and a labelled value for free - which
# is why it is the primary ground truth for reverse-engineering a binary
# log code. It
# also keeps printing when the radio is quiet and no log codes fire.
#
# WHY 0x79 IS THE GOOD ONE
# ------------------------
# 0x79 needs NO DATABASE. The printf format string and the source
# filename travel in the frame as NUL-terminated strings and the args are
# right there, so it decodes on any build with zero external data. Every
# other F3 opcode - 0x99 QSR4, 0x92 legacy QSR, 0x7E terse - trades that
# self-sufficiency for frame size and requires a build-matched hash
# database. If you have a choice, capture 0x79.
#
# THE SHARED HEADER
# -----------------
# Bytes 0..12 are the firmware's `msg_ext_type` header and are IDENTICAL in
# shape to 0x99's (diag_qsr4_terse_0x99.ksy):
#
#   cmd | ts_type | (arg descriptor) | drop_count | u64 timestamp
#    0       1              2              3         4..12
#
# 0x79 then continues with a message descriptor and inline strings;
# 0x99 replaces all of that with a u32 hash. Render the two diagrams side
# by side and the family resemblance is the whole story of QShrink.
#
# ARMING IT
# ---------
# F3 does not flow until the MESSAGE mask is armed via 0x7D
# DIAG_EXT_MSG_CONFIG_F. That is a SEPARATE mask from the log-code mask
# (0x73 DIAG_LOG_CONFIG_F) - arming one does nothing for the other, and
# forgetting this is the usual reason a capture has no F3 in it.
#   * SET_ALL_RT_MASKS (sub-cmd 5) - the entire F3 surface, all SSIDs,
#     all severities.
#   * SET_RT_MASK (sub-cmd 4) - one SSID or range at a severity floor.
#
# Bound it. F3 is chatty: an SDX6x two-minute all-F3 capture ran 790k x
# 0x99 against 20k x 0x79 in 122 seconds, ~83 MB.
#
# Source: the F3 extractor (decode_f3).
meta:
  id: diag_ext_msg_0x79
  title: DIAG - 0x79 EXT_MSG_F (plaintext F3 debug message)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x79]
  - id: ts_type
    type: u1
  - id: num_args
    doc: Count of u32 printf arguments following the descriptor.
    type: u1
  - id: drop_count
    doc: |
      Messages dropped since the last frame. F3 is lossy under load by
      design - the firmware drops rather than stall the radio, and tells
      you how many it dropped.
    type: u1
  - id: timestamp
    doc: 1.25 ms modem ticks.
    type: u8
  - id: line
    doc: Source line number of the MSG_* call site.
    type: u2
  - id: ss_id
    doc: |
      Subsystem id. This is the axis the F3 mask is armed along, so it is
      also the knob for bounding a too-chatty capture:
      `--ext-msg-f3-ss <id>`. Enumerate valid ranges with
      `diaggulp.py --ext-msg-f3-list-ss`.
    type: u2
  - id: ss_mask
    doc: |
      Severity mask. Levels are a floor - the chosen level plus everything
      more severe: low < med < high < error < fatal.
    type: u4
  - id: args
    doc: printf arguments, substituted into format_string.
    type: u4
    repeat: expr
    repeat-expr: num_args
  - id: format_string
    doc: |
      NUL-terminated printf format, e.g. "rsrp = %d". THE payload - this
      string is why 0x79 needs no database.
    type: strz
    encoding: ASCII
  - id: source_file
    doc: |
      NUL-terminated source filename of the call site.

      A frame cut off before this string is a PARSE ERROR in this tier.
      The field carries no `if: not _io.eof` guard. Such a guard
      would only excuse the one cut that lands exactly on format_string's
      terminator (a cut inside the filename raises regardless: strz needs
      its NUL), and the per-version profile has no end-of-stream test
      (deku reads sequentially), so that shape raises too. Both reference
      decoders - diaggrok.f3correlate._parse_ext_msg_f and the F3
      extractor - read such a frame with file "" instead.
    type: strz
    encoding: ASCII
