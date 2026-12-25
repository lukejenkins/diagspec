# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x11EB - LOG_DATA_PROTOCOL_LOGGING_C: one DPL (Data Protocol
# Logging) user-plane record: an 8-byte DPL header followed by one segment
# (up to 256 bytes) of a logged packet, normally an IP datagram.
# Per-direction siblings 0x1574 / 0x1575 share
# the framing but have 0 corpus records, so they get no spec. Layout only.
# Source of truth; do NOT hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md. byte[0] is the version
# gate, {0x00, 0x01}: two silicon dialects. v0x00 is the Sierra MDM9x30 /
# MDM9x50 dialect (MC7455, EM7565, RC400L, 81UMV91B1), v0x01 everything newer
# (SDX55, SDX62, M3100, ...). They differ only in the VALUES of the
# payload_kind enum at +2 (v0x00 0x1c / 0x38 / 0x39 / 0x7b / ...; v0x01 0x01 /
# 0x02 / 0x23..0x25 / 0x41 / ...), not in any offset or width, so both versions
# share ONE layout-regime type, `dpl_v00_v01`. Anything else lands in
# `unknown_version` with its bytes kept (diaggrok returns None).
#
# EVERY BYTE IS A NAMED SEQ FIELD:
#   [0]    version
#   [1]    hdr_const       0x01 on all 724,511 corpus records (sidecar census)
#   [2]    payload_kind    dialect-specific subtype enum (values: enrichment)
#   [3]    direction_raw   0x40 TX / 0x00 RX (also 0x10 / 0x50, rare); the
#                          raw byte is diffed, diaggrok's `direction` string
#                          is enrichment
#   [4:6]  packet_seq      u16 packet sequence number, shared by all of a
#                          packet's segments
#   [6]    segment         segment index within the packet, 0..N-1
#   [7]    flags           0x80 = the packet's LAST segment, else 0x00
#   [8:]   body_raw        this segment's bytes, size-eos (256 on every
#                          non-last segment)
#
# SEGMENTATION (an audit of this spec; diaggrok v6). The
# first draft of this spec mirrored diaggrok v5, a u24 counter at [4:7] and an
# "IP-bearing" flag, and passed the four-way diff, because both sides read the
# same three bytes and every fixture had byte 6 = 0. The corpus disagreed:
# byte 6 counts the 256-byte segments of a packet under one u16 packet_seq,
# byte 7 marks the last one. Reassembling by (version, direction, packet_seq)
# gives 45,286 / 45,394 multi-segment packets whose concatenated body is
# exactly one IP datagram long. Evidence: diaggrok _dpl_helpers
# "Segmentation"; findings.md. Fixtures include a two-segment packet per
# dialect (real headers and lengths, synthetic bodies).
# diaggrok v6 also renamed `counter` -> `packet_seq`, because the meaning
# changed and 0x11EB is published: a stale reader of `counter` now fails
# loudly instead of silently getting different numbers.
#
# F3 / 0x60: F3 is silent on every DPL header field (v0x00 GROUND on internal
# evidence; v0x01 INCONCLUSIVE, 38 F3-bearing captures, no print carries a
# header value); 0x60 is present on 172 / 340 bearing captures but no event
# is declared to carry a DPL header value. The field names are internally
# grounded, not F3 labels: address reversal / TTL / ICMP-type agreement for
# direction, and the reassembly length self-check for packet_seq / segment /
# flags.
#
# RAW_FIELDS (diffed, both versions): version, hdr_const, payload_kind,
# direction_raw, packet_seq, segment, flags, body_raw.
# ENRICHMENT PUNT (out of the diff): the IP decode of body_raw (ip_version,
# ip_src, ip_dst, ip_proto, ip_ttl, ip_payload_len). diaggrok attempts it only
# on a single-segment packet (segment 0, flags 0x80) whose IPv4 total_length /
# IPv6 payload_length accounts for the record exactly; that self-checking gate
# reads the record length, which the profile cannot, and is semantics, not
# layout. Reassembling segments is cross-record. diaggrok's `direction` string
# and `last_segment` bool, and the payload_kind tables, are enrichment too.
# tests/test_diag_0x11eb_per_version.py re-runs the IP decode over the spec's
# own body_raw against diaggrok, and reassembles the two-segment fixtures.
meta:
  id: diag_0x11eb
  title: DIAG log 0x11EB - Data Protocol Logging (DPL) user-plane record
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] DPL dialect: 0x00 (MDM9x30/9x50) or 0x01
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x00: dpl_v00_v01
        0x01: dpl_v00_v01
        _: unknown_version
types:
  dpl_v00_v01:
    doc: >-
      The 8-byte DPL header (after the version byte) and one segment of the
      logged packet. One type for both dialects: they share every offset and
      width.
    seq:
      - id: hdr_const      # [1] 0x01 corpus-wide
        type: u1
      - id: payload_kind   # [2] dialect-specific subtype enum
        type: u1
      - id: direction_raw  # [3] 0x40 TX/uplink, 0x00 RX/downlink
        type: u1
      - id: packet_seq     # [4:6] u16 packet sequence number
        type: u2
      - id: segment        # [6] segment index within the packet
        type: u1
      - id: flags          # [7] 0x80 = last segment, 0x00 = more follow
        type: u1
      - id: body_raw       # [8:] this segment's bytes (256 unless last)
        size-eos: true
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x00: {f3: bound, verdict: ground, fixtures: 4}
  0x01: {f3: bound, verdict: silent, fixtures: 6}
