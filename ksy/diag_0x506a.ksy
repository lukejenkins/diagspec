# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x506A - LOG_GSM_L1_NEW_BURST_METRICS. Layout only.
# Source of truth; do NOT hand-edit generated/.
#
# Serving-cell GSM burst metrics: one record per received idle-mode CCCH/BCCH
# block, up to four downlink bursts. byte[0] `version` is the Layer-1 gate:
# 0x04 on 675/675 corpus records (9 captures: EG25-G MDM9207 on firmware 30.201
# and A0.301, plus an EC25 drive), every record 150 B. The layout is a 1-byte
# header (header_byte1, 0x03 on 675/675) and FOUR fixed 37-byte burst slots
# (`repeat: expr`, 4). Slots fill from slot 0 with no gaps (675/675); an unused
# slot is all-zero. A single wire version, kept in the switch shape so a
# future firmware's version lands in `unknown_version` with its bytes intact
# instead of mis-parsing as v04.
#
# RAW_FIELDS (18) = version, body.header_byte1, and slot 0's sixteen raw wire
# fields (body.slots[0].<field>, against diaggrok's bursts[0].<field>).
# diaggrok's `bursts` list DROPS all-zero slots (a filter), so no list path
# reaches slots 1-3. Slot 0 is always used (num_bursts >= 1 is a field
# invariant, gap-free 675/675), so bursts[0] is slot 0 by position; if that
# ever breaks, the index fails the diff loudly. Slots 1-3 are cross-checked
# slot by slot (via each burst's `slot` index) in tests/test_diag_0x506a_per_
# version.py, which also pins the unused slots all-zero.
#
# ENRICHMENT (out of RAW_FIELDS): arfcn / band / band_name (the 0x5065 packed
# word split, arfcn_raw is in the diff), rx_power_dbm (= rx_power_dbm_x16 / 16),
# slot (a list index), num_bursts (a count of non-empty slots), payload_size.
#
# Grounding: F3 0x79 labels frame_number (l1_sc_irat 'SC leave_idle Fn' = last FN
# +1/+2) and rx_power_dbm_x16 (GARB->CXM 'DL=<n>dBm10', 'sc_pwr'). F3 is silent
# on word_12, word_14, word_16, word_18 and word_20 (neutral offset names: no
# evidence names them) and on header_byte1, field_23, word_24, field_28,
# tail_raw (kept raw). 0x60 events: absent on all 10 bearing sidecars.
#
# Reviewed against diaggrok v5. v5 renamed fields only: the five
# receiver words at +12..+21 are named by offset, gain_range_index and
# field_26 replace names no evidence gave. This spec already carried the
# neutral names, so no layout or field moved and regen writes no generated/
# change. Corpus unchanged (675 records, v0x04 only). F3 re-read: 1,895 GSM L1
# lines on one bearing capture, the labelled ones present, none naming
# +12..+21.
meta:
  id: diag_0x506a
  title: DIAG log 0x506A - GSM L1 new burst metrics
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x04 (150 B)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x04: v04
        _: unknown_version
types:
  v04:
    doc: 150 B record (version byte + 1 B header + 4 x 37 B burst slots).
    seq:
      - id: header_byte1      # [1] 0x03 on 675/675; no label, kept raw
        type: u1
      - id: slots             # [2:150] four fixed slots; an all-zero slot is unused
        type: burst_slot
        repeat: expr
        repeat-expr: 4
      - id: trailing          # empty on every committed fixture; surplus stays visible
        size-eos: true
  burst_slot:
    doc: 37 B serving-cell burst (diaggrok _SLOT_FMT '<IHIhhhhhHBBHBBB' + 8 B tail).
    seq:
      - id: frame_number      # [+0] u32 GSM TDMA FN (< 2715648)
        type: u4
      - id: arfcn_raw         # [+4] u16 bits 0-11 ARFCN, bits 12-15 band (enrichment split)
        type: u2
      - id: rssi              # [+6] u32 linear energy
        type: u4
      - id: rx_power_dbm_x16  # [+10] s16 received power, dBm x 16
        type: s2
      - id: word_12           # [+12] s16, no label (F3-silent)
        type: s2
      - id: word_14           # [+14] s16, no label (F3-silent)
        type: s2
      - id: word_16           # [+16] s16, no label; clamped to [-200, 200]
        type: s2
      - id: word_18           # [+18] s16, no label; mostly multiples of 4
        type: s2
      - id: word_20           # [+20] u16, no label; 148-27212
        type: u2
      - id: gain_range_index  # [+22] u8 2 / 3: range index of the receive-gain entry used for rx_power (firmware fill routine)
        type: u1
      - id: field_23          # [+23] u8 0 / 1 / 2: two flag bits of the metrics buffer, meaning not known
        type: u1
      - id: word_24           # [+24] u16: low word of ONE firmware u32 at +24..+27 (= word_20 * 384 within one word_20 step, 1329/1329)
        type: u2
      - id: field_26          # [+26] u8: third byte of that u32; tracks word_20 / 170.67 within +1
        type: u1
      - id: reserved          # [+27] u8: top byte of that u32; 0 on 1329/1329 bursts
        type: u1
      - id: field_28          # [+28] u8 0 / 1: one byte of a metrics-buffer word, meaning not known
        type: u1
      - id: tail_raw          # [+29:+37] 8 B, 0 on 1329/1329 bursts. Firmware: +29 u8, +30 i16, +32 u32 (constant 0), +36 u8
        size: 8
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x04: {f3: bound, verdict: ground, fixtures: 4}
