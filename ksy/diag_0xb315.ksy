# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB315 - LTE per-slot event record with a 19.2 MHz USTMR
# start / end interval. Layout only. Source of truth; do NOT hand-edit
# generated/.
#
# Per-version profile, see docs/ksy-profile.md: one type per wire version (or
# layout regime) behind `switch-on: version`, no pos: instances. Every record
# of both versions is 56 B, and the two versions share one layout:
#
#   * 0xB6 -> event_record   (SDX55-class builds, e.g. Inseego M3100)
#   * 0xB7 -> event_record   (SDX62 / SDX65 / SDX72 builds)
#   * anything else -> unknown_version (bytes kept; diaggrok declines).
#
# event_record, the 20 B head shared by every record:
#   [0]      version
#   [1:3]    hdr_word u2: bits 0-1 hdr_tag, bits 2-10 sfn (SFN mod 512),
#            bits 11-15 slot (0.5 ms slot, 0..19). The 9-bit sfn crosses a
#            byte, so the word is read whole and split by value instances.
#   [3]      category u1, which also selects the 36 B tail
#   [4:8]    start_ustmr: u24 (start_lo u2 + start_hi u1) + start_pad u1
#   [8:12]   end_ustmr: the same shape (end_lo, end_hi, end_pad)
#   [12:16]  duration_raw u4 (end - start over the 24-bit values, in u32)
#   [16:20]  event_type u4
#   [20:56]  detail, switched on category:
#     category 3 -> cond_sleep (36 B): args_raw (4 B), then eight u32 words,
#       the LTE LL1 conditional-sleep timeline. Each word is a 24-bit USTMR
#       with a zero top byte, and each is named by a plaintext LTE LL1
#       cond_sleep_dbg F3 print that carries the same value in the same
#       100 ms (48 / 48 words on six RM520N-GL records, 4 / 4 on Inseego
#       FX4200):
#         @24 req_proc_ustmr, @48 sf_bound_ustmr   (the scheduler print)
#         @28 last_pdcch_ustmr, @36 ss_stop_ustmr  ("sleep succeeded/failed")
#         @32 non_crtcl_teardown_ustmr             ("NON_CRTCL tear down")
#         @40 ss_ind_sent_ustmr                    ("ss_ind_sent")
#         @44 tx_lm_dcfg_ustmr                     ("tx_lm_dcfg")
#         @52 cnf_ustmr                            ("cond sleep CNF sent")
#       FX4200 leaves @32..47 zero. The head is zero past category: no slot,
#       interval or duration.
#     any other category -> event_detail (36 B): event_args (6 B raw), then
#       reserved_26 (30 B), zero on every corpus record of these categories.
#
# EVERY BYTE IS A NAMED SEQ FIELD. diaggrok parsed the category-3 tail as a
# 6 B event_args plus zero padding, which cut the first USTMR word in half
# and dropped the other seven. Modelling the tail by category found that, and
# diaggrok now decodes it.
#
# RAW_FIELDS: version, hdr_tag, sfn, slot (value instances over hdr_word),
# category, start_ustmr, end_ustmr (u24 value instances), duration_raw,
# event_type, then per tail: event_args, or args_raw and the eight USTMR words.
#
# ENRICHMENT PUNT: diaggrok's config_word (u32 @4 including start_pad),
# duration_ticks (low 24 bits of duration_raw), data_density and body_raw are
# derived or passthrough views, out of the diff. The pad bytes and
# reserved_26 are pinned zero by the per-version test.
#
# Record length: diaggrok returns None unless the record is EXACTLY 56 B. A
# short record is a parse error here; a long one keeps its surplus in
# `trailing` (empty on every committed fixture).
meta:
  id: diag_0xb315
  title: DIAG log 0xB315 - LTE per-slot event record
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0xB6 / 0xB7, both 56 B
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0xb6: event_record
        0xb7: event_record
        _: unknown_version
types:
  event_record:
    doc: 56 B event record (version byte + 55 B), shared by v0xB6 and v0xB7.
    seq:
      - id: hdr_word         # [1:3] slot<<11 | sfn9<<2 | hdr_tag
        type: u2
      - id: category         # [3] event category; 3 selects the cond_sleep tail
        type: u1
      - id: start_lo         # [4:6] low u16 of the u24 start USTMR
        type: u2
      - id: start_hi         # [6] high byte of the u24 start USTMR
        type: u1
      - id: start_pad        # [7] zero corpus-wide
        type: u1
      - id: end_lo           # [8:10] low u16 of the u24 end USTMR
        type: u2
      - id: end_hi           # [10] high byte of the u24 end USTMR
        type: u1
      - id: end_pad          # [11] zero corpus-wide
        type: u1
      - id: duration_raw     # [12:16] end - start in u32 (a wrap reads 0xFFxxxxxx)
        type: u4
      - id: event_type       # [16:20] raw
        type: u4
      - id: detail           # [20:56]
        type:
          switch-on: category
          cases:
            3: cond_sleep
            _: event_detail
    instances:
      hdr_tag:
        value: 'hdr_word & 3'
      sfn:
        value: '(hdr_word >> 2) & 0x1ff'
      slot:
        value: 'hdr_word >> 11'
      start_ustmr:
        value: 'start_lo | (start_hi << 16)'
      end_ustmr:
        value: 'end_lo | (end_hi << 16)'
  event_detail:
    doc: Tail of every category except 3.
    seq:
      - id: event_args       # [20:26] raw
        size: 6
      - id: reserved_26      # [26:56] zero on every corpus record of these categories
        size: 30
      - id: trailing         # empty on every committed fixture; surplus stays visible
        size-eos: true
  cond_sleep:
    doc: Category-3 tail, the LTE LL1 conditional-sleep record (eight USTMR words).
    seq:
      - id: args_raw         # [20:24] raw; not the F3 [monit | tx_lm_imm | num_cc] word
        size: 4
      - id: req_proc_ustmr   # [24:28] F3 cond-sleep scheduler req_proc_ustmr
        type: u4
      - id: last_pdcch_ustmr # [28:32] F3 "sleep succeeded|failed" last_pdcch_ustmr
        type: u4
      - id: non_crtcl_teardown_ustmr # [32:36] F3 cond-sleep print (see header)
        type: u4
      - id: ss_stop_ustmr    # [36:40] F3 cond-sleep print (see header)
        type: u4
      - id: ss_ind_sent_ustmr # [40:44] F3 cond-sleep print (see header)
        type: u4
      - id: tx_lm_dcfg_ustmr # [44:48] F3 cond-sleep print (see header)
        type: u4
      - id: sf_bound_ustmr   # [48:52] F3 cond-sleep scheduler sf_bound_ustmr
        type: u4
      - id: cnf_ustmr        # [52:56] F3 "cond sleep CNF sent ustmr"
        type: u4
      - id: trailing         # empty on every committed fixture; surplus stays visible
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0xb6: {f3: bound, verdict: ground, fixtures: 1}
  0xb7: {f3: bound, verdict: ground, fixtures: 5}
