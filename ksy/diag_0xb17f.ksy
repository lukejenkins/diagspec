# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB17F - LTE ML1 per-cell serving/neighbour measurement record.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: one type per wire version
# behind `switch-on: version`, no pos: instances, every byte a sequential seq
# field. byte[0] IS the discriminator (unlike 0xB193, whose outer byte is
# corpus-invariant and whose real key is the subpacket version). It co-varies
# with payload size across the whole corpus:
#
#   ver  size  silicon / modems                     identity field widths
#   ---  ----  -----------------------------------  -----------------------------
#   0x05  40 B  MDM9607 EG25-G, SDX62 CFW-3212,      earfcn u32@4, pci word u32@8
#               SDX55 FN980, MDM9250 MC7411, SDX20…  (dominant, cross-vendor)
#   0x04  36 B  MDM9625 Foxconn T77W595 ONLY         earfcn u16@4, pci word u16@6
#   0x03  32 B  MDM9200 MC7700 ONLY                  earfcn u16@4, pci word u16@6
#   0x01  20 B  MDM9600 Pantech UML290 ONLY          earfcn u16@4, pci word u16@6
#
# THE v0x03 / MDM9200 16-BIT-IDENTITY PATTERN IS A FAMILY TRAIT, not a quirk:
# sibling 0xB193's own v3 (also MDM9200 MC7700) likewise narrows earfcn to a u16
# and pci to a u16 where every newer chipset uses u32 (see diag_0xb193.ksy). On
# 0xB17F that older packing shifts every field after byte 4 down by 4 bytes and
# drops v0x05's trailing squal word, so 40 - 4 - 4 = 32. v0x04
# keeps the 16-bit identity but not the drop: 40 - 4 = 36. Its
# earfcn/pci match the co-emitted 0xB196 cell and the 0xB0C0-grounded cells on
# 423/423 records.
#
# ⛔ THE MIS-DECODE THIS .ksy PINS. diaggrok parser <= v9 read earfcn as
# u32@4 and pci as u32@8 on EVERY version - the v9 gate covered only the NEW
# measurement block, not the pre-existing identity fields. On a v0x03 frame that
# u32@4 read yields a 9-digit garbage EARFCN (165M..216M) on all 794 corpus
# records. Parser v10 version-gates the identity reads; the per-version types
# below read each width in its own type, so a regression back to the flat u32
# read would break the v03 / v04 Variants' diff. AT-grounded on an
# MC7700 validation run: the v0x03 earfcn and pci equal AT!GSTATUS, and match
# the EG25-G/CFW-3212 AT+QENG serving cell (same physical cell, different
# chipset + packing).
#
# WORD MAP. After the identity the record is whole u32 words; the narrow layouts
# carry them 4 bytes lower, and v0x03 ends before the squal word. Every field is
# in the three-way diff (the equivalence registry, one Variant per version) except
# reserved_2 and trailing, which tests/test_diag_0xb17f_per_version.py pins:
#
#   field          v05     v04     v03     decoded from it (value instance / diaggrok)
#   aux_b1_raw     [1]     [1]     [1]     nothing; 0x01 on v04/v05 fixtures, 0x00 on v03
#   reserved_2     [2:4]   [2:4]   [2:4]   zero on every committed fixture
#   earfcn         u4@4    u2@4    u2@4    UNMASKED, like diaggrok (range is a registry invariant)
#   pci_word       u4@8    u2@6    u2@6    pci = & 0x1ff, serving_priority = >> 9
#   rsrp_word      u4@12   u4@8    u4@8    rsrp = bits 0..11 (12..23 a copy)
#   rsrp_avg_word  u4@16   u4@12   u4@12   rsrp_avg = bits 0..11 (12..23 a copy)
#   rsrq_word      u4@20   u4@16   u4@16   rsrq = 0..9 (10..19 a copy), rsrq_avg = 20..29
#   rssi_word      u4@24   u4@20   u4@20   rssi = 10..21; bits 0..9 equal rsrq_avg
#   srxlev_word    u4@28   u4@24   u4@24   srxlev_raw = (w >> 19) & 0x7f; 0..18 unnamed
#   aux_word_raw   u4@32   u4@28   u4@28   nothing; live (0 on MC7411, non-zero elsewhere)
#   squal_word     u4@36   u4@32   -       squal_raw = (w >> 7) & 0x7f; 0..6 unnamed
#   trailing       eos     eos     eos     surplus past the fixed size; empty on every fixture
#
# V0X01 (MDM9600, 20 B). The v0x03 16-bit identity, then only three u32
# words at a coarser fixed point than the newer layouts (diaggrok v16):
#
#   field          v01     decoded from it (diaggrok enrichment)
#   aux_b1_raw     [1]     nothing; 0x00 on every v01 fixture
#   reserved_2     [2:4]   zero on every v01 fixture
#   earfcn         u2@4    EARFCN
#   pci_word       u2@6    pci = & 0x1ff, serving_priority = >> 9
#   rsrp_word      u4@8    rsrp = bits 0..8 at 1/4 dB (9..17 a copy),
#                          rsrq = bits 18..24 at 1/4 dB (25..31 a copy)
#   rssi_word      u4@12   rssi = bits 0..7 at 1/2 dB
#   aux_word_raw   u4@16   nothing; unlabelled
#   trailing       eos     surplus past 20 B; empty on every fixture
#
# The word carrying both rsrp and rsrq keeps diaggrok's name, rsrp_word, so the
# diff maps it one to one; diaggrok's rsrq_word is None on v0x01. There is no
# second filter tap and no S-criterion word on this layout. The 1/4 and 1/2 dB
# scales and their offsets are enrichment, grounded by diaggrok against the
# firmware's own serving-cell and CM-layer prints.
#
# The pci mask is load-bearing on v0x05 (raw u16@8 = 3308 where the true PCI is
# 236). pci / serving_priority / srxlev_raw / squal_raw are value instances
# INSIDE the type that owns the word, so each Variant diffs them as body.<name>.
#
# ⭐ AUDIT. The flat spec re-read five scalars
# through pos: instances and modelled nothing else; diaggrok <= v14 kept the
# rest only in body_raw, whose offsets shift by 4 bytes between layouts. Reading
# every byte sequentially and comparing the eight committed fixtures across six
# chipsets found four live regions with no named field: byte 1 (0x01 vs 0x00 by
# layout), srxlev bits 0..18 (0x6ad48 vs 0x6ad47), the word after srxlev (0 on
# MC7411, 0x13057 / 0x3057 / 0x309f / 0x1313f elsewhere) and squal bits 0..6
# (0, 4, 34). diaggrok v15 keeps every word raw at its own layout's offset
# (aux_b1_raw, the *_word fields, aux_word_raw) and they are in the diff. The
# other undecoded bits are copies of decoded fields or zero on every fixture
# (pinned by the per-version test). No semantics are assigned to the unnamed
# bits: F3 prints constant qrxlevmin / Sintra / Snonintra / pmax beside these
# records, and a constant fits many bit positions by coincidence.
#
# S-CRITERION EVALUATION FIELDS (parser v14), each named by the
# firmware's own F3 in lte_ml1_mdb_idle.c and joined record-for-record (see
# docs/findings.md):
#   serving_priority = pci word >> 9 (the bits the pci mask drops) == F3
#                      "Serv cell (%d,%d) prio %d" on every non-zero value
#   srxlev_raw = (srxlev_word >> 19) & 0x7f; srxlev = raw - 50 ==
#                trunc(F3 "S thresh check ... Srxlev") on 320/320 records
#   squal_raw  = (squal_word >> 7) & 0x7f (absent on v0x03); squal = raw - 35,
#                0x7f = saturated
# The raw 7-bit fields are layout (shift + mask) and in the diff; the -50/-35
# offsets and the 0x7f sentinel are enrichment (diaggrok srxlev/squal).
#
# ENRICHMENT PUNT (mirrors 0xB193's rsrp). rsrp/rsrq/rssi as 12- / 10-bit
# fixed-point subfields of their words (`raw/16 - offset` dBm/dB, the sibling
# 0xB193 convention) are a scale conversion = semantics, so the floats are NOT
# in the diff; the words they come from are. F3 ground truth
# (lte_ml1_mdb_idle.c:6627 rsrp_inst vs :6751 rsrp avg, MC7411 fully-resolving
# qsr4) shows the v0x05 rsrp words carry the FILTERED/averaged serving RSRP
# (0.15 dB from `rsrp avg`, 1.05 dB from `rsrp_inst`), replicated across both
# 12-bit halves of each word - NOT a {measured,averaged}x{rx0,rx1} split.
#
# RECORD LENGTH. diaggrok declines a record shorter than its version's fixed
# size and accepts a longer one, ignoring the surplus (its gate is a minimum;
# a corpus walk found one ~200 B framing-debris record it accepts).
# The types do the same structurally: a short record is a parse error, a long
# one keeps its surplus in `trailing`. A version outside {1, 3, 4, 5} lands in
# `unknown_version` with its bytes kept, where diaggrok declines. The
# per-version test pins acceptance == diaggrok at every cut of every fixture
# plus an extension; there is no length divergence to document.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0xb17f.py::
# parse_0xb17f, v16) over the eleven committed lte_ml1_serving_b17f_*.bin records.
meta:
  id: diag_0xb17f
  title: DIAG log 0xB17F - LTE ML1 serving and neighbour cell measurement
  license: Apache-2.0
  endian: le
seq:
  - id: version             # [0] layout discriminator: 0x05 -> 40 B, 0x04 -> 36 B, 0x03 -> 32 B, 0x01 -> 20 B
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x05: v05
        0x04: v04
        0x03: v03
        0x01: v01
        _: unknown_version
types:
  v05:
    doc: 40 B cross-vendor record (version byte + 39 B), 32-bit identity.
    seq:
      - id: aux_b1_raw      # [1] unnamed; 0x01 on every v0x04/v0x05 fixture (diaggrok aux_b1_raw)
        type: u1
      - id: reserved_2      # [2:4] zero on every committed fixture
        type: u2
      - id: earfcn          # [4:8] EARFCN, unmasked
        type: u4
      - id: pci_word        # [8:12] pci = low 9 bits, serving_priority = the bits above
        type: u4
      - id: rsrp_word       # [12:16] rsrp = bits 0..11 (bits 12..23 a copy)
        type: u4
      - id: rsrp_avg_word   # [16:20] rsrp_avg (the slower filter tap) = bits 0..11
        type: u4
      - id: rsrq_word       # [20:24] rsrq = bits 0..9 (10..19 a copy), rsrq_avg = bits 20..29
        type: u4
      - id: rssi_word       # [24:28] rssi = bits 10..21; bits 0..9 equal rsrq_avg on every fixture
        type: u4
      - id: srxlev_word     # [28:32] srxlev_raw = bits 19..25; bits 0..18 unnamed, live
        type: u4
      - id: aux_word_raw    # [32:36] unnamed, live (diaggrok aux_word_raw)
        type: u4
      - id: squal_word      # [36:40] squal_raw = bits 7..13; bits 0..6 unnamed, live
        type: u4
      - id: trailing        # surplus past 40 B (diaggrok ignores it); empty on every fixture
        size-eos: true
    instances:
      pci:
        value: 'pci_word & 0x1ff'
      serving_priority:
        value: 'pci_word >> 9'
      srxlev_raw:
        value: '(srxlev_word >> 19) & 0x7f'
      squal_raw:
        value: '(squal_word >> 7) & 0x7f'
  v04:
    doc: 36 B MDM9625 record, 16-bit identity, then v05's words 4 bytes lower.
    seq:
      - id: aux_b1_raw      # [1] unnamed; 0x01 on every v0x04 fixture
        type: u1
      - id: reserved_2      # [2:4] zero on every committed fixture
        type: u2
      - id: earfcn          # [4:6] EARFCN, u16
        type: u2
      - id: pci_word        # [6:8] pci = low 9 bits, serving_priority = the bits above
        type: u2
      - id: rsrp_word       # [8:12]
        type: u4
      - id: rsrp_avg_word   # [12:16]
        type: u4
      - id: rsrq_word       # [16:20]
        type: u4
      - id: rssi_word       # [20:24]
        type: u4
      - id: srxlev_word     # [24:28]
        type: u4
      - id: aux_word_raw    # [28:32]
        type: u4
      - id: squal_word      # [32:36]
        type: u4
      - id: trailing        # surplus past 36 B; empty on every fixture
        size-eos: true
    instances:
      pci:
        value: 'pci_word & 0x1ff'
      serving_priority:
        value: 'pci_word >> 9'
      srxlev_raw:
        value: '(srxlev_word >> 19) & 0x7f'
      squal_raw:
        value: '(squal_word >> 7) & 0x7f'
  v03:
    doc: 32 B MDM9200 record, 16-bit identity; ends after aux_word_raw (no squal word).
    seq:
      - id: aux_b1_raw      # [1] unnamed; 0x00 on every v0x03 fixture
        type: u1
      - id: reserved_2      # [2:4] zero on every committed fixture
        type: u2
      - id: earfcn          # [4:6] EARFCN, u16
        type: u2
      - id: pci_word        # [6:8] pci = low 9 bits, serving_priority = the bits above
        type: u2
      - id: rsrp_word       # [8:12]
        type: u4
      - id: rsrp_avg_word   # [12:16]
        type: u4
      - id: rsrq_word       # [16:20]
        type: u4
      - id: rssi_word       # [20:24]
        type: u4
      - id: srxlev_word     # [24:28]
        type: u4
      - id: aux_word_raw    # [28:32]
        type: u4
      - id: trailing        # surplus past 32 B; empty on every fixture
        size-eos: true
    instances:
      pci:
        value: 'pci_word & 0x1ff'
      serving_priority:
        value: 'pci_word >> 9'
      srxlev_raw:
        value: '(srxlev_word >> 19) & 0x7f'
  v01:
    doc: 20 B MDM9600 record, 16-bit identity, then three u32 words.
    seq:
      - id: aux_b1_raw      # [1] unnamed; 0x00 on every v0x01 fixture
        type: u1
      - id: reserved_2      # [2:4] zero on every v0x01 fixture
        type: u2
      - id: earfcn          # [4:6] EARFCN, u16
        type: u2
      - id: pci_word        # [6:8] pci = low 9 bits, serving_priority = the bits above
        type: u2
      - id: rsrp_word       # [8:12] rsrp = bits 0..8, rsrq = bits 18..24 (each written twice)
        type: u4
      - id: rssi_word       # [12:16] rssi = bits 0..7
        type: u4
      - id: aux_word_raw    # [16:20] unlabelled
        type: u4
      - id: trailing        # surplus past 20 B; empty on every fixture
        size-eos: true
    instances:
      pci:
        value: 'pci_word & 0x1ff'
      serving_priority:
        value: 'pci_word >> 9'
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, fixtures: 3}
  0x03: {f3: bound, verdict: ground, fixtures: 2}
  0x04: {f3: bound, fixtures: 2}
  0x05: {f3: bound, verdict: corroborate, fixtures: 4}
