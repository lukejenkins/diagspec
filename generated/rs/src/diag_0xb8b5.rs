// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb8b5.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb8b5, 0")]
pub struct Diag0xb8b5 {
    #[deku(endian = "little")]
    pub version: u32,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb8b5Body,
}

impl Diag0xb8b5 {
    pub fn subversion(&self) -> i64 {
        ((self.version as i64) >> 16_i64) & 255_i64
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb8b5Body {
    #[deku(id = "196608")]
    V3Id30000(V3),
    #[deku(id = "196609")]
    V3Id30001(V3),
    #[deku(id = "131072")]
    V2(V2),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb8b5Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb8b5Body::V3Id30000(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8b5Body::V3Id30001(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8b5Body::V2(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8b5Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb8b5 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push_str(",\"subversion\":");
        crate::rt::Dump::dump(&self.subversion(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V3 {
    #[deku(endian = "little")]
    pub field_a: u32,
    #[deku(endian = "little")]
    pub field_b: u32,
    #[deku(count = "usize::try_from((*field_b as i64) & 255_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<Entry>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V3 {
    pub fn count(&self) -> i64 {
        (self.field_b as i64) & 255_i64
    }
}

impl crate::rt::Dump for V3 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"field_a\":");
        crate::rt::Dump::dump(&self.field_a, o);
        o.push_str(",\"field_b\":");
        crate::rt::Dump::dump(&self.field_b, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"count\":");
        crate::rt::Dump::dump(&self.count(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Entry {
    #[deku(endian = "little")]
    pub field_d: u32,
    #[deku(endian = "little")]
    pub field_c: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail: Vec<u8>,
}

impl crate::rt::Dump for Entry {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"field_d\":");
        crate::rt::Dump::dump(&self.field_d, o);
        o.push_str(",\"field_c\":");
        crate::rt::Dump::dump(&self.field_c, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V2 {
    #[deku(count = "usize::try_from(11_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_4: Vec<u8>,
    pub marker: u8,
    #[deku(endian = "little")]
    pub tlv_header: u32,
    #[deku(endian = "little")]
    pub counter: u32,
    #[deku(count = "usize::try_from(74_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_24: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V2 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_4\":");
        crate::rt::Dump::dump(&self.reserved_4, o);
        o.push_str(",\"marker\":");
        crate::rt::Dump::dump(&self.marker, o);
        o.push_str(",\"tlv_header\":");
        crate::rt::Dump::dump(&self.tlv_header, o);
        o.push_str(",\"counter\":");
        crate::rt::Dump::dump(&self.counter, o);
        o.push_str(",\"reserved_24\":");
        crate::rt::Dump::dump(&self.reserved_24, o);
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
