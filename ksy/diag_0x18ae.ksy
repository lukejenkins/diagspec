# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x18AE - LOG_GNSS_GLOBAL_TIME_SERVICES_EVENTS, GNSS Global Time
# Services (GTS) events. Layout only. Source of truth; do NOT hand-edit
# generated/.
#
# Per-version profile (docs/ksy-profile.md): byte[0] `version` selects a layout
# regime, and inside every regime byte[1] `event` (the GTS event type, stable
# across silicon - the SIZE is not) selects the body:
#
#   * 0x04 / 0x05 -> v04_v05 (SDX20, SDX24, MDM9x40, MDM9250; v05 is the
#     MDM9250 C-V2X twin of v04): event 0x04 = timer_compact (15 B), event
#     0x01 = slot_array (432 B: 26 B header + 20 x 20 B slots + 6 B trailer),
#     event 0x08 = gettic (15 B).
#   * 0x06 -> v06 (MDM9150 16 B dominant; SDX55 3 / 11 / 75 B): event 0x04 =
#     timer16 (16 B), event 0x09 = gts_time (75 B).
#   * 0x07 -> v07 (MDM9205, Quectel BG95-M1 01.006.01.006; 2 captures, 180
#     records): event 0x08 = gettic (15 B), event 0x0c body-less (2 B, kept
#     in opaque_event with an empty rest).
#   * 0x08 -> v08 (SDX62 / SDX72): event 0x09 = gts_time (75 B).
#   * 0x09 -> v09 (SDX72 Inseego FX4200, HLA-2.27.1): event 0x09 =
#     gts_time_v09 (85 B) = the 75 B gts_time record as a 73 B sized substream
#     at [2:75], then raw_75_85. The v08 offsets carry over unchanged (F3:
#     gts.c:1684 ClientUp W/Ms/Tsrc/B/Tu 708/708, gts_log.c:2438 TimeBuff +FC
#     43/43); this firmware never fires GetGtsTime. [75:85] is F3-silent and
#     zero except rare live runs, so it stays raw (diaggrok gts_raw_75_85).
#     Sizing the substream makes gts_time's size-eos raw_52_75 end at [75]
#     exactly as diaggrok splits it, instead of absorbing the tail.
#   * every other event of a modelled version -> opaque_event (bytes kept);
#     every other version -> unknown_version (bytes kept).
#
# gettic is ONE shared type too: event 0x08 is the DPO GetTic record on v04,
# v05 and v07 alike, `<ver> 08 01 <tic u32> <ms u32> <u32>`. The firmware's
# own `mc_tick.c DPO11: GetTic %lu %lu %lu` print renders [7:11], [11:15],
# [3:7] in that order and equals the record on every field (BG95-M1 v07 45/45,
# MC7411 v04 92/92; diaggrok v14 gettic_*). [3:7] is that tic count, which is
# why diaggrok v15 no longer slices it into sfn_counter / sched_data.
#
# gts_time is ONE shared type: an audit of this spec found that v06
# event 0x09 on SDX55 carries the v08 GTS time record - its gps_week/gps_msec
# decode to the M2000 capture's own wall-clock stamp to the second, and on a
# FN980 its 129 records pair 1:1, same DIAG tick, with gts.c GetGtsTime prints.
# Seven of its fields are F3-confirmed byte-exact on v08 (gts.c:6842).
#
# The 8 bytes after the event header (v04/v05 [3:11], v06 timer16 [4:12]) are
# ONE u64 timer, `timer_19m2`: measured at exactly 19.200 MHz against the DIAG
# record clock on three chipsets, including an EM7511 run that carries across
# 2^32 into byte [7] - the USTMR clock of v08's F3-confirmed `ustmr`. diaggrok
# <= v10 read only its low u32 (sfn_counter / sched_data / v6_value are
# bit-slices of that word) and discarded the live high bytes.
#
# EVERY BYTE IS A NAMED SEQ FIELD. The runs diaggrok <= v10 discarded and v11
# now surfaces raw (F3 names none of them): the 432 B header after the timer
# (hdr_rest_raw [11:26]) and trailer ([426:432]); each slot's reserved runs
# (rel 3:12, 17:20; ~1% non-zero); gts_time's [2:6], [25], [34], [43],
# [48:52] and [52:75] ([67:75] live on SDX55). Bytes that are constant across
# the corpus walk (b2 = 0x01 on v04/v05; v06 timer16 [2]=0x00, [3]=0x01; the
# zero tails) are modelled for offset and pinned by
# tests/test_diag_0x18ae_per_version.py.
#
# ENRICHMENT / DIFF SEAM: sfn_counter, sched_data, v6_value and compact_status
# are diaggrok bit-slices / straddling reads of seq fields here (derived, out
# of RAW_FIELDS, their composition pinned by the per-version test). The slot
# array is out of the diff because diaggrok drops all-zero slots (a filter, not
# layout); the per-version test cross-checks every populated slot.
#
# Length gate: diaggrok declines a payload shorter than its (version, event)
# attested size (_EVENT_SIZES); here a short record is a parse error and a long
# one keeps its surplus in the type's last raw field.
meta:
  id: diag_0x18ae
  title: DIAG log 0x18AE - GNSS Global Time Services events
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x04/0x05 / 0x06 / 0x07 / 0x08 / 0x09
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x04: v04_v05
        0x05: v04_v05
        0x06: v06
        0x07: v07
        0x08: v08
        0x09: v09
        _: unknown_version
types:
  v04_v05:
    doc: SDX20 / SDX24 / MDM9x40 (v04) and MDM9250 (v05) GTS events.
    seq:
      - id: event        # [1] GTS event type
        type: u1
      - id: ev
        type:
          switch-on: event
          cases:
            0x04: timer_compact
            0x01: slot_array
            0x08: gettic
            _: opaque_event
  v06:
    doc: MDM9150 (16 B dominant) and SDX55 GTS events.
    seq:
      - id: event        # [1] GTS event type
        type: u1
      - id: ev
        type:
          switch-on: event
          cases:
            0x04: timer16
            0x09: gts_time
            _: opaque_event
  v07:
    doc: MDM9205 (Quectel BG95-M1) GTS events; event 0x0c (2 B) kept whole.
    seq:
      - id: event        # [1] GTS event type
        type: u1
      - id: ev
        type:
          switch-on: event
          cases:
            0x08: gettic
            _: opaque_event
  v08:
    doc: SDX62 / SDX72 GTS events.
    seq:
      - id: event        # [1] GTS event type
        type: u1
      - id: ev
        type:
          switch-on: event
          cases:
            0x09: gts_time
            _: opaque_event
  v09:
    doc: SDX72 Inseego FX4200 GTS events (events 0x01/0x0c/0x0e/0x0f/0x10/0x12/0x14 kept whole).
    seq:
      - id: event        # [1] GTS event type
        type: u1
      - id: ev
        type:
          switch-on: event
          cases:
            0x09: gts_time_v09
            _: opaque_event
  gts_time_v09:
    doc: v09 event 0x09, 85 B - the v06/v08 75 B GTS time record plus 10 bytes.
    seq:
      - id: rec            # [2:75] gts_time exactly; its raw_52_75 ends at [75]
        type: gts_time
        size: 73
      - id: raw_75_85      # [75:85] F3-silent, rare live runs (diaggrok gts_raw_75_85); surplus kept
        size-eos: true
  timer_compact:
    doc: v04/v05 event 0x04, 15 B.
    seq:
      - id: b2             # [2] 0x01 on every walked record
        type: u1
      - id: timer_19m2     # [3:11] u64 19.2 MHz timer (diaggrok timer_19m2)
        type: u8
      - id: tail           # [11:15] zero on every walked record; surplus stays visible
        size-eos: true
  gettic:
    doc: v04/v05/v07 event 0x08, 15 B - the DPO GetTic record (mc_tick.c DPO11).
    seq:
      - id: b2             # [2] 0x01 on every walked record
        type: u1
      - id: gettic_tic     # [3:7]   GetTic arg 3; steps 32.764 per ms of gettic_ms
        type: u4
      - id: gettic_ms      # [7:11]  GetTic arg 1; GNSS FCount-domain ms
        type: u4
      - id: gettic_u32_11  # [11:15] GetTic arg 2; unnamed, raw
        type: u4
      - id: tail           # [15:]   empty on every walked record; surplus stays visible
        size-eos: true
  slot_array:
    doc: v04/v05 event 0x01, 432 B GTS time-tag buffer (not per-cell measurements).
    seq:
      - id: b2             # [2] 0x01 on every walked record
        type: u1
      - id: timer_19m2     # [3:11] u64 19.2 MHz timer
        type: u8
      - id: hdr_rest_raw   # [11:26] live, unnamed by F3 (diaggrok full_hdr_raw)
        size: 15
      - id: slots          # [26:426] 20 x 20 B (diaggrok full_entries, zero slots dropped)
        type: slot
        repeat: expr
        repeat-expr: 20
      - id: trailer_raw    # [426:432] live [428:431] (diaggrok full_trailer_raw); surplus kept
        size-eos: true
  slot:
    seq:
      - id: field0_u8      # rel 0
        type: u1
      - id: counter_a      # rel 1:3, +75 per populated slot
        type: u2
      - id: rsv_3_12       # rel 3:12, ~1% non-zero (diaggrok rsv_3_12)
        size: 9
      - id: index_u16      # rel 12:14
        type: u2
      - id: counter_b      # rel 14:16, +2 per slot, continuous across records
        type: u2
      - id: marker         # rel 16, non-zero on the terminator slot
        type: u1
      - id: rsv_17_20      # rel 17:20, ~1% non-zero (diaggrok rsv_17_20)
        size: 3
  timer16:
    doc: v06 event 0x04, 16 B (MDM9150).
    seq:
      - id: b2             # [2] 0x00 on every walked record
        type: u1
      - id: b3             # [3] 0x01 on every walked record
        type: u1
      - id: timer_19m2     # [4:12] u64 19.2 MHz timer (diaggrok v6_value = low word)
        type: u8
      - id: tail           # [12:16] zero on every walked record; surplus stays visible
        size-eos: true
  gts_time:
    doc: v06 / v08 event 0x09, 75 B GTS time record (gts.c GetGtsTime).
    seq:
      - id: raw_2_6        # [2:6] [2] 2 on v06 / 0 on v08; [5] 0 on the no-valid-time form
        size: 4
      - id: gts_time_src   # [6]     F3 "Tsrc"
        type: u1
      - id: gps_week       # [7:9]   F3 "W"
        type: u2
      - id: gps_msec       # [9:13]  F3 "Ms"
        type: u4
      - id: clock_bias_s   # [13:17] F3 "B" (f32 seconds)
        type: f4
      - id: time_unc_s     # [17:25] F3 "Tu" (f64 seconds)
        type: f8
      - id: raw_25         # [25] constant 0x01 where F3 exists (not claimed as P)
        type: u1
      - id: ustmr          # [26:34] F3 "U"
        type: u8
      - id: raw_34         # [34] live, high nibble only observed
        type: u1
      - id: raw_u32_35     # [35:39] live, named by no F3 site (diaggrok v8_raw_u32_35); [38] is its top byte
        type: u4
      - id: fcount        # [39:43] F3 "FC" frame count
        type: u4
      - id: raw_43         # [43] constant 0x01 where F3 exists (not claimed as FC flag)
        type: u1
      - id: raw_i32_44     # [44:48] live, named by no F3 site (diaggrok v8_raw_i32_44)
        type: s4
      - id: raw_u32_48     # [48:52] 0..4 observed
        type: u4
      - id: raw_52_75      # [52:75] [67:75] live on SDX55; surplus kept
        size-eos: true
  opaque_event:
    doc: An event this spec does not model; the body is kept whole.
    seq:
      - id: rest
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x04: {f3: bound, verdict: ground, fixtures: 4}
  0x05: {f3: bound, verdict: ground, fixtures: 2}
  0x06: {f3: bound, verdict: ground, fixtures: 4}
  0x07: {f3: bound, verdict: ground, fixtures: 2}
  0x08: {f3: bound, verdict: ground, fixtures: 4}
  0x09: {f3: bound, verdict: ground, fixtures: 4}
