# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x99 DIAG_QSR4_EXT_MSG_TERSE_F. QShrink-4 HASHED F3.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED, STANDALONE frame starting
# at the opcode byte. See the bundle caveat below - this is NOT the right
# layout for a 0x99 record carved out of a 0x98 bundle.
#
# THE TRADE
# ---------
# Same 12-byte `msg_ext_type` header as 0x79 (diag_ext_msg_0x79.ksy),
# then the format string and filename are replaced by a single u32 hash
# into the build's `qdsp6m.qdb` symbol database. Frames get much smaller;
# the text becomes unrecoverable without the matching DB.
#
# Hash vocabularies are DISJOINT PER BUILD. The gate is per-firmware, not
# per chipset - a QDB from a sibling build of the same modem will not
# resolve these hashes. Confirm the build's QDB is in
# data/qsr4/qdb_corpus.json before planning a decode.
#
# The STRUCTURE decodes offline regardless: timestamp, hash (message
# identity), drop count and args. You can count, correlate and diff
# messages you cannot read - hash identity is often enough to spot "this
# message fires exactly at handover".
#
# THE NIBBLE-PACKED ARG DESCRIPTOR
# --------------------------------
#   arg_count = num_size_args & 0x0F
#   arg_size  = num_size_args >> 4       <- BYTES per arg, not bits
#
# and the frame is valid only if len(tail) == arg_count * arg_size. That
# check is what makes 0x99's args SELF-DELIMITING where 0x92's are not.
# diaggrok RAISES on a mismatch rather than emitting a plausible-but-wrong
# parse - the same discipline the per-code tier applies to version bytes.
# `args_well_formed` below is that check, expressed declaratively.
#
# THE BUNDLE CAVEAT (read before trusting args)
# ---------------------------------------------
# Field captures usually deliver 0x99 records INSIDE a 0x98 multi-radio
# bundle. In that form the carved record is header-only: `reclen` pins to
# the 20-byte minimum regardless of the format's real arg count, so the
# args are NOT at a recoverable coordinate. `qsr4.parse_qsr4_bundle`
# recovers the hash but explicitly not the args.
#
# This layout is for the UNWRAPPED frame: a `--ext-msg-f3` standalone
# capture, or the inner frame once 0x98 sub-framing is reconciled. Point
# it at a bundle-carved record and the parse FAILS (arg_bytes runs past
# the end of the record) - which is the layout telling you it is the
# wrong tool, exactly as intended.
#
# Source: diaggrok's qsr4.py::parse_qsr4_terse_frame
# (_QSR4_TERSE_HEADER = "<BBBBQLH", 18 bytes).
meta:
  id: diag_qsr4_terse_0x99
  title: DIAG - 0x99 QSR4_EXT_MSG_TERSE_F (hashed F3)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x99]
  - id: ts_type
    type: u1
  - id: num_size_args
    doc: Packed nibbles - low = arg count, high = BYTES per arg.
    type: u1
  - id: drop_count
    doc: Messages dropped since the last frame.
    type: u1
  - id: timestamp
    doc: 1.25 ms modem ticks.
    type: u8
  - id: hash
    doc: |
      Key into the build's qdsp6m.qdb. Same role as the 0x92 hash and the
      0x9D QSH hash: message IDENTITY without message TEXT.
    type: u4
  - id: unknown_11
    type: u2
  - id: arg_bytes
    doc: |
      Exactly arg_count * arg_size bytes, each argument little-endian
      unsigned. Kept raw: the element width derives from a nibble of
      num_size_args, and a typed repeat would need a width switch.

      The size IS the validity check the reference decoder enforces by
      raising: a frame shorter than the descriptor promises
      fails to parse, the same bytes on which qsr4.parse_qsr4_terse_frame
      raises. The alternative - `size-eos` plus an `args_well_formed`
      value instance comparing `arg_bytes.size` - is one the per-version
      profile refuses (no member access).
    size: arg_count * arg_size
  - id: trailing
    doc: |
      Bytes after the declared args. EMPTY on every well-formed frame; a
      non-empty tail is the surplus half of the old `args_well_formed`
      check and means the frame is mis-framed - do not trust the hash.
    size-eos: true
instances:
  arg_count:
    value: num_size_args & 0x0f
  arg_size:
    doc: Bytes per argument. 0 means no args, and the tail must be empty.
    value: (num_size_args >> 4) & 0x0f
