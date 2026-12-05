# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x13 DIAG_BAD_CMD_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# THE FRAME THAT TELLS YOU WHY YOUR CAPTURE IS EMPTY
# ---------------------------------------------------
# This is the modem saying "no". Its body is the REJECTED REQUEST,
# echoed back verbatim starting at that request's own opcode byte.
#
# That echo is the whole value of the frame. A capture that recorded its
# transmit side and came back empty usually contains the answer as a
# 0x13: you sent an arming command, the part refused it, and the reason
# nothing flowed is sitting right there naming the opcode it refused.
# Without reading the echo, "modem returned BAD_CMD" is a dead end; with
# it, you know exactly which command to stop sending.
#
# THE ECHO IS MEASURED, NOT INFERRED
# -------------------------------------------
# Every observed body begins with a byte that IS a known DIAG opcode,
# and where the rejected request is longer than one byte the rest of it
# follows unchanged:
#
#   13 63                        -> rejected 0x63 STATUS_SNAPSHOT_F
#   13 0c                        -> rejected opcode 0x0C
#   13 1d                        -> rejected 0x1D TS_F
#   13 80 12 1f 14 01 00 00 00   -> rejected a 0x80 subsys frame, 8 bytes
#   13 4b 0f 00 00               -> rejected 0x4B subsys 0x0F cmd 0x0000
#   13 4b 0f 18 00 01            -> rejected 0x4B subsys 0x0F, longer form
#   13 4b 44 01 90 08 ...        -> rejected 0x4B subsys 0x44, 40 bytes
#
# Five distinct body lengths (1, 4, 5, 8, 40) across TWO module families
# (CasaSystems CFW3212 SDX55-class, Telit LM960). A fixed-length reading
# would be wrong on four of the five. Nothing else explains a body whose
# first byte is always a valid opcode and whose length always equals the
# request that preceded it.
#
# ⛔ THIS IS WHY 0x63 HAS ZERO CORPUS FRAMES
# -------------------------------------------
# 0x63 STATUS_SNAPSHOT_F was once listed as an unmodelled opcode with
# corpus data. A CRC-verified sweep of 1.7M frames across 278 captures
# found ZERO 0x63 frames - and `13 63` above is the reason. The part
# does not implement it; it answers BAD_CMD. 0x63 is not awaiting
# analysis, it is unsupported on this fleet, and the evidence for that
# is a 0x13 frame rather than an absence.
#
# (The 2248 "0x63 frames" a .scan.json once reported came from a flat-DLF
# file misclassified as HDLC, where splitting on 0x7E makes fragment
# first-bytes look like low-numbered opcodes. That histogram does not
# CRC-verify.)
#
# ⚠️ CENSUS, STATED HONESTLY
# -----------------------------------
# 9 CRC-verified frames in the 2 MB-prefix sweep (3 captures, 1 family);
# the longer-prefix reads that produced the 5- 6- and 41-byte samples
# above add the Telit family. Small N - but unlike a scalar-field
# hypothesis, the echo claim is checkable per frame, and it holds on
# every frame seen.
#
# The echoed body is left OPAQUE rather than dispatched back into
# diag_hdlc_frame.ksy. It is a REQUEST, and several opcodes' requests
# and responses are indistinguishable in the bytes (0x73 /
# 0x7D). Dispatching would silently read a rejected request as a
# response. The opcode byte is surfaced on its own so the useful part is
# reachable without that risk.
#
# Sources of truth: the diaggulp capture tool (which checks for
# DIAG_BAD_CMD_F after every arming step and reports it), diaggrok hdlc.py.
meta:
  id: diag_bad_cmd_0x13
  title: DIAG - 0x13 BAD_CMD_F (rejection, echoing the request)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x13]
    doc: DIAG_BAD_CMD_F - the modem refusing a command.
  - id: rejected_opcode
    doc: |
      Opcode of the request that was refused. THIS IS THE FIELD YOU
      WANT: it names the command the modem would not run.

      Not an enum, deliberately. A part refuses opcodes precisely
      because it does not implement them, so the interesting values are
      the ones outside any list this repo maintains - 0x0C above is not
      in `OPCODE_NAMES` at all. Constraining it would reject the most
      informative frames.
    type: u1
  - id: rejected_body
    doc: |
      The rest of the refused request, verbatim, minus its opcode byte.
      EMPTY when a single-byte request was refused (0x63, 0x0C, 0x1D
      above) - which is normal, not a truncation.

      Left opaque on purpose: this is a REQUEST, and for 0x73 / 0x7D a
      request and its response are the same shape with no way to tell
      them apart in the bytes. Dispatching this back through
      diag_hdlc_frame.ksy would parse a rejected request as a response
      and succeed at it.
    size-eos: true
