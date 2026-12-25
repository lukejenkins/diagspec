# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB823 - LOG_NR5G_RRC_SERVING_CELL_INFO, the NR5G RRC
# serving-cell snapshot. Layout only. Source of truth;
# do NOT hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: one type per wire layout
# behind `switch-on: version`. byte[0] is the MINOR version and u16@2 the
# MAJOR version (derived from the bytes: u16@2 changes exactly when the
# layout changes, 0 on the 38 B layout and 3 on the 49 B one, while byte[0]
# changes 2 -> 3 inside the same 49 B layout). Three
# layouts, four versions (v02 to v04: 819 records / 137 captures in a sidecar
# census; v00 is newer):
#
#   * 0x00 -> v00      46 B, SDX62 (TCL MW513U)                   2 records
#   * 0x04 -> v04      38 B, SDX55 (RM500Q, EM9190, RXM-G1)      235 records
#   * 0x02 -> v02_v03  49 B, SDX62 / SDX65 (RM520N-GL, EM9291)   561 records
#   * 0x03 -> v02_v03  49 B, SDX72 (T99W640); byte-for-byte the v0x02 layout
#                      with only the minor byte differing          23 records
#   * anything else -> unknown_version (bytes kept; diaggrok declines)
#
# v02_v03 = v04 + 11 bytes: a 3-byte sub-header [4:7] and the 60-bit NCGI u64
# [9:17] (PLMN TBCD << 36 | 36-bit NCI) ahead of the shared run.
#
# v00 = v02_v03 without the 3-byte sub-header [4:7]. Its u64 [6:14] is
# cell_id_merged, NOT an NCGI: the firmware ORs NCI << 28 over PLMN << 36, so the
# two overlap and the PLMN cannot be read back. diaggrok derives the 36-bit NCI
# (ncgi_nci) from its top nibble + the late nci, out of diff scope. diaggrok also
# refuses a v00 record whose version_major is not 3 (a zero-filled 46 B buffer
# also has byte[0] = 0); this spec parses one. The per-version test pins that.
#
# EVERY BYTE IS A NAMED SEQ FIELD. An audit of this spec found four
# regions diaggrok v10 read past, now surfaced by diaggrok v11 and in the diff
# (v12 only renamed a field to version_major; the layout is unchanged):
#   - version_major [2:4]: the MAJOR version (0 on v04, 3 on v02_v03); it moves
#     with the layout, so a future (major, minor) gate can key on it.
#   - word_22 (v04 [22:26] / v02_v03 [33:37]): LIVE, {0, 1, 3, 4} over the
#     corpus (1 / 0 / 4 / 3 on 535 / 190 / 90 / 4 records).
#     No F3 / 0x60 / AT label for it, so it stays raw.
#   - tac (tail [6:10], u32): the NR Tracking Area Code. Named by F3 + AT: on
#     an RXM-G1 v04 n41 cell it equals the capture's own F3 print
#     "TAC=<tac>; TAC_str=<tac>" and the TAC AT+C5GREG returns. (The RM520N-GL
#     CM-layer F3 "CID Update: TAC=%d" prints only the TAC's top octet, which
#     agrees with this field on both cells of its capture.)
#   - nr_band (tail [10:12], u16): the NR operating band (41 / 77 / 25 / 5 ...),
#     consistent with the 3GPP NR-ARFCN band of nr_arfcn on every record, and
#     printed as "Band 41" in the RXM-G1 capture.
# tail_0_5_raw (tail [0:6]) carries no label in any oracle and stays raw.
# diaggrok keeps its 12-byte tail_raw for back-compat; the diff covers it as
# its three pieces (tail_0_5_raw + tac + nr_band).
#
# version_hi [1] (0x00 corpus-wide) and v02_v03 subhdr_raw [4:7]
# (01 01 00 corpus-wide) are modelled for offset and pinned by
# tests/test_diag_0xb823_per_version.py.
#
# ENRICHMENT PUNT: ncgi_marker (cell_global_id >> 32) and the NCGI decode
# (ncgi_mcc / ncgi_mnc / ncgi_nci via 0xB821's decode_ncgi) are derived from
# the cell_global_id u64, which IS in the diff. payload_size is a whole-payload
# aggregate (the 0x1d20 data_density rule), not a layout field.
#
# Record length: diaggrok returns None unless the record is EXACTLY 46 / 38 / 49 B
# for its version. A short record is a parse error here; a long one keeps its
# surplus in `trailing` (empty on every committed fixture).
meta:
  id: diag_0xb823
  title: DIAG log 0xB823 - NR5G RRC serving cell info
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] MINOR version: 0x00 / 0x04 / 0x02 / 0x03
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x00: v00
        0x04: v04
        0x02: v02_v03
        0x03: v02_v03
        _: unknown_version
types:
  v00:
    doc: 46 B SDX62 (TCL MW513U) record (version byte + 45 B).
    seq:
      - id: version_hi      # [1] 0x00 on both records; no label
        type: u1
      - id: version_major   # [2:4] u16 MAJOR version; 3 on v00
        type: u2
      - id: pci             # [4:6] physical cell id (0..1007)
        type: u2
      - id: cell_id_merged  # [6:14] u64 PLMN TBCD << 36 ORed with NCI << 28; not an NCGI
        type: u8
      - id: nr_arfcn        # [14:18] DL NR-ARFCN
        type: u4
      - id: nr_arfcn_2      # [18:22] second NR-ARFCN (== the cell's SIB1 UL point A)
        type: u4
      - id: dl_bandwidth    # [22:24] raw
        type: u2
      - id: ul_bandwidth    # [24:26] raw
        type: u2
      - id: nci             # [26:30] NR Cell Identity, low 32 bits
        type: u4
      - id: word_22         # [30:34] the v04 word_22 analogue; 4 on both records -> raw
        type: u4
      - id: tail_0_5_raw    # [34:40] unlabelled
        size: 6
      - id: tac             # [40:44] NR Tracking Area Code (24-bit, high byte 0)
        type: u4
      - id: nr_band         # [44:46] NR operating band number
        type: u2
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  v04:
    doc: 38 B SDX55 record (version byte + 37 B).
    seq:
      - id: version_hi      # [1] 0x00 corpus-wide; no label
        type: u1
      - id: version_major   # [2:4] u16 MAJOR version; 0 on v04
        type: u2
      - id: pci             # [4:6] physical cell id (0..1007)
        type: u2
      - id: nr_arfcn        # [6:10] DL NR-ARFCN
        type: u4
      - id: nr_arfcn_2      # [10:14] second NR-ARFCN (UL on v0x03; role unpinned here)
        type: u4
      - id: dl_bandwidth    # [14:16] raw
        type: u2
      - id: ul_bandwidth    # [16:18] raw
        type: u2
      - id: nci             # [18:22] NR Cell Identity, low 32 bits
        type: u4
      - id: word_22         # [22:26] live {0,1,3,4}, unlabelled -> raw
        type: u4
      - id: tail_0_5_raw    # [26:32] unlabelled
        size: 6
      - id: tac             # [32:36] NR Tracking Area Code (24-bit, high byte 0)
        type: u4
      - id: nr_band         # [36:38] NR operating band number
        type: u2
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  v02_v03:
    doc: 49 B SDX62 / SDX65 (0x02) and SDX72 (0x03) record (version byte + 48 B).
    seq:
      - id: version_hi      # [1] 0x00 corpus-wide; no label
        type: u1
      - id: version_major   # [2:4] u16 MAJOR version; 3 on v02_v03
        type: u2
      - id: subhdr_raw      # [4:7] 01 01 00 corpus-wide; unlabelled
        size: 3
      - id: pci             # [7:9] physical cell id (0..1007)
        type: u2
      - id: cell_global_id  # [9:17] 60-bit NCGI u64: PLMN TBCD << 36 | 36-bit NCI
        type: u8
      - id: nr_arfcn        # [17:21] DL NR-ARFCN
        type: u4
      - id: nr_arfcn_2      # [21:25] second NR-ARFCN (UL on v0x03)
        type: u4
      - id: dl_bandwidth    # [25:27] raw
        type: u2
      - id: ul_bandwidth    # [27:29] raw
        type: u2
      - id: nci             # [29:33] NR Cell Identity, low 32 bits (== cell_global_id low dword)
        type: u4
      - id: word_22         # [33:37] the v04 word_22 analogue; live {0,1,4}, unlabelled -> raw
        type: u4
      - id: tail_0_5_raw    # [37:43] unlabelled
        size: 6
      - id: tac             # [43:47] NR Tracking Area Code (24-bit, high byte 0)
        type: u4
      - id: nr_band         # [47:49] NR operating band number
        type: u2
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: ground, fixtures: 1}
  0x02: {f3: bound, verdict: ground, fixtures: 4}
  0x03: {f3: bound, verdict: ground, fixtures: 3}
  0x04: {f3: bound, verdict: ground, fixtures: 3}
