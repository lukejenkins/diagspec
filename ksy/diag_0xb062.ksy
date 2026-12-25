# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB062 - LTE MAC RACH Attempt (LOG_LTE_MAC_RACH_ATTEMPT).
# Layout only. Source of truth; do not hand-edit generated/.
#
# Same COUNT-PREFIXED SUBPACKET envelope as 0xB192: a 4-byte outer frame
# (version u8, num_subpackets u8, counter u16) then self-describing subpackets,
# each `id(u8) ver(u8) size(u16)` + body where `size` is INCLUSIVE of that
# 4-byte subpacket header. The whole corpus carries exactly ONE subpacket,
# id=6 (RACH attempt), and that is what diaggrok reads: the subpacket header
# at fixed offset 4, the body behind it, everything after `subpacket_length`
# untouched (`subpacket_payload = data[8:]`).
#
# Per-version profile (docs/ksy-profile.md): the lone subpacket's
# header is three plain seq fields (subpacket_id / subpacket_version /
# subpacket_length), and the body is a sized `switch-on` over the subpacket
# version. That replaces the old `repeat: num_subpackets` + `subpackets[0].*`
# member-access instances (the profile has no indexing); a second subpacket,
# never observed, would land in `trailing` with its bytes kept. The old
# per-body `pos:` instance for the Msg3 MAC PDU is now a sequential sized
# field right after the 2 reserved bytes, gated `if: msg3_grant_bytes > 0`
# (absent == diaggrok's None), followed by the trailer. A grant larger than
# the body is a parse error here where diaggrok leaves the PDU None; every
# committed fixture holds the whole PDU.
#
# VERSION GATE. Byte[0] is the outer DIAG log version.
# `switch-on: version` lists the one checked version, 0x01: it is diaggrok's
# outer gate and the whole corpus (221,147 records in 569 captures by the
# .scan.json sidecars). The only other byte-0 values the sidecars record are one
# 0x00 record (233 B, all zero) and one 0xC1 record (138 B, no subpacket id 6),
# each in a capture flagged polluted; a walk of both shows foreign bytes, not a
# RACH record. The envelope, the subpacket switch and `trailing` are the `v01`
# type; any other byte 0 is `unknown_version`, which keeps every byte undecoded
# instead of reading it as this layout. Registry paths are therefore `body.*`
# for the envelope and `body.body.*` for the RACH body (the 0xB193 nesting).
#
# ⛔ THE VERSION KEY IS THE **SUBPACKET** VERSION, NOT byte[0]. byte[0] is the
# outer DIAG log version, corpus-invariant 0x01 across every payload size - it
# discriminates NOTHING ("size invariance != format invariance"). The real
# discriminator is the subpacket's own `subpacket_version` at [5], which selects
# the body regime AND fixes the record size 1:1 with the chipset generation:
#   * sp_ver 0x02  -> 40 B  MDM9x07/9x30 (Sierra MC7455; Quectel EG25/EG95; SIMCom SIM7600) [rach_body_v2]
#   * sp_ver 0x03  -> 44 B  MDM9x50 (Sierra MC7411/EM7511/EM7565; Telit LM960; Quectel EG18) [rach_body_v3]
#   * sp_ver 0x31  -> 56 B  SDX55 (Quectel RM500Q-AE, SIMCom SIM8202, Inseego M2000/M3100)   [rach_body_v31]
#   * sp_ver 0x32  -> 60 B  SDX6x (Quectel RM520N-GL, Sierra EM9291)                         [rach_body_v32]
# The ver-0x03 body is the ver-0x02 body shifted +2 (a 2-byte 00 00 prefix).
# ver-0x31 reuses the ver-0x03 body byte-for-byte with a longer trailer; ver-0x32
# keeps attempt_result at the shared offset but shifts rar_valid/timing_advance +3.
# All four RE'd the same way (a success-vs-failure diff over our own corpus).
# The switch key is `subpacket_id == 6 ? subpacket_version : 0`: a subpacket
# that is not the RACH attempt (never observed) keeps raw bytes
# (rach_body_raw), as does an unmodelled version.
#
# RACH-attempt body reverse-engineered from our own DLF/HDLC corpus.
# Grounded over 2,494 Sierra records. v5 adds
# preamble_index / preamble_target_power_dbm / tc_rnti / msg3_grant_bytes and the
# Msg3 MAC PDU, each F3-named by lte_mac_rach.c (rach_send_preamble cur_raid /
# pwr_lvl, rach_preamble_resp tmp_rnti, trblk_size) and the PDU's CCCH SDU
# byte-matched to the co-captured 0xB0C0 UL-CCCH PDU. The two original scalars:
#   * attempt_result - outcome enum {0,1,2,4} (0 = success). Value 1 is the
#     failed / no-RAR outcome: all 2,234 ver-2 result==1 records have
#     rar_valid==0 and timing_advance==0xffff.
#   * timing_advance - the 11-bit RAR Timing Advance Command (TS 36.321 §6.1.5),
#     T_A in [0, 1282]. 0xffff => no RAR received. Pinned by: 0xffff-on-every-
#     failed-RACH; bounded to [0,1282] on all 64 valid records; gated by the
#     adjacent rar_valid flag; plausible cell ranges via TS 36.213 §4.2.3
#     (78.07 m/unit). The 0xffff->None mask and the *78.07 metres derivation are
#     ENRICHMENT (diaggrok), not layout - this file models the raw u16 only.
#
# Grounded byte-for-byte against diaggrok parsers/diag_0xb062.py::parse_0xb062
# over the committed real fixtures of all four subpacket versions (mc7455 v2,
# em7511 v3, rm500qae v31 x2, rm520ngl v32 x2): the envelope scalars (counter
# included, since diaggrok exposes it) and the
# raw body scalars + Msg3 PDU diff four-way per version
# (tests/test_diag_0xb062_per_version.py pins the enriched rar_valid /
# timing_advance / tc_rnti semantics beside them).
meta:
  id: diag_0xb062
  title: DIAG log 0xB062 - LTE MAC RACH attempt
  license: Apache-2.0
  endian: le
seq:
  - id: version              # [0] outer DIAG log version; 0x01 on every corpus record
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        _: unknown_version
types:
  # --- the outer v0x01 record [1:] ------------------------------------------
  v01:
    doc: The outer v0x01 record. The envelope, the lone subpacket, then `trailing`.
    seq:
      - id: num_subpackets       # [1] == 1 across the corpus
        type: u1
      - id: counter              # [2:4] config/instance marker (NOT an SFN); live
        type: u2
      # --- the lone subpacket header [4:8] -----------------------------------
      - id: subpacket_id         # [4] 6 = RACH attempt
        type: u1
      - id: subpacket_version    # [5] THE structural discriminator
        type: u1
      - id: subpacket_length     # [6:8] INCLUSIVE of these 4 header bytes (== record_len - 4)
        type: u2
      - id: body                 # [8:4+subpacket_length]; absent (never observed) on a short length
        size: subpacket_length - 4
        if: subpacket_length >= 4
        type:
          switch-on: 'subpacket_id == 6 ? subpacket_version : 0'
          cases:
            0x02: rach_body_v2    # MDM9x07/9x30 40 B
            0x03: rach_body_v3    # MDM9x50      44 B
            0x31: rach_body_v31   # SDX55        56 B (== v3 layout, longer trailer)
            0x32: rach_body_v32   # SDX6x        60 B (rar_valid/TA shifted +3)
            _: rach_body_raw
      - id: trailing             # any further subpacket (never observed); empty on every fixture
        size-eos: true

  unknown_version:
    doc: An outer version other than 0x01. Every byte kept, undecoded.
    seq:
      - id: raw
        size-eos: true

  # --- RACH attempt body, ver 0x02 (MDM9x30 / 40 B) ---------------------------
  # Offsets below are body-relative (body starts at record byte 8).
  rach_body_v2:
    seq:
      - id: attempt_seq       # [0]  preamble transmission counter (1..preambleTransMax)
        type: u1
      - id: attempt_result    # [1]  outcome enum {0=success,1=failed/no-RAR,2,4}
        type: u1
      - id: unknown_02        # [2]  == 0x01 across corpus
        type: u1
      - id: enum_03           # [3]  correlated secondary enum {1,3,7}
        type: u1
      - id: preamble_index    # [4]  RAPID 0..63 (F3 rach_send_preamble cur_raid)
        type: u1
      - id: unknown_05        # [5]
        type: u1
      - id: preamble_target_power_dbm  # [6:8] PREAMBLE_RECEIVED_TARGET_POWER (F3 pwr_lvl)
        type: s2
      - id: reserved_08       # [8:10]
        size: 2
      - id: rar_valid         # [10] 1 => RAR received => tc_rnti/timing_advance valid
        type: u1
      - id: tc_rnti           # [11:13] RAR Temporary C-RNTI (F3 tmp_rnti); stale unless rar_valid
        type: u2
      - id: timing_advance    # [13:15] 11-bit RAR TA; 0xffff => no RAR
        type: u2
      - id: reserved_0f       # [15:19]
        size: 4
      - id: msg3_grant_bytes  # [19] Msg3 UL-grant TB size, bytes (F3 trblk_size)
        type: u1
      - id: reserved_14       # [20:22] (byte before the PDU is 0..7 — HARQ id? CANDIDATE)
        size: 2
      - id: msg3_mac_pdu      # [22:+grant] raw UL-SCH MAC PDU of Msg3 (TS 36.321 §6.1.2); absent on a 0 grant
        size: msg3_grant_bytes
        if: msg3_grant_bytes > 0
      - id: trailer           # not yet RE'd
        size-eos: true

  # --- RACH attempt body, ver 0x03 (MDM9x50 / 44 B) ---------------------------
  # ver 0x02 shifted +2 by a leading 00 00 prefix through the TA; Msg3 block +2 more.
  rach_body_v3:
    seq:
      - id: prefix            # [0:2] == 00 00
        size: 2
      - id: attempt_seq       # [2]  preamble transmission counter (1..preambleTransMax)
        type: u1
      - id: attempt_result    # [3]  outcome enum {0=success,1=failed/no-RAR,2,4}
        type: u1
      - id: unknown_04        # [4]  == 0x01 across corpus
        type: u1
      - id: enum_05           # [5]  correlated secondary enum {1,3,7}
        type: u1
      - id: preamble_index    # [6]  RAPID 0..63 (F3 rach_send_preamble cur_raid)
        type: u1
      - id: unknown_07        # [7]
        type: u1
      - id: preamble_target_power_dbm  # [8:10] PREAMBLE_RECEIVED_TARGET_POWER (F3 pwr_lvl)
        type: s2
      - id: reserved_0a       # [10:12]
        size: 2
      - id: rar_valid         # [12] 1 => RAR received => tc_rnti/timing_advance valid
        type: u1
      - id: tc_rnti           # [13:15] RAR Temporary C-RNTI (F3 tmp_rnti); stale unless rar_valid
        type: u2
      - id: timing_advance    # [15:17] 11-bit RAR TA; 0xffff => no RAR
        type: u2
      - id: reserved_11       # [17:21]
        size: 4
      - id: msg3_grant_bytes  # [21] Msg3 UL-grant TB size, bytes (F3 trblk_size)
        type: u1
      - id: reserved_16       # [22:24] (byte before the PDU is 0..7 — HARQ id? CANDIDATE)
        size: 2
      - id: msg3_mac_pdu      # [24:+grant] raw UL-SCH MAC PDU of Msg3 (TS 36.321 §6.1.2); absent on a 0 grant
        size: msg3_grant_bytes
        if: msg3_grant_bytes > 0
      - id: trailer           # not yet RE'd
        size-eos: true

  # --- RACH attempt body, ver 0x31 (SDX55 / 56 B) ----------------------------
  # Byte-for-byte the ver-0x03 body with 12 extra trailer bytes.
  rach_body_v31:
    seq:
      - id: prefix            # [0:2] == 00 00
        size: 2
      - id: attempt_seq       # [2]  preamble transmission counter (1..preambleTransMax)
        type: u1
      - id: attempt_result    # [3]  outcome enum {0=success,1=failed/no-RAR,2,4}
        type: u1
      - id: unknown_04        # [4]  == 0x01 across corpus
        type: u1
      - id: enum_05           # [5]  correlated secondary enum {1,3,7}
        type: u1
      - id: preamble_index    # [6]  RAPID 0..63 (F3 rach_send_preamble cur_raid)
        type: u1
      - id: unknown_07        # [7]
        type: u1
      - id: preamble_target_power_dbm  # [8:10] PREAMBLE_RECEIVED_TARGET_POWER (F3 pwr_lvl)
        type: s2
      - id: reserved_0a       # [10:12]
        size: 2
      - id: rar_valid         # [12] 1 => RAR received => tc_rnti/timing_advance valid
        type: u1
      - id: tc_rnti           # [13:15] RAR Temporary C-RNTI (F3 tmp_rnti); stale unless rar_valid
        type: u2
      - id: timing_advance    # [15:17] 11-bit RAR TA; 0xffff => no RAR
        type: u2
      - id: reserved_11       # [17:21]
        size: 4
      - id: msg3_grant_bytes  # [21] Msg3 UL-grant TB size, bytes (F3 trblk_size)
        type: u1
      - id: reserved_16       # [22:24] (byte before the PDU is 0..7 — HARQ id? CANDIDATE)
        size: 2
      - id: msg3_mac_pdu      # [24:+grant] raw UL-SCH MAC PDU of Msg3 (TS 36.321 §6.1.2); absent on a 0 grant
        size: msg3_grant_bytes
        if: msg3_grant_bytes > 0
      - id: trailer           # not yet RE'd
        size-eos: true

  # --- RACH attempt body, ver 0x32 (SDX6x / 60 B) -----------------------------
  # ver-0x31 grammar with a 3-byte-wider gap before rar_valid: everything from
  # rar_valid onward sits +3 (rec 23/24/26, grant rec 32, Msg3 PDU rec 35).
  rach_body_v32:
    seq:
      - id: prefix            # [0:2] == 00 00
        size: 2
      - id: attempt_seq       # [2]  preamble transmission counter (1..preambleTransMax)
        type: u1
      - id: attempt_result    # [3]  outcome enum {0=success,1=failed/no-RAR,2,4} (lower confidence: single failure sampled)
        type: u1
      - id: unknown_04        # [4]  == 0x01 across corpus
        type: u1
      - id: enum_05           # [5]  correlated secondary enum {1,3,7}
        type: u1
      - id: preamble_index    # [6]  RAPID 0..63 (F3 rach_send_preamble cur_raid)
        type: u1
      - id: unknown_07        # [7]
        type: u1
      - id: preamble_target_power_dbm  # [8:10] PREAMBLE_RECEIVED_TARGET_POWER (F3 pwr_lvl)
        type: s2
      - id: reserved_0a       # [10:15]
        size: 5
      - id: rar_valid         # [15] 1 => RAR received => tc_rnti/timing_advance valid
        type: u1
      - id: tc_rnti           # [16:18] RAR Temporary C-RNTI (F3 tmp_rnti); stale unless rar_valid
        type: u2
      - id: timing_advance    # [18:20] 11-bit RAR TA; 0xffff => no RAR
        type: u2
      - id: reserved_14       # [20:24]
        size: 4
      - id: msg3_grant_bytes  # [24] Msg3 UL-grant TB size, bytes (F3 trblk_size)
        type: u1
      - id: reserved_19       # [25:27] (byte before the PDU is 0..7 — HARQ id? CANDIDATE)
        size: 2
      - id: msg3_mac_pdu      # [27:+grant] raw UL-SCH MAC PDU of Msg3 (TS 36.321 §6.1.2); absent on a 0 grant
        size: msg3_grant_bytes
        if: msg3_grant_bytes > 0
      - id: trailer           # not yet RE'd
        size-eos: true

  # --- fallback for any future/unmapped subpacket version --------------------
  rach_body_raw:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 6}
