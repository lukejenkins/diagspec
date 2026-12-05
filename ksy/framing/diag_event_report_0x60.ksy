# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x60 DIAG_EVENT_REPORT_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# THE THIRD DATA CHANNEL
# ----------------------
# A DIAG capture carries three independent streams, not two:
#
#   binary logs   0x10 LOG_F        -> the per-code .ksy tier
#   F3 debug text 0x79 / 0x99 / ... -> diag_ext_msg_0x79.ksy et al
#   EVENTS        0x60              -> this file
#
# Events are the firmware's own state-transition breadcrumbs - "RRC state
# changed", "PLMN selected", "call end" - emitted as tiny fixed-shape
# records rather than as printf text or as a numbered log payload. They
# are cheap enough that the firmware emits them when it is too busy to
# emit anything else, which makes them exactly the channel you want on a
# capture where the log stream went quiet.
#
# WHERE THIS LAYOUT COMES FROM
# ----------------------------
# Derived empirically, not from a header file: a candidate
# grammar was fitted against every CRC-verified 0x60 frame in the corpus
# and scored on "does the item walk consume the declared length exactly".
# The layout below is the one that reaches 100%:
#
#   9195 / 9195 frames, 37540 events, 148 distinct event ids,
#   28 captures, 9 module families spanning MDM9607-class (Quectel
#   EG25-G) to SDX72-class (Quectel RG650V) - Casa cfw3212, Quectel
#   RM520N-GL / RM500Q / RG650V / EG25-G, Telit FN980 / LM960,
#   Wistron LV55, Netgear AirCard 791L.
#
# The competing readings all top out far short of that - a fixed 8-byte
# timestamp reaches only 67-78%, and the two other plausible placements
# of the payload-spec bits reach 5-35%. Those numbers are the evidence;
# the residual is zero, so this is a solved layout rather than a
# hypothesis.
#
# THE PACKED ID WORD - THE ONE THING TO UNDERSTAND HERE
# -----------------------------------------------------
# Each event begins with a u16 that is NOT just an id. It packs three
# fields, and getting the split wrong desyncs the whole frame:
#
#   bit    15  TIMESTAMP WIDTH   0 = full 8-byte qtimetick
#                                1 = 2-byte delta (the compact form)
#   bits 14:13 PAYLOAD SPEC      0 = no payload
#                                1 = exactly 1 byte
#                                2 = exactly 2 bytes
#                                3 = u1 length prefix, then that many
#   bits 12:0  EVENT ID          0..8191
#
# Bit 15 is the trap. Events with it set are the SAME ids as their
# bit-15-clear twins - 0xEC84 and 0x6C84 are both event 3204 - they just
# carry a short timestamp. A walker that always reads 8 timestamp bytes
# parses cleanly right up until the first compact event and then emits
# confident garbage for the rest of the frame. That failure produced the
# phantom "event ids" 0x0000 / 0x00FF / 0xFFFF during this analysis; none
# of them are real.
#
# BOTH DIRECTIONS, NO PARAMETER NEEDED
# -------------------------------------
# 0x60 carries a host->modem ARMING command as well as the modem->host
# report: `60 01` turns the event stream on, `60 00` turns it off. Unlike
# its neighbours 0x73 and 0x7D, no `is_response` parameter is required
# here, because the two forms are distinguishable by length alone - see
# `is_request`. A capture that recorded its transmit side (the same kind
# of capture that holds 0x73/0x7D frames at all) will contain the arming
# command, so a reader that assumes "0x60 means report" mis-parses it.
#
# NAMES - AND WHAT IS STILL NOT MODELLED
# ----------------------------------------------
# The ids are no longer all bare numbers. The vendor's own event catalog
# (2059 ids, 1282 of them with a DECLARED payload width) names
# them. `event_id_named` below carries the subset that
# survived a corpus test - the declaration is a prediction, and an id
# whose observed payload contradicts its declared one is reported, not
# quietly renamed.
#
# Still NOT modelled: the payload CONTENTS. Naming an id says what the
# event is, not how to read its bytes; the field breakdowns exist only as
# prose in the catalog's comments, and several payloads were widened after
# 2014 (that copy of the catalog is MSM8996-era). Decoding them is
# per-id work, starting from the per-id width comparison.
meta:
  id: diag_event_report_0x60
  title: DIAG - 0x60 EVENT_REPORT_F (the event stream)
  license: Apache-2.0
  endian: le
seq:
  - id: opcode
    contents: [0x60]
  - id: enable
    doc: |
      REQUEST form only. 1 turns the event stream on for the capture
      window, 0 turns it off - `diagmunge.diag_cmd.build_event_report_enable`
      sends exactly these two bytes, and it is the switch qcsuper
      and SCAT arm too. No accompanying mask is needed: the default
      surface is all events, which is why this opcode's arming is a single
      byte where 0x73's is a two-step handshake.
    type: u1
    if: is_request
  - id: len_events
    doc: |
      REPORT form only. Byte length of the event region that follows.
      Holds for 9195/9195 corpus frames, so a mismatch means a truncated
      frame rather than an unknown variant - see `declared_len_matches`.
    type: u2
    if: not is_request
  - id: events
    doc: |
      One or more back-to-back event items. A zero-length region is
      legal and observed (`60 00 00`) - an empty event report.
    size: len_events
    type: event_stream
    if: not is_request
instances:
  is_request:
    doc: |
      Unlike 0x73 and 0x7D, this opcode's direction IS inferable, so no
      parameter is needed: the host->modem arming command is exactly two
      bytes (opcode + enable flag) and a modem->host report is at least
      three (opcode + u16 length). No report can be two bytes long,
      because its length field alone occupies both remaining bytes.

      All 9195 corpus frames are REPORTS - none of our captures recorded
      the arming transmit - so the request branch is grounded in
      `diagmunge.diag_cmd.build_event_report_enable`, which this repo
      sends for real, rather than in observed bytes.
    value: _io.size == 2
  declared_len_matches:
    doc: |
      Whether `len_events` agrees with the bytes actually present. Kaitai
      has already used the declared value to size the substream, so this
      is the reader's truncation check, not a parse guard. False by
      convention on a request, which has no length field at all.
    value: 'not is_request and len_events == _io.size - 3'
types:
  event_stream:
    doc: |
      The event region. Sized by `len_events`, so `repeat: eos` stops at
      the region end rather than running into the CRC.
    seq:
      - id: events
        type: event_item
        repeat: eos

  event_item:
    doc: |
      One event: a packed id word, a timestamp whose WIDTH the id word
      selects, and a payload whose LENGTH the id word also selects.
      Self-delimiting - which is why the whole-frame walk is a decisive
      test of the layout.
    seq:
      - id: id_raw
        doc: |
          Packed: bit 15 = timestamp width, bits 14:13 = payload spec,
          bits 12:0 = event id. Use `event_id`, never this raw word.
        type: u2
      - id: ts_full
        doc: |
          Full 64-bit qtimetick, present when bit 15 is clear. Same time
          base as the LOG_F `ts64` field, so events and log records on one
          capture are directly comparable without alignment.
        type: u8
        if: not has_short_ts
      - id: ts_delta
        doc: |
          Compact 16-bit timestamp, present when bit 15 is set. Observed
          to increase monotonically within a frame alongside the full
          timestamps of neighbouring events, consistent with a truncation
          or delta of the same tick counter. NOT decoded to an absolute
          time here: the reference point is a reader-side question, and
          asserting one would be inventing structure.
        type: u2
        if: has_short_ts
      - id: len_payload
        doc: Present only for payload spec 3 - the variable-length form.
        type: u1
        if: payload_spec == 3
      - id: payload
        doc: |
          Event-specific bytes. Length comes from the spec bits: 0, 1 or 2
          bytes inline, or `len_payload` bytes for spec 3. Contents are
          NOT decoded - that needs the vendor's per-id event catalog.
        size: 'payload_spec == 3 ? len_payload : payload_spec'
    instances:
      has_short_ts:
        doc: Bit 15 - selects the 2-byte timestamp over the 8-byte one.
        value: (id_raw & 0x8000) != 0
      payload_spec:
        doc: |
          Bits 14:13. 0/1/2 = that many payload bytes inline; 3 = a u1
          length prefix followed by that many bytes.
        value: (id_raw >> 13) & 0x3
      event_id:
        doc: |
          Bits 12:0 - the actual event id. 148 distinct values across the
          corpus; the top of the census is 2520, 2243, 3255, 3204 and
          1951.

          Rendered through `event_id_named` for the ids this repo has
          GROUNDED - see that enum. Every other id stays a bare number,
          which is the honest rendering: a name we cannot check is not a
          decode.
        value: id_raw & 0x1fff
        enum: event_id_named
enums:
  event_id_named:
    # ONLY the ids that could be grounded, and grounding means the
    # CORPUS agrees, not that a catalog asserts. Two independent catalogs
    # name this id space - the vendor's own event catalog (2059 ids) and a
    # community scrape of the vendor log viewer's ItemType list - and they
    # agree on every id both
    # cover, modulo spelling. That is corroboration, not evidence: both
    # could be wrong the same way. So each id below ALSO passes at least
    # one test the corpus could have failed:
    #
    #   WIDTH   the catalog DECLARES a payload width and every corpus
    #           event of that id carries exactly it;
    #   CYCLE   the id participates in a start/end pairing whose counts
    #           match exactly, per capture, and whose time order is the
    #           one the name implies;
    #   VALUES  the payload bytes are structured the way the name says
    #           (a small state enum, a timer id + a millisecond duration);
    #   PAIRED  the id co-occurs 1:1 with another named event in the
    #           order the two names imply;
    #   F3      a co-temporal firmware debug print, decoded from the same
    #           capture, describes what the name says the event is - the
    #           firmware labelling its own event.
    #
    # Ids naming nothing here - including 3255, the THIRD most common id
    # in the corpus, which neither catalog names - stay bare numbers.
    387: wcdma_l1_state                # WIDTH 1 - 11,022/11,022 events, 6 module
                                       # families; values a small
                                       # state enum {00,02,01,0a,09}. Multi-mode
                                       # parts report WL1 state on an LTE/NR fleet.
    411: gps_pd_session_end            # WIDTH 1, CYCLE
    595: gps_srch_hw_polling1          # WIDTH 10
    601: gps_pd_fix_start              # WIDTH 3, CYCLE
    602: gps_pd_fix_end                # CYCLE (payload widened past the declared 1)
    605: gps_pd_session_start          # CYCLE (payload widened past the declared 7)
    614: gps_pd_position               # CYCLE (declared payload-less; 1 byte observed)
    621: sd_event_action               # WIDTH 8
    1022: mm_state                     # WIDTH 2
    1023: gmm_state                    # WIDTH 2
    1286: gps_lm_session_start         # WIDTH 1, CYCLE
    1287: gps_lm_session_end           # WIDTH 0, CYCLE
    1288: gps_lm_fix_request_start     # WIDTH 0, CYCLE
    1605: lte_rrc_timer_status         # VALUES (timer id + u32 milliseconds)
    1606: lte_rrc_state_change         # WIDTH 1, VALUES
    1609: lte_rrc_dl_msg               # WIDTH 2, PAIRED (with lte_rrc_paging)
    1610: lte_rrc_ul_msg               # WIDTH 2
    1682: ipv6_sm_event                # WIDTH 4
    1951: gnss_tle_time_update_c        # F3 - 93/93 occurrences co-temporal
                                       # with tle_ptm_mgr.cpp's "GPS_WK:...,
                                       # GPS_MSEC:..., valid:1" (512x lift):
                                       # the tle module, doing a time update.
    2243: gnss_spectrum_analyzer_status # F3 - gpsfft_spansrchcore.c (the GPS
                                       # FFT span-search core, 86x) and
                                       # "Scan complete recvd, stopping sample
                                       # log" (960x). A spectrum scan.
    2483: lte_scell_state_change_enhanced # PAIRED (with 2728, below) + VALUES:
                                       # byte 3 is an SCell index (1..4 seen),
                                       # u16@4 in PCI range (<504) on 222/222
                                       # events; the same test fails (0/n) on
                                       # most other >=8-byte ids.
    2520: lte_ml1_search_idle           # F3 - lte_LL1_macrosleep_sched.c and
                                       # the tech-4 clock manager: LTE lower
                                       # layer 1, idle/sleep scheduling.
    2728: lte_scell_state_change_enhanced3 # PAIRED - count == 2483's in 105/105
                                       # captures (11,340 each), and every 2483
                                       # has a 2728 within +-8 events sharing
                                       # its first 8 payload bytes (222/222, 5
                                       # module families): the 18-byte v3 of the
                                       # same SCell event. Community-only name,
                                       # like 3260; past the 2014 catalog's 2672.
    3260: lte_rrc_paging               # PAIRED - and note this name has only
                                       # the community catalog behind it; the
                                       # 2014 vendor catalog stops at id 2672.
