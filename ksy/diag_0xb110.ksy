# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB110 - LTE ML1 MSGR message log.
# Layout only. Source of truth; do not hand-edit generated/.
#
# The modem's internal message router (MSGR) logs a message as
#   [u32 log QTimer, masked] [u32 0] [the message, as sent]
# and a message starts with its 16-byte MSGR header, so a well-formed record is
# an 8-byte log prefix, a 16-byte header and a payload:
#   [0:4]   log_qtimer    the 19.2 MHz QTimer at log time, masked to 24 bits
#                         on most builds and to 27 bits on MDM9x07-family
#                         builds (byte 3 takes 0..7 there)
#   [4:8]   pad_4         0
#   [8:12]  word8         the UMID: id, type | instance << 4, module, tech
#   [12:14] sender        the sending module and its tech
#   [14]    proc          0 or 1, constant per build
#   [15]    zero_15       0
#   [16]    priority      0x7f; 0 on a message logged with its header unset
#   [17]    zero_17       0
#   [18]    init_arg      0, or 1 on three message ids
#   [19]    zero_19       0
#   [20:24] send_qtimer   the QTimer at send time; 0 on builds that do not
#                         stamp it
#   [24:]   payload       the message body, keyed by the UMID
#
# NO VERSION BYTE. Byte 0 is the low byte of a clock and byte 9 is the UMID
# type nibble, which changes from record to record inside one capture. The
# record is therefore read on a discriminator that is in its bytes: the top
# nibble of word8.
#   0x0, 0x1 -> msgr_message   the UMID tech byte is 0x04 or 0x1f
#   0xc      -> pointer_form   word8 is a data pointer, not a UMID (below)
#   anything else -> undecoded (the bytes are kept, nothing is read)
# Only the three attested nibbles are listed. A record with another one is not
# decoded as the nearest layout.
#
# THE POINTER FORM. One sender of two static messages passes the address of
# its local message pointer where the pointer is expected, so the log copies
# 32 or 216 bytes of that sender's stack. word8 is then the address of the
# message and the rest is spilled registers and stale locals: `stack` is raw.
#
# THE UMID BYTES are value instances of msgr_message, read off word8, which
# comes down as a parameter. One u32 then serves both branches.
#
# DIVERGENCES FROM diaggrok, deliberate and pinned by the per-version test:
#   * diaggrok gates the header (byte 9 in an attested set, the constants at
#     15..19, the sender tech and proc per firmware family) and returns None
#     when a gate fails. Those gates are comparisons, not layout: here such a
#     record still parses as msgr_message, with the same bytes.
#     One such form is decoded on both sides: a message logged with its
#     header unset (every byte from 15 on is zero; bytes 8..14 are zero too,
#     or a UMID, sender and proc). It is an ordinary msgr_message here, and
#     its four committed records are in the equivalence diff.
#   * diaggrok accepts the pointer form only at 40 bytes or more, with zero
#     bytes at 3..7, an 8-aligned pointer and two more pointers behind it. A
#     shorter one (a real 32-byte record is a committed fixture) parses here
#     and is None there.
#   * A record under 24 bytes on the msgr branch is a parse error here and
#     None in diaggrok.
#
# RAW_FIELDS (the equivalence registry, one Variant per branch):
#   msgr:    log_qtimer, body.umid_id, body.umid_type, body.umid_module,
#            body.sender, body.priority, body.init_arg, body.send_qtimer
#   pointer: log_qtimer, word8
# diaggrok reads [0:8] as one u64; it equals log_qtimer because pad_4 is 0 on
# every committed fixture, which the per-version test pins.
#
# ENRICHMENT, out of the diff: the firmware-family label (a comparison over
# bytes 9, 11, 13 and 14), and the LTE frame number that four message types
# carry at payload bytes 2..3 (SFN << 4 | subframe). Which types carry it is
# a lookup on (umid_id, sender), so the payload stays raw here. proc,
# umid_tech, pad_4 and the three zero bytes have no diaggrok attribute of
# their own; the per-version test pins them.
meta:
  id: diag_0xb110
  title: DIAG log 0xB110 - LTE ML1 MSGR message log
  license: Apache-2.0
  endian: le
seq:
  - id: log_qtimer
    type: u4
  - id: pad_4
    type: u4
  - id: word8
    type: u4
  - id: body
    type:
      switch-on: word8 >> 28
      cases:
        0x0: msgr_message(word8)    # UMID tech 0x04
        0x1: msgr_message(word8)    # UMID tech 0x1f
        0xc: pointer_form
        _: undecoded
types:
  msgr_message:
    doc: |
      The rest of the 16-byte MSGR header (the UMID is word8) and the message
      payload.
    params:
      - id: umid
        type: u4
    seq:
      - id: sender                  # module in the low byte, tech in the high
        type: u2
      - id: proc
        type: u1
      - id: zero_15
        type: u1
      - id: priority
        type: u1
      - id: zero_17
        type: u1
      - id: init_arg
        type: u1
      - id: zero_19
        type: u1
      - id: send_qtimer
        type: u4
      - id: payload
        size-eos: true
    instances:
      umid_id:
        value: umid & 0xff
      umid_type:                    # type in the low nibble, instance << 4
        value: (umid >> 8) & 0xff
      umid_module:
        value: (umid >> 16) & 0xff
      umid_tech:
        value: (umid >> 24) & 0xff
  pointer_form:
    doc: |
      Stack bytes of the sender, logged in place of a message. Nothing in
      them is a message field.
    seq:
      - id: stack
        size-eos: true
  undecoded:
    doc: A word8 whose top nibble is none of the attested three.
    seq:
      - id: raw
        size-eos: true
