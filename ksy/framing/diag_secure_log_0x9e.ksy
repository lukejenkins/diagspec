# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x9E DIAG_SECURE_LOG_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# A cleartext envelope wrapped around ciphertext we cannot decrypt: the
# keys live in the modem's TrustZone and we do not hold them. This is a
# WALL, not a to-do. Nothing in this repo will decode the body.
#
# WHY IT IS STILL WORTH MODELLING
# -------------------------------
# 1. The envelope is PLATFORM-WIDE, not a module-vendor quirk. The same
#    fields parse identically on four families across three vendors and
#    three chipset generations:
#        Quectel RM520N-GL   SDX62
#        Sierra   EM9291     SDX65   (25992/25992 frames)
#        Quectel  RG650VNA   SDX72
#        Foxconn  T99W640    SDX72   (5260/5260 frames)
#    Only the keyed body stays opaque; the header generalizes.
# 2. `sequence` is a monotonic event counter, so a backward jump flags a
#    stream restart or a dropped span - data-loss detection through an
#    unreadable payload, the same trick 0x80's counter enables.
#
# THE REFINEMENT WORTH STUDYING
# -----------------------------
# The original framing was "body encrypted from offset 24".
# The refinement: there is a CLEARTEXT INNER SUB-HEADER first, and
# the ciphertext actually begins 8 bytes further in.
#
# How it was found is the interesting part. The single-capture view
# (RM520N-GL, body entropy 7.998 b/B, all 256 byte values, 0.39% zeros)
# looked uniformly encrypted and hid the prefix completely. A FOURTH
# chipset family - RG650VNA SDX72, surfaced only by the check-EVERY-
# capture rule - had a near-fixed 100-byte body whose entropy dipped to
# 6.33 b/B. That dip WAS the cleartext prefix showing through. Deep-body
# entropy is ~8.0 on every family; the low number was structure, not
# weaker encryption.
#
# AND THE OVERGENERALIZATION THAT FOLLOWED
# ----------------------------------------
# The same pass initially called `inner_tag` an "INVARIANT 0x0110,
# platform-wide tag" - from the two captures that happened to
# agree. Two more families refuted it: 0x0000 on T99W640 (5260/5260,
# 100%) and 0x0111 on RM520N-GL. It is a PER-BUILD CONSTANT. Do not
# assert a value, and treat "invariant across the two things I looked at"
# as a hypothesis, not a finding.
#
# Source: diaggrok's hdlc.py::parse_secure_log_envelope.
meta:
  id: diag_secure_log_0x9e
  title: DIAG - 0x9E SECURE_LOG_F (cleartext envelope, keyed body)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x9e]
  - id: version
    doc: Observed 0x01 on every family measured.
    type: u1
  - id: type_flags
    doc: Observed 0xC2, with a rare 0x82 sub-type.
    type: u1
  - id: unknown_03
    doc: Frame offsets 3..12.
    size: 9
  - id: sequence
    doc: |
      Monotonic u32 event counter. Steps by a VARIABLE amount (median
      ~1-2), so it indexes secure-log EVENTS, not 0x9E frames 1:1 - use it
      for gap detection, never as a frame count. Monotonic-nondecreasing
      99.77% on the Sierra EM9291 set (17956..210665).
    type: u4
  - id: unknown_10
    doc: Frame offsets 16..24.
    size: 8
  - id: secure_body
    doc: Cleartext inner sub-header, then the keyed region.
    type: secure_log_inner
    size-eos: true
types:
  secure_log_inner:
    seq:
      - id: iv_or_nonce
        doc: |
          100% distinct per record on both RG650VNA and EM9291 - an IV,
          nonce, or per-record counter.
        size: 4
      - id: build_tag
        doc: |
          Vendor / build tag bytes. byte[1] is build-constant but NOT
          universal: 0x13 Quectel SDX72, 0xCC Sierra SDX65, 0x00 on both
          Foxconn SDX72 and Quectel SDX62. byte[0] is constant on
          RG650VNA (0x4D) and small-varying on EM9291 (0x1C..0x20).
          Semantics deliberately not asserted.
        size: 2
      - id: inner_tag
        doc: |
          PER-BUILD CONSTANT, not a universal magic. Observed 0x0110
          (RG650VNA + EM9291), 0x0000 (T99W640), 0x0111 (RM520N-GL, n=3).
        type: u2
      - id: ciphertext
        doc: |
          Where the encryption actually begins - NOT at frame offset 24 as
          first framed. Entropy ~8.0 b/B on every family. Requires
          TrustZone keys; out of scope permanently.
        size-eos: true
