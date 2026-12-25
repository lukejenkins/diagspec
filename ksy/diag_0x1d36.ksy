# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1d36 - IPA WAN bearer-stats snapshot at bearer deregistration.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: one type per wire version
# behind `switch-on: version`, no pos: instances. Corpus-uniform version=0x00 /
# size=144 across RM520N-GL SDX62, Inseego M3100, Sierra EM9291, Foxconn
# T99W373/T99W640 (v2). Any other version lands in
# `unknown_version` with its bytes kept (diaggrok declines it).
#
# The old flat spec kept body_raw = data[1:] as a raw passthrough and re-read
# every named field INSIDE it through `pos: N` instances (each byte read twice).
# Per version the named fields are plain seq fields in wire order, and the bytes
# diaggrok does not name are raw seq fields (`reserved_1`, `reserved_18`,
# `tail`), so the v00 seq covers [1:144] exactly once. diaggrok's body_raw is
# that concatenation; tests/test_diag_0x1d36_per_version.py pins it.
#
# valid_mask is the low byte of status_word (diaggrok reads both at +8). It is a
# value instance here (status_word & 0xff), so it stays in the three-way diff
# without a second read of byte +8.
#
# The 144 B size gate: v00 reads 52 B of named fields, then a 92 B `tail`, then
# `trailing` (size-eos). A short record is a parse error (diaggrok returns
# None); surplus bytes land in `trailing` (diaggrok also returns None, pinned).
#
# Field semantics (evidence lives in the diaggrok parser docstring):
#   bearer_uid   F3-GROUNDED: == ipa_wan.c "WAN get Bearer stats / WAN DS Bearer
#                Deregister ... uid = N" (7/7, 2 captures, qdb 6552b4be).
#   valid_mask   bit N (N=1..4) gates the u64 counter at 20 + 8*(N-1); measured
#                0 violations / 649 records.
#   pkts_*/bytes_*  pkts/bytes pairing measured (IP-packet-size ratios); slot 1
#                is the CANDIDATE downlink, slot 0 the CANDIDATE uplink.
#   stream_id    CANDIDATE counter-set id; status_word / word_12 raw.
#
# data_density / payload_size / counters_valid (diaggrok) are derived from the
# payload length or from valid_mask - not distinct positional fields, out of
# the layout/diff scope.
meta:
  id: diag_0x1d36
  title: DIAG log 0x1D36 - IPA WAN bearer statistics at deregistration
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] u8 - corpus invariant == 0x00 - dispatch key
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x00: v00
        _: unknown_version
types:
  v00:
    doc: 144 B record (version byte + 143 B body).
    seq:
      - id: reserved_1     # [1:4] raw; not named by diaggrok (inside body_raw)
        size: 3
      - id: config_word    # [4:8] u32 - == 4 on every sampled record
        type: u4
      - id: status_word    # [8:12] u32 - raw; low byte is valid_mask
        type: u4
      - id: word_12        # [12:16] u32 - raw; bit 31 toggles per record
        type: u4
      - id: stream_id      # [16] u8 - CANDIDATE counter-set / instance id
        type: u1
      - id: bearer_uid     # [17] u8 - IPA WAN bearer uid (F3-grounded)
        type: u1
      - id: reserved_18    # [18:20] raw; not named by diaggrok (inside body_raw)
        size: 2
      - id: pkts_0         # [20:28] u64 - packet counter, slot 0 (mask bit 1)
        type: u8
      - id: pkts_1         # [28:36] u64 - packet counter, slot 1 (mask bit 2)
        type: u8
      - id: bytes_0        # [36:44] u64 - byte counter, slot 0 (mask bit 3)
        type: u8
      - id: bytes_1        # [44:52] u64 - byte counter, slot 1 (mask bit 4)
        type: u8
      - id: tail           # [52:144] raw; zero on RM520N/EM9291, M3100 pointer-shaped words @68..
        size: 92
      - id: trailing       # empty on every 144 B record; surplus stays visible
        size-eos: true
    instances:
      valid_mask:          # [8] u8 - field-presence bitmask (bits 1..4 -> counters)
        value: status_word & 0xff
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: ground, fixtures: 4}
