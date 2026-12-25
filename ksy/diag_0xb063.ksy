# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xb063 - LTE MAC DL transport block. Layout only.
# Source of truth; do not hand-edit generated/.
#
# Per-version pilot of the profile (docs/ksy-profile.md). Facts
# are from the diaggrok parser (diag_0xb063.py). Modelled:
#   v0x01  classic LTE-MAC subpacket container (MDM9200 .. SDX24). Each
#          subpacket is a sized substream; DL-TB subpackets (id 0x07, version
#          1 / 2 / 4) carry num_samples packed samples, then 0..3 alignment bytes.
#   v0x31  SDX55: 8 B header + 532 B cell_stats (raw) + TB entries (raw).
#   v0x32  SDX6x / SDX72 (RM520N-GL, RG650V-NA): 8 B header (3 B hdr_raw + u32 num_entries) + TB
#          entries (raw, same constraint-search framing as v0x31).
#
# v0x31 / v0x32 entries stay raw in every target (a known limit of the
# profile): an SDU
# element can carry an RLC extension of n = byte9 item words then T trailer
# words (4n + 4T B), and no field gives T, so diaggrok frames entries by a
# constraint search, which neither Kaitai nor deku declares.
#
# Reviewed against diaggrok v6. v6 adds a relaxed fallback
# search (T in [1, min(3, 2n)], harq_id < 8; Orbic R500L5 v0x31, RG650V-NA
# v0x32) and a derived `framing_relaxed` flag. Neither changes a byte this spec
# reads, so no case changes. The v6 fixtures diff through the existing v31 / v32
# variants. tests/test_diag_0xb063_per_version.py checks that diaggrok's framed
# entries rebuild `entries_raw` byte for byte, which the field diff cannot see.
meta:
  id: diag_0xb063
  title: DIAG log 0xB063 - LTE MAC DL transport block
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
        0x31: v31
        0x32: v32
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
          # diaggrok walks samples only for id 0x07 with version 1 / 2 / 4
          switch-on: 'subpacket_id == 7 ? subpacket_version : 0'
          cases:
            1: dl_tb_v1
            2: dl_tb_v2
            4: dl_tb_v4
            _: subpacket_raw
  dl_tb_v1:
    seq:
      - id: num_samples
        type: u1
      - id: samples
        type: sample_v1
        repeat: expr
        repeat-expr: num_samples
      - id: align_raw
        size-eos: true
  dl_tb_v2:
    seq:
      - id: num_samples
        type: u1
      - id: samples
        type: sample_v2
        repeat: expr
        repeat-expr: num_samples
      - id: align_raw
        size-eos: true
  dl_tb_v4:
    seq:
      - id: num_samples
        type: u1
      - id: samples
        type: sample_v4
        repeat: expr
        repeat-expr: num_samples
      - id: align_raw
        size-eos: true
  subpacket_raw:
    doc: Not a DL-TB subpacket diaggrok walks; everything after num_samples is kept.
    seq:
      - id: num_samples
        type: u1
      - id: align_raw
        size-eos: true
  sample_v1:
    doc: subpacket_version 1 (MC7700), 10 B + mac_hdr.
    seq:
      - id: harq_id
        type: u1
      - id: rnti_type
        type: u1
      - id: timing          # sfn bits 4..15, subframe bits 0..3
        type: u2
      - id: tbs
        type: u2
      - id: v1_reserved_raw
        size: 3
      - id: mac_hdr_len
        type: u1
      - id: mac_hdr
        size: mac_hdr_len
    instances:
      sfn:
        value: timing >> 4
      subframe:
        value: timing & 0xf
  sample_v2:
    doc: subpacket_version 2, 12 B + mac_hdr.
    seq:
      - id: timing
        type: u2
      - id: rnti_type
        type: u1
      - id: harq_id
        type: u1
      - id: pmch_id
        type: u2
      - id: tbs
        type: u2
      - id: rlc_pdus
        type: u1
      - id: padding_bytes
        type: u2
      - id: mac_hdr_len
        type: u1
      - id: mac_hdr
        size: mac_hdr_len
    instances:
      sfn:
        value: timing >> 4
      subframe:
        value: timing & 0xf
  sample_v4:
    doc: subpacket_version 4, a 2 B prefix then the version-2 sample.
    seq:
      - id: sub_id_raw
        type: u1
      - id: cell_id_raw
        type: u1
      - id: timing
        type: u2
      - id: rnti_type
        type: u1
      - id: harq_id
        type: u1
      - id: pmch_id
        type: u2
      - id: tbs
        type: u2
      - id: rlc_pdus
        type: u1
      - id: padding_bytes
        type: u2
      - id: mac_hdr_len
        type: u1
      - id: mac_hdr
        size: mac_hdr_len
    instances:
      sfn:
        value: timing >> 4
      subframe:
        value: timing & 0xf
  v31:
    seq:
      - id: hdr_raw
        size: 3
      - id: num_entries
        type: u2
      - id: hdr_word6_raw
        type: u2
      - id: cell_stats_raw  # 19 x 28 B slots
        size: 532
      - id: entries_raw     # TB entries, framed by diaggrok's constraint search
        size-eos: true
  v32:
    doc: |
      8 B header + TB entries. Unlike v0x31 there is no cell_stats block and
      num_entries is a u32 (diaggrok: `unpack_from("<I", data, 4)`, entries
      from offset 8). The entries stay raw in every target (a known limit of
      the profile): diaggrok frames them by a constraint search.
    seq:
      - id: hdr_raw
        size: 3
      - id: num_entries
        type: u4
      - id: entries_raw     # TB entries, framed by diaggrok's constraint search
        size-eos: true
  unknown_version:
    doc: A version this spec does not model; its bytes are kept.
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 5}
  0x31: {f3: bound, verdict: ground, fixtures: 6}
  0x32: {f3: bound, verdict: ground, fixtures: 3}
