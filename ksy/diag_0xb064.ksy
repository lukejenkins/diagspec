# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xb064 - LTE MAC UL transport block. Layout only.
# Source of truth; do not hand-edit generated/.
#
# Facts are from the diaggrok parser (diag_0xb064.py v6). One wire
# version, v0x01, on every chipset: the LTE-MAC subpacket container that 0xB063
# v0x01 also uses (diag_0xb063.ksy). Each subpacket is a sized substream. A
# UL-TB subpacket (id 0x08) carries num_samples packed samples, then 0..3
# alignment bytes. The sample layout is picked by the subpacket version, and
# each layout regime is one type:
#   sp08 v1           MDM9x07 / 9x30 / 9x50   12 B + mac_hdr
#   sp08 v2 v3 v5 v8  SDX20..SDX55 (v2), SDX62 / SDX65 (v3), Orbic R562L5 (v5),
#                     Foxconn T99W640 (v8)    u8 sub_id_raw, u8 cell_id_raw, then the v1 sample
#   sp08 v7           SDX72 RG650V-NA         u8 prefix_raw, then the v1 sample
# Any other (id, version) keeps its body raw, as diaggrok does.
#
# v5 / v7 / v8 were found by an audit of this spec. diaggrok v5 left their
# samples in align_raw. The four corpus invariants that ground sp08
# v1..v3 (frame, tbs arithmetic, rlc_pdus == SDU subheaders, bsr_trig <-> BSR
# CE) hold on every v5 / v7 / v8 sample, and so does harq_id == (10*sfn + sf)
# mod 8. No F3 or 0x60 print covers v7, so its one prefix byte stays raw
# (prefix_raw), not named sub_id or cell_id.
#
# RAW_FIELDS: the header, every subpacket header, num_samples, align_raw and
# every sample byte (timing as sfn / subframe, the split diaggrok returns).
# Enrichment punt: rnti_type_name, bsr_trig_name and mac_subheaders (the
# TS 36.321 UL-SCH subheader + CE decode of mac_hdr) are derived, not layout.
meta:
  id: diag_0xb064
  title: DIAG log 0xB064 - LTE MAC UL transport block
  license: Apache-2.0
  endian: le
seq:
  - id: version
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
      - id: num_subpackets
        type: u1
      - id: hdr_raw
        size: 2
      - id: subpackets
        type: subpacket
        repeat: expr
        repeat-expr: num_subpackets
      - id: unparsed_raw    # bytes after the last subpacket (diaggrok: unparsed_raw)
        size-eos: true
  subpacket:
    seq:
      - id: subpacket_id
        type: u1
      - id: subpacket_version
        type: u1
      - id: subpacket_size  # includes this 4-byte header
        type: u2
      - id: body
        size: subpacket_size - 4
        if: subpacket_size >= 5
        type:
          # diaggrok walks samples only for id 0x08 with version 1 / 2 / 3 / 5 / 7 / 8
          switch-on: 'subpacket_id == 8 ? subpacket_version : 0'
          cases:
            1: ul_tb_v1
            2: ul_tb_v2_v3_v5_v8
            3: ul_tb_v2_v3_v5_v8
            5: ul_tb_v2_v3_v5_v8
            7: ul_tb_v7
            8: ul_tb_v2_v3_v5_v8
            _: subpacket_raw
  ul_tb_v1:
    seq:
      - id: num_samples
        type: u1
      - id: samples
        type: sample_v1
        repeat: expr
        repeat-expr: num_samples
      - id: align_raw
        size-eos: true
  ul_tb_v2_v3_v5_v8:
    seq:
      - id: num_samples
        type: u1
      - id: samples
        type: sample_v2_v3_v5_v8
        repeat: expr
        repeat-expr: num_samples
      - id: align_raw
        size-eos: true
  ul_tb_v7:
    seq:
      - id: num_samples
        type: u1
      - id: samples
        type: sample_v7
        repeat: expr
        repeat-expr: num_samples
      - id: align_raw
        size-eos: true
  subpacket_raw:
    doc: Not a UL-TB subpacket diaggrok walks; everything after num_samples is kept.
    seq:
      - id: num_samples
        type: u1
      - id: align_raw
        size-eos: true
  sample_v1:
    doc: sp08 version 1, 12 B + mac_hdr.
    seq:
      - id: harq_id
        type: u1
      - id: rnti_type       # 0 C-RNTI, 3 RA-RNTI (the RAR-granted Msg3)
        type: u1
      - id: timing          # sfn bits 4..15, subframe bits 0..3
        type: u2
      - id: tbs
        type: u2
      - id: rlc_pdus
        type: u1
      - id: padding_bytes
        type: u2
      - id: bsr_event_raw
        type: u1
      - id: bsr_trig        # 0 none, 3 Short BSR, 4 Long BSR
        type: u1
      - id: mac_hdr_len
        type: u1
      - id: mac_hdr
        size: mac_hdr_len
    instances:
      sfn:
        value: timing >> 4
      subframe:
        value: timing & 0xf
  sample_v2_v3_v5_v8:
    doc: sp08 version 2 / 3 / 5 / 8, a 2 B prefix then the version-1 sample.
    seq:
      - id: sub_id_raw
        type: u1
      - id: cell_id_raw
        type: u1
      - id: harq_id
        type: u1
      - id: rnti_type
        type: u1
      - id: timing
        type: u2
      - id: tbs
        type: u2
      - id: rlc_pdus
        type: u1
      - id: padding_bytes
        type: u2
      - id: bsr_event_raw
        type: u1
      - id: bsr_trig
        type: u1
      - id: mac_hdr_len
        type: u1
      - id: mac_hdr
        size: mac_hdr_len
    instances:
      sfn:
        value: timing >> 4
      subframe:
        value: timing & 0xf
  sample_v7:
    doc: sp08 version 7 (SDX72), a 1 B raw prefix then the version-1 sample.
    seq:
      - id: prefix_raw      # 00 on every corpus sample; no oracle names it
        type: u1
      - id: harq_id
        type: u1
      - id: rnti_type
        type: u1
      - id: timing
        type: u2
      - id: tbs
        type: u2
      - id: rlc_pdus
        type: u1
      - id: padding_bytes
        type: u2
      - id: bsr_event_raw
        type: u1
      - id: bsr_trig
        type: u1
      - id: mac_hdr_len
        type: u1
      - id: mac_hdr
        size: mac_hdr_len
    instances:
      sfn:
        value: timing >> 4
      subframe:
        value: timing & 0xf
  unknown_version:
    doc: A version this spec does not model; the bytes are kept.
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 8}
