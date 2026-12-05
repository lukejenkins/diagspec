# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - container: a QMDL2 capture file.
#
# QMDL / QMDL2 is what the on-device `diag_mdlog` writes (and what the
# vendor log viewer produces). You get these off Android handsets, off
# Ethernet-DIAG CPEs, and off anything running the stock vendor capture
# daemon rather than a host-side tool.
#
# THE MOST IMPORTANT THING ABOUT THIS FILE FORMAT
# -----------------------------------------------
# For years the community believed QMDL2 v2 contained a proprietary,
# undecoded "diag_id-multiplexed sub-record" framing marked by the byte
# triple `10 5f 02` - supposedly ~80% of the bytes in a capture (394k
# "v2 sub-records" against 55k standard HDLC frames in the cfw3212
# reference file).
#
# THAT WAS A PHANTOM. The `10 5f 02`
# count was an artifact of scanning ESCAPED, UN-DEFRAMED bytes: the
# triple occurs by coincidence inside HDLC frame payloads - especially
# inside 0x9D QSH-trace frames, which are ~78% of frames - and across
# 0x7D escape and frame boundaries. Deframe properly (split on 0x7E,
# unescape 0x7D, validate CRC-16/X-25) and the region resolves at 99.99%
# CRC-valid (4919/4921 segments in a 256 KB prefix, 22524/22526 in 1 MB)
# into ORDINARY DIAG opcodes: 0x10, 0x9D, 0x99, 0x9E, 0x79, 0x98.
#
# So this layout models NO v2 sub-records, because there are none. The
# lesson generalizes: a byte pattern counted on an escaped stream is not
# evidence of structure. Any "magic" found before deframing needs to
# survive deframing before it means anything.
#
# WHAT IS ACTUALLY IN THE FILE
# ----------------------------
#   [ u32 LE header_length ][ header_length - 4 header bytes ][ HDLC to EOF ]
#
# NOTE THE `- 4`. `header_length` is measured from FILE OFFSET 0 and
# therefore counts its own 4-byte length field. Measured: the
# reference capture reports header_length = 77, and file offset 77 is
# exactly where the next structure begins - an ordinary HDLC frame whose
# CRC validates. Offset 81 (what "77 bytes AFTER the u32" would predict)
# lands mid-frame.
#
# The first release of this layout got that wrong and gave binding_header
# `size: header_length`, over-consuming 4 bytes. The damage was not just
# an off-by-four: those 4 stolen bytes (`4b 12 22 02`) were the head of
# the following frame, and having them stuck on the end is what made the
# header tail look like an unmodellable blob. With the boundary correct
# the tail closes exactly as 12 pad bytes + a repeat of the GUID.
#
# The leading u32 and the QSHRINK4 binding header it sizes are confirmed
# by direct measurement on cfw3212_gnss_130s.qmdl2. Everything after
# is a raw HDLC-framed DIAG byte stream - hand it to
# diag_hdlc_stream.ksy, exactly as if it were a bare .bin capture.
#
# The binding header maps diag_id -> QSHRINK4 GUID -> protection-domain
# name. A "diag_id" is a per-PD logical channel: `mdm/modem/root_pd` is
# the modem root protection domain, `APPS` the application processor.
# This is the first empirical confirmation of a mapping that libdiag.so
# format strings and SCAT's parse_event_diag_qshrink_id had each
# predicted separately - three independent sources now agree.
#
# CONFIDENCE, STATED HONESTLY
# -----------------------------------
# A corpus-wide sweep of all 165 QMDL / QMDL2 files in the capture and
# dump corpus found EXACTLY ONE file carrying this pre-HDLC prologue:
# the original cfw3212 reference. So the file-level header's internal
# field walk is STILL single-capture and stays labelled tentative. A
# second QMDL2-with-prologue capture is still wanted.
#
# What the sweep DID establish, and what changed here:
#
#  1. `header_length` is inclusive of its own u32 (see above). Proven by
#     landing on a CRC-valid frame boundary, not by assumption. FIXED.
#
#  2. The same diag_id -> PD-name binding is ALSO emitted in-band, as an
#     ordinary `0x4B / subsys 0x12 / cmd 0x0222` DIAG frame - modelled in
#     diag_hdlc_frame.ksy::qshrink4_binding_table. That frame was found,
#     CRC-valid and walked to exact length, in 8 captures across 3 device
#     trees (Wistron LV55, CasaSystems CFW3212, cfw3212 wardriving), all
#     reporting diag_id 1 -> "APPS", diag_id 2 -> "mdm/modem/root_pd".
#
#  3. Because of (2) the single byte immediately preceding the PD name in
#     THIS header can be promoted from padding-of-unknown-meaning to
#     `diag_id`: it reads 0x02, and the independent in-band encoding maps
#     diag_id 2 to that same string. Two independent encodings in the
#     same file agreeing on the same value is real evidence - it is not
#     the "two agreeing captures" trap, which was two instances of ONE
#     encoding.
#
# Still NOT established, still `unknown_*`: which byte is
# `diagid_entry_count`, and the meaning of the two u32-shaped runs. Do
# not build value assertions on those until a second prologue capture
# turns up.
#
# DETECTION
# -----------------
# This block used to say `diaggrok.dlf.detect_format` sniffs `10 5f 02`
# in the first 4 KB and returns "qmdl2-v2" for this file. It did sniff
# that triple - but it did NOT return "qmdl2-v2" for THIS file.
# Measured: the triple's first occurrence in cfw3212_gnss_130s.qmdl2 is at
# offset 4801, which is 705 bytes PAST the 4096-byte window. The corpus's
# only genuine QMDL2-with-prologue capture was classified "hdlc".
#
# So the phantom did not merely fail to be structure - it failed as a
# heuristic too, in the direction nobody was watching. Generalize: a
# detector keyed on "does a coincidence occur often enough, soon enough"
# has no error bound you can state.
#
# detect_format now uses the STRUCTURE this file documents:
#
#   1. u32 at offset 0 is plausibly small (8 <= header_length <= 4096);
#   2. file offset header_length begins a CRC-VALID DIAG frame.
#
# Condition 2 is the discriminator (a stray 16-bit CRC agreeing at a
# predicted offset is a 1-in-65536 event) and it is also what catches the
# off-by-four: offset header_length + 4 lands mid-frame, and a mid-frame
# CRC does not validate. A length check alone cannot see that error - it
# parses without throwing, which is how the off-by-four survived.
#
# Corpus result: 1 match (this file, header_length=77), 0 false positives
# across 165 QMDL / QMDL2 files. And `iter_records` no longer raises
# UnsupportedFormatError - once the boundary is READ rather than guessed,
# the container is just [prologue][HDLC], so it skips header_length bytes
# and hands the rest to the ordinary HDLC walker.
# See diaggrok's dlf.py::qmdl2_prologue_length.
#
# Sources of truth: the direct header measurement
# (analyze_qmdl2_v2_header.py) and diaggrok's
# dlf.py::detect_format.
meta:
  id: diag_qmdl2_file
  title: DIAG - QMDL2 capture (QSHRINK4 binding header + HDLC stream)
  license: Apache-2.0
  endian: le
  file-extension:
    - qmdl2
seq:
  - id: header_length
    doc: |
      Total byte length of the file prologue, measured FROM OFFSET 0 -
      i.e. this u32 counts itself. This is the `header_length` field
      named in libdiag.so's own format string ("Adding qmdl2 header
      without DIAGID-GUID mapping: ... header_length: %d,
      diagid_entry_count: %d"). Measured 77 (0x4D) on the cfw3212
      reference capture, where file offset 77 is the start of a CRC-valid
      DIAG frame and offset 81 is mid-frame.
    type: u4
  - id: binding_header
    doc: |
      QSHRINK4 diag_id -> GUID -> protection-domain binding table.
      `header_length - 4` bytes, because header_length includes the u32
      above.

      Guarded by the detector's own plausibility bound (detect_format
      condition 1: 8 <= header_length <= 4096). The per-version
      profile needs it: header_length is a u4, and a bare u4 may not
      enter `-` because uint32 wraps in C++ and not in Python; under the
      guard the value is narrowed into [8, 4096] and the arithmetic is
      identical in every target. A file whose header_length is outside
      the bound is not a QMDL2 prologue by the detector's definition -
      here it parses with binding_header ABSENT and the rest of the file
      in hdlc_stream.
    size: header_length - 4
    type: qshrink4_binding_header
    if: header_length >= 8 and header_length <= 4096
  - id: hdlc_stream
    doc: |
      Everything else: an ordinary 0x7E-delimited, 0x7D-escaped, CRC-16
      terminated DIAG stream. Feed to diag_hdlc_stream.ksy. There is no
      further container structure here - that was the phantom.
    size-eos: true
types:
  qshrink4_binding_header:
    doc: |
      TENTATIVE FIELD WALK - single capture, not cross-validated. The GUID
      and the PD-name strings are directly observed and high confidence;
      the scalar fields around them are a plausible reading, not a
      verified one.

      Reference bytes (cfw3212_gnss_130s.qmdl2, file offsets 0x04..0x4C,
      i.e. this substream's 73 bytes):

        02 | 01 01 00 00 00 | d4 07 19 71 33 c8 c7 16 ab a2 1b e4 45 5d 2e 09
        01 00 00 00 | 02 | "mdm/modem/root_pd" 00 | 00 x12
        d4 07 19 71 33 c8 c7 16 ab a2 1b e4 45 5d 2e 09

      1 + 5 + 16 + 4 + 1 + 18 + 12 + 16 = 73 = header_length - 4. The
      substream closes exactly, with no leftovers - which it did not do
      before the off-by-four was fixed.

      What comes NEXT, at file offset 77, is not part of this header: it
      is the first HDLC frame, and it happens to be the in-band twin of
      this table - `4b 12 22 02 01 02 01 05 "APPS\0" 02 12
      "mdm/modem/root_pd\0" <crc> 7e`. See
      diag_hdlc_frame.ksy::qshrink4_binding_table.
    seq:
      - id: version
        doc: Observed 0x02 - the "v2" in QMDL2 v2.
        type: u1
      - id: unknown_01
        doc: |
          Observed 01 01 00 00 00. One of these is plausibly
          `diagid_entry_count` (libdiag.so names such a field) but which
          one is not established from a single capture, so it is not split.
        size: 5
      - id: guid
        doc: |
          16-byte QSHRINK4 symbol-database GUID for the peripheral. This
          is the key that would let a matching qdsp6m.qdb resolve the
          hashed F3 (0x99) and QSH-trace (0x9D) messages in this file.
        size: 16
      - id: unknown_16
        doc: Observed 01 00 00 00. Shape suggests a u32; meaning unestablished.
        size: 4
      - id: diag_id
        doc: |
          Logical channel id for the PD named next. Reads 0x02, and the
          in-band QSHRINK4 binding frame in this same file independently
          maps diag_id 2 -> "mdm/modem/root_pd". Two independent
          encodings agreeing on one value is why this byte is named
          rather than left in a blob.
        type: u1
      - id: pd_name
        doc: |
          NUL-terminated Protection Domain name, e.g.
          "mdm/modem/root_pd" (modem root PD) or "APPS" (application
          processor PD). THIS is the physical meaning of a diag_id: a
          per-PD logical channel on the shared DIAG path.
        type: strz
        encoding: ASCII
      - id: pd_name_padding
        doc: |
          12 zero bytes. Reads as fixed-width padding for the PD-name
          field, but only one capture has been measured, so "12 zeros
          here" is the claim - not "the name field is 30 bytes wide".
        size: 12
      - id: guid_repeat
        doc: |
          Byte-identical repeat of `guid` above. Once the off-by-four was
          corrected the header closed exactly on this 16-byte run with
          nothing left over; before the fix it was 4 bytes of the
          NEXT FRAME longer, which is why the region read as structureless.
          Why the GUID appears twice is not established from one capture.
        size: 16
