# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB0E1 - LTE NAS/ESM OTA Outgoing message.
# Layout only. Source of truth; do not hand-edit generated/.
#
# ONE .ksy PER DIAG CODE. 0xB0E1 is the LTE-NAS code that does NOT share
# the 0xB0E2/E3/EC/ED envelope: diaggrok's diag_0xb0e1.py has its OWN parser
# (parse_0xb0e1 -> Diag0xB0E1), NOT the shared _parse_nas_ota framer. Confirming
# that divergence early is exactly why the shared-envelope assumption
# had to be checked per code before authoring — a single shared LTE-NAS .ksy
# would have mis-modeled this record (reading its extra_hdr+seq_word as the start
# of the NAS PDU). So 0xB0E1 gets its own layout, per-version.
#
# Wire layout (diaggrok parse_0xb0e1 v5). The
# record is a TS 24.301 §9.1 SECURITY-PROTECTED NAS PDU behind the 4-byte DIAG
# NAS header. F3-grounded: each record is the same-tick protected outer of a
# 0xB0E3 message, 6 octets longer (15/15 F3-labelled, SDX20..SDX62).
#   [0]     u1    version        DIAG NAS extended-header version (== 1, gated)
#   [1]     u1    rrc_rel        (0x09)
#   [2]     u1    rrc_ver_major  (0x05)
#   [3]     u1    rrc_ver_minor  (0x00)
#   [4]     u1    sec_hdr_type (hi nibble, == 2) | prot_disc (lo nibble, == 7)
#   [5:9]   u4be  nas_mac        NAS-MAC, MSB first (TS 24.301 §9.5)
#   [9]     u1    nas_seq        UL NAS sequence number
#   [10:]   bytes inner_pdu      inner ESM message (ciphered unless EEA0)
#   nas_pdu = [4:], the whole protected PDU (what GSMTAP frames).
#
# ⛔ SUPERSEDED: the layout before the v5 fix read [4] as an opaque 0xB0E1-only
# `extra_hdr` (0x27 = sec_hdr 2 | PD 7) and [5:9] as a `seq_word`, with nas_pdu
# from [9]. That was the security header seen without its spec: seq_word was the
# NAS-MAC, and nas_pdu started one octet into the inner message's header (it
# swallowed nas_seq). diaggrok fixed it in v5; this layout follows.
#
# The .ksy stops at the opaque inner_pdu: the plaintext-APN DNS-label decode
# (fast.t-mobile.com on the LV55 EEA0 records) that diaggrok's `apn` surfaces is a
# label SCAN — SEMANTICS, out of the raw-field diff (the 0x1384 nmea_sentence
# rule). payload_size (== len) is a whole-payload aggregate, out of scope (the
# 0x1d20 data_density rule).
#
# Grounded byte-for-byte against diaggrok's raw view over the 4 committed real
# .bin fixtures (EM7511 rec0/rec1, the LV55 plaintext-APN record, and the
# dominant 65B MC7411 opaque record).
#
# PER-VERSION PROFILE (docs/ksy-profile.md). The root is
# `version` + a `body` switched on it: v0x01 is the only version diaggrok accepts
# (its byte-0 gate), and `_: unknown_version` keeps any other version's bytes
# instead of misreading them as v0x01. Paths are `body.<field>` (registry).
#
# nas_pdu is NOT in this spec. It is payload[4:], an OVERLAPPING view of the
# exact bytes sec_b0 | nas_mac | nas_seq | inner_pdu already read, and the
# profile refuses the `pos:` re-read that expressed it (deku reads each byte
# once). Every one of its bytes is still diffed through those four fields, and
# tests/test_diag_0xb0e1_per_version.py pins diaggrok's nas_pdu to their
# concatenation (MAC big-endian). The GSMTAP adapter slices payload[4:] itself.
meta:
  id: diag_0xb0e1
  title: DIAG log 0xB0E1 - LTE NAS ESM security-protected OTA outgoing
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] u8 - DIAG NAS extended-header version (== 1)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: v01
        _: unknown_version
types:
  v01:
    doc: |
      The TS 24.301 §9.1 security-protected NAS PDU behind the rest of the
      4-byte DIAG NAS header. Offsets below are record offsets.
    seq:
      - id: rrc_rel          # [1] u8 (0x09)
        type: u1
      - id: rrc_ver_major    # [2] u8 (0x05)
        type: u1
      - id: rrc_ver_minor    # [3] u8 (0x00)
        type: u1
      - id: sec_b0           # [4] u8 sec_hdr_type | prot_disc (split below)
        type: u1
      - id: nas_mac          # [5:9] u32 BIG-endian NAS-MAC in an LE record
        type: u4be
      - id: nas_seq          # [9] u8 UL NAS sequence number
        type: u1
      - id: inner_pdu        # [10:] inner ESM message, opaque here
        size-eos: true
    instances:
      sec_hdr_type:
        value: (sec_b0 >> 4) & 0x0f
      prot_disc:
        value: sec_b0 & 0x0f
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 4}
