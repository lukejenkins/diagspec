// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x4801.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x4801, 0")]
pub struct Diag0x4801 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x4801Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x4801Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x4801Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x4801Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0x4801Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x4801 {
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
pub struct V01 {
    pub num_entries: u8,
    #[deku(count = "usize::try_from(*num_entries as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<AcqSlot>,
    #[deku(read_all)]
    pub unused_slots: Vec<u8>,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_entries\":");
        crate::rt::Dump::dump(&self.num_entries, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"unused_slots\":");
        crate::rt::Dump::dump(&self.unused_slots, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct AcqSlot {
    #[deku(endian = "little")]
    pub uarfcn: u16,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(endian = "little")]
    pub flags: u16,
    pub reserved_6: u8,
    pub b7_raw: u8,
    #[deku(endian = "little")]
    pub rssi: i16,
    #[deku(endian = "little")]
    pub reserved_10: u16,
    pub tail_marker: u8,
}

impl crate::rt::Dump for AcqSlot {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"uarfcn\":");
        crate::rt::Dump::dump(&self.uarfcn, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"reserved_6\":");
        crate::rt::Dump::dump(&self.reserved_6, o);
        o.push_str(",\"b7_raw\":");
        crate::rt::Dump::dump(&self.b7_raw, o);
        o.push_str(",\"rssi\":");
        crate::rt::Dump::dump(&self.rssi, o);
        o.push_str(",\"reserved_10\":");
        crate::rt::Dump::dump(&self.reserved_10, o);
        o.push_str(",\"tail_marker\":");
        crate::rt::Dump::dump(&self.tail_marker, o);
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
