# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout: 0x10 DIAG_LOG_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte - i.e. exactly the `body` that diaggrok.hdlc._process_frame
# hands to its extractors. `contents: [0x10]` makes the file reject
# anything else instead of mis-parsing it.
#
# This is the opcode that carries every binary log record. The full
# opcode zoo lives in diag_hdlc_frame.ksy; this file exists so the 0x10
# layout can be rendered as its own diagram without 400 lines of siblings
# in the frame.
#
# THE TWO LENGTH FIELDS
# ---------------------
#   10 | pending_msgs | outer_len | inner_len | log_code | ts64 | payload
#    1        1            2           2          2        8      rest
#
# outer_len and inner_len are duplicates, and a well-formed frame
# satisfies both == len(frame) - 4. The 4 excluded bytes are the opcode
# and pending_msgs at the front plus the inner_len duplicate itself.
#
# That identity is a real integrity check, not decoration. A boot-blob
# fragment that merely STARTS with 0x10 and declares length 1 makes a
# downstream flat-DLF re-encode step by that field and desync the whole
# stream. `diaggrok.hdlc._is_len_desync` implements the check and
# the opt-in `drop_desync` gate discards such frames.
#
# The redundancy is also useful as a signature: qsr4.py recognises an
# inner LOG_F inside a 0x98 bundle by spotting the duplicated length at
# the expected relative offset.
#
# Source of truth: diaggrok's hdlc.py::_extract_log_f
# and the layout comment above _LOG_F_MIN_LEN.
meta:
  id: diag_log_f
  title: DIAG - 0x10 DIAG_LOG_F frame (binary log record carrier)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    doc: DIAG_LOG_F.
    contents: [0x10]
  - id: pending_msgs
    doc: |
      Further log packets queued in the modem. 0 = "complete standalone
      LOG packet", which is 100% of frames in the cfw3212 reference set.
    type: u1
  - id: outer_len
    doc: Must equal frame length minus 4. See _is_len_desync.
    type: u2
  - id: inner_len
    doc: Duplicate of outer_len. Redundant on the wire, useful as a signature.
    type: u2
  - id: log_code
    doc: |
      The 16-bit subsystem-partitioned message id. The key into the
      per-code .ksy tier and the reference decoder's parser registry.
    type: u2
  - id: ts64
    doc: |
      OUTER timestamp, 1.25 ms modem ticks. NOT the inner `log_time`
      the live-streaming path reads (chipset-dependent, ~17.24 ns/tick on
      SDX62). Same width, same apparent position, ~72000x rate
      difference.
    type: u8
  - id: payload
    doc: |
      Log-code-specific bytes. Byte 0 here is byte 0 of the matching
      ksy/diag_0x<code>.ksy - this is the seam between the
      framing tier and the decode tier.
    size-eos: true
instances:
  declared_frame_len:
    doc: |
      What outer_len claims the frame length is. Compare with the actual
      length: a mismatch is the desync signature.
    value: outer_len + 4
  lengths_agree:
    doc: False means the frame is mis-framed or a boot-blob fragment.
    value: outer_len == inner_len
