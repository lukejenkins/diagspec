// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1875.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1875, 0")]
pub struct Diag0x1875 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1875Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1875Body {
    #[deku(id = "0")]
    V00(V00),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1875Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1875Body::V00(v) => crate::rt::Dump::dump(v, o),
            Diag0x1875Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1875 {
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
    #[deku(endian = "little")]
    pub field_1_lo: u16,
    pub field_1_hi: u8,
    #[deku(endian = "little")]
    pub num_entries: u32,
    #[deku(reader = "{ let n = usize::try_from(*num_entries as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(Entry::from_reader_with_ctx(deku::reader, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in entries.iter() { deku::DekuWriter::to_writer(x, deku::writer, ())?; } Ok::<_, DekuError>(()) }")]
    pub entries: Vec<Entry>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V00 {
    pub fn field_1_u24(&self) -> i64 {
        (self.field_1_lo as i64) | ((self.field_1_hi as i64) << 16_i64)
    }
}

impl crate::rt::Dump for V00 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"field_1_lo\":");
        crate::rt::Dump::dump(&self.field_1_lo, o);
        o.push_str(",\"field_1_hi\":");
        crate::rt::Dump::dump(&self.field_1_hi, o);
        o.push_str(",\"num_entries\":");
        crate::rt::Dump::dump(&self.num_entries, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"field_1_u24\":");
        crate::rt::Dump::dump(&self.field_1_u24(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Entry {
    #[deku(endian = "little")]
    pub sfn_timestamp: u64,
    #[deku(endian = "little")]
    pub timing_advance: u32,
    #[deku(endian = "little")]
    pub field_12_u32: u32,
    #[deku(endian = "little")]
    pub timing_offset_a: u32,
    #[deku(endian = "little")]
    pub timing_offset_b: u32,
    #[deku(endian = "little")]
    pub field_24_u32: u32,
    #[deku(endian = "little")]
    pub field_28_u32: u32,
    #[deku(endian = "little")]
    pub field_32_u32: u32,
    #[deku(endian = "little")]
    pub field_36_u32: u32,
    #[deku(endian = "little")]
    pub field_40_u32: u32,
    #[deku(endian = "little")]
    pub reserved_44: u32,
}

impl crate::rt::Dump for Entry {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sfn_timestamp\":");
        crate::rt::Dump::dump(&self.sfn_timestamp, o);
        o.push_str(",\"timing_advance\":");
        crate::rt::Dump::dump(&self.timing_advance, o);
        o.push_str(",\"field_12_u32\":");
        crate::rt::Dump::dump(&self.field_12_u32, o);
        o.push_str(",\"timing_offset_a\":");
        crate::rt::Dump::dump(&self.timing_offset_a, o);
        o.push_str(",\"timing_offset_b\":");
        crate::rt::Dump::dump(&self.timing_offset_b, o);
        o.push_str(",\"field_24_u32\":");
        crate::rt::Dump::dump(&self.field_24_u32, o);
        o.push_str(",\"field_28_u32\":");
        crate::rt::Dump::dump(&self.field_28_u32, o);
        o.push_str(",\"field_32_u32\":");
        crate::rt::Dump::dump(&self.field_32_u32, o);
        o.push_str(",\"field_36_u32\":");
        crate::rt::Dump::dump(&self.field_36_u32, o);
        o.push_str(",\"field_40_u32\":");
        crate::rt::Dump::dump(&self.field_40_u32, o);
        o.push_str(",\"reserved_44\":");
        crate::rt::Dump::dump(&self.reserved_44, o);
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
