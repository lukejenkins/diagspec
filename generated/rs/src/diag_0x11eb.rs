// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x11eb.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x11eb, 0")]
pub struct Diag0x11eb {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x11ebBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x11ebBody {
    #[deku(id = "0")]
    DplV00V01Id0(DplV00V01),
    #[deku(id = "1")]
    DplV00V01Id1(DplV00V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x11ebBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x11ebBody::DplV00V01Id0(v) => crate::rt::Dump::dump(v, o),
            Diag0x11ebBody::DplV00V01Id1(v) => crate::rt::Dump::dump(v, o),
            Diag0x11ebBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x11eb {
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
pub struct DplV00V01 {
    pub hdr_const: u8,
    pub payload_kind: u8,
    pub direction_raw: u8,
    #[deku(endian = "little")]
    pub packet_seq: u16,
    pub segment: u8,
    pub flags: u8,
    #[deku(read_all)]
    pub body_raw: Vec<u8>,
}

impl crate::rt::Dump for DplV00V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_const\":");
        crate::rt::Dump::dump(&self.hdr_const, o);
        o.push_str(",\"payload_kind\":");
        crate::rt::Dump::dump(&self.payload_kind, o);
        o.push_str(",\"direction_raw\":");
        crate::rt::Dump::dump(&self.direction_raw, o);
        o.push_str(",\"packet_seq\":");
        crate::rt::Dump::dump(&self.packet_seq, o);
        o.push_str(",\"segment\":");
        crate::rt::Dump::dump(&self.segment, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"body_raw\":");
        crate::rt::Dump::dump(&self.body_raw, o);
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
