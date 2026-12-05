# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# THE FRAMING TIER - focused opcode layout:
# 0x7D DIAG_EXT_MSG_CONFIG_F.
#
# INPUT CONTRACT: one unescaped, CRC-STRIPPED frame starting at the
# opcode byte.
#
# THE OTHER MASK - THE ONE THAT ARMS F3
# --------------------------------------
# 0x73 LOG_CONFIG_F arms the LOG stream. It does nothing at all for the
# F3 debug-message stream, and that asymmetry is a standing trap: a
# capture with a perfect all-logs mask still contains zero 0x79 / 0x99
# F3 records if this opcode was never sent. Since F3 is the firmware's
# own printf trace - the ground-truth oracle the whole per-code decode
# effort leans on - losing it silently is expensive.
#
# The unit here is the SSID (subsystem id), not the log code. Each
# subsystem has a runtime severity mask; setting it to 0xFFFFFFFF makes
# that subsystem emit its full F3 surface. diaggulp speaks five
# sub-commands (1, 2, 3, 4, 5), and all five are modelled below.
#
# DIRECTION IS A PARAMETER, NOT SOMETHING YOU CAN SNIFF
# ------------------------------------------------------
# Every sub-command's response inserts or replaces a word relative to its
# request, at the same offset, with no tag distinguishing them. Sub-command
# 5 is the sharpest case: the request's two RESERVED bytes sit exactly
# where the response's STATUS word sits. So `is_response` is a parameter
# you supply from what the capture recorded - the frame cannot tell you.
#
#   ksdump/ksv:  the parameter is positional, e.g.
#                DiagExtMsgConfig0x7d(True, KaitaiStream(...))
#
# WHERE THIS LAYOUT COMES FROM - AND HOW SOLID EACH PIECE IS
# -----------------------------------------------------------
# The five sub-commands are NOT equally well attested. Read the per-type
# docs before trusting a field:
#
#   sub 5 SET_ALL_RT_MASKS   request:  SENT FOR REAL by diaggulp
#                                      (`build_ext_msg_config_set_all_rt_masks_request`),
#                                      and tests/test_framing_ksy.py parses
#                                      that builder's exact bytes.
#                            response: 12 CRC-verified corpus frames, all
#                                      exactly 8 bytes.
#
#   sub 4 SET_RT_MASK        request:  HARDWARE-VERIFIED on a live
#                                      Quectel EG25-G (MDM9607) by arming a
#                                      single SSID and reading the runtime
#                                      table back with sub 3.
#                                      ⛔ The previous layout here was WRONG:
#                                      it omitted `status` and carried ONE
#                                      mask for the range. See the
#                                      set_rt_mask_body doc.
#                            response: 271 CRC-verified corpus frames across
#                                      8 captures. The length invariant
#                                      `8 + 4 * (ssid_last - ssid_first + 1)`
#                                      holds 271/271 and `status` is 0x0001
#                                      in 271/271. The observed ranges are
#                                      the classic DIAG SSID blocks
#                                      (0-2, 7-8, 63-66, 2000-2007,
#                                      3000-3013, 5000-5032, 9500-9509,
#                                      10350-10377), which independently
#                                      confirms the two u16s are an SSID
#                                      range.
#
#   sub 1 QUERY_SSID_RANGES  request:  a bare sub-command byte, built by
#                                      diaggulp (`_build_ext_msg_query_ss_ranges`)
#                                      and by the probe-log generator.
#                            response: HARDWARE-VERIFIED on the
#                                      EG25-G: status u2, num_ranges
#                                      u2, reserved u2, then the pairs at
#                                      offset 7 from the sub-command byte's
#                                      frame (6 from the body). The earlier
#                                      "num_ranges at offset 1" hypothesis
#                                      read ONE bogus descending pair out of
#                                      a 25-range reply.
#
#   sub 2 GET_BUILD_MASK     request:  HARDWARE-VERIFIED.
#   sub 3 GET_RT_MASK        response: Both share the mask-table shape below.
#                                      sub 2 is the build-time per-SSID
#                                      CAPABILITY table (invariant to the
#                                      runtime mask - byte-identical read at
#                                      runtime 0x00000000, 0xFFFFFFFF and
#                                      0x0000001F); sub 3 is the RUNTIME
#                                      table, i.e. what F3 is armed to now.
#                                      sub 3 is the readback a capture
#                                      needs so it can record the mask it
#                                      destroys.
#
# THERE IS NO ASYMMETRY IN SUB 4 - THAT WAS THE BUG.
# This file previously said the request carries ONE u32 for the whole range
# while the response carries ONE PER SSID, and called that "measured, not
# assumed". Only the RESPONSE half was measured (271 corpus frames); the
# request half was the unverified one, and it was wrong. Measured on live
# silicon: request and response share ONE struct - sub_cmd, first,
# last, status, then one u32 per SSID. Sending a single u32 for the range
# 30..35 set entry 30 correctly, entry 31 to out-of-buffer garbage, and left
# 32..35 untouched; six copies set all six.
#
# ⚠️ Note which side the corpus was on. The 271-frame response invariant
# `8 + 4 * (ssid_last - ssid_first + 1)` was right the whole time and is
# exactly this layout. The reading that had no frames behind it is the one
# that drifted - the standing argument for grading evidence per field.
#
# Sources of truth: diaggulp (`_enable_ext_msg_f3`,
# `_build_ext_msg_set_rt_mask`, `_build_ext_msg_query_ss_ranges`,
# `_parse_ext_msg_ss_ranges`).
meta:
  id: diag_ext_msg_config_0x7d
  title: DIAG - 0x7D EXT_MSG_CONFIG_F (the F3 runtime-mask arming)
  license: Apache-2.0
  endian: le
params:
  - id: is_response
    doc: |
      True for a modem -> host response, false for a host -> modem
      request. Selects which of the two same-offset readings applies.
    type: bool
seq:
  - id: opcode
    contents: [0x7d]
  - id: sub_cmd
    doc: |
      Selects the layout of everything after it. Unlike 0x73 there is no
      3-byte pad - the sub-command sits at frame offset 1.
    type: u1
    enum: ext_msg_config_sub_cmd
  - id: body
    doc: |
      Sub-command body. A substream, so an unmodelled sub-command or a
      longer-than-expected tail is ignored rather than fatal.
    size-eos: true
    type:
      switch-on: sub_cmd
      cases:
        'ext_msg_config_sub_cmd::query_ssid_ranges': query_ssid_ranges_body(is_response)
        'ext_msg_config_sub_cmd::get_build_mask': mask_table_body(is_response)
        'ext_msg_config_sub_cmd::get_rt_mask': mask_table_body(is_response)
        'ext_msg_config_sub_cmd::set_rt_mask': set_rt_mask_body(is_response)
        'ext_msg_config_sub_cmd::set_all_rt_masks': set_all_rt_masks_body
        _: opaque_body
types:
  query_ssid_ranges_body:
    doc: |
      Sub-command 1 - "which SSIDs does this build even have?". The SSID
      set is firmware-dependent, so this is the only reliable way to know
      what a SET_RT_MASK may target.

      The REQUEST is empty: the sub-command byte is the whole message.

      The RESPONSE is HARDWARE-VERIFIED on a live Quectel EG25-G
      (MDM9607, EG25GGBR07A08M2G) with the F3 plane silenced so the reply
      could not be truncated.

      ⛔ The previous shape here - `num_ranges` at body offset 0, pairs at 2 -
      was WRONG, and wrong in a way that reads as success: on the EG25-G's
      107-byte body it yields ONE pair, (25, 0), a range whose *last* is below
      its *first*, and silently discards the other 24. The corrected offsets
      are self-checking - `7 + 4 * 25 == 107` exactly, every pair ascends, and
      the values are plainly SSID-shaped (0..120, 500..506, 1000..1007 ...
      49152..49251; 647 SSIDs total).
    params:
      - id: is_response
        type: bool
    seq:
      - id: status
        doc: 0x0001 on the accepted read measured.
        type: u2
        if: is_response
      - id: num_ranges
        type: u2
        if: is_response
      - id: reserved
        doc: Zero in the measured reply.
        type: u2
        if: is_response
      - id: ranges
        type: ssid_range
        repeat: expr
        repeat-expr: num_ranges
        if: is_response

  ssid_range:
    doc: One advertised SSID block, inclusive at both ends.
    seq:
      - id: ssid_first
        type: u2
      - id: ssid_last
        type: u2

  mask_table_body:
    doc: |
      Sub-commands 2 and 3 - READ a per-SSID mask table. Same shape as
      sub-command 4, which is the structural point: one struct serves the
      read, the write and the write's echo.

      Sub 2 is the BUILD-TIME capability table (what levels this firmware
      image can emit at all); sub 3 is the RUNTIME table (what F3 is armed to
      right now). Hardware-verified on a live EG25-G.

      REQUEST: `sub_cmd, ssid_first, ssid_last` and nothing else - 5 bytes
      from the sub-command byte. ⚠️ A bare 1-byte request is legal and returns
      a header with NO array; that is a short REQUEST, not a truncated reply,
      and reading it as "the mask is 0" is the exact failure to
      prevent.

      RESPONSE sizing differs between the two, and only sub 2 honours the
      requested window:

        sub 3  fixed 495 bytes from the sub-command byte == 7 + 4 * 122,
               whatever range was asked for. `ssid_last` echoes the request.
        sub 2  7 + 4 * (min(ssid_last, 121) + 1). `ssid_last` reads a CONSTANT
               121 - the size of SSID range 0 (0..120) - NOT the array length.
               Reading it as a length is wrong in the dangerous direction: a
               1-entry reply still reports 121.

      ⚠️ Sub 2 is invariant to the runtime mask - byte-identical when read at
      runtime 0x00000000, 0xFFFFFFFF and 0x0000001F, while sub 3 moved. That
      is what makes it a *capability* table rather than a second view of the
      same state.
    params:
      - id: is_response
        type: bool
    seq:
      - id: ssid_first
        type: u2
      - id: ssid_last
        doc: |
          Sub 3: echoes the request. Sub 2 response: the constant 121. See the
          type doc - this is not an array length.
        type: u2
      - id: status
        doc: 0x0001 on every accepted read observed. Absent from a request.
        type: u2
        if: is_response
      - id: masks
        doc: |
          Response only. One u32 per ss_id, starting at offset 7 from the
          opcode byte. ⛔ NOT 9. The array origin is self-checking against the
          two measured reply lengths (495 == 7 + 4*122, 491 == 7 + 4*121), and
          a bounded SET_RT_MASK on ss_id N moves exactly the entry at 7 + 4*N.
          A 2-byte-off reading is INVISIBLE on the uniform byte-splat tables
          that SET_ALL produces - rotating a splat by 16 bits gives the splat
          back - and surfaces only on non-uniform masks, which is precisely how
          it survived as an "unexplained residual".
        type: u4
        repeat: eos
        if: is_response

  set_rt_mask_body:
    doc: |
      Sub-command 4 - arm F3 for one SSID range at a chosen severity,
      leaving every other subsystem dark. The bounded alternative to
      sub-command 5's all-or-nothing: on a chatty SDX72 the full
      F3 surface can dominate capture size.

      REQUEST and RESPONSE share ONE struct - the same header and the same
      per-SSID mask array. `is_response` is still a parameter because the
      `status` word means "0, I am asking" one way and "0x0001, accepted" the
      other, but no OFFSET moves. See the file header for why this file used
      to claim otherwise.
    params:
      - id: is_response
        type: bool
    seq:
      - id: ssid_first
        type: u2
      - id: ssid_last
        doc: Inclusive - hence the `+ 1` in `ssid_count`.
        type: u2
      - id: status
        doc: |
          Zero in a request; 0x0001 in all 271 corpus response frames, so its
          non-success values are unattested and this file does not invent an
          enum for them.
        type: u2
      - id: rt_masks
        doc: |
          One runtime severity mask per SSID in `[ssid_first, ssid_last]`, in
          BOTH directions. diaggulp builds a request's values from
          `_f3_level_mask` - the chosen MSG_LVL_* bit ORed with every
          more-severe bit, i.e. "this severity and above"; 0xFFFFFFFF is
          everything. Corpus response values cluster on 0x1E / 0x1F.

          ⚠️ Unlike sub-command 5, the value here is stored VERBATIM - no
          prefix-OR transform. Verified on ss_ids 3, 7, 10, 20 and the range
          30..35 by reading the table back with sub-command 3.
        type: u4
        repeat: expr
        repeat-expr: ssid_last - ssid_first + 1
    instances:
      ssid_count:
        doc: |
          SSIDs covered by the range - the `rt_masks` element count, and
          the reason a response is longer than its request whenever
          diaggulp's single-SSID convention (first == last) is not used.
        value: ssid_last - ssid_first + 1

  set_all_rt_masks_body:
    doc: |
      Sub-command 5 - set EVERY SSID's runtime mask in one shot. The blunt
      instrument `_enable_ext_msg_f3` uses, and the best-attested
      sub-command here: sent for real, and 12 corpus responses.

      Needs no `is_response`: request and response are the same 6 bytes,
      and the only field whose MEANING changes is documented in place.
    seq:
      - id: reserved_or_status
        doc: |
          Two reserved zero bytes in a request (diaggulp packs `<BxxI`),
          the status word in a response. Same offset either way - this
          single field is the clearest illustration of why direction has
          to be told to the parser rather than inferred.
        type: u2
      - id: rt_mask
        doc: |
          The runtime severity mask applied to every SSID.
          `_enable_ext_msg_f3` sends 0xFFFFFFFF - "emit your whole F3
          surface for this capture window".

          ⛔ THE RESPONSE ECHOES THE REQUEST, NOT WHAT WAS STORED. Measured on
          a live EG25-G (MDM9607), the firmware stores a CUMULATIVE PREFIX-OR
          over this field's little-endian bytes - `stored[i] = OR(req[0..i])`
          - so 0x12345678 arms 0x7E7E7E78 and 0xAABBCCDD arms 0xFFFFDDDD,
          while the reply echoes the requested u32 verbatim either way. Only
          0x00000000 and 0xFFFFFFFF are fixed points; every REDUCED mask
          silently arms MORE than asked. 16/16 rows, 7 of them stated as
          predictions before the arm. The only trustworthy reading is
          a sub-command 3 readback - see `mask_table_body`.
        type: u4

  opaque_body:
    doc: |
      Sub-commands this repo neither sends nor has observed. Structurally
      accounted for, deliberately not decoded - the sub-command space is
      large and inventing layouts for it would defeat the point of the
      per-sub-command evidence grading in the file header.
    seq:
      - id: raw
        size-eos: true
enums:
  ext_msg_config_sub_cmd:
    # Only the ones diaggulp can name from its own send path.
    # Kaitai renders an unlisted value as a bare number, which is the
    # honest treatment of the rest of the sub-command space.
    1: query_ssid_ranges
    2: get_build_mask
    3: get_rt_mask
    4: set_rt_mask
    5: set_all_rt_masks
