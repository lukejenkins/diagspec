// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1507.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1507, 0")]
pub struct Diag0x1507 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1507Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1507Body {
    #[deku(id = "0")]
    V00(V00),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1507Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1507Body::V00(v) => crate::rt::Dump::dump(v, o),
            Diag0x1507Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1507 {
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
pub struct V00 {
    pub hdr_b1: u8,
    pub hdr_b2: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_3: Vec<u8>,
    #[deku(endian = "little")]
    pub mcc: u16,
    #[deku(endian = "little")]
    pub mnc: u16,
    #[deku(endian = "little")]
    pub tac: u16,
    #[deku(endian = "little")]
    pub cell_id: u32,
    pub state_a: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_17: Vec<u8>,
    pub state_b: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_21: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V00 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_b2\":");
        crate::rt::Dump::dump(&self.hdr_b2, o);
        o.push_str(",\"reserved_3\":");
        crate::rt::Dump::dump(&self.reserved_3, o);
        o.push_str(",\"mcc\":");
        crate::rt::Dump::dump(&self.mcc, o);
        o.push_str(",\"mnc\":");
        crate::rt::Dump::dump(&self.mnc, o);
        o.push_str(",\"tac\":");
        crate::rt::Dump::dump(&self.tac, o);
        o.push_str(",\"cell_id\":");
        crate::rt::Dump::dump(&self.cell_id, o);
        o.push_str(",\"state_a\":");
        crate::rt::Dump::dump(&self.state_a, o);
        o.push_str(",\"reserved_17\":");
        crate::rt::Dump::dump(&self.reserved_17, o);
        o.push_str(",\"state_b\":");
        crate::rt::Dump::dump(&self.state_b, o);
        o.push_str(",\"reserved_21\":");
        crate::rt::Dump::dump(&self.reserved_21, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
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
