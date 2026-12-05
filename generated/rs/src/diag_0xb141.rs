// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb141.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb141, 0")]
pub struct Diag0xb141 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb141Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb141Body {
    #[deku(id = "121")]
    V79(V79),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb141Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb141Body::V79(v) => crate::rt::Dump::dump(v, o),
            Diag0xb141Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb141 {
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
pub struct V79 {
    pub hdr_b1: u8,
    #[deku(endian = "little")]
    pub hdr_reserved: u16,
    #[deku(count = "usize::try_from((*hdr_b1 as i64) >> 3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub records: Vec<Record>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V79 {
    pub fn num_records(&self) -> i64 {
        (self.hdr_b1 as i64) >> 3_i64
    }
    pub fn hdr_b1_low(&self) -> i64 {
        (self.hdr_b1 as i64) & 7_i64
    }
}

impl crate::rt::Dump for V79 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_reserved\":");
        crate::rt::Dump::dump(&self.hdr_reserved, o);
        o.push_str(",\"records\":");
        crate::rt::Dump::dump(&self.records, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"num_records\":");
        crate::rt::Dump::dump(&self.num_records(), o);
        o.push_str(",\"hdr_b1_low\":");
        crate::rt::Dump::dump(&self.hdr_b1_low(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Record {
    #[deku(endian = "little")]
    pub sfn: u16,
    pub subframe: u8,
    pub reserved_3: u8,
    #[deku(endian = "little")]
    pub num_rx: u32,
    #[deku(endian = "little")]
    pub reserved_8: u32,
    #[deku(endian = "little")]
    pub reserved_12: u32,
    #[deku(endian = "little", count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub coef_a_q14: Vec<u16>,
    #[deku(endian = "little", count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub coef_b_q14: Vec<u16>,
    #[deku(endian = "little")]
    pub word_32: u32,
    #[deku(endian = "little")]
    pub word_36: u32,
    #[deku(endian = "little")]
    pub word_40: u32,
    #[deku(endian = "little")]
    pub word_44: u32,
    #[deku(endian = "little")]
    pub word_48: u32,
}

impl crate::rt::Dump for Record {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sfn\":");
        crate::rt::Dump::dump(&self.sfn, o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe, o);
        o.push_str(",\"reserved_3\":");
        crate::rt::Dump::dump(&self.reserved_3, o);
        o.push_str(",\"num_rx\":");
        crate::rt::Dump::dump(&self.num_rx, o);
        o.push_str(",\"reserved_8\":");
        crate::rt::Dump::dump(&self.reserved_8, o);
        o.push_str(",\"reserved_12\":");
        crate::rt::Dump::dump(&self.reserved_12, o);
        o.push_str(",\"coef_a_q14\":");
        crate::rt::Dump::dump(&self.coef_a_q14, o);
        o.push_str(",\"coef_b_q14\":");
        crate::rt::Dump::dump(&self.coef_b_q14, o);
        o.push_str(",\"word_32\":");
        crate::rt::Dump::dump(&self.word_32, o);
        o.push_str(",\"word_36\":");
        crate::rt::Dump::dump(&self.word_36, o);
        o.push_str(",\"word_40\":");
        crate::rt::Dump::dump(&self.word_40, o);
        o.push_str(",\"word_44\":");
        crate::rt::Dump::dump(&self.word_44, o);
        o.push_str(",\"word_48\":");
        crate::rt::Dump::dump(&self.word_48, o);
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
