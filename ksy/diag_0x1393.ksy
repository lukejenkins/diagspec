# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1393 - LOG_QMI_LINK_3_TX_PDU: one QMUX-framed QMI PDU the
# modem transmitted on QMI link 3 (modem -> host responses / indications).
# Layout only. Source of truth; do NOT hand-edit generated/.
#
# The record IS the whole QMUX frame, if_type byte included: the T99W640
# fox-unlock tool's raw 20 B UNLOCK response is byte-identical to a 0x1393
# record, and on SDX72 the apps-side rmnet bridge's F3 frame-size prints match
# the QMI-link record lengths in order (diaggrok _qmux_helpers docstring,
# "External grounding"). QMUX/QMI framing is universal across QMI implementations, so
# every header field below is spec ground truth, not a guessed invariant.
#
# Per-version profile, see docs/ksy-profile.md. byte[0] is the QMUX
# `if_type` marker (0x01), which is also what the family's gate and the
# corpus `size_byte0_pairs` call the version: 0x01 on every record of all 31
# bearing captures (EG25-G, SIM7600, NL668, EP06-A, EM060K, LM960, T99W175,
# T99W640). One wire version, so one case; anything else lands in
# `unknown_version` with its bytes kept (diaggrok returns None).
#
# The one in-version fork is QMI's transaction-id width: 1 byte for QMI_CTL
# (service 0x00), 2 bytes LE for every other service. It is an in-bytes switch
# on `service` (the 0xB800 nested-switch precedent), narrowed to the txn field
# alone, so message_id / tlv_length / tlvs keep one path on both branches. The
# harness registers one Variant per branch (`v01_ctl`, `v01_svc`), fixtures
# picked by the record's own service byte.
#
# EVERY BYTE IS A NAMED SEQ FIELD: the 6 B QMUX header, the SDU flags + txn +
# message id + TLV length, the TLV region as one raw `tlv_raw` of exactly
# tlv_length bytes, then `trailing`. diaggrok requires the TLV length to consume
# the record exactly and declines otherwise, so `trailing` is empty on every
# record it accepts; tests/test_diag_0x1393_per_version.py pins that.
#
# WHY THE TLV CHAIN IS NOT MODELLED, after the 0x1544 precedent. The region is
# a [u8 type][u16 LE len][value] chain and is walkable in Kaitai (a sized
# substream + `repeat: eos`), but an overrunning TLV then RAISES and the whole
# record is lost, header included. diaggrok's decode_qmi_tlvs instead keeps the
# record and reports `tlvs == []`. These C++ legs are the shipping
# kismet_cap_cell_diag decode path (it ships with no Python), so the layout stops at
# `tlv_raw`, which never fails, and the walk stays in enrichment. The per-version
# test re-walks `tlv_raw` on every fixture and checks it against diaggrok's
# `tlvs`, so the chain is still cross-checked, just outside the diff.
#
# RAW_FIELDS (diffed, both branches): version (= diaggrok if_type), qmux_length,
# control_flag, service, client_id, sdu_flags, txn.txn_id, message_id,
# tlv_length, tlv_raw.
# ENRICHMENT PUNT (out of the diff): the TLV walk (diaggrok tlvs[]), each TLV's
# `ascii` rendering and the result-TLV (type 0x02) result / error split, the
# NAS serving-system (msg 0x0024) and network-time (msg 0x004C) decodes, and the
# service-name table. Those read TLV values by (service, message_id), which is
# semantics, not layout.
meta:
  id: diag_0x1393
  title: DIAG log 0x1393 - QMI link 3 Tx PDU
  license: Apache-2.0
  endian: le
seq:
  - id: version            # [0] QMUX if_type marker, 0x01 (diaggrok if_type)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x01: qmux_v01
        _: unknown_version
types:
  qmux_v01:
    doc: QMUX header (6 B incl. if_type) + QMI SDU header + TLV region.
    seq:
      - id: qmux_length    # [1:3] bytes after if_type (= record length - 1)
        type: u2
      - id: control_flag   # [3] QMUX sender flag: 0x80 on TX (0x00 on the RX twin 0x1392)
        type: u1
      - id: service        # [4] QMI service id (0x00 CTL, 0x02 DMS, 0x03 NAS, ...)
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
      - id: trailing       # empty on every record diaggrok accepts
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
