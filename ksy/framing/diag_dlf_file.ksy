# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - container: a flat DLF capture file.
#
# DLF (Diagnostic Log Format) is the ALREADY-DEFRAMED container: the HDLC
# layer has been stripped, CRCs verified and discarded, and each LOG_F
# record rewritten into a flat 12-byte header. It is what qcsuper, the
# vendor log viewer and this repo's own tooling write, and it is the
# format most committed captures use.
#
# NO FILE HEADER. NO MAGIC. The file is a bare sequence of records - the
# first byte of the file is the first byte of the first record's length
# field. That is why format detection is a heuristic rather than a magic
# check (see the detection section below).
#
#     +-----------+-----------+-----------------+-------------------+
#     | rec_len   | log_code  | ts64            | payload           |
#     | u16       | u16       | u64             | rec_len - 12 bytes|
#     +-----------+-----------+-----------------+-------------------+
#     ^ next record starts at (this record's offset + rec_len)
#
# DLF vs HDLC: THE 4-BYTE DIFFERENCE THAT TRIPS EVERYONE
# ------------------------------------------------------
# A DLF record and an unescaped LOG_F frame carry the same information
# but NOT the same bytes. The LOG_F frame is:
#
#     10 | pending_msgs | outer_len | inner_len | log_code | ts64 | payload
#
# and the DLF record drops FOUR bytes from it - the opcode and
# pending_msgs at the front, and the redundant inner_len duplicate:
#
#     rec_len | log_code | ts64 | payload
#
# with rec_len recomputed as 12 + len(payload). So the two containers'
# headers are the same width (12 bytes) at the same alignment, which is
# exactly why mixing them up produces plausible-looking garbage instead
# of an obvious crash. Running diaggrok.hdlc.iter_log_records over a DLF
# file yields near-nothing, and the converse is equally true.
#
# THE TIMESTAMP IS THE OUTER ONE
# ------------------------------
# `ts64` here is the OUTER file-format timestamp in 1.25 ms modem
# ticks. It is NOT the inner DIAG frame `log_time` that the live
# streaming path (diaggrok.frame.parse_outer_frame) reads, which is a
# chipset-dependent high-frequency counter (~17.24 ns/tick on SDX62,
# ~19.07 ns/tick on SDX20). Both are u64, both arrive under the name
# `log_time` in different code paths, and their rates differ by
# ~72000x. Converting to wall-clock also needs the
# modem's boot-time offset, which is not in the file.
#
# HOW A DLF FILE IS RECOGNIZED (diaggrok.dlf.detect_format)
# ---------------------------------------------------------
# With no magic to check, detection walks the first 8 records and
# requires that every one of them has a rec_len in [12, 65535], fits
# inside the file, AND carries a log_code that the diaggrok parser
# registry knows about. Requiring a REGISTERED code is what makes it
# safe: with ~700 known codes the per-record false-positive rate is ~1%,
# so across 8 records it is ~1e-16.
#
# That last clause used to be caller-supplied, and passing a too-small
# code set silently flipped the classification and misrouted the
# walker. `iter_records` now always uses the full registry.
#
# TRUNCATION IS TOLERATED, DELIBERATELY
# -------------------------------------
# The shipping walker STOPS at the first malformed header (rec_len < 12,
# or a record that overruns the file) rather than raising, so a capture
# killed mid-write still yields every complete record before the cut.
# Kaitai has no equivalent "stop quietly" mode - `repeat: eos` on a
# truncated tail will throw - so a parse error at the very end of a file
# usually means truncation, not corruption. Check whether the last
# record's rec_len overruns EOF before assuming the file is bad.
#
# A rec_len BELOW 12 is the other malformed shape. Here `payload` is
# guarded by `if: rec_len >= 12` (the per-version profile refuses a
# `size:` that can go negative, because the three targets disagree on
# one: ksc's Python yields nothing, C++ casts to a huge size_t, deku
# errors). So such a record parses as its 12-byte header with `payload`
# ABSENT (None / Option::None, not empty), and the walk continues at
# +12 - where the reference walker would already have stopped. Treat an
# absent payload as "the file is malformed from here on".
#
# Source of truth: diaggrok's dlf.py (iter_log_records,
# pack_records, _looks_like_flat_dlf, detect_format).
meta:
  id: diag_dlf_file
  title: DIAG - flat DLF capture file (deframed log records)
  license: Apache-2.0
  endian: le
  file-extension:
    - dlf
seq:
  - id: records
    type: record
    repeat: eos
types:
  record:
    seq:
      - id: rec_len
        doc: |
          Total record size INCLUDING this 12-byte header. Minimum 12 (an
          empty payload); maximum 65535 by the u16 width, which is why
          `pack_records` refuses to emit a longer record rather than
          silently truncate.
        type: u2
      - id: log_code
        doc: |
          The 16-bit DIAG log code - the key into the per-code layout tier
          (one diag_0x<code> layout per log code) and the reference
          decoder's parser registry. Ranges are subsystem-partitioned: 0x14xx-0x15xx GNSS,
          0x18xx LTE ML1, 0x1Cxx NR5G ML1, 0xB0xx LTE RRC/NAS, 0xB1xx LTE
          MAC/RLC, 0xB8xx NR5G L1.
        type: u2
      - id: ts64
        doc: |
          OUTER timestamp, 1.25 ms modem ticks. Not the inner
          `log_time` - see the file header.
        type: u8
      - id: payload
        doc: |
          Log-code-specific bytes. Byte 0 here is byte 0 of the matching
          per-code .ksy - this field is the seam between the framing tier
          and the decode tier. ABSENT (not empty) when rec_len < 12: see
          the truncation notes in the file header.
        size: rec_len - 12
        if: rec_len >= 12
    instances:
      payload_len:
        value: rec_len - 12
      is_header_only:
        doc: A legal record with no payload. Rare but valid.
        value: rec_len == 12
