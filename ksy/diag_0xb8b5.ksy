# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xb8b5 - NR5G MAC Tx-power dist stats, chipset-divergent structural decode.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, docs/ksy-profile.md: one type per wire version
# behind `switch-on: version` (the u32 at [0:4]), no pos: instances, no _io.
# `subversion` (byte[2]) is a value instance, (version >> 16) & 0xff.
#
#   * version 0x00030000 / 0x00030001 -> `v3`, the self-describing entry layout
#     diaggrok's v6 parser reads: a 12 B header (version,
#     field_a u32, field_b u32 whose LOW BYTE is the entry count) then `count`
#     16 B entries (field_d u32, field_c u32, tail 8 B), so len == 12 + 16*count.
#     12 B = 0 entries (the header-only form), 28 B = 1 (RM520N-GL / EM9291
#     SDX62), 44 B = 2 (NR UL CA; T99W373 SDX35, T99W640 SDX7x). 0x00030001 is
#     the T99W640 bring-up minor revision with the same layout.
#   * version 0x00020000 -> `v2`, the SDX55 98 B TLV shell: 11 reserved bytes,
#     marker u8 @15, tlv_header u32 @16, counter u32 @20, 74 reserved bytes
#     (TRUE offsets, corpus-locked over 35 real EM9190 records).
#   * anything else -> `unknown_version`, bytes kept (diaggrok declines).
#
# The count rule is structural here: `entries` repeats `count` times and
# `trailing` (size-eos) holds the rest. A record shorter than its count claims
# is a parse error (diaggrok: None); a longer one leaves bytes in `trailing`
# (diaggrok: None, its gate is `len == 12 + 16*count`). The pin test checks both.
#
# PARSE-IF-IT-FITS EXEMPTION: the 90 B v3 TLV shell (Inseego M3100,
# RM520N-GL under QSH; marker@7, tlv_header@8, counter@12, counter2 u16@18) is
# told apart from the entry forms by LENGTH ALONE. An idle shell's first 12 B
# (00000300 00000001 00000000) are byte-identical to a real 12 B header-only
# record. The profile has no end-of-stream test, so this spec does NOT model
# the shell: it parses as a v3 header (+ count entries) with a non-empty
# `trailing`. tests/test_diag_0xb8b5_per_version.py pins diaggrok's shell
# fields to the record's bytes at the shell offsets, written out independently.
#
# The 140 B v3 idle form (TCL MW513U) falls under the same exemption: a header
# whose count is 0, then 128 zero bytes, told apart from the 12 B header-only
# record by length alone. Here the 128 bytes land in `trailing`; diaggrok keeps
# them raw as slots_raw. The same test pins the two as equal.
#
# Overlapping views diaggrok exposes (pinned, not diffed): top-level field_d /
# field_c / tail are entry 0 (or, header-only, tail = field_b's 4 bytes);
# entries[].tail is a hex string there and bytes here.
#
# payload_size (diaggrok) is len(data), is_header_only / is_tlv_shell /
# reserved_all_zero are derived booleans, nr_band is derived (field_d + 1,
# F3-grounded): all out of the layout/diff scope.
meta:
  id: diag_0xb8b5
  title: DIAG log 0xB8B5 - NR5G MAC Tx power distribution statistics
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0:4] u32 - 0x00030000 / 0x00030001 (v3) or 0x00020000 (SDX55 v2)
    type: u4             #   == subversion << 16 (+ the v3.1 minor byte); dispatch key
  - id: body
    type:
      switch-on: version
      cases:
        0x00030000: v3
        0x00030001: v3
        0x00020000: v2
        _: unknown_version
instances:
  subversion:            # byte[2]: 0x03 v3 / 0x02 v2 (the 0xB971 convention)
    value: (version >> 16) & 0xff
types:
  v3:
    doc: 12 B header + count 16 B entries (len == 12 + 16*count).
    seq:
      - id: field_a        # [4:8] u32 raw (byte[7] = 0x01 anchor)
        type: u4
      - id: field_b        # [8:12] u32 raw; low byte is the entry count
        type: u4
      - id: entries        # [12:12+16*count]
        type: entry
        repeat: expr
        repeat-expr: count
      - id: trailing       # empty on every entry-form record; the rest of the 90 B shell / 140 B idle form lands here
        size-eos: true
    instances:
      count:               # [8] u8 - entry count (byte[8])
        value: field_b & 0xff
  entry:
    seq:
      - id: field_d        # NR operating band - 1 (F3-grounded, cc_idx i == entry i)
        type: u4
      - id: field_c        # raw (measurement magnitude candidate)
        type: u4
      - id: tail           # raw 8 B (byte 6 a small varying int on active captures)
        size: 8
  v2:
    doc: SDX55 98 B TLV shell (EM9190).
    seq:
      - id: reserved_4     # [4:15] all-zero corpus-wide
        size: 11
      - id: marker         # [15] constant 0x01 across every observed v2 record
        type: u1
      - id: tlv_header     # [16:20] tag 0x0001 + len (0 idle); high u16 = NR band - 1
        type: u4
      - id: counter        # [20:24] free-running monotonic (0 idle)
        type: u4
      - id: reserved_24    # [24:98] all-zero corpus-wide (incl. the 70 B TLV body)
        size: 74
      - id: trailing       # empty on every 98 B record; surplus stays visible
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x20000: {f3: untracked, fixtures: 4}
  0x30000: {f3: untracked, fixtures: 8}
  0x30001: {f3: untracked, fixtures: 3}
