// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1391.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1391, 0")]
pub struct Diag0x1391 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1391Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1391Body {
    #[deku(id = "1")]
    QmuxV01(QmuxV01),
    #[deku(id = "254")]
    QmuxTruncatedFe(QmuxTruncatedFe),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1391Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1391Body::QmuxV01(v) => crate::rt::Dump::dump(v, o),
            Diag0x1391Body::QmuxTruncatedFe(v) => crate::rt::Dump::dump(v, o),
            Diag0x1391Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1391 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct QmuxV01 {
    #[deku(endian = "little")]
    pub qmux_length: u16,
    pub control_flag: u8,
    pub service: u8,
    pub client_id: u8,
    pub sdu_flags: u8,
    #[deku(ctx = "*service as i64")]
    pub txn: QmuxV01Txn,
    #[deku(endian = "little")]
    pub message_id: u16,
    #[deku(endian = "little")]
    pub tlv_length: u16,
    #[deku(count = "usize::try_from(*tlv_length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tlv_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum QmuxV01Txn {
    #[deku(id = "0")]
    TxnCtl(TxnCtl),
    #[deku(id_pat = "_", writer = "match self { Self::TxnSvc(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    TxnSvc(TxnSvc),
}

impl crate::rt::Dump for QmuxV01Txn {
    fn dump(&self, o: &mut String) {
        match self {
            QmuxV01Txn::TxnCtl(v) => crate::rt::Dump::dump(v, o),
            QmuxV01Txn::TxnSvc(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for QmuxV01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"qmux_length\":");
        crate::rt::Dump::dump(&self.qmux_length, o);
        o.push_str(",\"control_flag\":");
        crate::rt::Dump::dump(&self.control_flag, o);
        o.push_str(",\"service\":");
        crate::rt::Dump::dump(&self.service, o);
        o.push_str(",\"client_id\":");
        crate::rt::Dump::dump(&self.client_id, o);
        o.push_str(",\"sdu_flags\":");
        crate::rt::Dump::dump(&self.sdu_flags, o);
        o.push_str(",\"txn\":");
        crate::rt::Dump::dump(&self.txn, o);
        o.push_str(",\"message_id\":");
        crate::rt::Dump::dump(&self.message_id, o);
        o.push_str(",\"tlv_length\":");
        crate::rt::Dump::dump(&self.tlv_length, o);
        o.push_str(",\"tlv_raw\":");
        crate::rt::Dump::dump(&self.tlv_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct QmuxTruncatedFe {
    #[deku(endian = "little")]
    pub declared_qmux_length: u16,
    pub control_flag: u8,
    pub service: u8,
    pub client_id: u8,
    pub sdu_flags: u8,
    #[deku(ctx = "*service as i64")]
    pub txn: QmuxTruncatedFeTxn,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum QmuxTruncatedFeTxn {
    #[deku(id = "0")]
    TxnCtl(TxnCtl),
    #[deku(id_pat = "_", writer = "match self { Self::TxnSvc(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    TxnSvc(TxnSvc),
}

impl crate::rt::Dump for QmuxTruncatedFeTxn {
    fn dump(&self, o: &mut String) {
        match self {
            QmuxTruncatedFeTxn::TxnCtl(v) => crate::rt::Dump::dump(v, o),
            QmuxTruncatedFeTxn::TxnSvc(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for QmuxTruncatedFe {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"declared_qmux_length\":");
        crate::rt::Dump::dump(&self.declared_qmux_length, o);
        o.push_str(",\"control_flag\":");
        crate::rt::Dump::dump(&self.control_flag, o);
        o.push_str(",\"service\":");
        crate::rt::Dump::dump(&self.service, o);
        o.push_str(",\"client_id\":");
        crate::rt::Dump::dump(&self.client_id, o);
        o.push_str(",\"sdu_flags\":");
        crate::rt::Dump::dump(&self.sdu_flags, o);
        o.push_str(",\"txn\":");
        crate::rt::Dump::dump(&self.txn, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct TxnCtl {
    pub txn_id: u8,
}

impl crate::rt::Dump for TxnCtl {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"txn_id\":");
        crate::rt::Dump::dump(&self.txn_id, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct TxnSvc {
    #[deku(endian = "little")]
    pub txn_id: u16,
}

impl crate::rt::Dump for TxnSvc {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"txn_id\":");
        crate::rt::Dump::dump(&self.txn_id, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct UnknownVersion {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for UnknownVersion {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}
