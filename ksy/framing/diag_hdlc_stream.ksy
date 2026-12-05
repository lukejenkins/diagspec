# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER — layer 0: a raw HDLC-framed DIAG byte stream.
#
# This is the file to open when someone says "that capture is HDLC
# encapsulated." It answers exactly one question — WHERE ARE THE FRAME
# BOUNDARIES — and deliberately stops there, because the next step
# (unescaping) is a transform Kaitai cannot express.
#
# WHAT A RAW-HDLC CAPTURE IS
# --------------------------
# The DIAG DM port is a byte-oriented serial pipe with no packet
# boundaries of its own, so DIAG borrows HDLC's byte-stuffing trick
# (the same one PPP/RFC-1662 uses, and for the same reason):
#
#   * 0x7E is the FLAG byte. It never appears inside a frame, so it can
#     be scanned for unambiguously to recover framing after a resync.
#   * To keep that promise, any 0x7E or 0x7D inside the frame is escaped
#     to a two-byte sequence: 0x7D, then (original XOR 0x20).
#         0x7E -> 7D 5E
#         0x7D -> 7D 5D
#   * The last two bytes before the flag are a CRC-16 over the
#     *unescaped* frame body (see diag_hdlc_frame.ksy for the exact
#     variant and its known-answer test).
#
# So the on-disk stream is:  <escaped frame> 7E <escaped frame> 7E ...
#
# WHY THIS .ksy STOPS AT THE BOUNDARY
# -----------------------------------
# Kaitai Struct is a declarative LAYOUT language: it can seek, size,
# repeat, and dispatch, but it cannot run a byte-substitution pass over
# a field before parsing it. Un-escaping is precisely such a pass. So
# `frame_escaped` is modelled as opaque bytes and the pipeline is:
#
#     diag_hdlc_stream.ksy   -> frame boundaries          (this file)
#     [ unescape: 7D xx -> xx^0x20 ]                      (host code)
#     [ strip trailing 2-byte CRC ]                       (host code)
#     diag_hdlc_frame.ksy    -> opcode + body             (next file)
#
# `diaggrok.hdlc.hdlc_unescape` is the reference implementation of the
# middle step; `harness/framing_fixtures.py::hdlc_unescape` mirrors it
# so the diagspec tests can chain the two layouts end to end.
#
# EMPTY FRAMES ARE NORMAL, NOT CORRUPTION
# ---------------------------------------
# Real captures open with a flag byte, and some writers emit 7E 7E
# between frames as an idle fill. Both produce zero-length elements
# here. `diaggrok.hdlc._process_frame` drops anything under 4 bytes
# (opcode + 2 CRC + >=1 payload byte) before doing any work; this
# layout surfaces them instead of hiding them, because seeing the runts
# is how you tell "idle fill" from "the stream desynced".
#
# THE LAST ELEMENT MAY BE UNTERMINATED
# ------------------------------------
# A capture killed mid-frame ends without a trailing 0x7E, so
# `eos-error: false` lets the final element run to EOF rather than
# throwing. That truncated tail is real and should be visible — it is
# the signature of a capture that was cut short, and its CRC will fail.
#
# Source of truth: diaggrok's hdlc.py (hdlc_unescape,
# iter_log_records, _process_frame) and
# diaggrok's dlf.py::detect_format, which classifies a
# stream as "hdlc" when the first 64 KB holds >= 4 flag bytes.
meta:
  id: diag_hdlc_stream
  title: DIAG - raw HDLC-framed byte stream (frame boundaries only)
  license: Apache-2.0
  endian: le
  file-extension:
    - qmdl
    - bin
seq:
  - id: frames
    doc: |
      Every 0x7E-delimited element in the capture, in order. Elements are
      still ESCAPED and still carry their trailing CRC-16 - unescape and
      strip before handing to diag_hdlc_frame.ksy.
    type: escaped_frame
    repeat: eos
types:
  escaped_frame:
    doc: |
      One 0x7E-delimited element. Zero-length is legal and common (leading
      flag, or 7E 7E idle fill). The trailing flag itself is consumed and
      not stored.
    seq:
      - id: body
        doc: |
          Escaped frame bytes, CRC included. Feed through
          `hdlc_unescape` then drop the last 2 bytes to obtain the input
          for diag_hdlc_frame.ksy.
        terminator: 0x7e
        consume: true
        include: false
        eos-error: false
    instances:
      is_empty:
        doc: True for a leading flag or 7E 7E idle fill - not corruption.
        value: body.size == 0
      is_runt:
        doc: |
          Too short to be a real frame even before unescaping: the reference
          decoder requires >= 4 bytes (opcode + 2 CRC + >= 1 payload byte) and
          silently drops anything smaller.
        value: body.size < 4
      lead_byte:
        doc: |
          First byte of the still-escaped element.

          THE ONE FIELD YOU CAN READ WITHOUT UNESCAPING - with a catch.
          For every DIAG opcode except one, `lead_byte` IS the opcode:
          no opcode value equals 0x7D, so byte 0 is never the start of an
          escape sequence. The exception is 0x7E DIAG_EXT_MSG_TERSE_F,
          whose opcode collides with the flag byte and is therefore
          emitted as `7D 5E` - so `lead_byte == 0x7D` means the opcode is
          0x7E, not 0x7D.

          Everything after byte 0 can shift by one per preceding escape,
          so no other offset is readable pre-unescape. This is why an
          opcode census is cheap on a raw stream but a field census is not.
        value: body[0]
        if: body.size > 0
      lead_byte_is_escaped_terse:
        doc: |
          lead_byte == 0x7D, i.e. this frame is a 0x7E DIAG_EXT_MSG_TERSE_F
          whose opcode had to be escaped. The single opcode/flag collision
          in the protocol.
        value: body[0] == 0x7d
        if: body.size > 0
