# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x506C - LOG_GSM_L1_BURST_METRICS. Layout only.
# Source of truth; do NOT hand-edit generated/.
#
# Serving-cell GSM burst metrics, the legacy twin of 0x506A: one record per
# received idle-mode CCCH/BCCH block, up to four downlink bursts. VERSION-LESS
# (diaggrok version_less=True): byte[0] is `header_byte0`, 0x03 on 763/763
# corpus records
# (10 captures: EG25-G MDM9207 on 30.201 and A0.301, an EC25 drive, and the
# MC7700 MDM9200), every record 93 B. One layout, so the root is FLAT (the
# profile's single-layout form, as 0x1480 / 0x1d20): header_byte0, then FOUR fixed
# 23-byte burst slots (`repeat: expr`, 4), then `trailing`. There is no
# version to switch on; a future firmware that changes the layout is caught by
# diaggrok's 93 B size gate and by `trailing` / a short-read error here.
#
# The burst slot is the first 23 B of a 0x506A 37 B slot (same field order,
# byte-equal on 1329/1329 co-emitted bursts). Byte map: 1 + 4 x 23 = 93.
#
# RAW_FIELDS (11) = header_byte0, and slot 0's ten raw wire fields
# (slots[0].<field>, against diaggrok's bursts[0].<field>). diaggrok's
# `bursts` list DROPS all-zero slots (a filter), so no list path reaches slots
# 1-3. Slot 0 is always used (num_bursts >= 1 is a field invariant, slots fill
# gap-free 763/763), so bursts[0] is slot 0 by position; if that ever breaks,
# the index fails the diff loudly. Slots 1-3 are cross-checked slot by slot
# (via each burst's `slot` index) in tests/test_diag_0x506c_per_version.py,
# which also pins the unused slots all-zero.
#
# ENRICHMENT (out of RAW_FIELDS): arfcn / band / band_name (the 0x5065 packed
# word split; arfcn_raw is in the diff), rx_power_dbm (= rx_power_dbm_x16 /
# 16), slot (a list index), num_bursts (a count of non-empty slots),
# payload_size.
#
# Grounding: F3 0x79 labels frame_number (l1_sc_irat 'SC
# leave_idle Fn' = last FN +1/+2, 75/85) and rx_power_dbm_x16 (GARB->CXM
# 'DL=<n>dBm10' within 1 dB 336/341; 'sc_pwr'). F3 is silent on word_12,
# word_14, word_16, word_18 and word_20, which carry neutral offset names (no
# evidence names them), and on header_byte0 (kept raw). gain_range_index is
# named from the firmware fill routine (see 0x506A, whose first 23 slot bytes
# are this slot). 0x60 events: absent on all
# 10 bearing captures.
#
# Reviewed against diaggrok v4. v4 renamed fields only: channel is
# header_byte0, the five receiver words at +12..+21 are named by offset, and
# gain_range_index replaces a name no evidence gave. This spec already carried
# the neutral names, so no layout or field moved and regen writes no
# generated/ change. Corpus unchanged (763 records, all 93 B, byte 0 = 0x03).
# F3 re-read: 4,138 GSM L1 lines on one bearing capture, the labelled ones
# present, none naming +12..+21 or byte 0.
meta:
  id: diag_0x506c
  title: DIAG log 0x506C - GSM L1 burst metrics
  license: Apache-2.0
  endian: le
seq:
  - id: header_byte0          # [0] u8 0x03 on 763/763; NOT a version (no label, raw)
    type: u1
  - id: slots            # [1:93] four fixed slots; an all-zero slot is unused
    type: burst_slot
    repeat: expr
    repeat-expr: 4
  - id: trailing         # empty on every committed fixture; surplus stays visible
    size-eos: true
types:
  burst_slot:
    doc: 23 B serving-cell burst (diaggrok _SLOT_FMT '<IHIhhhhhHB').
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
      - id: word_18           # [+18] s16, no label; -8..16, mostly multiples of 4
        type: s2
      - id: word_20           # [+20] u16, no label; 148-27212
        type: u2
      - id: gain_range_index  # [+22] u8 1 (MC7700 only) / 2 / 3: range index of the receive-gain entry (firmware fill routine)
        type: u1
