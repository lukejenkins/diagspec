# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x506C - LOG_GSM_L1_BURST_METRICS. Layout only.
# Source of truth; do NOT hand-edit generated/.
#
# Serving-cell GSM burst metrics, the legacy twin of 0x506A: one record per
# received idle-mode CCCH/BCCH block, up to four downlink bursts. VERSION-LESS
# (diaggrok version_less=True): byte[0] is the `channel` byte of the SRLabs
# diag-parser gsm_l1_burst_metrics struct, 0x03 on 763/763 corpus records
# (10 captures: EG25-G MDM9207 on 30.201 and A0.301, an EC25 drive, and the
# MC7700 MDM9200), every record 93 B. One layout, so the root is FLAT (the
# profile's single-layout form, as 0x1480 / 0x1d20): channel, then FOUR fixed
# 23-byte burst slots (`repeat: expr`, 4), then `trailing`. There is no
# version to switch on; a future firmware that changes the layout is caught by
# diaggrok's 93 B size gate and by `trailing` / a short-read error here.
#
# The burst slot is the first 23 B of a 0x506A 37 B slot (same field order,
# byte-equal on 1329/1329 co-emitted bursts). Byte map: 1 + 4 x 23 = 93.
#
# RAW_FIELDS (11) = channel, and slot 0's ten raw wire fields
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
# Grounding: SCAT (output only) matches arfcn/band/rssi/rx_power on 1165/1165
# lines (MC7700 235/235); F3 0x79 labels frame_number (l1_sc_irat 'SC
# leave_idle Fn' = last FN +1/+2, 75/85) and rx_power_dbm_x16 (GARB->CXM
# 'DL=<n>dBm10' within 1 dB 336/341; 'sc_pwr'). F3 is silent on dc_offset_i/q,
# freq_offset, timing_offset, snr, gain_state (CANDIDATE names from the
# diag-parser struct) and on channel (kept raw). 0x60 events: absent on all
# 10 bearing captures.
meta:
  id: diag_0x506c
  title: DIAG log 0x506C - GSM L1 burst metrics
  license: Apache-2.0
  endian: le
seq:
  - id: channel          # [0] u8 0x03 on 763/763; NOT a version (no label, raw)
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
      - id: rssi              # [+6] u32 linear energy (SCAT RSSI)
        type: u4
      - id: rx_power_dbm_x16  # [+10] s16 received power, dBm x 16 (SCAT RxPwr)
        type: s2
      - id: dc_offset_i       # [+12] s16 CANDIDATE, F3-silent
        type: s2
      - id: dc_offset_q       # [+14] s16 CANDIDATE, F3-silent
        type: s2
      - id: freq_offset       # [+16] s16 CANDIDATE, clamped to [-200, 200]
        type: s2
      - id: timing_offset     # [+18] s16 CANDIDATE, -8..16, mostly multiples of 4
        type: s2
      - id: snr               # [+20] u16 CANDIDATE, 148-27212
        type: u2
      - id: gain_state        # [+22] u8 CANDIDATE, 1 (MC7700 only) / 2 / 3
        type: u1
