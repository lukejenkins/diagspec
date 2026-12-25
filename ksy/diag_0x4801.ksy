# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x4801 - LOG_WCDMA_RRC_ACQ_SUMMARY_INFORMATION.
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# The WCDMA RRC acquisition summary: one record lists the acquisition attempts
# of a WCDMA frequency scan, one 13-byte slot each (the DL UARFCN tried and the
# Rx AGC measured there). Until diaggrok parser v7 this code was read as an LTE
# cell-search log; equipment id 4, the 0x60 EVENT_WCDMA_RRCCSP_SCAN_START that
# precedes every record, and two F3 sites that label the channel (wChan) and
# the power (ACQ_CNF rxagc) byte-for-byte all say WCDMA.
#
# byte[0] `version` is the Layer-1 gate: 0x01 on all 23,984 corpus records
# (306 captures). One wire version, one type (`v01`); any other version parses
# as `unknown_version` and keeps its bytes, where diaggrok declines.
#
# v01: byte[1] `num_entries` (1..25) then `num_entries` 13-byte slots, then the
# rest of the fixed 327-byte buffer as `unused_slots`. Past `num_entries` the
# buffer holds uninitialized memory (0xDEADDE fill, pointer-like words, not on
# the 13-byte stride), so it is one raw run, not 25 - n slots. Every byte of the
# record is a sequential field; the concatenation equals the payload.
#
# RAW_FIELDS (7): version, body.num_entries (diaggrok `slots_declared`), and per
# slot body.entries[].{uarfcn, flags, b7_raw, rssi, tail_marker}. diaggrok v7
# keeps every declared slot in wire order, so the two lists align 1:1. (v6
# dropped slots whose byte 7 read 0 as "no cell found", which made a per-slot
# diff impossible and discarded real data; F3 refutes that meaning.)
#
# ENRICHMENT PUNT (out of the diff): diaggrok's `umts_band` is a TS 25.101 DL
# table lookup on `uarfcn`; `truncated` / `empty_reason` / `slots_walked` are
# derived. The reserved runs (`reserved_2`, `reserved_6`, `reserved_10`) are
# CONST 0x00 corpus-wide and not exposed by diaggrok, so
# tests/test_diag_0x4801_per_version.py pins them instead. `unused_slots` is
# heap residue, not a field of the record.
#
# Fixtures: 9 real records (diaggrok's wcdma_4801_*.bin test data) across
# SDX20 (LM960), SDX55 (SIM8202G-M2, FX2000), SDX65 (EM9291), MDM9250 (MC7411)
# and an SC200E: both `flags` sentinels, all four `tail_marker` values, b7_raw
# 0 and 1, and two short records whose `unused_slots` is non-zero.
meta:
  id: diag_0x4801
  title: DIAG log 0x4801 - WCDMA RRC acquisition summary
  license: Apache-2.0
  endian: le
seq:
  - id: version                 # [0] u8 Layer-1 gate, corpus-invariant 0x01
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        _: unknown_version
types:
  v01:
    seq:
      - id: num_entries         # [1] u8 slots declared (1..25 observed)
        type: u1
      - id: entries
        type: acq_slot
        repeat: expr
        repeat-expr: num_entries
      - id: unused_slots        # rest of the 327-byte buffer: heap residue
        size-eos: true
  acq_slot:
    # One acquisition attempt, 13 bytes.
    seq:
      - id: uarfcn              # [0:2] u16 DL UARFCN tried (F3 wChan)
        type: u2
      - id: reserved_2          # [2:4] u16 CONST 0x0000
        type: u2
      - id: flags               # [4:6] u16 chipset-family sentinel
                                #       (0x0000 SDX20/MDM9250, 0x0fff SDX55+)
        type: u2
      - id: reserved_6          # [6] u8 CONST 0x00
        type: u1
      - id: b7_raw              # [7] u8 0/1, F3-silent (formerly read as
                                #     cell_found; 1 on failed acquisitions)
        type: u1
      - id: rssi                # [8:10] s16 dBm, acquisition Rx AGC
                                #        (F3 ACQ_CNF rxagc)
        type: s2
      - id: reserved_10         # [10:12] u16 CONST 0x0000
        type: u2
      - id: tail_marker         # [12] u8 search-type marker (bijective with
                                #      the F3 ACQ REQ Srch_Type)
        type: u1
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 9}
