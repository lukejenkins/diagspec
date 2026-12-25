# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB8C0 - NR5G L1 per-slot receive configuration.
# A nested TLV. Layout only. Source of truth; do NOT hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: `switch-on: version`, every
# byte a named sequential field, no pos: instances, no _io.
#
# VERSION GATE. byte[0] `version` selects one layout regime, shared by all three
# wire versions (the TLV grammar is self-describing, so the versions differ in
# which element types and lengths they carry, not in how the bytes are framed):
#
#   * version=0x08  SDX55 / SDX65 (RM500Q, EM9190, RXM-G1, M2000, FN980, LV55,
#                   SIM8202G-M2, R500L5): 1,712,177 corpus records, 16..4088 B.
#   * version=0x07  SDX62 / SDX65 (RM520N-GL, M3100): 89,185 records, 16..972 B.
#   * version=0x00  SDX62 (TCL MW513U): 13,956 records, 16..828 B.
#
# Any other version lands in `unknown_version` with its bytes kept (diaggrok
# declines it).
#
# FRAMING. A 4 B header (version, hdr_b1, companion, hdr_b3), then TLVs to the
# end of the record. Every TLV opens with a little-endian u32 header
#
#     bits  0..7   type
#     bits  8..19  length, in bytes, INCLUDING this header
#     bits 20..31  tag
#
# which is read here as four byte-aligned pieces (the 12-bit fields straddle
# byte 2, and a profile bit field may not cross a byte): tlv_type, len_lo, then
# byte 2 as tag_lo (its high nibble) and len_hi (its low nibble), then tag_hi.
# `length` and `tag` are value instances over those.
#
# A top-level TLV is a 0xFC container on 1,815,314 of 1,815,318 corpus records
# (one or two per record). A container's body is a run of child TLVs: 0xFE is a
# bare 4 B marker, anything else is an element whose first word is a timing
# word. The 16 B sentinel record is one container holding two markers.
#
# TAG IS A BACK-LINK. On every child TLV, marker or element, `tag` is the
# length in u32 words of the TLV before it, and 1 on a container's first child
# (the container header is one word). So a marker after a 48 B element has
# tag 12, and an element straight after a 48 B element has tag 12 too. A
# container's own tag is 0. Checked on 755,098 TLVs in 55,473 records of 43
# captures (ten device models, all three versions) with no exception; every
# marker there is 4 B.
#
# GROUNDING: F3-VERDICT v0x00 / v0x07 / v0x08 is GROUND.
#   sfn, slot      the firmware's own debug print "cmd id = N, sfn = M,
#                  fr_unit_slotn = K" is matched by an element logged within
#                  20 ms on all three versions (K = 4 * slot): 140/140 MW513U,
#                  352/352 RXM-G1, 472/474 RM520N-GL. LABELED.
#   timing_hi,     F3 SILENT. Raw bit fields of the timing word, positional
#   elem_rev,      names only. elem_rev takes one value per (version, element
#   seq_num        type) except v0x08 type 0x02; seq_num steps once per slot.
#   words          F3 SILENT on every word after the timing word (each 6..16 bit
#                  slice was joined to every printed value within 20 ms: chance
#                  level only), so they stay raw u32s. No name is invented.
#   0x60 events    present, no label (near-chance payload matches).
#
# RAW_FIELDS (15) = version, body.companion, the two container header values
# (length, tag) and, per child TLV in wire order, tlv_type / length / tag plus
# the element body's timing_word, sfn, slot, timing_hi, elem_rev, seq_num and
# words, and the marker body's raw bytes. An element-only field reads as absent
# on a marker, and the reverse.
#
# ENRICHMENT (out of the diff, pinned by the per-version test):
#   * the PDSCH scrambling seed. On a type 0x03 element of 52 B, the third word
#     after the timing word is the 3GPP TS 38.211 section 7.3.1.1 seed
#     n_RNTI * 2^15 + q * 2^14 + n_ID. diaggrok exposes rnti / codeword / n_id.
#     The profile has no list indexing, and a dedicated type for this one
#     element would take its other ten words out of the shared `words` field,
#     so the split of that word stays outside the layout.
#   * diaggrok's legacy overlapping views (record_descriptor, content_descriptor,
#     meas_config_flags, record_id), its counts (num_containers, num_slots,
#     num_cell_configs, num_body_words, payload_size) and `tiled`.
#
# WHERE THIS SPEC AND diaggrok DIFFER ON A RECORD THAT DOES NOT TILE. diaggrok
# walks the TLVs and reports `tiled`; a v0x07 / v0x08 record that fails keeps a
# header-only decode, a v0x00 one is declined. This spec has no such verdict. It
# reads any chain whose lengths fit, so:
#   * a top-level TLV that is not 0xFC keeps its body raw. On the four 4,088 B
#     corpus records that open with 0xFD that covers the lead and every element
#     after it; diaggrok v10 decodes those elements (a "spill" record);
#   * a TLV whose length is under 4 reads as a bare header;
#   * a non-marker child shorter than 8 B, or not a multiple of 4 B, keeps its
#     body raw.
# diaggrok calls each of these untiled, spill records apart. A length that overruns its parent, or bytes
# left over that cannot hold a header, is a parse error here.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0xb8c0.py::
# parse_0xb8c0) over the nine committed real-corpus .bin fixtures: four v0x00
# (MW513U), two v0x07 (RM520N-GL) and three v0x08 (RM500Q-AE and two more
# SDX55 records), a 16 B sentinel in each version.
meta:
  id: diag_0xb8c0
  title: DIAG log 0xB8C0 - NR5G L1 per-slot receive configuration
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] Layer-1 version gate: 0x00 / 0x07 / 0x08
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x00: v00_v07_v08
        0x07: v00_v07_v08
        0x08: v00_v07_v08
        _: unknown_version
types:
  v00_v07_v08:
    doc: The 3 remaining header bytes, then top-level TLVs to the end of the record.
    seq:
      - id: hdr_b1                # [1] 0x00 on 1,815,318 corpus records
        type: u1
      - id: companion             # [2] 0x03 on v0x00, 0x02 on v0x07, 0x00 on v0x08 (diaggrok companion)
        type: u1
      - id: hdr_b3                # [3] 0x00 on 1,815,318 corpus records
        type: u1
      - id: containers            # [4:] one or two 0xFC containers on every record that tiles
        type: container
        repeat: eos
  container:
    doc: A top-level TLV. Type 0xFC holds child TLVs; any other type keeps its body raw.
    seq:
      - id: tlv_type              # bits 0..7: 0xFC (0xFD on four 4,088 B corpus records)
        type: u1
      - id: len_lo                # bits 8..15: low 8 bits of the length
        type: u1
      - id: tag_lo                # bits 20..23: low 4 bits of the tag (high nibble of byte 2)
        type: b4
      - id: len_hi                # bits 16..19: high 4 bits of the length (low nibble of byte 2)
        type: b4
      - id: tag_hi                # bits 24..31: high 8 bits of the tag
        type: u1
      - id: body
        size: 'length >= 4 ? length - 4 : 0'
        type:
          switch-on: tlv_type
          cases:
            0xfc: container_body
            _: raw_body
    instances:
      length:                     # in bytes, header included
        value: (len_hi << 8) | len_lo
      tag:                        # 0 on every corpus container
        value: (tag_hi << 4) | tag_lo
  container_body:
    seq:
      - id: tlvs                  # child TLVs in wire order, markers included
        type: tlv
        repeat: eos
  tlv:
    doc: A child TLV. 0xFE is a marker; anything else is an element.
    seq:
      - id: tlv_type              # bits 0..7: 0xFE marker, else the element type (0x01..0x0A on the corpus)
        type: u1
      - id: len_lo                # bits 8..15
        type: u1
      - id: tag_lo                # bits 20..23
        type: b4
      - id: len_hi                # bits 16..19
        type: b4
      - id: tag_hi                # bits 24..31
        type: u1
      - id: body
        size: 'length >= 4 ? length - 4 : 0'
        type:
          switch-on: 'is_element ? 1 : 0'
          cases:
            1: element_body
            _: raw_body
    instances:
      length:                     # in bytes, header included
        value: (len_hi << 8) | len_lo
      tag:                        # the previous TLV's length in u32 words; 1 on a first child
        value: (tag_hi << 4) | tag_lo
      is_element:                 # true when the body is a timing word plus whole u32 words
        value: tlv_type != 0xfe and length >= 8 and length % 4 == 0
  element_body:
    doc: An element's body. The timing word is F3-grounded; the words after it are raw.
    seq:
      - id: timing_word           # u32: bits 0..1 zero, slot, SFN, then three raw fields
        type: u4
      - id: words                 # the u32 words after the timing word; raw
        type: u4
        repeat: eos
    instances:
      slot:                       # bits 2..6 - NR slot, 0..19 on every corpus element (F3 GROUND)
        value: (timing_word >> 2) & 0x1f
      sfn:                        # bits 7..16 - NR system frame number (F3 GROUND)
        value: (timing_word >> 7) & 0x3ff
      timing_hi:                  # bits 17..19 - raw (2 or 3)
        value: (timing_word >> 17) & 0x7
      elem_rev:                   # bits 20..23 - raw
        value: (timing_word >> 20) & 0xf
      seq_num:                    # bits 24..31 - raw; steps once per slot (diaggrok seq)
        value: timing_word >> 24
  raw_body:
    doc: Bytes kept as they are. Empty for a marker on every corpus record.
    seq:
      - id: raw
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: ground, fixtures: 4}
  0x07: {f3: bound, verdict: ground, fixtures: 2}
  0x08: {f3: bound, verdict: ground, fixtures: 3}
