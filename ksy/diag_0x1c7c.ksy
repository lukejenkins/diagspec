# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1c7c - ME-engine telemetry, GNSS.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: byte[0] `version` selects
# one of TWO generations behind `switch-on`, every byte is a sequential seq
# field, and there are no pos: instances.
#
#   * version 0x01 (`v1`) - the SDX55 / Inseego M3100 "$PQME" generation,
#     202 B fixed:
#       [1]       flag_high      0x00 on SDX55/SDX62; a per-talker ID on the M3100
#       [2:101]   ascii_window   the $PQME* sentence, its CR/LF/NUL run and a
#                                live pre-tail residue (enrichment, see below)
#       [101:201] tail_u32       25 x u32-LE, END-ANCHORED at a fixed offset
#       [201]     tail_byte_201  one trailing byte outside the u32 array
#
#   * version 0x02 (`v2`) - the SDX62 binary generation, a TLV CHAIN
#     (diaggrok v16): [1] n_entries, then n_entries x (tag u1, tag_version
#     u1, length u1, body[length]), consuming the payload exactly. Each
#     (tag, tag_version) has one length on every vendor seen. byte[1] was
#     called the "subtype" and bytes [2:5] the anchors of fixed "templates":
#     they are the entry count and the FIRST entry's header, and a template is
#     a packing (which entries the firmware queued into one record).
#
#     Each entry's body is a sized substream switched on
#     (tag << 16 | tag_version << 8 | length): one type per (tag, version,
#     length) that carries a field diaggrok names, `raw_body` otherwise. The
#     typed bodies name diaggrok's fields and keep every other byte as
#     raw_<body offset>:
#
#       tag ver len  type        named (body offset)       diaggrok template (entry #)
#       14  1   17   tag14_v1    vendor_tag_lo/hi 6/7,     Sub01 vendor_signature (0)
#                                vendor_flag 8, vendor_flag2 13
#       2c  3   55   tag2c_v3    state_flag_a 0            Sub03 (0)
#       22  1   52   tag22_v1    state_flag_b 6            Sub03 (1)
#       00  1   117  tag00_v1    clock_vendor 24, vendor_byte 32   Sub05 365 B (0)
#       2d  1   51   tag2d_v1    clock_eng_a 2             Sub05 365 B (1)
#       2b  1   56   tag2b_v1    clock_eng_b 0             Sub05 365 B (3)
#       27  1   46   tag27_v1    clock_eng 0, vendor_byte 17       Sub05Sz229 (0)
#       1c  1   81   tag1c_v1    clock_lead 76, engine_clock 77    Sub07Tag25 (4)
#       1d  1   61   tag1d_v1    clock_lead 56, engine_clock 57    Sub07Tag25 echo1 (5)
#       32  1   47   tag32_v1    clock_lead 40, engine_clock 41    Sub07Tag25 echo2 (6)
#       05  1   49   tag05_v1    engine_clock 2            Sub07Tag03 (1)
#       0b  1   43   tag0b_v1    record_seq 0              Sub07Tag03 (2)
#       0c  1   40   tag0c_v1    record_seq 0              Sub07Tag03 seq_siblings[0] (3)
#       30  2   71   tag30_v2    record_seq 0              Sub07Tag03 seq_siblings[1] (5)
#       17  1   38   tag17_v1    record_seq 2              Sub07Tag09 (4)
#       0e  1   72   tag0e_v1    seq_counter 0, seq_counter_paired 4,
#                                counter_c 17              Sub09 (0)
#       10  1   43   tag10_v1    vendor_signature 0, fine_clock 2  Sub09 (1)
#
#     A typed body is layout of its tag, so it applies wherever the tag
#     appears: tag 0x2c v3 opens the 127 B Sub03 record and sits third in the
#     229 B one. diaggrok names a field only in its template.
#
# --- THE DIAGGROK FIX THIS LAYOUT FOUND (diaggrok v17) ---
# Read as a chain, five of diaggrok's v16 template fields straddled an
# entry boundary. tag=0x25's clock was read one byte early (@218, so
# (clock << 8 | 0x01): the "+256000/record" cadence); it is u32-LE @219 =
# entry 0x1c body[77:81], +1000/record, echoed in entries 0x1d / 0x32.
# tag=0x03's clock likewise (@69 -> @70 = entry 0x05 body[2:6]); its
# "u32-BE record_seq @117 + siblings @163/@240" began on the (tag, version,
# length) headers of entries 0x0b / 0x0c / 0x30, whose bodies open with ONE
# u32-LE sequence number; tag=0x09's "u32-BE @254" began on entry 0x17's
# length byte (the counter is body[2:6]). diaggrok v17 reads all of them
# inside their entries; the generated code and diaggrok now agree on every
# fixture, and the old reads are pinned as what they were in
# tests/test_diag_0x1c7c_per_version.py.
#
# --- DIFF SEAM (the equivalence registry) ---
# One Variant per diaggrok dataclass with fixtures: v1, and for v2 Sub01,
# Sub03, Sub05, Sub05Sz229, Sub07Tag25, Sub07Tag03, Sub07Tag09, Sub09 and the
# generic Report. Every v2 Variant diffs n_entries and the chain's
# entries[].tag / .tag_version / .length (diaggrok v17 carries `entries` on
# every template); a template Variant also diffs its named fields by entry
# position (body.entries[k].body.<field>, equivalence.resolve_path).
#
# --- DELIBERATE DIVERGENCES FROM DIAGGROK (pinned in the per-version test) ---
# 1. Which template a v2 record is (size + first-entry anchors + tag=0x25's
#    echo agreement) is diaggrok's classification over the chain, not a
#    layout: this spec reads every v2 record as the chain.
# 2. diaggrok declines a chain that does not close; here the surplus lands in
#    `trailing`. A chain that runs short is a parse error in both. At every
#    cut of every fixture the two agree: a prefix never has surplus.
# 3. diaggrok declines an empty chain (`02 00`) and a v1 record whose byte 2
#    is not '$'; this spec parses both (an empty `entries`; `ascii_window`
#    keeps the byte). Neither is a prefix of a fixture.
#
# --- ENRICHMENT PUNTS (layout here, out of the diff) ---
# 1. The v1 $PQME sentence split: diaggrok finds the sentence with a '$'
#    search, ends it at the first CR / LF / NUL, comma-splits it (PWRRPT /
#    CC) and slices `pre_tail_residue` from the end of the terminator run to
#    @101. All scans, so [2:101] is ONE opaque `ascii_window`; the test pins
#    that it starts with the sentence and ends with the residue.
# 2. v2 entry bodies other than the named fields: per-tag RE frontier. No F3
#    site prints any v2 field (F3 checked by subsystem label on the SDX62
#    captures), so they stay raw.
# 3. Derived views: v1 `flag` (version | flag_high << 8), `trailer`,
#    `trailer_has_dead_marker`, the parsed sentence; v2 `header_const` (the
#    first entry's header, diffed as entries[0]), `report_tag` (diffed),
#    `engine_clock_echoes_ok`, payload_size, entry `offset`.
#
# Grounded byte-for-byte against diaggrok (parsers/diag_0x1c7c.py) on 5 v1
# fixtures (SDX55 PWRRPT / CC, M3100 BL / CC) and 27 v2 records (Quectel
# RM520N-GL, Sierra EM9291, Casa CFW3212, Foxconn T99W640; SDX6x / SDX7x).
meta:
  id: diag_0x1c7c
  title: DIAG log 0x1C7C - GNSS ME-engine telemetry
  license: Apache-2.0
  endian: le
seq:
  - id: version              # [0] 0x01 = $PQME 202 B / 0x02 = SDX62 TLV chain
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v1
        0x02: v2
        _: unknown_version
types:
  v1:
    doc: 202 B $PQME record (version byte + 201 B).
    seq:
      - id: flag_high        # [1] 0x00 SDX55/SDX62; per-talker ID on the M3100
        type: u1
      - id: ascii_window     # [2:101] sentence + CR/LF/NUL run + pre-tail residue
        size: 99
      - id: tail_u32         # [101:201] 25 x u32-LE, end-anchored
        type: u4
        repeat: expr
        repeat-expr: 25
      - id: tail_byte_201    # [201] outside the u32 array
        type: u1
      - id: trailing         # empty on every fixture (diaggrok reads [0:202])
        size-eos: true
  v2:
    doc: SDX62 TLV chain, [1] n_entries then n_entries entries.
    seq:
      - id: n_entries        # [1] diaggrok `subtype` (templates) / `n_entries` (Report)
        type: u1
      - id: entries
        type: v2_entry
        repeat: expr
        repeat-expr: n_entries
      - id: trailing         # empty iff the chain closes (diaggrok declines otherwise)
        size-eos: true
  v2_entry:
    seq:
      - id: tag
        type: u1
      - id: tag_version
        type: u1
      - id: length
        type: u1
      - id: body
        size: length
        type:
          switch-on: (tag << 16) | (tag_version << 8) | length
          cases:
            0x140111: tag14_v1
            0x2c0337: tag2c_v3
            0x220134: tag22_v1
            0x000175: tag00_v1
            0x2d0133: tag2d_v1
            0x2b0138: tag2b_v1
            0x27012e: tag27_v1
            0x1c0151: tag1c_v1
            0x1d013d: tag1d_v1
            0x32012f: tag32_v1
            0x050131: tag05_v1
            0x0b012b: tag0b_v1
            0x0c0128: tag0c_v1
            0x300247: tag30_v2
            0x170126: tag17_v1
            0x0e0148: tag0e_v1
            0x10012b: tag10_v1
            _: raw_body
  raw_body:
    seq:
      - id: raw
        size-eos: true
  # --- typed entry bodies; offsets are body-relative ---
  tag14_v1:
    doc: 17 B. The whole 22 B Sub01 record's one entry.
    seq:
      - id: raw_0            # [0:6] (0x72 0x05 / 0x74 0x09 + 4 B on the two vendors)
        size: 6
      - id: vendor_tag_lo    # [6]  0x72 Quectel / 0x73 Sierra
        type: u1
      - id: vendor_tag_hi    # [7]  0x05 Quectel / 0x09 Sierra
        type: u1
      - id: vendor_flag      # [8]
        type: u1
      - id: raw_9
        size: 4
      - id: vendor_flag2     # [13] 0x01 Quectel / 0x00 Sierra
        type: u1
      - id: raw_14
        size: 3
  tag2c_v3:
    doc: 55 B. Sub03's first entry.
    seq:
      - id: state_flag_a     # [0] {0x80, 0x02}
        type: u1
      - id: raw_1
        size: 54
  tag22_v1:
    doc: 52 B. Sub03's second entry.
    seq:
      - id: raw_0
        size: 6
      - id: state_flag_b     # [6] {0x0F, 0x01}
        type: u1
      - id: raw_7
        size: 45
  tag00_v1:
    doc: 117 B. The 365 B Sub05 record's first entry.
    seq:
      - id: raw_0
        size: 24
      - id: clock_vendor     # [24:28] u32-LE wall clock, vendor rate (+1000 Q / +991 S)
        type: u4
      - id: raw_28
        size: 4
      - id: vendor_byte      # [32] 0x02 Quectel / 0x04 Sierra
        type: u1
      - id: raw_33
        size: 84
  tag2d_v1:
    doc: 51 B. The 365 B Sub05 record's second entry.
    seq:
      - id: raw_0
        size: 2
      - id: clock_eng_a      # [2:6] u32-LE engine tick, +1000/record
        type: u4
      - id: raw_6
        size: 45
  tag2b_v1:
    doc: 56 B. The 365 B Sub05 record's fourth entry.
    seq:
      - id: clock_eng_b      # [0:4] u32-LE engine tick, +1000/record
        type: u4
      - id: raw_4
        size: 52
  tag27_v1:
    doc: 46 B. The 229 B Sub05 record's first entry.
    seq:
      - id: clock_eng        # [0:4] u32-LE engine tick, +~1000/record
        type: u4
      - id: raw_4
        size: 13
      - id: vendor_byte      # [17] 0x14 Quectel / 0x11 Sierra
        type: u1
      - id: raw_18
        size: 28
  tag1c_v1:
    doc: 81 B. Sub07 tag=0x25's fifth entry; ends with the engine clock.
    seq:
      - id: raw_0
        size: 76
      - id: clock_lead       # [76] 0x01 on every record seen
        type: u1
      - id: engine_clock     # [77:81] u32-LE, +1000/record (diaggrok v17)
        type: u4
  tag1d_v1:
    doc: 61 B. Sub07 tag=0x25's sixth entry; its copy of the clock.
    seq:
      - id: raw_0
        size: 56
      - id: clock_lead       # [56] 0x01 on every record seen
        type: u1
      - id: engine_clock     # [57:61] == tag1c_v1.engine_clock (echo1)
        type: u4
  tag32_v1:
    doc: 47 B. Sub07 tag=0x25's seventh entry; its copy of the clock.
    seq:
      - id: raw_0
        size: 40
      - id: clock_lead       # [40] 0x01 on every record seen
        type: u1
      - id: engine_clock     # [41:45] == tag1c_v1.engine_clock (echo2)
        type: u4
      - id: raw_45
        size: 2
  tag05_v1:
    doc: 49 B. Sub07 tag=0x03's second entry.
    seq:
      - id: raw_0            # [0:2] e.g. 0x76 0x05 / 0x76 0x09 / 0x73 0x09
        size: 2
      - id: engine_clock     # [2:6] u32-LE, +1000/record (diaggrok v17)
        type: u4
      - id: raw_6
        size: 43
  tag0b_v1:
    doc: 43 B. Sub07 tag=0x03's third entry.
    seq:
      - id: record_seq       # [0:4] u32-LE, +1/record (diaggrok v17)
        type: u4
      - id: raw_4
        size: 39
  tag0c_v1:
    doc: 40 B. Sub07 tag=0x03's fourth entry.
    seq:
      - id: record_seq       # [0:4] == tag0b_v1.record_seq (seq_siblings[0])
        type: u4
      - id: raw_4
        size: 36
  tag30_v2:
    doc: 71 B. Sub07 tag=0x03's sixth entry.
    seq:
      - id: record_seq       # [0:4] == tag0b_v1.record_seq (seq_siblings[1])
        type: u4
      - id: raw_4
        size: 67
  tag17_v1:
    doc: 38 B. Sub07 tag=0x09's fifth entry.
    seq:
      - id: raw_0            # [0:2] 0x00 0x01 on every record seen
        size: 2
      - id: record_seq       # [2:6] u32-LE, +1/record (diaggrok v17)
        type: u4
      - id: raw_6
        size: 32
  tag0e_v1:
    doc: 72 B. Sub09's first entry.
    seq:
      - id: seq_counter          # [0:4] u32-LE, +1/record
        type: u4
      - id: seq_counter_paired   # [4:8] u32-LE, seq_counter + a firmware constant
        type: u4
      - id: raw_8
        size: 9
      - id: counter_c            # [17:21] u32-LE third monotonic counter
        type: u4
      - id: raw_21
        size: 51
  tag10_v1:
    doc: 43 B. Sub09's second entry.
    seq:
      - id: vendor_signature # [0:2] 0x72 0x05 Quectel / 0x74 0x09 Sierra
        size: 2
      - id: fine_clock       # [2:6] u32-LE fine clock
        type: u4
      - id: raw_6
        size: 37
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 5}
  0x02: {f3: bound, verdict: ground, fixtures: 27}
