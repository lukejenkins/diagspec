# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0xB0E0 - LTE NAS/ESM OTA Incoming message, security protected.
# Layout only. Source of truth; do not hand-edit generated/.
#
# ONE .ksy PER DIAG CODE. 0xB0E0 is the INCOMING twin of 0xB0E1 and, like
# it, does NOT use the shared 0xB0E2/E3/EC/ED plain-OTA envelope: diaggrok's
# diag_0xb0e0.py is its own parser (parse_0xb0e0 -> Diag0xB0E0), a structural
# mirror of the validated 0xB0E1 v5 frame.
#
# Wire layout (diaggrok parse_0xb0e0 v3). A TS 24.301 §9.1 SECURITY-PROTECTED NAS
# PDU behind the 4-byte DIAG NAS header:
#   [0]     u1    version        DIAG NAS extended-header version (== 1, gated)
#   [1]     u1    rrc_rel        (0x09)
#   [2]     u1    rrc_ver_major  (0x05)
#   [3]     u1    rrc_ver_minor  (0x00)
#   [4]     u1    sec_hdr_type (hi nibble, 1-4) | prot_disc (lo nibble, == 7)
#   [5:9]   u4be  nas_mac        NAS-MAC, MSB first (TS 24.301 §9.5)
#   [9]     u1    nas_seq        DL NAS sequence number
#   [10:]   bytes inner_pdu      inner ESM message (ciphered unless EEA0 / type 1|3)
#   nas_pdu = [4:], the whole protected PDU (what GSMTAP frames).
#
# ⚠️ ZERO CORPUS RECORDS: these builds log incoming protected ESM on
# 0xB0EA, never here. The fixtures are therefore synthetic
# (enrichment/py/diag_0xb0e0_fixture.py): the two records diaggrok's own tests
# build, plus a sec_hdr 1 and a sec_hdr 3 record for the v3 gate. The layout is
# the 0xB0E1 frame, which is F3-grounded on the outgoing direction (15/15).
#
# The spec reads the sec_hdr_type nibble and does not gate it. diaggrok v3 gates
# it to the protected types 1-4 (the DL path logs 2 and 3; the pre-v3 gate was
# the outgoing twin's 2 and would have dropped a real record). That gate is a
# parser decision, not layout, so it lives in diaggrok and the per-version test.
#
# The plaintext-APN DNS-label scan (`apn`) is SEMANTICS, out of the raw-field diff
# (the 0x1384 nmea_sentence rule). payload_size (== len) is a whole-payload
# aggregate, out of scope (the 0x1d20 data_density rule). is_uplink is a constant
# bool, out of the diff (a bool never reprs equal to a u1).
#
# PER-VERSION PROFILE (docs/ksy-profile.md). The root is `version` + a `body`
# switched on it: v0x01 is the only version diaggrok accepts, and
# `_: unknown_version` keeps any other version's bytes. nas_pdu is NOT modelled:
# it is payload[4:], an overlapping view of sec_b0 | nas_mac | nas_seq |
# inner_pdu (all diffed), which the profile refuses as a `pos:` re-read.
# tests/test_diag_0xb0e0_per_version.py pins diaggrok's nas_pdu to that
# concatenation, as 0xB0E1's test does.
meta:
  id: diag_0xb0e0
  title: DIAG log 0xB0E0 - LTE NAS ESM security-protected OTA incoming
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
      - id: nas_seq          # [9] u8 DL NAS sequence number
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
  0x01: {f3: bound, f3_scope: code, fixtures: 4}
