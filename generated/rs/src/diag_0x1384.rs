// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1384.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1384, 0")]
pub struct Diag0x1384 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1384Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1384Body {
    #[deku(id = "50")]
    V32(V32),
    #[deku(id = "2")]
    V02(V02),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1384Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1384Body::V32(v) => crate::rt::Dump::dump(v, o),
            Diag0x1384Body::V02(v) => crate::rt::Dump::dump(v, o),
            Diag0x1384Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1384 {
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
pub struct V32 {
    #[deku(endian = "little")]
    pub client_id: u32,
    #[deku(endian = "little")]
    pub nmea_bitmap: u16,
    pub nmea_length: u8,
    #[deku(count = "usize::try_from(200_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub nmea_body: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V32 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"client_id\":");
        crate::rt::Dump::dump(&self.client_id, o);
        o.push_str(",\"nmea_bitmap\":");
        crate::rt::Dump::dump(&self.nmea_bitmap, o);
        o.push_str(",\"nmea_length\":");
        crate::rt::Dump::dump(&self.nmea_length, o);
        o.push_str(",\"nmea_body\":");
        crate::rt::Dump::dump(&self.nmea_body, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V02 {
    #[deku(endian = "little")]
    pub client_id: u32,
    #[deku(endian = "little")]
    pub nmea_bitmap: u16,
    pub fix_quality: u8,
    pub reserved: u8,
    pub nmea_length: u8,
    #[deku(count = "usize::try_from(200_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub nmea_body: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V02 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"client_id\":");
        crate::rt::Dump::dump(&self.client_id, o);
        o.push_str(",\"nmea_bitmap\":");
        crate::rt::Dump::dump(&self.nmea_bitmap, o);
        o.push_str(",\"fix_quality\":");
        crate::rt::Dump::dump(&self.fix_quality, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"nmea_length\":");
        crate::rt::Dump::dump(&self.nmea_length, o);
        o.push_str(",\"nmea_body\":");
        crate::rt::Dump::dump(&self.nmea_body, o);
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
