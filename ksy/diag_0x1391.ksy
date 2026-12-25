# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1391 - LOG_QMI_LINK_2_TX_PDU: one QMUX-framed QMI PDU the
# modem transmitted on QMI link 2 (modem -> host responses / indications).
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# On the 0x1393 template, diag_0x1393.ksy; the TX twin of 0x1390. The
# record IS the whole QMUX frame, if_type byte included. RM520N-GL DMS 0x21 /
# 0x22 / 0x23 responses carry 'Quectel' / 'RM520N-GL' / the revision string, and
# the NAS 0x0024 decode was validated against AT+QENG across v6-v8. The LV55 NAS
# 0x004C indications match the 0xB0EC EMM Information they relay, 4/4.
# QMUX/QMI framing is universal across QMI implementations, so every header field below
# is spec ground truth, not a guessed invariant.
#
# Per-version profile, see docs/ksy-profile.md. byte[0] is the QMUX
# `if_type` marker, which the parser's gate calls the version
# ({0x01, 0xFE}). A corpus walk found:
# 59,466 records 0x01 + 2 records 0xFE over 303 bearing captures and more than
# twenty modems, MDM9x30 through SDX72.
#
# TWO CASES, ONE HEADER.
#   0x01 qmux_v01 - the whole frame, as on 0x1393.
#   0xFE qmux_truncated_fe - a TX frame's QMUX header logged WITHOUT its body:
#        fe | u16 qmux_length | 0x80 | service | client |
#        sdu_flags | txn, cut off before message_id. Grounded by pairing on the
#        Wistron LV55: each stub sits where the response to a specific 0x1390
#        FOTA request (svc 0x2A msg 0x24, txn 0x126 / 0x21D) would be, and its
#        declared length (553 / 598) is that full response's size - 1. So the
#        stub's `declared_qmux_length` describes the frame that was NOT logged,
#        not this record (it is NOT len - 1). The txn uses the same width switch
#        as v01. `trailing` keeps any byte past the txn (none in the corpus).
#
# The one in-version fork is QMI's transaction-id width: 1 byte for QMI_CTL
# (service 0x00), 2 bytes LE for every other service. It is an in-bytes switch
# on `service` (the 0xB800 nested-switch precedent), narrowed to the txn field
# alone, so message_id / tlv_length / tlv_raw keep one path on both branches.
# The harness registers one Variant per v01 branch (`v01_ctl`, `v01_svc`) and
# one for the stub (`vfe_svc`), fixtures picked by the record's own bytes.
#
# EVERY BYTE IS A NAMED SEQ FIELD: the 6 B QMUX header, the SDU flags + txn +
# message id + TLV length, the TLV region as one raw `tlv_raw` of exactly
# tlv_length bytes, then `trailing`. diaggrok decodes `qmi` only when the TLV
# length consumes the record exactly, so `trailing` is empty on every record it
# decodes; tests/test_diag_0x1391_per_version.py pins that. The corpus census's
# one 3,073 B Kismet-stress record (a 47 B DMS frame + 3,026 merged non-QMUX
# bytes) parses here with the surplus in `trailing`.
#
# WHY THE TLV CHAIN IS NOT MODELLED, after the 0x1544 precedent, as on 0x1393.
# A Kaitai walk (sized substream + `repeat: eos`) RAISES on an overrunning TLV
# and the whole record is lost, header included, in the shipping C++ leg
# (kismet_cap_cell_diag, whose native decode path ships with no Python). The layout stops at `tlv_raw`, which
# never fails; the per-version test re-walks it against diaggrok's `qmi.tlvs`.
#
# RAW_FIELDS v01 (diffed, both branches): version (= diaggrok version),
# qmux_length (= body_len), control_flag, service, client_id, sdu_flags,
# txn.txn_id, message_id, tlv_length, tlv_raw. RAW_FIELDS 0xFE: version,
# declared_qmux_length, control_flag, service, client_id, sdu_flags, txn.txn_id.
# ENRICHMENT PUNT (out of the diff): the TLV walk (diaggrok qmi.tlvs), each
# TLV's `ascii` rendering and the result-TLV result / error split, the NAS
# serving-system (msg 0x0024) and network-time (msg 0x004C) decodes, the
# service / flags name tables, and the legacy `apns` ASCII scrape of FOTA TLVs.
meta:
  id: diag_0x1391
  title: DIAG log 0x1391 - QMI link 2 Tx PDU
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] QMUX if_type marker: 0x01 frame, 0xFE header-only stub
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: qmux_v01
        0xfe: qmux_truncated_fe
        _: unknown_version
types:
  qmux_v01:
    doc: QMUX header (6 B incl. if_type) + QMI SDU header + TLV region.
    seq:
      - id: qmux_length    # [1:3] bytes after if_type (= record length - 1)
        type: u2
      - id: control_flag   # [3] QMUX sender flag: 0x80 on TX (0x00 on the RX twin 0x1390)
        type: u1
      - id: service        # [4] QMI service id (0x00 CTL, 0x02 DMS, 0x03 NAS, 0x10 LOC, 0x2A FOTA, ...)
        type: u1
      - id: client_id      # [5] QMI client id
        type: u1
      - id: sdu_flags      # [6] CTL: 0x01 resp / 0x02 ind; other services: 0x02 resp / 0x04 ind
        type: u1
      - id: txn            # [7] or [7:9]: width depends on service
        type:
          switch-on: service
          cases:
            0x00: txn_ctl
            _: txn_svc
      - id: message_id     # QMI message id, u16 LE
        type: u2
      - id: tlv_length     # byte length of the TLV region
        type: u2
      - id: tlv_raw        # exactly tlv_length bytes of QMI TLVs (walked in enrichment)
        size: tlv_length
      - id: trailing       # empty on every record diaggrok decodes as qmi
        size-eos: true
  qmux_truncated_fe:
    doc: >-
      The QMUX header of a TX frame logged without its body (byte0 0xFE),
      cut off after the transaction id.
    seq:
      - id: declared_qmux_length  # [1:3] qmux_length of the UNLOGGED frame (full frame = this + 1)
        type: u2
      - id: control_flag   # [3] 0x80, the TX sender bit
        type: u1
      - id: service        # [4] QMI service id
        type: u1
      - id: client_id      # [5] QMI client id
        type: u1
      - id: sdu_flags      # [6] SDU flags of the unlogged frame
        type: u1
      - id: txn            # [7] or [7:9]: width depends on service
        type:
          switch-on: service
          cases:
            0x00: txn_ctl
            _: txn_svc
      - id: trailing       # anything after the txn (empty on both corpus stubs)
        size-eos: true
  txn_ctl:
    doc: QMI_CTL (service 0x00) transaction id, 1 byte.
    seq:
      - id: txn_id
        type: u1
  txn_svc:
    doc: Non-CTL service transaction id, 2 bytes LE.
    seq:
      - id: txn_id
        type: u2
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: bound, verdict: ground, fixtures: 10}
  0xfe: {f3: bound, verdict: ground, fixtures: 1}
