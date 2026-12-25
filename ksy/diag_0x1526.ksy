# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1526 - LOG_GNSS_NAV_MEAS_VALIDITY, per-satellite GNSS
# measurement-engine record. Layout only. Source of truth; do
# NOT hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: one type per wire version
# behind `switch-on: version`, no pos: instances. byte[0] `version` selects one
# of TWO fixed-size layouts sharing this log code:
#
#   * version=0x02 -> 54 B modern SDX-class record (3.19M records / 33 chipsets).
#   * version=0x01 -> 44 B legacy MDM9200 (Sierra MC7700) sibling: same
#     per-SV measurement semantics, a 20 B middle region instead of v02's 16 B
#     aux + clock words, C/N0 quartet at the tail [28:44].
#
# Both versions are registered Variants (the equivalence registry), each diffing its
# own field set through `body.<name>`; the v01 branch that the old flat spec
# modelled but never diffed is now in the three-way diff. Any other
# version lands in `unknown_version` with its bytes kept (diaggrok declines it).
#
# EVERY BYTE IS A NAMED SEQ FIELD. The old flat spec read the diaggrok-exposed
# scalars as `pos:` instances and modelled nothing else, so v02's `aux_b2_raw`
# (b2) and `aux_b8_23_raw` (b8-23) - which diaggrok v8 surfaces raw because
# MDM9x07-class silicon populates them - were never in the diff. They are now.
# On v01 the same discipline found a real gap (the ⭐ rule: a layout exists to improve the diaggrok parser): the
# 20 B middle region b8-27 carries live bytes on the committed MC7700 fixtures
# (b22-25 vary) and `Diag0x1526V01` discarded it. diaggrok v9 surfaces it as
# `aux_b8_27_raw`; it is in the v01 diff. `reserved_2` (v01, 0x00 on all
# 11,198 records), `reserved_26` / `reserved_30` (v02, 0x0000 corpus-wide) are
# modelled for offset and pinned zero by tests/test_diag_0x1526_per_version.py.
#
# rcvr_time (48-bit receiver clock, Q16 ms): diffed as its TWO native wire words
# - a u32 low word @32 (rcvr_time_lo) and a u16 high word @36 (rcvr_time_hi).
# diaggrok's rcvr_time_ticks = (hi<<32)|lo is the derived composition, out of the
# raw diff (like rcvr_time_ms); diaggrok exposes matching rcvr_time_lo/hi raw-word
# properties. A composed 48-bit `value:` instance was tried first but ksc 0.10
# types any arithmetic value instance int32_t (only a pure typed-field SELECTION
# keeps width), truncating the top 16 bits in the C++ leg; the two exact
# word-reads carry the same information (and the profile's width rule refuses
# the composition for the same reason).
#
# ENRICHMENT / DIFF SEAM - the C/N0 quartet (cn0_dbhz, cn0_adj_dbhz, and the
# rare 2nd-signal pair) is a raw f32 in the layout, but diaggrok surfaces the
# all-zero bit pattern as None ("SV in view but unmeasured this epoch" sentinel,
# `_opt_f32`). That None-ing is a SEMANTIC transform, not a layout fact, so the
# cn0 fields are modelled as raw f4 seq fields (both versions) but are OUT of
# RAW_FIELDS; the per-version test pins "diaggrok None <=> raw 0.0, else equal"
# on every fixture of both versions. rcvr_time_ms (ticks / 65536) and the
# derived cn0_correction_db are likewise diaggrok-computed, out of scope.
#
# Record length: diaggrok returns None unless the record is EXACTLY 54 / 44 B.
# A short record is a parse error here; a long one keeps its surplus in
# `trailing` (empty on every committed fixture) where diaggrok declines.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x1526.py::
# _parse_v02 / _parse_v01) over the committed inline-hex fixtures: 5 v=0x02
# (FX_CN0/FX_RARE/FX_NOMEAS/FX_EM9190 + FX_EG25G_AUX, real RM520N-GL / EM9190 /
# EG25-G records) and 3 v=0x01 (FX_V01_SINGLE/DUAL/NOMEAS, real MC7700).
meta:
  id: diag_0x1526
  title: DIAG log 0x1526 - GNSS per-satellite measurement validity
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x02 (54 B) / 0x01 (44 B)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x02: v02
        0x01: v01
        _: unknown_version
types:
  v02:
    doc: 54 B SDX-class record (version byte + 53 B).
    seq:
      - id: sv_id                 # [1] satellite id in the meas_task_id namespace
        type: u1
      - id: aux_b2_raw            # [2] semantics unknown; populated on MDM9x07-class (diaggrok aux_b2_raw)
        type: u1
      - id: meas_task_id          # [3] per-firmware measurement-task / signal-job discriminator
        type: u1
      - id: signal_marker         # [4:6] 0x0002 single-signal; 0x0302 / 0x0202 dual-signal
        type: u2
      - id: meas_age_companion    # [6:8] block-level age companion state (partial)
        type: u2
      - id: aux_b8_23_raw         # [8:24] 16 B; all zero on SDX-class, partly populated on MDM9x07/9230/9240
        size: 16
      - id: meas_age_accum        # [24:26] measurement-age / accumulated-drift accumulator
        type: u2
      - id: reserved_26           # [26:28] 0x0000 corpus-wide (so meas_age_accum is u16, not u32)
        type: u2
      - id: meas_uncertainty      # [28:30] per-SV noise / uncertainty word
        type: u2
      - id: reserved_30           # [30:32] 0x0000 corpus-wide
        type: u2
      - id: rcvr_time_lo          # [32:36] receiver clock, low u32 word (Q16 ms)
        type: u4
      - id: rcvr_time_hi          # [36:38] receiver clock, high u16 word
        type: u2
      - id: cn0_dbhz_raw          # [38:42] f32 pre-adjustment C/N0; all-zero = unmeasured (enrichment)
        type: f4
      - id: cn0_adj_dbhz_raw      # [42:46] f32 engine-reported C/N0 (enrichment)
        type: f4
      - id: cn0_sig2_dbhz_raw     # [46:50] f32 2nd-signal C/N0, dual-signal only (enrichment)
        type: f4
      - id: cn0_sig2_adj_dbhz_raw # [50:54] f32 2nd-signal adjusted C/N0 (enrichment)
        type: f4
      - id: trailing              # empty on every committed fixture; surplus stays visible
        size-eos: true
  v01:
    doc: 44 B legacy MDM9200 record (version byte + 43 B).
    seq:
      - id: sv_id                 # [1] satellite id in the meas_task_id namespace
        type: u1
      - id: reserved_2            # [2] 0x00 on all 11,198 MC7700 records
        type: u1
      - id: meas_task_id          # [3] measurement-task discriminator
        type: u1
      - id: signal_marker         # [4:6] 0x0002 single-signal; 0x0302 dual-signal
        type: u2
      - id: meas_age_companion    # [6:8] block-level state (partial)
        type: u2
      - id: aux_b8_27_raw         # [8:28] 20 B middle region, semantics unknown; live on real records (diaggrok v9 aux_b8_27_raw)
        size: 20
      - id: cn0_dbhz_raw          # [28:32] f32 primary C/N0; all-zero = unmeasured (enrichment)
        type: f4
      - id: cn0_adj_dbhz_raw      # [32:36] f32 adjusted C/N0 (enrichment)
        type: f4
      - id: cn0_sig2_dbhz_raw     # [36:40] f32 2nd-signal C/N0, dual-signal only (enrichment)
        type: f4
      - id: cn0_sig2_adj_dbhz_raw # [40:44] f32 2nd-signal adjusted C/N0 (enrichment)
        type: f4
      - id: trailing              # empty on every committed fixture; surplus stays visible
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: absent, fixtures: 3}
  0x02: {f3: bound, verdict: ground, fixtures: 5}
