# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB8DD - NR5G LL1 FW Serving FTL (frequency-tracking-loop state
# of the serving NR carrier). Layout only. Source of truth; do
# NOT hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: one type per wire version
# behind `switch-on: version`, every byte a named sequential field, no pos:
# instances. byte[0] `version` selects one of TWO fixed-size layouts:
#
#   * version=0x07 -> 544 B  SDX55 (RM500Q-AE, EM9190, SIM8202G-M2, RXM-G1,
#                            M2000, LV55, R500L5, FT980m): 56,410 corpus records.
#   * version=0x06 -> 588 B  SDX62 (RM520N-GL R01A08) / SDX65 (Inseego M3100):
#                            12,921 corpus records.
#
# Any other version lands in `unknown_version` with its bytes kept (diaggrok
# declines it). diaggrok also declines any record whose length is not its
# version's (587 / 543 B one-byte-short, the 101..951 B misframe singletons);
# here a short record is a parse error and a long one keeps its surplus in
# `trailing` (empty on every committed fixture).
#
# GROUNDING: F3-VERDICT v0x07 / v0x06 is GROUND.
# The fields diaggrok names, and the oracle for each:
#   sfn_word & 0x3ff   SFN           F3 "RX_IU_TIME_UPDATE ... sysframe" (ctl 0)
#   xo_freq_error_q45  s32 Q45 XO    F3 ferr_by_flo_q45 (v06, M3100 12,022/12,296);
#                      freq error    v07: predicts F3 freq_err within 0.1 % with
#                                    rf_freq_khz, nothing fitted (RXM-G1 704/790)
#   ftl_snr[4]         per-chain     == same-tick 0xB8D8 words bit-exact (3 modems)
#   nr_arfcn           NR-ARFCN      == nearest preceding 0xB97F CC0 (4 modems)
#   rf_freq_khz (v07)  RF kHz        the freq_err prediction above; u32@100 repeats
#                                    it on 56,410/56,410 records
# Everything else is F3-SILENT (a sweep of every body slot against every
# F3 arg: valjoin), so it is modelled RAW with positional names - the 0x1807
# marker_a/marker_b rule. No semantic name below is invented; "4 slots" is a
# STRUCTURAL observation (see next paragraph), not a label.
#
# ⭐ DIAGGROK AUDIT (this spec's reason to exist):
#   1. `slot` WAS MIS-MODELLED. diaggrok v3/v4 read `u16@4 >> 10` as an NR slot
#      index. A per-capture histogram over 13,400 records / 8 modems refutes it:
#      the value is {0, 5} on RXM-G1, RM520N-GL AND the FT980m FR2 mmWave camp
#      (where a 120 kHz-SCS slot index would sweep 0..79), {16, 32} on the
#      EM9190 (lone bits 14 / 15 - impossible slot numbers), 16 on the
#      RM500Q-AE, {16, 20} on the M2000, {0, 16, 32, 48} on the LV55, {32, 37}
#      on the R500L5 and 37 (= 32 + 5) on the M3100: set {0, 5, 16, 20, 32, 37,
#      48}, i.e. bits 14..15 plus a small low field. It is a
#      flag / record-kind field: on the RM520N it selects
#      which of hdr_word8 / hdr_word12 is populated (105 / 90 records) and on
#      the FT980m which value word_156 takes (1162 / 876). Only bits 0..9 were
#      ever F3-grounded. diaggrok v5 exposes the six bits RAW as
#      `sfn_word_hi6`; both are value instances here and in the diff.
#   2. Nothing is discarded: diaggrok keeps body_raw = data[1:], and
#      tests/test_diag_0xb8dd_per_version.py pins body_raw == the seq fields
#      concatenated (the 0x1d36 idiom), so every raw region below is checked
#      against diaggrok on the Python leg even though only the named fields
#      are in the three-way diff.
#   3. Widths / signedness of the diaggrok fields are right: ftl_snr u32 is
#      bit-exact against 0xB8D8, xo_freq_error_q45 s32 spans -2.4..+5.0 ppm,
#      nr_arfcn u32. The 4 x 96 B rx_blocks are 48 B live + 48 B zero per block
#      on the 2-Rx units and fully live on the M3100; the sub-structure is not
#      grounded, so the block size stays diaggrok's 96 B.
#
# STRUCTURE OF THE RAW BODY (per-offset census, tools/diag_5gof3_2026_10_21_
# b8dd_f3ground.py census, 15,308 v07 records on 8 modems - RXM-G1, EM9190,
# RM500Q-AE, FT980m, SIM8202G-M2, M2000, LV55, R500L5 - and 12,491 v06 records
# on RM520N-GL + M3100):
#   * Three regions come in FOUR slots with the same population pattern as the
#     four FTL-SNR words (2 populated on 2-Rx modems, 4 on the 4-Rx M3100):
#     `pairs_28` / `pairs_24` (4 x {s32, s32}), `words_60` / `words_56`
#     (4 x u32) and, on v06, the 12 B `chains` triplets {ftl_snr, w1, w2(s32)}
#     whose first word is the FTL SNR diaggrok reads at stride 12.
#   * const_112 (v07) == 0x4d on 18,952 records of 8 modems: modelled as a u4 and
#     pinned by the per-version test, not as `contents:` (a different value is
#     a finding to surface, not a parse error).
#   * hdr_word6: an 8-bit per-capture constant + a 2-bit counter in bits 8..9
#     (149 / 405 / 661 / 917 on RXM-G1 and RM520N; 59 / 315 / 571 / 827 on the
#     FT980m). Not the serving PCI (tracker: noise-level join vs 0xB97F). Raw.
#   * hdr_word16..24 (v07), hdr_word16/20 (v06), reserved_196 (v06): zero on
#     every fixture; the v07 u16 halves at 20 and 24 take 2 values corpus-wide.
#
# RAW_FIELDS v07 (10) = version, hdr_b2, sfn, sfn_word_hi6, hdr_word6, ftl_snr,
# nr_arfcn, rf_freq_khz, xo_freq_error_q45, rx_blocks. v06 (9) = the same
# without rf_freq_khz, ftl_snr read through `chains[].ftl_snr`.
# ENRICHMENT (out of the diff): xo_freq_error_ppm = q45 * 1e6 / 2^45 and
# payload_size (diaggrok-derived). rf_freq_khz_dup is modelled, not mapped.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0xb8dd.py::
# parse_0xb8dd) over the four committed real-corpus .bin fixtures: 2 v=0x07
# (RXM-G1 SDX55, EM9190 SDX55 with empty rx_blocks) and 2 v=0x06 (RM520N-GL
# SDX62, Inseego M3100 SDX65).
meta:
  id: diag_0xb8dd
  title: DIAG log 0xB8DD - NR5G LL1 serving frequency-tracking loop
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x07 (544 B) / 0x06 (588 B)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x07: v07
        0x06: v06
        _: unknown_version
types:
  word_pair:
    doc: One of the four 8 B slots at pairs_28 (v07) / pairs_24 (v06). F3-silent, raw.
    seq:
      - id: w0                    # s32; large, mostly positive; top byte {0x00, 0x01, 0xff} on 6 modems -> signed
        type: s4
      - id: w1                    # s32; small, both signs (top byte 0x00 / 0xff)
        type: s4
  chain_v06:
    doc: One of the four 12 B v06 slots at [80:128]; the first word is diaggrok's ftl_snr (stride 12).
    seq:
      - id: ftl_snr               # u32 FTL SNR, raw linear (== 0xB8D8 u32@12/16/20/24, bit-exact)
        type: u4
      - id: w1                    # u32; F3-silent (tracker: "the two words after each SNR"), raw
        type: u4
      - id: w2                    # s32; F3-silent, both signs, raw
        type: s4
  v07:
    doc: 544 B SDX55 record (version byte + 543 B).
    seq:
      - id: hdr_b1                # [1] 0x00 corpus-wide
        type: u1
      - id: hdr_b2                # [2] 0x00 on v07 (diaggrok hdr_b2; 0x03 on v06)
        type: u1
      - id: hdr_b3                # [3] 0x00 corpus-wide
        type: u1
      - id: sfn_word              # [4:6] bits 0..9 SFN (F3 GROUND); bits 10..15 raw flags (see sfn / sfn_word_hi6)
        type: u2
      - id: hdr_word6             # [6:8] 8-bit per-capture constant + 2-bit counter; not PCI; raw
        type: u2
      - id: hdr_word8             # [8:12] 0x00020000 on 91 EM9190 records, else 0; raw
        type: u4
      - id: hdr_word12            # [12:16] {0, 1} on the FT980m; raw
        type: u4
      - id: hdr_word16            # [16:20] 0 on 15,308 records / 8 modems
        type: u4
      - id: hdr_word20            # [20:24] low u16 takes 2 values (EM9190 / RM500Q-AE pool), else 0; raw
        type: u4
      - id: hdr_word24            # [24:28] low u16 takes 2 values (same pool), else 0; raw
        type: u4
      - id: pairs_28              # [28:60] 4 x {s32, s32}; slots 2..3 zero on 2-Rx units; raw
        type: word_pair
        repeat: expr
        repeat-expr: 4
      - id: words_60              # [60:76] 4 x u32; slots 2..3 zero on 2-Rx units; raw
        type: u4
        repeat: expr
        repeat-expr: 4
      - id: ftl_snr               # [76:92] 4 x u32 per-chain FTL SNR (diaggrok ftl_snr, stride 4)
        type: u4
        repeat: expr
        repeat-expr: 4
      - id: nr_arfcn              # [92:96] u32 NR-ARFCN (== 0xB97F CC0)
        type: u4
      - id: rf_freq_khz           # [96:100] u32 tuned RF frequency, kHz (diaggrok rf_freq_khz)
        type: u4
      - id: rf_freq_khz_dup       # [100:104] == rf_freq_khz on 56,410/56,410 records; not mapped
        type: u4
      - id: xo_freq_error_q45     # [104:108] s32 fractional XO frequency error, Q45
        type: s4
      - id: word_108              # [108:112] live; raw
        type: u4
      - id: const_112             # [112:116] == 0x4d (77) on 18,952 records / 8 modems; pinned by test
        type: u4
      - id: word_116              # [116:120] top byte 0xEF..0xF7 on every record (8 modems): a negative fixed-point value; raw
        type: s4
      - id: raw_120               # [120:148] 28 B live (s16@124/126 correlate only weakly with F3 RSSI); raw
        size: 28
      - id: quad_148              # [148:152] 4 B, small per-byte values (e.g. 09 07 06 05); raw
        size: 4
      - id: word_152              # [152:156] live; raw
        type: u4
      - id: word_156              # [156:160] low u16 live ({803, 1574, 184, 251, 29, 1414}); raw
        type: u4
      - id: rx_blocks             # [160:544] 4 x 96 B (diaggrok rx_blocks); 48 B live + 48 B zero per block on 2-Rx units
        size: 96
        repeat: expr
        repeat-expr: 4
      - id: trailing              # empty on every committed fixture; surplus stays visible
        size-eos: true
    instances:
      sfn:                        # [4:6] & 0x3ff - F3 GROUND (RX_IU_TIME_UPDATE sysframe)
        value: sfn_word & 0x3ff
      sfn_word_hi6:               # [4:6] >> 10 - raw flags, NOT a slot index (see header)
        value: sfn_word >> 10
  v06:
    doc: 588 B SDX62 / SDX65 record (version byte + 587 B).
    seq:
      - id: hdr_b1                # [1] 0x00 corpus-wide
        type: u1
      - id: hdr_b2                # [2] 0x03 on v06 (diaggrok hdr_b2)
        type: u1
      - id: hdr_b3                # [3] 0x00 corpus-wide
        type: u1
      - id: sfn_word              # [4:6] bits 0..9 SFN (F3 GROUND); bits 10..15 raw flags
        type: u2
      - id: hdr_word6             # [6:8] 8-bit per-capture constant + 2-bit counter; not PCI; raw
        type: u2
      - id: hdr_word8             # [8:12] populated on the "5" record kind (RM520N 105/195); raw
        type: u4
      - id: hdr_word12            # [12:16] populated on the "0" record kind (RM520N 90/195); raw
        type: u4
      - id: hdr_word16            # [16:20] 0 on every fixture
        type: u4
      - id: hdr_word20            # [20:24] 0 on every fixture
        type: u4
      - id: pairs_24              # [24:56] 4 x {s32, s32}; raw
        type: word_pair
        repeat: expr
        repeat-expr: 4
      - id: words_56              # [56:72] 4 x u32; raw
        type: u4
        repeat: expr
        repeat-expr: 4
      - id: xo_freq_error_q45     # [72:76] s32 fractional XO frequency error, Q45 (F3 ferr_by_flo_q45)
        type: s4
      - id: word_76               # [76:80] 2 values on the RM520N; raw
        type: u4
      - id: chains                # [80:128] 4 x {ftl_snr, w1, w2}; diaggrok ftl_snr = chains[].ftl_snr
        type: chain_v06
        repeat: expr
        repeat-expr: 4
      - id: nr_arfcn              # [128:132] u32 NR-ARFCN (== 0xB97F CC0; 647328 on all 12,296 M3100 records)
        type: u4
      - id: word_132              # [132:136] live; raw
        type: u4
      - id: raw_136               # [136:192] 56 B live; two 28 B halves on the fixtures (unverified); raw
        size: 56
      - id: word_192              # [192:196] low u16 live; raw
        type: u4
      - id: reserved_196          # [196:204] 0 on every fixture
        size: 8
      - id: rx_blocks             # [204:588] 4 x 96 B (diaggrok rx_blocks); fully live on the 4-Rx M3100
        size: 96
        repeat: expr
        repeat-expr: 4
      - id: trailing              # empty on every committed fixture; surplus stays visible
        size-eos: true
    instances:
      sfn:                        # [4:6] & 0x3ff - F3 GROUND
        value: sfn_word & 0x3ff
      sfn_word_hi6:               # [4:6] >> 10 - raw flags, NOT a slot index
        value: sfn_word >> 10
  unknown_version:
    seq:
      - id: raw
        size-eos: true
