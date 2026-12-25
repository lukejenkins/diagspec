# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - layer 1: ONE unescaped DIAG frame.
#
# THE TOP-LEVEL FILE. If you only open one .ksy to understand DIAG, open
# this one: it is the whole opcode zoo in a single dispatch table.
#
# INPUT CONTRACT (read this before you get a parse error)
# -------------------------------------------------------
# This layout expects ONE frame that has ALREADY been:
#   1. cut out of the 0x7E-delimited stream (see diag_hdlc_stream.ksy),
#   2. UNESCAPED (7D xx -> xx ^ 0x20),
#   3. left WITH its trailing 2-byte CRC-16.
# Feeding it still-escaped bytes silently produces garbage after the
# first escape sequence. `harness/framing_fixtures.py` does steps 1-2 for
# the tests; `diaggrok.hdlc.hdlc_unescape` is the shipping equivalent.
#
# A DLF-sourced record is NOT a frame: the flat-DLF container stores
# records with the HDLC layer already stripped AND the LOG_F header
# re-shaped. Use diag_dlf_file.ksy for those. Confusing the two is the
# single most common framing mistake - see diag_dlf_file.ksy's header for
# the exact 4-byte difference.
#
# THE CRC
# -------
# The last two bytes are CRC-16 over everything before them. The wire
# variant on SDX20/SDX55/SDX62/SDX72 is the REFLECTED CCITT form:
# reflected poly 0x8408, register seeded 0xFFFF, bytes fed LSB-first,
# result XORed with 0xFFFF - i.e. CRC-16/X-25. Known-answer test:
# crc("123456789") == 0x906E. Kaitai cannot compute it, so `crc16` is
# stored as a plain u2 for the reader to check; `diaggrok.hdlc.crc16_ccitt`
# is the reference. Note that a non-reflected variant silently rejects
# 100% of real frames.
#
# HOW THE OPCODES ACTUALLY SPLIT UP
# ---------------------------------
# The 20 opcodes diaggrok recognizes are not peers; they fall into five
# groups, and knowing which group you are in tells you what to expect:
#
#   CARRIES BINARY LOG RECORDS  (what the per-code .ksy tier consumes)
#     0x10 LOG_F                 the classic path
#     0x98 MULTI_RADIO_CMD_F     an 8-byte routing wrapper around 0x10
#
#   CARRIES F3 DEBUG TEXT  (the firmware's own printf stream)
#     0x79 EXT_MSG_F             plaintext - self-decoding, no DB needed
#     0x99 QSR4_EXT_MSG_TERSE_F  hashed - needs the build's qdsp6m.qdb
#     0x92 QSR_EXT_MSG_TERSE_F   legacy hashed - needs a legacy QDB
#     0x7E EXT_MSG_TERSE_F       terse - needs a QDB (and collides with
#                                the flag byte, so it is always escaped)
#     0x9C MSG_SMALL_F           compact MSG variant
#     0x9D QSH_TRACE_PAYLOAD_F   QSH health telemetry, hash+args
#
#   OPAQUE WITHOUT A KEY OR DATABASE
#     0x80 SUBSYS_CMD_VER_2_F    QShrink4 bulk batch; header decodes,
#                                body needs the message-hash DB
#     0x9E SECURE_LOG_F          header decodes, body is TrustZone-
#                                encrypted and stays that way
#
#   CARRIES EVENTS  (the third data channel)
#     0x60 EVENT_REPORT_F        the firmware's state-transition
#                                breadcrumbs; solved layout, dispatched
#                                below
#
#   CONTROL / COMMAND-RESPONSE  (host -> modem and back; not log data)
#     0x00 VERNO_F   0x13 BAD_CMD_F   0x1C DIAG_VER_F   0x1D TS_F
#     0x7C EXT_BUILD_ID_F        the identity/diagnostic family -
#                                dispatched below; every request
#                                is a bare opcode byte, so an empty body
#                                IS the request form
#     0x4B SUBSYS_CMD_F          dispatched; opaque per (subsys, cmd)
#                                except the QSHRINK4 binding
#     0x63 STATUS_SNAPSHOT_F     REFUSED by this fleet - see opaque_body
#     0x73 LOG_CONFIG_F          direction-ambiguous; not dispatched
#     0x7D EXT_MSG_CONFIG_F      direction-ambiguous; not dispatched
#
# 0x73 LOG_CONFIG_F and 0x7D EXT_MSG_CONFIG_F are the two you send: they
# arm the log-code mask and the F3 message mask respectively. Nothing
# flows until you do. Both are fully modelled in the tier -
# diag_log_config_0x73.ksy and diag_ext_msg_config_0x7d.ksy - but they
# stay `opaque_body` HERE because their layouts depend on frame
# DIRECTION, which the bytes do not carry. See `opaque_body` below.
#
# WHY THIS FILE IS SELF-CONTAINED
# -------------------------------
# No `meta/imports`. Each opcode body is inlined even where a focused
# per-opcode file (diag_log_f.ksy, diag_multi_radio_0x98.ksy, ...) models
# the same bytes. That mirrors the repo rule for the per-code tier -
# "share a framing family by copying the envelope stanza, never by
# merging" - and it means ksv/ksdump/the Web
# IDE need exactly one file with no import path.
#
# Sources of truth: diaggrok's hdlc.py (OPCODE_NAMES,
# _MULTI_RADIO_WRAPPER_OFFSET, parse_subsys_v2_header,
# parse_secure_log_envelope, parse_qsr_terse_0x92_envelope, _extract_log_f),
# diaggrok's qsr4.py (0x99 / 0x9D headers) and the F3 extractor
# (0x79).
meta:
  id: diag_hdlc_frame
  title: DIAG - one unescaped, CRC-bearing frame (opcode dispatch)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    doc: |
      DIAG command code. Determines everything that follows.

      A plain integer, not `enum: diag_opcode`: the per-version profile
      refuses a switch on an enum-typed field (ksc types it as an enum
      object, deku as an integer). The `diag_opcode` table below
      still names every value, and the switch cases carry the name as a
      comment.
    type: u1
  - id: body
    doc: |
      Opcode-specific payload: everything between the opcode byte and the
      2-byte CRC trailer.
    size: _io.size - 3
    type:
      switch-on: opcode
      cases:
        0x10: log_f_body  # log_f
        0x98: multi_radio_body  # multi_radio_cmd_f
        0x80: subsys_v2_body  # subsys_cmd_ver_2_f
        0x9e: secure_log_body  # secure_log_f
        0x79: ext_msg_body  # ext_msg_f
        0x99: qsr4_terse_body  # qsr4_ext_msg_terse_f
        0x92: qsr_terse_body  # qsr_ext_msg_terse_f
        0x9d: qsh_trace_body  # qsh_trace_payload_f
        0x4b: subsys_cmd_body  # subsys_cmd_f
        0x60: event_report_body  # event_report_f
        # The identity/diagnostic family. Every request in it is a
        # BARE OPCODE BYTE, so the body substream is empty for a request and
        # non-empty for a response - direction is inferable from size alone,
        # which is exactly what 0x73/0x7D lack. See `identity_family` below.
        #
        # ⚠️ bad_cmd_f (0x13) is listed here because it is DISPATCHED here,
        # NOT because it fits that argument. It has no request form at all
        # (modem -> host only), so an empty 0x13 body is malformed rather
        # than a request, and its instance is `is_empty`, not `is_request`.
        # Same `if:` mechanism, different claim - spelled out under
        # `identity_family`. Do not collapse the two when editing this list.
        0x00: verno_body  # verno_f
        0x13: bad_cmd_body  # bad_cmd_f
        0x1c: diag_ver_body  # diag_ver_f
        0x1d: ts_body  # ts_f
        0x7c: ext_build_id_body  # ext_build_id_f
        _: opaque_body
  - id: crc16
    doc: |
      CRC-16/X-25 over `opcode` + `body`. Kaitai cannot verify it; compare
      against CRC-16/X-25 computed over frame[:-2].
    type: u2
enums:
  diag_opcode:
    0x00: verno_f
    0x10: log_f
    0x13: bad_cmd_f
    0x1c: diag_ver_f
    0x1d: ts_f
    0x4b: subsys_cmd_f
    0x60: event_report_f
    0x63: status_snapshot_f
    0x73: log_config_f
    0x79: ext_msg_f
    0x7c: ext_build_id_f
    0x7d: ext_msg_config_f
    0x7e: ext_msg_terse_f
    0x80: subsys_cmd_ver_2_f
    0x92: qsr_ext_msg_terse_f
    0x98: multi_radio_cmd_f
    0x99: qsr4_ext_msg_terse_f
    0x9c: msg_small_f
    0x9d: qsh_trace_payload_f
    0x9e: secure_log_f
types:

  # ---------------------------------------------------------------- 0x10
  log_f_body:
    doc: |
      DIAG_LOG_F - the opcode that carries every binary log record, and
      the reason this protocol is interesting.

      Two nested length fields, which is the part that confuses people:

        opcode 0x10 | pending_msgs | outer_len | inner_len | log_code | ts64 | payload
        <---------- 1 ----------> 1 <--- 2 ---> <--- 2 ---> <-- 2 --> <- 8 ->

      A well-formed frame satisfies  outer_len == inner_len == frame_len - 4,
      where frame_len counts from the opcode byte through the last payload
      byte (CRC excluded). The 4 dropped bytes are `opcode + pending_msgs`
      at the front and the redundant `inner_len` duplicate. That identity
      is what the reference decoder's length-desync check tests: a boot-blob
      fragment that merely STARTS with 0x10 and carries rec_len=1 desyncs a
      whole flat-DLF re-encode downstream.
    seq:
      - id: pending_msgs
        doc: |
          Number of further log packets queued in the modem. 0 means "this
          is a complete, standalone LOG packet" - the overwhelmingly common
          case (100% of frames in the cfw3212 reference capture).
        type: u1
      - id: outer_len
        doc: Declared length; must equal frame length minus 4. See _is_len_desync.
        type: u2
      - id: inner_len
        doc: |
          Duplicate of outer_len. Genuinely redundant on the wire - and the
          duplication is itself a useful signature: `qsr4.py` uses the
          length-echo at the same relative offset to recognise an inner
          LOG_F inside a 0x98 bundle.
        type: u2
      - id: log_code
        doc: |
          THE log code. 16-bit subsystem-partitioned message id - 0xB0C0 is
          LTE RRC OTA, 0x1476 is a GNSS position report, and so on. This is
          the key into the per-code .ksy tier (ksy/diag_0x<code>.ksy)
          and into the reference decoder's parser registry.
        type: u2
      - id: ts64
        doc: |
          OUTER timestamp: 1.25 ms modem ticks.

          DO NOT CONFUSE WITH THE INNER `log_time`. The DIAG live-
          streaming path (the outer-frame parse) reads a
          DIFFERENT 64-bit counter under the same parameter name, and that
          one is a chipset-dependent high-frequency counter: ~17.24 ns/tick
          on SDX62, ~19.07 ns/tick on SDX20. Two timestamps, same width,
          same apparent position, rates differing by ~72000x. Absolute-time
          math done with the wrong one is off by orders of magnitude.
        type: u8
      - id: payload
        doc: |
          Log-code-specific bytes. THIS is where the per-code .ksy tier
          begins - diag_0x1c8f.ksy's byte 0 is this field's byte 0.
        size-eos: true

  # ---------------------------------------------------------------- 0x98
  multi_radio_body:
    doc: |
      DIAG_MULTI_RADIO_CMD_F - an 8-byte routing wrapper around a complete
      inner frame.

      THE SINGLE MOST IMPORTANT THING IN THIS FILE. On SDX72-class parts
      (Quectel RG650V, SDX72) there are ZERO bare 0x10 frames -
      every log record is wrapped in 0x98. A parser that only knows 0x10
      decodes 0% of such a capture and reports it as empty rather than as
      unsupported.

      It is NOT an SDX72/5G-only construct either. SDX20 LTE-only parts
      (Telit LM960 32.01.110) wrap SELECTIVELY: LTE L2 codes
      (RLC/MAC/PDCP, 0xB0xx-0xB1xx) arrive over 0x98 while GNSS, LTE PHY
      and higher-layer LTE arrive bare. The split is per-RAT diag routing -
      when the kernel diag driver hands a record to a per-RAT subsystem
      demuxer, that demuxer wraps it. So chipset class does not predict
      the framing; you must handle both unconditionally.

      The inner frame carries NO CRC of its own - the outer frame's CRC
      covers everything.

      The wrapper carries a MIX, not just LOG. A CFW-3212 capture showed
      inner 0x10 = 5611, inner 0x79 = 396, inner 0x99 = 48. An F3 extractor
      that classifies only TOP-LEVEL opcodes silently drops the wrapped
      F3 - which is why `inner.opcode` is modelled as the full enum
      here rather than asserted to be log_f.
    seq:
      - id: version
        doc: |
          Header version, `1` in every CRC-valid frame measured (SDX24,
          SDX55, SDX72). Formerly named `radio_id`.
        type: u1
      - id: pad
        doc: Two bytes, observed zero.
        size: 2
      - id: wrapper_id
        doc: |
          Varies between wrapped streams (0, 1, 2, 0xFFFFFFFF observed);
          likely one copy per subscription. Split a wrapped stream
          by this value. Formerly named `tx_mask`.
        type: u4
      - id: inner
        doc: |
          A complete inner DIAG frame starting at wrapper offset 8, opcode
          byte first, with NO trailing CRC.
        type: inner_frame
        size-eos: true
  inner_frame:
    doc: A CRC-less DIAG frame nested inside a 0x98 wrapper.
    seq:
      - id: opcode
        type: u1
      - id: body
        size-eos: true
        type:
          switch-on: opcode
          cases:
            0x10: log_f_body  # log_f
            0x79: ext_msg_body  # ext_msg_f
            0x99: qsr4_terse_body  # qsr4_ext_msg_terse_f
            0x9d: qsh_trace_body  # qsh_trace_payload_f
            _: opaque_body

  # ---------------------------------------------------------------- 0x80
  subsys_v2_body:
    doc: |
      DIAG_SUBSYS_CMD_VER_2_F - a DIAG_SERV file read: the build's
      `qdsp6m.qdb` QShrink hash database streamed to the host by
      `diag_qshrink4_daemon` in chunks. The same stanza
      as `diag_subsys_v2_0x80.ksy`, which carries the full evidence; keep
      the two equal - `tests/test_frame_stanza_sync_6736.py` enforces
      it.

      ONE INTENDED DIFFERENCE: `payload` here is `size-eos`, not sized by
      `read_len`. The focused spec models a READ (record_type 2). This
      frame tier parses every 0x80 frame of a stream, and on OPEN /
      OPEN_ACK / CLOSE the bytes at [22:24] are a GUID or the frame's
      tail, not a length, so sizing by them would raise. `trailing` is
      therefore absent here.

      DO NOT treat this like 0x98. The byte at frame offset 8 is 0x10 on
      the RG650V, which looks like an inner LOG_F opcode and is not; it is
      4 or 5 on the wistron lv55. The reference decoder keeps 0x80 out of
      its multi-radio wrapper-offset table for exactly this reason.
    seq:
      - id: subsystem
        doc: Must be 0x12 (DIAG_SERV).
        type: u1
      - id: command
        doc: Observed 0x16 on rg650vna SDX72 and wistron lv55.
        type: u1
      - id: version
        doc: Observed 0x08 on rg650vna SDX72 and wistron lv55.
        type: u1
      - id: unknown_04
        doc: |
          Frame offsets 4..10. INCLUDES the byte at offset 8, deliberately
          left unnamed (see the 0x98 trap above).
        size: 6
      - id: counter
        doc: |
          (more_data << 15) | sequence. Consecutive READ chunks step the
          sequence by exactly 1; any other delta is a dropped or reordered
          chunk, except the transfer's final chunk, where bit 15 clears.
          See HdlcStats.subsys_0x80_gap_report.
        type: u2
      - id: format_id
        doc: Observed 1 on both builds.
        type: u2
      - id: record_type
        doc: |
          File-transfer operation: 0 OPEN, 1 OPEN_ACK, 2 READ, 3 CLOSE.
          The fields below are the READ header; only valid when this is 2.
        type: u2
      - id: handle
        doc: File handle, echoed by this transfer's CLOSE frame (READ).
        type: u2
      - id: file_offset
        doc: Byte offset of this chunk within the served file (READ).
        type: u4
      - id: read_len
        doc: Bytes of file content in this chunk (READ); 4000 until the tail.
        type: u2
      - id: unknown_18
        doc: Frame offsets 24..27 - the tail of the 27-byte header.
        size: 3
      - id: payload
        doc: |
          The rest of the frame. On a READ it is `read_len` bytes of the
          served file, verbatim; see the stanza doc for why it is not
          sized by `read_len` here.
        size-eos: true

  # ---------------------------------------------------------------- 0x9E
  secure_log_body:
    doc: |
      DIAG_SECURE_LOG_F - a cleartext envelope wrapped around ciphertext
      we cannot and will not decrypt (the keys live in TrustZone).

      Worth modelling anyway, for two reasons. First, the envelope is
      QUALCOMM-PLATFORM-WIDE, not a vendor quirk: identical fields parse on
      Quectel RM520N-GL (SDX62), Sierra EM9291 (SDX65), Quectel RG650VNA
      (SDX72) and Foxconn T99W640 (SDX72) - 25992/25992 frames on the
      Sierra alone. Second, `sequence` is a monotonic event counter,
      so a backward jump flags a stream restart or a dropped span even
      though the body is unreadable.

      The earlier framing "the body is encrypted from byte 24" was
      REFINED: there is a cleartext inner sub-header first, and the
      ciphertext actually starts 8 bytes further in. It was found by the check-every-
      capture rule - the RG650VNA's near-fixed 100-byte body had entropy
      6.33 b/B against 7.998 elsewhere, and that dip was the cleartext
      prefix showing through.

      `inner_tag` is a PER-BUILD CONSTANT, not a universal magic. Observed
      0x0110 (RG650VNA + EM9291), 0x0000 (T99W640, 5260/5260), 0x0111
      (RM520N-GL, n=3). An earlier pass called it platform-wide from the two
      captures that happened to agree - do not assert a value.
    seq:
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
          ~1-2), so it indexes secure-log EVENTS, not 0x9E frames 1:1. Use
          it for gap detection, not for frame counting.
        type: u4
      - id: unknown_10
        doc: Frame offsets 16..24.
        size: 8
      - id: secure_body
        doc: The cleartext inner sub-header, then ciphertext.
        type: secure_log_inner
        size-eos: true
  secure_log_inner:
    doc: Cleartext prefix of the 0x9E body, then the keyed region.
    seq:
      - id: iv_or_nonce
        doc: |
          100% distinct per record on both RG650VNA and EM9291 - an IV,
          nonce, or per-record counter.
        size: 4
      - id: build_tag
        doc: |
          Two vendor/build tag bytes. byte[1] is build-constant but not
          universal: 0x13 Quectel SDX72, 0xCC Sierra SDX65, 0x00 Foxconn
          SDX72 and Quectel SDX62. byte[0] is constant on some families and
          small-varying on others. Semantics deliberately not asserted.
        size: 2
      - id: inner_tag
        doc: Per-build constant. Do NOT assert a value - see the type doc.
        type: u2
      - id: ciphertext
        doc: |
          Where the encryption actually begins. Entropy ~8.0 b/B on every
          family measured. Not decodable without TrustZone keys we do not
          hold, and out of scope for this project.
        size-eos: true

  # ---------------------------------------------------------------- 0x79
  ext_msg_body:
    doc: |
      DIAG_EXT_MSG_F - PLAINTEXT F3. The friendly one.

      F3 is the firmware's own printf stream - the human-readable
      serialization of the same quantities the binary log codes carry in
      machine form. A print like `new meas rsrpx16 = %d` hands you the
      scaling, the units and a label for free, which makes F3 the single
      best ground truth for reverse-engineering a binary log
      code.

      0x79 is the variant that needs NO database: the format string and the
      source filename travel in the frame as NUL-terminated strings, and
      the args are right there. Every other F3 opcode (0x99, 0x92, 0x7E)
      trades that self-sufficiency for size and requires a build-matched
      hash DB.

      The first 12 bytes are the firmware's `msg_ext_type` header and are
      SHARED with 0x99 - compare this stanza against qsr4_terse_body and
      the family resemblance is obvious.

      F3 does not flow until you arm the message mask with 0x7D
      EXT_MSG_CONFIG_F. That is a separate mask from the log-code mask -
      arming one does nothing for the other.
    seq:
      - id: ts_type
        type: u1
      - id: num_args
        doc: Count of u32 args following the descriptor.
        type: u1
      - id: drop_count
        doc: Messages dropped since the last frame - F3 is lossy under load.
        type: u1
      - id: timestamp
        doc: 1.25 ms modem ticks.
        type: u8
      - id: line
        doc: Source line number of the MSG_* call site.
        type: u2
      - id: ss_id
        doc: |
          Subsystem id. This is the axis the F3 mask is armed along -
          `--ext-msg-f3-ss <id>` bounds a capture to one subsystem when the
          full surface is too chatty (and it is: 790k x 0x99 in 122 s on an
          SDX6x).
        type: u2
      - id: ss_mask
        doc: Severity mask - low < med < high < error < fatal.
        type: u4
      - id: args
        doc: printf arguments, substituted into `format_string`.
        type: u4
        repeat: expr
        repeat-expr: num_args
      - id: format_string
        doc: NUL-terminated printf format, e.g. "rsrp = %d".
        type: strz
        encoding: ASCII
      - id: source_file
        doc: |
          NUL-terminated source filename. Same stanza as
          diag_ext_msg_0x79.ksy: unconditional, so a frame cut
          off exactly on format_string's terminator is a parse error here
          too (the old `if: not _io.eof` excused only that one cut; a cut
          inside the filename already raised). The reference decoders read
          such a frame with file "" instead.
        type: strz
        encoding: ASCII

  # ---------------------------------------------------------------- 0x99
  qsr4_terse_body:
    doc: |
      DIAG_QSR4_EXT_MSG_TERSE_F - QShrink-4 hashed F3.

      Same first 12 bytes as 0x79 (`msg_ext_type`), then the format string
      is replaced by a u32 hash into the build's `qdsp6m.qdb` symbol
      database. That is the whole trade: much smaller frames, but the text
      is unrecoverable without the matching DB. Hash vocabularies are
      DISJOINT per build - the DB gate is strictly per-firmware, not per
      chipset.

      The arg descriptor is a packed nibble pair, which is why 0x99 args
      are self-delimiting where 0x92's are not:
        arg_count = num_size_args & 0x0F
        arg_size  = num_size_args >> 4     (BYTES per arg, not bits)
      and `len(tail) == arg_count * arg_size` is a hard validity check -
      the reference decoder raises rather than emit a plausible-but-wrong
      parse.

      CAVEAT: field captures usually deliver 0x99 records inside a 0x98
      bundle, where the carved record is header-only and the args are NOT
      at a recoverable coordinate. This layout is for the STANDALONE frame
      (a --ext-msg-f3 capture, or the inner frame once 0x98 sub-framing is
      reconciled). See qsr4.py::parse_qsr4_terse_frame vs parse_qsr4_bundle.
    seq:
      - id: ts_type
        type: u1
      - id: num_size_args
        doc: Packed nibbles - low = arg count, high = bytes per arg.
        type: u1
      - id: drop_count
        type: u1
      - id: timestamp
        type: u8
      - id: hash
        doc: |
          Key into the build's qdsp6m.qdb. Same role as the 0x92 hash and
          the 0x9D QSH hash: message identity without message text.
        type: u4
      - id: unknown_11
        type: u2
      - id: arg_bytes
        doc: |
          Exactly arg_count * arg_size bytes, each arg little-endian
          unsigned; kept raw (the width is a nibble, not a type). The size
          is the validity check the reference decoder enforces by raising:
          a short frame fails to parse (same stanza as
          diag_qsr4_terse_0x99.ksy).
        size: arg_count * arg_size
      - id: trailing
        doc: Bytes after the declared args - empty on a well-formed frame.
        size-eos: true
    instances:
      arg_count:
        value: num_size_args & 0x0f
      arg_size:
        doc: Bytes per argument. 0 means "no args", and the tail must be empty.
        value: (num_size_args >> 4) & 0x0f

  # ---------------------------------------------------------------- 0x92
  qsr_terse_body:
    doc: |
      DIAG_QSR_EXT_MSG_TERSE_F - the LEGACY (pre-QSR4) terse F3 envelope.

      Clean-room characterized from 210,891 records on an EG25-G MDM9207
      capture, then cross-validated against EM7455 SWI9X30C / MDM9230
      (1,597,412 frames) and an EG25-G A0.301 DLF (136,213 frames).

      THE LESSON IN THIS ENVELOPE: layout is cross-chipset invariant;
      VALUES are not. The single-capture pass annotated several bytes as
      "const" that turned out to be const WITHIN a chipset and divergent
      ACROSS chipsets - `format_marker` is 0x09 on MDM9207 and 0x00 on
      MDM9230; `descriptor_tail` is all-zero on MDM9207 (so it read as
      timestamp high padding) and non-zero on MDM9230.

      Consequently the reference decoder asserts ONLY the opcode and the length
      relation `body_len == 24 + 4*num_args`, never the version marker -
      and that is why the parser generalized across both chipsets
      unchanged. This is the rare case where a permissive, non-version-
      asserting parse is CORRECT rather than a mis-parse risk, because the
      marker varies without a layout change. (Contrast the per-code .ksy
      tier, where a version byte gates the layout and MUST be asserted.)
    seq:
      - id: reserved_01
        doc: |
          Timestamp type. 0x00 on MDM9207 and MDM9230, 0x02 on MDM9x15
          (EM7355). Not asserted.
        type: u1
      - id: num_args
        doc: Drives the hard length invariant body_len == 24 + 4*num_args.
        type: u1
      - id: drop_count
        doc: |
          Messages lost since the previous one, saturating at 255. Not the
          high byte of num_args.
        type: u1
      - id: format_marker
        doc: |
          CHIPSET-SPECIFIC, not universal. 0x09 on MDM9207 (EG25-G), 0x00
          on MDM9230 (EM7455). Deliberately not asserted by the parser.
        type: u1
      - id: timestamp
        doc: Monotonic non-decreasing on both chipsets measured.
        type: u4
      - id: descriptor_tail
        doc: |
          A real descriptor field, NOT timestamp overflow - all-zero on
          MDM9207 but non-zero on MDM9230 while the u32 timestamp stayed
          monotonic, which is what ruled out the overflow reading.
        size: 3
      - id: msg_descriptor
        doc: Line / subsystem / flags, not split - byte 4 varies by chipset.
        size: 8
      - id: hash
        doc: |
          Per-build QSR message-DB key. Vocabularies are disjoint per build
          (704 distinct on EG25-G A0.301, 1278 on EM7455 SWI9X30C).
        type: u4
      - id: args
        type: u4
        repeat: expr
        repeat-expr: num_args

  # ---------------------------------------------------------------- 0x9D
  qsh_trace_body:
    doc: |
      DIAG_QSH_TRACE_PAYLOAD_F - QSH health
      telemetry: periodic thermal, CPU, NPA and resource metrics.

      Structurally an F3 cousin - a u32 printf hash into the build's QDB
      plus packed args - but on a different header shape. Worth modelling
      because of sheer volume: 0x9D is roughly 78% of frames in the
      cfw3212 QMDL2 reference capture, and it was the coincidental source
      of the `10 5f 02` byte triple that produced the phantom "QMDL2 v2
      sub-record" for years (see diag_qmdl2_file.ksy).
    seq:
      - id: subtype
        type: u1
      - id: unknown_02
        type: u2
      - id: unknown_04
        type: u2
      - id: marker
        type: u2
      - id: timestamp
        type: u4
      - id: hash
        doc: u32 QDB (Qtrace-section) printf hash - offset-pinned at 12.
        type: u4
      - id: payload
        doc: Packed args for the hashed format string.
        size-eos: true

  # ---------------------------------------------------------------- 0x4B
  subsys_cmd_body:
    doc: |
      DIAG_SUBSYS_CMD_F - the generic "route this to a subsystem" opcode.
      A subsystem id plus a u16 sub-command select among many unrelated
      layouts, so almost every (subsys, cmd) pair stays opaque here.

      TWO pairs are modelled, each for a stated reason:

        subsys 0x12, cmd 0x0222 -> the QSHRINK4 diag_id binding table.
        subsys 0x44, cmd 0x9001 -> the QSH-trace arming maskset.

      THE RESTRAINT IS MEASURED. A CRC-verified census of every
      0x4B frame in the corpus found 19 distinct (subsys, cmd) pairs over
      119 frames in 8 captures. A single fixed layout for 0x4B would
      therefore be wrong 18 times out of 19.

      What the census settles about the REST of that space:

        * Every pair has ONE fixed body length across every frame of it -
          no length variation anywhere. That is what makes per-pair
          modelling tractable at all.
        * Only THREE pairs recur across VENDORS: 0x44/0x9001, 0x32/0x0006
          and 0x12/0x0230. Sixteen appear in CasaSystems CFW3212 captures
          only, so modelling them would be modelling one vendor's
          firmware and calling it the protocol.
        * subsys 0x08 cmd 0x0000 answers `de ad de ad de ad`. That is a
          stub, not a layout - there is nothing there to model, which is
          a settled answer rather than a gap.

      The first pair is the only structure in a capture that names the
      peripherals whose hashed messages you cannot otherwise resolve:

      This is the IN-BAND twin of the file-level binding header modelled by
      diag_qmdl2_file.ksy. A QMDL2 file emits the mapping twice - once as a
      pre-HDLC file prologue, once as this ordinary frame at the head of
      the stream - and a plain .qmdl / raw-HDLC capture emits only this
      one. That matters practically: the in-band frame is the mapping you
      can still recover from a capture that has no QMDL2 prologue at all.

      Measured: CRC-valid and walked to exact body length in 8
      corpus captures across 3 device trees (Wistron LV55 3.33.101.0,
      CasaSystems CFW3212 USC_1.1.99.0, and the cfw3212 wardriving
      session), every one of them reporting version=1, entry_count=2,
      diag_id 1 -> "APPS", diag_id 2 -> "mdm/modem/root_pd".

      The length-prefixed entry walk is self-checking: a wrong reading
      leaves trailing bytes instead of landing exactly on the CRC. It
      landed exactly in all 8.
    seq:
      - id: subsys_id
        doc: Target subsystem. 0x12 is the DIAG service itself.
        type: u1
      - id: subsys_cmd
        doc: Sub-command within that subsystem. 0x0222 is the QSHRINK4 binding.
        type: u2
      - id: sub_body
        size-eos: true
        type:
          switch-on: pair_key
          cases:
            0x120222: qshrink4_binding_table
            0x449001: qsh_trace_maskset_body
            # The other 17 pairs: `.raw`. An explicit default because the
            # profile requires one (deku errors on an unmatched case).
            _: opaque_body
    instances:
      pair_key:
        doc: |
          `(subsys_id << 16) | subsys_cmd` - the dispatch key, because a
          (subsys, cmd) PAIR selects the layout and neither half does it
          alone. Kaitai needs one expression to switch on.
        value: (subsys_id << 16) | subsys_cmd
      is_qshrink4_binding:
        doc: The QSHRINK4 diag_id binding table.
        value: subsys_id == 0x12 and subsys_cmd == 0x0222
      is_qsh_trace_maskset:
        doc: The 0x9D QSH-trace arming maskset.
        value: subsys_id == 0x44 and subsys_cmd == 0x9001

  # -------------------------------------------- 0x4B subsys 0x44 cmd 0x9001
  qsh_trace_maskset_body:
    doc: |
      THE FRAME THAT TURNS ON 0x9D. `0x9D QSH_TRACE_PAYLOAD_F` is 92.9% of
      frames in a QSH-armed capture and exactly 0% without this command -
      it is the single highest-leverage (subsys, cmd) pair in the 0x4B
      space, which is why it is the second one modelled.

      WHY THIS PAIR EARNED A LAYOUT
      --------------------------------------
      A corpus census of every CRC-verified 0x4B frame found 19 distinct
      (subsys, cmd) pairs, and MOST of them appear in exactly one device
      tree - modelling those would be modelling one vendor's firmware.
      This pair is one of only three that recur across VENDORS, and it is
      the only one of the three that is also grounded on the write side:
      `diagmunge.diag_cmd.build_qsh_trace_maskset_set` is the shipping
      sender, so the request layout below is pinned to bytes this repo
      actually transmits rather than to a fixture that re-derives them.

      Measured: 8 CRC-verified response frames across 7 captures and 4
      firmware trees spanning 2 vendors (CasaSystems CFW3212, Quectel
      RG650V), every one of them byte-identical - `4b 44 01 90 00 00 00 00`.

      DIRECTION IS SIZE-INFERABLE HERE
      ---------------------------------
      Unlike 0x73 / 0x7D, this pair needs no direction parameter. The
      response payload is a bare u32 status (4 bytes). The request payload
      is a 4-word header plus one u32 slot per (ssid, level) pair, so it is
      at minimum 16 bytes - and 16 is the DISARM form (count = 0), not a
      degenerate case. 4 vs >=16 is a real gap, not a coincidence of the
      one maskset we happen to send.

      ⚠️ THE ARM LATCHES IN THE MODEM. Measured on an RM520N-GL: after one
      armed run, a capture 1.7 h later was still flooding 0x9D. Only the
      empty-maskset disarm zeroes it. A "no-QSH baseline" recorded without
      an explicit disarm is not one.

      Sources of truth: diagmunge's diag_cmd.py
      (build_qsh_trace_maskset_set, which also states the ssid ordering
      rule) and diaggulp's _enable_qsh_trace.
    seq:
      - id: response
        type: qsh_trace_maskset_response
        if: is_response
      - id: request
        type: qsh_trace_maskset_request
        if: not is_response
    instances:
      is_response:
        doc: |
          `_io` is the sub-body substream - opcode, subsys, cmd and CRC all
          excluded - so a response leaves exactly its 4-byte status here.
        value: _io.size == 4

  qsh_trace_maskset_response:
    seq:
      - id: status
        doc: |
          0 = armed, and 0x9D should start flowing.

          ⚠️ A non-zero status is NOT necessarily an error, and status 1 is
          NOT a per-subsystem capability signal. Measured meanings:

            1  the (ssid, level) pairs were not in strictly ascending ssid
               order. Appending ANY ssid below the maskset's last ssid
               fails, whichever ssid it is. Reading this as "the modem
               rejected that subsystem" is refuted.
            2  SDX24-class parts (LM960) dispatch the command and return 2,
               emitting no 0x9D. A real per-generation negative.

          ⛔ Judge subsystem acceptance by whether 0x9D frames actually
          arrive carrying that subsys_id, never by this word.
        type: u4

  qsh_trace_maskset_request:
    doc: |
      Pinned to `build_qsh_trace_maskset_set`'s output, not to a fixture.
    seq:
      - id: arg_count
        doc: |
          `3 + count`. Each (ssid, level) pair occupies one u32 slot and so
          counts as one arg word, mirroring the 0x9002 convention.
        type: u4
      - id: word_a
        doc: |
          ⚠️ Observed 1 (the builder's default). Semantics unconfirmed -
          plausibly a version or client-id by analogy with 0x9002's
          action/enable/client_id header, but that is an analogy, not
          evidence. Exposed as an overridable kwarg by the builder so a
          hardware bisection can sweep it.
        type: u4
      - id: word_b
        doc: ⚠️ Observed 1. Same standing as `word_a`.
        type: u4
      - id: count
        doc: Number of (ssid, level) pairs. 0 is the DISARM form.
        type: u4
      - id: pairs
        type: qsh_trace_ssid_level
        repeat: expr
        repeat-expr: count

  qsh_trace_ssid_level:
    seq:
      - id: ssid
        doc: |
          QSH category. ONE namespace with the `subsys_id` carried in the
          0x9D frames it arms, which is what makes per-subsystem
          rate accounting possible with no qdb at all.

          ⛔ MUST ascend strictly across the pair list, or the whole SET
          fails with status 1.
        type: u2
      - id: level
        doc: |
          ⚠️ NOT a small monotonic threshold like an F3 ext-msg level.
          Some SSIDs carry a per-subsystem BITMASK here (a level such as
          0x087F, not a threshold). No range check applies.
        type: u2

  qshrink4_binding_table:
    doc: |
      diag_id -> Protection Domain name.

      A "diag_id" is a per-PD logical channel on the shared DIAG path.
      "APPS" is the application processor; "mdm/modem/root_pd" the modem
      root protection domain. Knowing which diag_id a hashed 0x99 / 0x9D
      message came from is what tells you WHICH qdsp6m.qdb could resolve
      it - the binding is the index into the symbol databases, not
      decoration.

      Predicted by libdiag.so's own format strings; this layout is the
      measured source that agrees with them.
    seq:
      - id: version
        doc: Observed 1 across every corpus capture carrying this frame.
        type: u1
      - id: entry_count
        doc: |
          Number of diag_id entries that follow. This is the field
          libdiag.so's format string calls `diagid_entry_count`
          ("... header_length: %d, diagid_entry_count: %d"). Observed 2.
        type: u1
      - id: entries
        type: binding_entry
        repeat: expr
        repeat-expr: entry_count

  binding_entry:
    seq:
      - id: diag_id
        doc: Logical channel id. Observed 1 = APPS, 2 = mdm/modem/root_pd.
        type: u1
      - id: name_len
        doc: |
          Byte length of `name` INCLUDING its NUL terminator - 5 for
          "APPS\0", 18 for "mdm/modem/root_pd\0". That it matches the
          string exactly in every observed entry is what makes this walk
          self-validating rather than a guess.
        type: u1
      - id: name
        doc: |
          The name without its NUL. Read as `name_len - 1` bytes plus the
          `terminator` byte rather than as a padded strz of `name_len`
          (which the profile refuses); the walk advances `name_len`
          either way. `name_len` 0 carries neither.
        type: str
        size: name_len - 1
        encoding: ASCII
        if: name_len > 0
      - id: terminator
        doc: |
          The NUL `name_len` counts: 0 in every observed entry. A u1, not
          `contents: [0]`, because the profile refuses `contents` with
          `if:`. The padded strz this replaced did not check it either.
        type: u1
        if: name_len > 0
  # ------------------------------------------- 0x60 the event stream
  event_report_body:
    doc: |
      The EVENT channel - the third data stream in a DIAG capture,
      alongside binary logs and F3. A length-delimited run of
      self-delimiting event items, each a packed id word + a timestamp
      whose width that word selects + a payload whose length it also
      selects.

      Layout derived empirically and it is SOLVED: it walks 9195/9195
      CRC-verified corpus frames (37540 events, 148 distinct ids, 28
      captures, MDM9607 through SDX72). See diag_event_report_0x60.ksy for the
      full write-up of the packed id word, including the bit-15 timestamp-
      width trap that a fixed-8-byte reading falls into.

      Also handles the host->modem ARMING command (`60 01` / `60 00`),
      which a transmit-recording capture contains. Direction is inferable
      by length here, so unlike 0x73/0x7D this opcode needs no parameter
      and can be dispatched from this file.
    seq:
      - id: enable
        doc: Request form only - 1 arms the event stream, 0 disarms it.
        type: u1
        if: is_request
      - id: len_events
        type: u2
        if: not is_request
      - id: events
        size: len_events
        type: event_stream
        if: not is_request
    instances:
      is_request:
        doc: |
          NOTE the constant differs from the same instance in
          diag_event_report_0x60.ksy: this `_io` is the BODY substream
          (opcode and CRC already excluded), so a two-byte arming command
          leaves one byte here, not two.
        value: _io.size == 1

  event_stream:
    seq:
      - id: events
        type: event_item
        repeat: eos

  event_item:
    seq:
      - id: id_raw
        doc: |
          Packed: bit 15 = timestamp width, bits 14:13 = payload spec,
          bits 12:0 = event id. Use `event_id`, never this raw word.
        type: u2
      - id: ts_full
        doc: 64-bit qtimetick - same time base as the LOG_F `ts64` field.
        type: u8
        if: not has_short_ts
      - id: ts_delta
        doc: The compact 2-byte form, selected by bit 15.
        type: u2
        if: has_short_ts
      - id: len_payload
        type: u1
        if: payload_spec == 3
      - id: payload
        doc: |
          Event-specific bytes. NOT decoded - that needs the vendor's
          per-id event catalog, which we do not hold.
        size: 'payload_spec == 3 ? len_payload : payload_spec'
    instances:
      has_short_ts:
        value: (id_raw & 0x8000) != 0
      payload_spec:
        value: (id_raw >> 13) & 0x3
      event_id:
        value: id_raw & 0x1fff

  # ------------------------------- 0x00 / 0x13 / 0x1C / 0x1D / 0x7C
  #
  # THE IDENTITY / DIAGNOSTIC FAMILY, AND WHY IT CAN BE DISPATCHED
  # --------------------------------------------------------------
  # 0x00 / 0x1C / 0x1D / 0x7C answer "what am I talking to". 0x13 answers
  # "why did that not work". Together they are the handshake at the head
  # of a capture: diaggulp fires 0x00 as its anchor probe, and if the part
  # refuses something you get a 0x13 naming the opcode it refused.
  #
  # These are the SAME kind of request/response opcode as 0x73 and 0x7D,
  # and yet they dispatch here while those two do not. The difference is
  # one property, and it is worth being precise about it:
  #
  #   0x73 / 0x7D  a request and its response are the SAME LENGTH and the
  #                same shape. Read a SET_MASK request as a response and
  #                `log_type` is eaten as `status`; BOTH parses succeed
  #                and only one is true. Nothing in the bytes decides.
  #
  #   this family   every request is the OPCODE BYTE ALONE. So the body
  #                substream is EMPTY for a request and non-empty for a
  #                response. `_io.size == 0` is not a heuristic here, it
  #                is the complete discriminator.
  #
  # Hence `is_request` below is a size test, and the response layout sits
  # behind an `if:`. A request frame parses to a body with no response
  # sub-object rather than to a mis-read one.
  #
  # ⚠️ 0x13 IS THE EXCEPTION TO THE PATTERN, NOT AN INSTANCE OF IT.
  # BAD_CMD_F only ever travels modem -> host, so a zero-length 0x13 body
  # is not "the request form" - it is a malformed frame. It is modelled
  # with the same `if:` so a truncated frame degrades to an empty body
  # instead of throwing, but `is_request` would be a lie and it is called
  # `is_empty` there instead.
  #
  # ⚠️ CENSUS, STATED HONESTLY. 6 / 9 / 3 / 3 / 3 CRC-verified frames
  # respectively, across 1-2 module families, out of 1.7M CRC-valid frames
  # in 278 captures. These opcodes fire ONCE per capture session, at the
  # head, if the capture tool probed at all. Size invariance over a handful
  # of frames is not format invariance and none of them carries a version
  # field to gate on - so the focused files grade each field individually
  # rather than flattening. Do not read a clean dispatch here as a claim
  # of broad verification.
  #
  # (A ``.scan.json`` ``outer_opcodes`` block will tell you these opcodes
  # have tens of thousands of frames. It counts un-CRC-verified 0x7E
  # splits and is wrong by 3-4 orders of magnitude on exactly the rare
  # opcodes. The counts above are CRC-verified.)
  #
  # Full derivations, per-field grading and reference frames live in the
  # focused files: diag_verno_0x00.ksy, diag_bad_cmd_0x13.ksy,
  # diag_ver_0x1c.ksy, diag_ts_0x1d.ksy and diag_ext_build_id_0x7c.ksy.

  verno_body:
    doc: |
      DIAG_VERNO_F - the anchor probe. diaggulp sends this first
      at every capture precisely because the answer is unmistakable: 55
      bytes of ASCII build dates. If it comes back, the DM port is alive,
      the framing is right and the CRC variant is right.

      ⛔ `ver_dir` is a vendor-internal build directory ("olympic." on
      the reference), NOT a product name. The build id an operator would
      recognize is in 0x7C.
    seq:
      - id: response
        type: verno_response
        if: not is_request
    instances:
      is_request:
        doc: The request is the byte `00` alone, so its body is empty.
        value: _io.size == 0

  verno_response:
    doc: |
      55 bytes total including the opcode; 54 here. The date/time fields
      are FIXED WIDTH and NOT NUL-terminated - reading them as `strz`
      overruns into the next field, which is the trap this split removes.
      The walk closing at exactly 54 with every string legible is the
      evidence that the split is right.
    seq:
      - id: comp_date
        doc: '`__DATE__`, e.g. "May 13 2023". Fixed 11, not NUL-terminated.'
        size: 11
        type: str
        encoding: ASCII
      - id: comp_time
        doc: '`__TIME__`, "HH:MM:SS". Fixed 8.'
        size: 8
        type: str
        encoding: ASCII
      - id: rel_date
        doc: |
          Release date, same fixed 11-byte form. Observed EARLIER than
          `comp_date` on the reference, so these are two independent
          dates rather than one duplicated.
        size: 11
        type: str
        encoding: ASCII
      - id: rel_time
        doc: Release time, "HH:MM:SS". Fixed 8.
        size: 8
        type: str
        encoding: ASCII
      - id: ver_dir
        doc: ⛔ Vendor build-directory codename. NOT a product name.
        size: 8
        type: str
        encoding: ASCII
      - id: scm
        doc: ⚠️ Name from the classic DIAG field order; semantics unverified.
        type: u1
      - id: mob_cai_rev
        doc: ⚠️ Name from the classic DIAG field order; semantics unverified.
        type: u1
      - id: mob_model
        doc: ⚠️ Observed 0xFF - reads as "not set", not as model 255.
        type: u1
      - id: mob_firm_rev
        doc: ⚠️ Observed 100 (0x0064). Semantics unverified.
        type: u2
      - id: slot_cycle_index
        doc: ⚠️ Observed 0. Semantics unverified.
        type: u1
      - id: hw_maj
        doc: ⚠️ Observed 1. Semantics unverified.
        type: u1
      - id: hw_min
        doc: |
          ⚠️ Observed 0x99. This byte and `hw_maj` could equally be one
          u16 (0x9901); six frames from two families cannot distinguish
          those readings, so the conventional split is flagged rather
          than asserted.
        type: u1

  bad_cmd_body:
    doc: |
      DIAG_BAD_CMD_F - the modem saying no, and naming what it refused.

      THE FRAME THAT EXPLAINS AN EMPTY CAPTURE. Its body is the rejected
      REQUEST, echoed verbatim from that request's own opcode byte. A
      capture that recorded its transmit side and came back empty usually
      contains the answer here.

      This is also the evidence that 0x63 STATUS_SNAPSHOT_F has zero
      corpus frames because the fleet REFUSES it: `13 63`.
    seq:
      - id: response
        type: bad_cmd_response
        if: not is_empty
    instances:
      is_empty:
        doc: |
          ⚠️ NOT `is_request`. BAD_CMD_F only ever travels modem -> host;
          a zero-length body is a malformed/truncated frame, not the
          request form. Guarded so such a frame degrades to an empty body
          rather than throwing.
        value: _io.size == 0

  bad_cmd_response:
    seq:
      - id: rejected_opcode
        doc: |
          THE FIELD YOU WANT: the command the modem would not run.

          Deliberately not an enum. A part refuses opcodes precisely
          because it does not implement them, so the informative values
          are the ones outside any list this repo maintains (0x0C, seen
          in the corpus, is not in `diag_opcode` at all).
        type: u1
      - id: rejected_body
        doc: |
          The rest of the refused request, verbatim, minus its opcode.
          EMPTY when a single-byte request was refused - normal, not a
          truncation. Five distinct total lengths observed (1/4/5/8/40),
          so a fixed-length reading would be wrong four times in five.

          ⛔ Left opaque on purpose - NOT dispatched back through this
          file. These are REQUEST bytes, and for 0x73 / 0x7D a request
          and its response are indistinguishable in the bytes; re-entering
          the dispatch would parse a rejected request as a response and
          SUCCEED at it.
        size-eos: true

  diag_ver_body:
    doc: |
      DIAG_DIAG_VER_F - the version of the DIAG PROTOCOL itself, not the
      firmware (0x7C) and not the build dates (0x00). Three bytes on the
      wire, the smallest useful frame in the protocol. It answers "which
      dialect of DIAG am I talking to", which sits underneath every "why
      does this opcode BAD_CMD on this part but work on that one".
    seq:
      - id: response
        type: diag_ver_response
        if: not is_request
    instances:
      is_request:
        doc: The request is the byte `1c` alone.
        value: _io.size == 0

  diag_ver_response:
    seq:
      - id: version
        doc: |
          Observed 8 on every corpus frame (3 frames, one module family) -
          recorded as an observation and deliberately NOT constrained. A
          different protocol version is the entire reason this field
          exists; pinning it would reject exactly the frames it is for.
        type: u2

  ts_body:
    doc: |
      DIAG_TS_F - the modem's timebase, sampled on demand. The u64 it
      returns is the SAME clock that stamps every 0x10 LOG_F outer header,
      verified by direct comparison with co-temporal LOG_F frames rather
      than assumed from the opcode's name.
    seq:
      - id: response
        type: ts_response
        if: not is_request
    instances:
      is_request:
        doc: The request is the byte `1d` alone.
        value: _io.size == 0

  ts_response:
    seq:
      - id: timestamp
        doc: |
          The modem ts64 - the same clock as the LOG_F outer header and the
          flat-DLF record header.

          ⚠️ The trap: the upper 48 bits are 1.25 ms units and the
          LOW 16 ARE FRACTIONAL. Reading the whole u64 as 1.25 ms ticks
          overstates elapsed time by a factor of 65536.

          ⚠️ NOT the inner DIAG frame `log_time`, which is a different,
          chipset-dependent, much higher-frequency counter.
        type: u8

  ext_build_id_body:
    doc: |
      DIAG_EXT_BUILD_ID_F - the one that actually names the firmware.
      0x00 gives compile dates and a vendor build-dir codename; this
      gives the string an operator recognizes ("RG520NNADAR03A03M4G" on
      the reference, i.e. what the module reports over AT as AT+QGMR).

      This is the frame qdb selection needs: the QSHRINK4 symbol database
      must be build-matched to resolve 0x99 / 0x9D hashed messages, and
      this names the build.
    seq:
      - id: response
        type: ext_build_id_response
        if: not is_request
    instances:
      is_request:
        doc: The request is the byte `7c` alone.
        value: _io.size == 0

  ext_build_id_response:
    doc: |
      1 + 3 + 4 + 4 + 20 + 1 = 33 bytes on the reference; 32 here. The
      closure is the evidence - a wrong split leaves a remainder or eats
      into a string.
    seq:
      - id: reserved
        doc: |
          ⚠️ Observed `01 00 00`. The leading 0x01 is plausibly a version
          or sub-command echo, but three same-family frames cannot tell
          that from a constant, so it is not split out.
        size: 3
      - id: msm_hw_version
        doc: ⚠️ Observed 0x1991. Name conventional; value unverified.
        type: u4
      - id: mobile_model_id
        doc: ⚠️ Observed 0x014E. Name conventional; value unverified.
        type: u4
      - id: build_id
        doc: NUL-terminated firmware build id - the qdb-selection key.
        type: strz
        encoding: ASCII
      - id: model_string
        doc: |
          ⚠️ EMPTY on every observed frame - but PRESENT. A walk that
          stops after `build_id` looks correct until the first device
          that populates this.
        type: strz
        encoding: ASCII

  # ------------------------------------------------------- everything else
  opaque_body:
    doc: |
      Structurally accounted for, deliberately not decoded.

      Covers what is left after the dispatch wiring: the two
      DIRECTION-AMBIGUOUS control opcodes (0x73 LOG_CONFIG_F, 0x7D
      EXT_MSG_CONFIG_F), the refused-by-the-fleet 0x63 STATUS_SNAPSHOT_F,
      and the remaining F3 variants (0x7E EXT_MSG_TERSE_F, 0x9C
      MSG_SMALL_F).

      SEVEN opcodes used to be in this list and have left it, each for a
      reason worth keeping straight:

        0x4B SUBSYS_CMD_F      -> `subsys_cmd_body`. Still
                                  opaque for every (subsys, cmd) pair but
                                  TWO - the QSHRINK4 binding table and the
                                  QSH-trace arming maskset. A corpus census
                                  found 19 distinct pairs over 119 frames,
                                  so one fixed layout would still be wrong
                                  16 times out of 18 in a single capture.
        0x60 EVENT_REPORT_F    -> `event_report_body`. A SOLVED
                                  layout, not a partial one: it walks
                                  9195/9195 CRC-verified corpus frames.
        0x00 0x13 0x1C 0x1D
        0x7C                   -> the identity/diagnostic family,
                                  dispatched above. Direction is decided
                                  by `_io.size == 0` because every request
                                  in that family is a bare opcode byte.

      What remains here is request/response shaped with NO size or content
      discriminator - a sub-command byte selects among many layouts, or
      the two directions are the same length. A single fixed `seq` would
      be a lie, and this layout says so rather than inventing structure.

      0x63 STATUS_SNAPSHOT_F stays opaque for a different and settled
      reason: a CRC-verified sweep of 1.7M frames found ZERO of them, and
      a `13 63` BAD_CMD frame says why - the part refuses the opcode. It
      is unsupported on this fleet, not merely unanalyzed.

      WHY 0x73 AND 0x7D ARE STILL OPAQUE *HERE*
      -------------------------------------------------
      They are no longer opaque in the tier: diag_log_config_0x73.ksy and
      diag_ext_msg_config_0x7d.ksy model both of them, both directions.
      But they cannot be dispatched from THIS file, because their layouts
      depend on something the bytes do not carry - whether the frame is a
      request or a response. Those two files take that as a REQUIRED
      PARAMETER. A frame walker has to supply it from what the capture
      recorded, so wiring them in here would mean either guessing a
      direction or infecting the whole top-level type with a parameter
      that 18 of the 20 opcodes do not need. Open the focused files.

      (These are the two opcodes you SEND: 0x73 LOG_CONFIG_F arms the
      log-code mask, 0x7D EXT_MSG_CONFIG_F arms the F3 message mask -
      nothing flows until you do. They appear in a capture only if the
      capture tool recorded its own transmit side, which is why what we
      have is overwhelmingly the response direction.)
    seq:
      - id: raw
        size-eos: true
