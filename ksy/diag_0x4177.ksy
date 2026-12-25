# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x4177 - LOG_WCDMA_STEP_1_EDITION_2. Layout only.
# Source of truth; do NOT hand-edit generated/.
#
# Per-version profile (docs/ksy-profile.md): one type per wire version
# behind `switch-on: version`, no pos: instances, every byte a named seq field.
# byte[0] selects one of FIVE stride-family layouts: a fixed header, then a
# list of fixed-stride elements to the end of the record.
#
#   ver   header  stride  silicon                       F3
#   0x01  24 B    5 B     MDM9625 (T77W595)             GROUND: WCDMA Step-1 peaks
#   0x05  29 B    6 B     MDM9x30 (MC7455), MDM9x35     ABSENT (LOG-only captures)
#                         (AirCard 791L)
#   0x07  34 B    7 B     MDM9207 (EG25-G, RC400L ...)  subsystem labeled, header silent
#   0x08  42 B    7 B     SDX20 (LM960), MDM9250, ...   subsystem labeled, header silent
#   0x0b  25 B    5 B     SDX55 / SDX62 / SDX65         subsystem labeled, header silent
#
# Byte map verified over the whole corpus by a corpus walk (241 captures,
# 518,097 records, 0 stride violations): every constant noted below holds on
# 100% of its version's records.
#
# HEADER SKELETON, shared by all five: lead bytes, a signed word (hdr_s16), a
# constant run, (v05/v07/v08) a 7 B variable run, a u16 word, 00 00, the family
# segment `2d 20 00 XX 00` (XX = 0x60 on v01/v05/v08, 0x47 on v07/v0b), and a
# u16 COUNT right before the elements: the number FOUND, so it equals the
# logged element count or exceeds it when the log cap (16; 32 on v0b) clips.
# On v01, F3 names the count (`num_peaks`, srchsched.c:3412 arg0) and the word
# (`freq_word`, fit to TUNE_TO_CHAN). On the other versions F3 names none of
# these bytes, so they carry structural / offset names (hdr_s16, hdr_word,
# hdr_count, hdr_var_raw, hdr_u16_at<N>); diaggrok v9 surfaces them raw under
# the same names.
#
# ELEMENTS, all versions: u16 position (< 20480, the Step-1 slot range), u16
# energy (descending), u8 flag (0/1), then a per-version zero pad (v05 1 B,
# v07/v08 2 B). That is v01's F3-grounded peak shape. An audit of this spec found
# diaggrok <= v8 lossy on three counts, all fixed in v9 and diffed here:
#   * v05 is a STRIDE code (6 B), not fixed 29 B: 11 AirCard 791L records with
#     elements were silently dropped (returned None).
#   * signal_quality is u16: element byte +3 is non-zero on 29 v07 and 174
#     v0b elements, which a u8 read truncated (0x012c read as 0x2c).
#   * v08 carries the flag at +4 (1 on 5,863 / 15,193 elements); diaggrok
#     discarded it as "4 bytes of zero padding".
# Element names stay diaggrok's (cells[].cell_id / signal_quality / flag) on
# v05/v07/v08/v0b until a same-silicon Step-1 F3 witness re-names them; v01
# keeps its F3-grounded peak names.
#
# Constant runs (lead, const_*, zero_*, segment, pads) are raw seq fields, not
# `contents:`: diaggrok reports a deviation as hdr_const_ok=False rather than
# rejecting the record, so a failing magic here would disagree with it for a
# non-layout reason. tests/test_diag_0x4177_per_version.py pins them.
#
# Record length: diaggrok returns None unless (len - header) % stride == 0. A
# record with a partial trailing element fails `repeat: eos` here.
meta:
  id: diag_0x4177
  title: DIAG log 0x4177 - WCDMA step-1 search, edition 2
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] Layer-1 version gate
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        0x05: v05
        0x07: v07
        0x08: v08
        0x0b: v0b
        _: unknown_version
types:
  v01:
    doc: 24 B header + 5 B Step-1 peaks (MDM9625), F3-grounded.
    seq:
      - id: lead_1             # [1] 0x00
        type: u1
      - id: hdr_i16_at2        # [2:4] signed, unnamed (-426..-19)
        type: s2
      - id: const_4_11         # [4:11] 00 02 00 fe 00 02 00
        size: 7
      - id: freq_word_prev     # [11:13] 0, or == freq_word
        type: u2
      - id: freq_word          # [13:15] carrier DL frequency, ~131.43 kHz/LSB (raw)
        type: u2
      - id: zero_15            # [15:17] 00 00
        type: u2
      - id: segment            # [17:22] 2d 20 00 60 00
        size: 5
      - id: num_peaks          # [22:24] peaks FOUND; logged = min(num_peaks, 16)
        type: u2
      - id: peaks
        type: step1_peak
        repeat: eos
  v05:
    doc: 29 B header + 6 B elements (MDM9x30 / MDM9x35).
    seq:
      - id: lead               # [1:3] 01 01
        size: 2
      - id: core               # [3:29]
        type: core_a
      - id: cells
        type: cell6
        repeat: eos
  v07:
    doc: 34 B header + 7 B elements (MDM9207).
    seq:
      - id: lead               # [1:4] 01 01 01
        size: 3
      - id: core               # [4:30]
        type: core_a
      - id: const_tail         # [30:34] 00 00 68 01
        size: 4
      - id: cells
        type: cell7
        repeat: eos
  v08:
    doc: 42 B header + 7 B elements (SDX20 / MDM9250 / MDM9x40 / EM060K).
    seq:
      - id: lead               # [1:4] 00 01 01
        size: 3
      - id: core               # [4:30]
        type: core_a
      - id: const_tail         # [30:34] 00 00 68 01
        size: 4
      - id: hdr_u16_at34       # [34:36] variable u16, unnamed
        type: u2
      - id: const_ff           # [36:42] ff ff ff ff ff ff
        size: 6
      - id: cells
        type: cell7
        repeat: eos
  v0b:
    doc: 25 B header + 5 B elements (SDX55 / SDX62 / SDX65).
    seq:
      - id: lead               # [1:3] 01 01
        size: 2
      - id: hdr_s16            # [3:5] signed word
        type: s2
      - id: const_run          # [5:8] 00 02 00
        size: 3
      - id: hdr_u16_at8        # [8:10] variable u16 (v01's freq_word_prev position)
        type: u2
      - id: hdr_word           # [10:12] variable u16 (v01's freq_word position; F3-silent here)
        type: u2
      - id: zero_pair          # [12:14] 00 00
        type: u2
      - id: segment            # [14:19] 2d 20 00 47 00
        size: 5
      - id: hdr_count          # [19:21] == logged element count (0..32), corpus-wide
        type: u2
      - id: const_tail         # [21:23] 68 01
        size: 2
      - id: hdr_u16_at23       # [23:25] variable u16, unnamed
        type: u2
      - id: cells
        type: cell5
        repeat: eos
  core_a:
    doc: The 26 B header core v05 / v07 / v08 share, after their lead bytes.
    seq:
      - id: hdr_s16            # +0 signed word
        type: s2
      - id: const_run          # +2 00 02 00 02 00 02
        size: 6
      - id: hdr_var_raw        # +8 7 B variable run, unnamed
        size: 7
      - id: hdr_word           # +15 variable u16 (v01's freq_word position; F3-silent here)
        type: u2
      - id: zero_pair          # +17 00 00
        type: u2
      - id: segment            # +19 2d 20 00 XX 00
        size: 5
      - id: hdr_count          # +24 elements FOUND (>= logged; cap 16)
        type: u2
  step1_peak:
    seq:
      - id: peak_pos_cx8       # slot-relative position, chip x8 (< 20480)
        type: u2
      - id: peak_energy        # descending within a record
        type: u2
      - id: flag               # 0 / 1
        type: u1
  cell5:
    seq:
      - id: cell_id            # u16 position (< 20480)
        type: u2
      - id: signal_quality     # u16 energy (descending); > 255 on 174 corpus elements
        type: u2
      - id: flag               # 0 / 1
        type: u1
  cell6:
    seq:
      - id: cell_id
        type: u2
      - id: signal_quality
        type: u2
      - id: flag
        type: u1
      - id: pad_5              # 0x00
        type: u1
  cell7:
    seq:
      - id: cell_id
        type: u2
      - id: signal_quality
        type: u2
      - id: flag
        type: u1
      - id: pad_5_6            # 00 00
        type: u2
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 3}
  0x05: {f3: bound, verdict: absent, fixtures: 4}
  0x07: {f3: bound, verdict: ground, fixtures: 3}
  0x08: {f3: bound, verdict: ground, fixtures: 5}
  0x0b: {f3: bound, verdict: ground, fixtures: 3}
