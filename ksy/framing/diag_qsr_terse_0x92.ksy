# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x92 DIAG_QSR_EXT_MSG_TERSE_F. LEGACY (pre-QSR4) hashed F3.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# Clean-room characterized from 210,891 records on an EG25-G MDM9207
# capture, then cross-chipset validated against EM7455 SWI9X30C / MDM9230
# (1,597,412 frames) and an EG25-G A0.301 DLF (136,213 frames).
# All three parse 100% with monotonic timestamps.
#
# THE LESSON THIS ENVELOPE TEACHES
# --------------------------------
# LAYOUT is cross-chipset invariant. VALUES are not.
#
# The original single-capture pass annotated several bytes as "const".
# Cross-validation showed they are const WITHIN a chipset and divergent
# ACROSS chipsets:
#
#   format_marker    0x09 const on MDM9207, 0x00 const on MDM9230
#   descriptor_tail  all-zero on MDM9207 (so it read as timestamp high
#                    padding), non-zero on MDM9230
#   msg_descriptor[4]  0x04 in ~56% of MDM9207 records vs ~9% on MDM9230
#
# The `descriptor_tail` case is the sharpest: the "timestamp overflow"
# reading was refuted because the u32 timestamp at offset 5 stayed
# monotonic on MDM9230 even while those three bytes were non-zero. If it
# had been the high half of the timestamp, monotonicity would have broken.
#
# WHY THE PERMISSIVE PARSE IS CORRECT HERE
# ----------------------------------------
# diaggrok asserts ONLY the opcode and the length relation
# `body_len == 24 + 4*num_args`, never the version/format marker. That is
# why the parser generalized across MDM9207 and MDM9230 unchanged.
#
# This is the RARE case where not asserting a version byte is right rather
# than reckless: the marker varies WITHOUT a layout change, so asserting
# it would reject valid frames. Contrast the per-code .ksy tier, where a
# version byte gates the layout and MUST be asserted - there, a permissive
# parse silently mis-reads a future revision (the "size invariance is not
# format invariance" trap). The distinction is whether the byte SELECTS a
# layout or merely LABELS a build.
#
# THE TEXT IS DB-GATED, THE ENVELOPE IS NOT
# -----------------------------------------
# `hash` is a per-build QSR message-DB key - the identical role the 0x99
# QSR4 hash plays. Vocabularies are disjoint per build: 704 distinct
# hashes on EG25-G A0.301, 1278 on EM7455 SWI9X30C. We hold no MDM9207 or
# MDM9230 QDB, so the text does not render. The structured
# envelope - timestamp, hash, args - decodes offline today.
#
# So 0x92's blocker is the SAME qdb gate as 0x99's, not a novel
# undecodable format. That refines the decode-blocker matrix: one
# wall, two opcodes.
#
# Source: diaggrok's hdlc.py::parse_qsr_terse_0x92_envelope.
meta:
  id: diag_qsr_terse_0x92
  title: DIAG - 0x92 QSR_EXT_MSG_TERSE_F (legacy hashed F3)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x92]
  - id: reserved_01
    doc: |
      Timestamp type. 0x00 on MDM9207 and MDM9230, 0x02 on MDM9x15
      (EM7355). Not asserted.
    type: u1
  - id: num_args
    doc: |
      Drives the hard length invariant body_len == 24 + 4*num_args, which
      holds on 100% of frames across all three validated sets. The reference
      decoder REJECTS a frame that violates it rather than mis-parse a stray.
    type: u1
  - id: drop_count
    doc: |
      Messages lost since the previous one, saturating at 255. Not the
      high byte of num_args: with this byte non-zero the length still equals
      24 + 4*num_args, on every such frame measured (EM7355), and those frames
      follow a gap in the clock.
    type: u1
  - id: format_marker
    doc: |
      QSR terse format/version marker. CHIPSET-SPECIFIC, not universal:
      0x09 on MDM9207 (EG25-G), 0x00 on MDM9230 (EM7455). Deliberately
      NOT asserted - see the file header on why permissive is right here.
    type: u1
  - id: timestamp
    doc: Monotonic non-decreasing on both chipsets measured.
    type: u4
  - id: descriptor_tail
    doc: |
      A real descriptor field, NOT timestamp overflow. All-zero on
      MDM9207 - which is why the single-capture pass read it as timestamp
      high padding - but non-zero on MDM9230 while the u32 timestamp
      stayed monotonic. That monotonicity is what ruled the overflow
      reading out.
    size: 3
  - id: msg_descriptor
    doc: |
      Line / subsystem / flags. Deliberately not split: byte 4 varies by
      chipset (~56% == 0x04 on MDM9207 vs ~9% on MDM9230), so a confident
      sub-field walk from one capture would be wrong.
    size: 8
  - id: hash
    doc: Per-build QSR message-DB key. Vocabularies disjoint per build.
    type: u4
  - id: args
    type: u4
    repeat: expr
    repeat-expr: num_args
instances:
  expected_body_len:
    doc: |
      24 + 4*num_args - the invariant. Compare against the real frame
      length; a mismatch means this is not a valid 0x92 frame.
    value: 24 + 4 * num_args
