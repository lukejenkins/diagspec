# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x80 DIAG_SUBSYS_CMD_VER_2_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# WHAT THIS ACTUALLY IS
# -------------------------------------
# NOT a "QShrink4 bulk-log batch" and NOT compressed. These frames are a
# FILE being streamed to the host - the build's `qdsp6m.qdb` QShrink hash
# database, served by `diag_qshrink4_daemon` over a small DIAG_SERV
# open/read/close protocol. Proof: 741/742 rg650vna bodies and 426/426
# wistron-lv55 bodies equal `qdb[offset:offset+len]` byte-for-byte.
#
# The prior model here described a 27-byte header over an opaque
# compressed body, with three field names read off a SINGLE RG650V
# capture where each happened to be constant. A second capture (wistron
# lv55, different vendor/chipset/build, caught from the transfer's start)
# separated all three:
#
#   [16:18] "field_count = 4"  -> file HANDLE (lv55 carries 1; each
#                                 capture's CLOSE echoes its own value)
#   [18]    "channel_tag"      -> low byte of the u32 file OFFSET at
#                                 [18:22]; its "8 distinct values" are
#                                 offset & 0xFF over a 4000-byte stride
#   [8]     "0x10 marker"      -> 0x10 on rg650v, 4/5 on lv55; meaning
#                                 UNRESOLVED, deliberately still unnamed
#
# RECORD TYPES
# ------------
# `record_type` at [14:16] is the file-transfer OPERATION, not a constant:
#   0 OPEN      guid [18:34] + total file size u32 [34:38]
#   1 OPEN_ACK  guid [16:32] + handle [32]
#   2 READ      handle [16:18], offset [18:22], len [22:24], data [27:]
#   3 CLOSE     handle [16:18]
#
# This spec models the READ (record_type == 2) layout, which is the only
# variable-length one and >99% of frames. OPEN/OPEN_ACK/CLOSE are 38/35/19
# bytes with their own layouts; parse them with
# diaggrok.hdlc.parse_subsys_v2_header, which handles all four.
#
# DROP DETECTION - WITH ONE LEGITIMATE EXCEPTION
# ----------------------------------------------
# `counter` is (more_data << 15) | sequence. Consecutive READ chunks step
# the sequence by 1, so a different delta is a dropped or reordered chunk
# - EXCEPT on a transfer's final chunk, where bit 15 clears and a naive
# mod-2**16 delta reads 32769. That is a completed transfer, not a drop;
# HdlcStats.subsys_0x80_gap_report reports it as `final_chunks`.
#
# THE TRAP: 0x80 IS NOT 0x98
# --------------------------
# On the RG650V the byte at frame offset 8 is 0x10, which looks exactly
# like an inner DIAG_LOG_F opcode at the offset 0x98's inner frame starts.
# It is not one - the bytes after it are a chunk counter and a DIAG_SERV
# file-read header. Unwrapping 0x80 the way you unwrap 0x98 produces
# confident nonsense: a plausible log_code, a plausible timestamp, and a
# payload of qdb file bytes. (The resemblance is shallower still: lv55
# carries 4 there, so it is one build's coincidence.)
#
# diaggrok encodes this as a deliberate omission - 0x80 is kept OUT of
# `_MULTI_RADIO_WRAPPER_OFFSET`, with a comment saying why. That byte
# stays inside `unknown_04` below rather than being given a name.
meta:
  id: diag_subsys_v2_0x80
  title: DIAG - 0x80 SUBSYS_CMD_VER_2_F (DIAG_SERV file-read chunk)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x80]
  - id: subsystem
    doc: |
      Must be 0x12 (DIAG_SERV). The gate is load-bearing: 0x80 is one
      byte, and non-DIAG data that HDLC-splits into frames starting with
      it otherwise decodes into file-opens announcing multi-GB files.
    type: u1
  - id: command
    doc: Observed 0x16 on rg650vna SDX72 and wistron lv55.
    type: u1
  - id: version
    doc: Observed 0x08 on rg650vna SDX72 and wistron lv55.
    type: u1
  - id: unknown_04
    doc: |
      Frame offsets 4..10. INCLUDES the 0x10-valued inner-segment marker
      at offset 8 - deliberately left unnamed, because naming it invites
      the 0x98-style unwrap that is documented as wrong.
    size: 6
  - id: counter
    doc: |
      (more_data << 15) | sequence. Consecutive READ chunks step the
      sequence by exactly 1; any other delta is a dropped or reordered
      chunk - EXCEPT the transfer's final chunk, where bit 15 clears and
      the naive mod-2**16 delta reads 32769. See `sequence` / `more_data`.
    type: u2
  - id: format_id
    doc: Observed 1 on both builds.
    type: u2
  - id: record_type
    doc: |
      File-transfer operation: 0 OPEN, 1 OPEN_ACK, 2 READ, 3 CLOSE.
      This spec models READ; the header below is only valid when this is 2.
    type: u2
  - id: handle
    doc: |
      File handle, echoed by this transfer's CLOSE frame. Per-transfer,
      not per-build: 4 on rg650vna, 1 on wistron lv55.
    type: u2
  - id: file_offset
    doc: |
      Byte offset of this chunk within the served file. Consecutive
      chunks stride by `read_len` (4000 until the tail).
    type: u4
  - id: read_len
    doc: |
      Bytes of file content in `payload`. 0x0FA0 (4000) for full chunks,
      short on the transfer's final chunk, and 0 on the zero-length reads
      that bookend a transfer.
    type: u2
  - id: unknown_18
    doc: Frame offsets 24..27 - the tail of the 27-byte header.
    size: 3
  - id: payload
    doc: |
      `read_len` bytes of the SERVED FILE, verbatim - not compressed, not
      encoded. Concatenating chunks by `file_offset` reconstructs the file
      (the reference decoder's served-file reassembler does exactly this).

      Sized by the header's own `read_len` under the per-version
      profile.
      A frame truncated in transport is therefore a PARSE ERROR - the
      chunk must not be trusted as file content, and now it cannot be
      read as one. Before the migration this was `size-eos` plus a
      `read_len_matches` value instance (`read_len == payload.size`),
      which the profile refuses (no member access in expressions).
    size: read_len
  - id: trailing
    doc: |
      Bytes after the declared payload. EMPTY on every well-formed READ
      chunk; a non-empty tail is the surplus half of the old
      `read_len_matches` check and means the frame is mis-framed.
    size-eos: true
instances:
  sequence:
    doc: Chunk sequence number - `counter` with the more-data flag masked off.
    value: counter & 0x7fff
  more_data:
    doc: |
      True while more chunks follow. Clears on the transfer's final chunk,
      which is the one legitimate break in the +1 sequence rule.
    value: (counter & 0x8000) != 0
