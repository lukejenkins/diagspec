// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb1a7.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb1a7, 0")]
pub struct Diag0xb1a7 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb1a7Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb1a7Body {
    #[deku(id = "16")]
    V10(V10),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb1a7Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb1a7Body::V10(v) => crate::rt::Dump::dump(v, o),
            Diag0xb1a7Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb1a7 {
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
pub struct V10 {
    pub header_marker: u8,
    pub num_entries: u8,
    pub first_idx: u8,
    pub last_idx: u8,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub header_reserved: Vec<u8>,
    #[deku(endian = "little")]
    pub entry_size: u16,
    #[deku(endian = "little")]
    pub sclk_timestamp: u32,
    #[deku(reader = "{ let n = usize::try_from(*num_entries as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(*entry_size as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, *entry_size as i64 as u16)?); } Ok::<_, DekuError>(v) }", writer = "{ for x in entries.iter() { crate::rt::write_sized(deku::writer, usize::try_from(*entry_size as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, *entry_size as i64 as u16)?; } Ok::<_, DekuError>(()) }")]
    pub entries: Vec<Entry>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V10 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_marker\":");
        crate::rt::Dump::dump(&self.header_marker, o);
        o.push_str(",\"num_entries\":");
        crate::rt::Dump::dump(&self.num_entries, o);
        o.push_str(",\"first_idx\":");
        crate::rt::Dump::dump(&self.first_idx, o);
        o.push_str(",\"last_idx\":");
        crate::rt::Dump::dump(&self.last_idx, o);
        o.push_str(",\"header_reserved\":");
        crate::rt::Dump::dump(&self.header_reserved, o);
        o.push_str(",\"entry_size\":");
        crate::rt::Dump::dump(&self.entry_size, o);
        o.push_str(",\"sclk_timestamp\":");
        crate::rt::Dump::dump(&self.sclk_timestamp, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "entry_size: u16")]
pub struct Entry {
    #[deku(skip, default = "entry_size")]
    pub entry_size: u16,
    pub entry_type: u8,
    pub entry_marker: u8,
    #[deku(endian = "little")]
    pub sfn_subframe: u16,
    #[deku(endian = "little")]
    pub sclk_timestamp: u32,
    #[deku(ctx = "*entry_size as i64, *entry_type as i64 as u8")]
    pub body: EntryBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64, arg0: u8", id = "id")]
pub enum EntryBody {
    #[deku(id = "28")]
    Family28(#[deku(ctx = "arg0")] Family28),
    #[deku(id = "32")]
    Family32Id20(#[deku(ctx = "arg0")] Family32),
    #[deku(id = "36")]
    Family36(#[deku(ctx = "arg0")] Family36),
    #[deku(id = "40")]
    Family32Id28(#[deku(ctx = "arg0")] Family32),
    #[deku(id_pat = "_", writer = "match self { Self::Opaque(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    Opaque(Opaque),
}

impl crate::rt::Dump for EntryBody {
    fn dump(&self, o: &mut String) {
        match self {
            EntryBody::Family28(v) => crate::rt::Dump::dump(v, o),
            EntryBody::Family32Id20(v) => crate::rt::Dump::dump(v, o),
            EntryBody::Family36(v) => crate::rt::Dump::dump(v, o),
            EntryBody::Family32Id28(v) => crate::rt::Dump::dump(v, o),
            EntryBody::Opaque(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Entry {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"entry_type\":");
        crate::rt::Dump::dump(&self.entry_type, o);
        o.push_str(",\"entry_marker\":");
        crate::rt::Dump::dump(&self.entry_marker, o);
        o.push_str(",\"sfn_subframe\":");
        crate::rt::Dump::dump(&self.sfn_subframe, o);
        o.push_str(",\"sclk_timestamp\":");
        crate::rt::Dump::dump(&self.sclk_timestamp, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "entry_type: u8")]
pub struct Family28 {
    #[deku(skip, default = "entry_type")]
    pub entry_type: u8,
    #[deku(ctx = "*entry_type as i64")]
    pub cell: Family28Cell,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Family28Cell {
    #[deku(id = "2")]
    CellU16(CellU16),
    #[deku(id_pat = "_", writer = "match self { Self::Opaque(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    Opaque(Opaque),
}

impl crate::rt::Dump for Family28Cell {
    fn dump(&self, o: &mut String) {
        match self {
            Family28Cell::CellU16(v) => crate::rt::Dump::dump(v, o),
            Family28Cell::Opaque(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Family28 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"cell\":");
        crate::rt::Dump::dump(&self.cell, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "entry_type: u8")]
pub struct Family32 {
    #[deku(skip, default = "entry_type")]
    pub entry_type: u8,
    #[deku(endian = "little")]
    pub tag: u16,
    #[deku(ctx = "*entry_type as i64")]
    pub cell: Family32Cell,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Family32Cell {
    #[deku(id = "2")]
    CellU32(CellU32),
    #[deku(id_pat = "_", writer = "match self { Self::Opaque(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    Opaque(Opaque),
}

impl crate::rt::Dump for Family32Cell {
    fn dump(&self, o: &mut String) {
        match self {
            Family32Cell::CellU32(v) => crate::rt::Dump::dump(v, o),
            Family32Cell::Opaque(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Family32 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"tag\":");
        crate::rt::Dump::dump(&self.tag, o);
        o.push_str(",\"cell\":");
        crate::rt::Dump::dump(&self.cell, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "entry_type: u8")]
pub struct Family36 {
    #[deku(skip, default = "entry_type")]
    pub entry_type: u8,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub word_8: Vec<u8>,
    #[deku(endian = "little")]
    pub tag: u16,
    #[deku(ctx = "*entry_type as i64")]
    pub cell: Family36Cell,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Family36Cell {
    #[deku(id = "2")]
    CellU32(CellU32),
    #[deku(id_pat = "_", writer = "match self { Self::Opaque(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    Opaque(Opaque),
}

impl crate::rt::Dump for Family36Cell {
    fn dump(&self, o: &mut String) {
        match self {
            Family36Cell::CellU32(v) => crate::rt::Dump::dump(v, o),
            Family36Cell::Opaque(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Family36 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"word_8\":");
        crate::rt::Dump::dump(&self.word_8, o);
        o.push_str(",\"tag\":");
        crate::rt::Dump::dump(&self.tag, o);
        o.push_str(",\"cell\":");
        crate::rt::Dump::dump(&self.cell, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CellU16 {
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap: Vec<u8>,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl crate::rt::Dump for CellU16 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"gap\":");
        crate::rt::Dump::dump(&self.gap, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CellU32 {
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap: Vec<u8>,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pre_earfcn: Vec<u8>,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl crate::rt::Dump for CellU32 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"gap\":");
        crate::rt::Dump::dump(&self.gap, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"pre_earfcn\":");
        crate::rt::Dump::dump(&self.pre_earfcn, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Opaque {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for Opaque {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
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
