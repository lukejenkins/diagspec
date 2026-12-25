// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb368.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb368, 0")]
pub struct Diag0xb368 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb368Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb368Body {
    #[deku(id = "59")]
    V3b(V3b),
    #[deku(id = "61")]
    V3d(V3d),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb368Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb368Body::V3b(v) => crate::rt::Dump::dump(v, o),
            Diag0xb368Body::V3d(v) => crate::rt::Dump::dump(v, o),
            Diag0xb368Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb368 {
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
pub struct V3b {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub version_pad: Vec<u8>,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub pci: u32,
    #[deku(endian = "little")]
    pub rat: u32,
    #[deku(endian = "little")]
    pub band: u32,
    #[deku(endian = "little")]
    pub word_14: u32,
    #[deku(endian = "little")]
    pub word_18: u32,
    #[deku(count = "usize::try_from(72_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub prefix_raw: Vec<u8>,
    pub cell_count: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub count_pad_raw: Vec<u8>,
    #[deku(count = "usize::try_from(32_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<V3bCell>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V3b {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_pad\":");
        crate::rt::Dump::dump(&self.version_pad, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"rat\":");
        crate::rt::Dump::dump(&self.rat, o);
        o.push_str(",\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"word_14\":");
        crate::rt::Dump::dump(&self.word_14, o);
        o.push_str(",\"word_18\":");
        crate::rt::Dump::dump(&self.word_18, o);
        o.push_str(",\"prefix_raw\":");
        crate::rt::Dump::dump(&self.prefix_raw, o);
        o.push_str(",\"cell_count\":");
        crate::rt::Dump::dump(&self.cell_count, o);
        o.push_str(",\"count_pad_raw\":");
        crate::rt::Dump::dump(&self.count_pad_raw, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V3bCell {
    #[deku(endian = "little")]
    pub idx: u32,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub pci: u32,
    #[deku(endian = "little")]
    pub rat: u32,
    #[deku(endian = "little")]
    pub band: u32,
    #[deku(endian = "little")]
    pub word_14: u32,
    #[deku(endian = "little")]
    pub word_18: u32,
    #[deku(endian = "little")]
    pub word_1c: u32,
    #[deku(endian = "little")]
    pub word_20: u32,
    #[deku(endian = "little")]
    pub word_24: u32,
    #[deku(endian = "little")]
    pub word_28: u32,
    #[deku(endian = "little")]
    pub word_2c: u32,
    #[deku(endian = "little")]
    pub word_30: u32,
}

impl crate::rt::Dump for V3bCell {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"idx\":");
        crate::rt::Dump::dump(&self.idx, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"rat\":");
        crate::rt::Dump::dump(&self.rat, o);
        o.push_str(",\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"word_14\":");
        crate::rt::Dump::dump(&self.word_14, o);
        o.push_str(",\"word_18\":");
        crate::rt::Dump::dump(&self.word_18, o);
        o.push_str(",\"word_1c\":");
        crate::rt::Dump::dump(&self.word_1c, o);
        o.push_str(",\"word_20\":");
        crate::rt::Dump::dump(&self.word_20, o);
        o.push_str(",\"word_24\":");
        crate::rt::Dump::dump(&self.word_24, o);
        o.push_str(",\"word_28\":");
        crate::rt::Dump::dump(&self.word_28, o);
        o.push_str(",\"word_2c\":");
        crate::rt::Dump::dump(&self.word_2c, o);
        o.push_str(",\"word_30\":");
        crate::rt::Dump::dump(&self.word_30, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V3d {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub version_pad: Vec<u8>,
    #[deku(endian = "little")]
    pub cgi_raw: u64,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub pci: u32,
    #[deku(endian = "little")]
    pub rat: u32,
    #[deku(endian = "little")]
    pub band: u32,
    #[deku(endian = "little")]
    pub word_14: u32,
    #[deku(endian = "little")]
    pub word_18: u32,
    #[deku(count = "usize::try_from(48_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub prefix_raw: Vec<u8>,
    pub cell_count: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub count_pad_raw: Vec<u8>,
    #[deku(count = "usize::try_from(32_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<V3dCell>,
    #[deku(count = "usize::try_from(620_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub trailer_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V3d {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_pad\":");
        crate::rt::Dump::dump(&self.version_pad, o);
        o.push_str(",\"cgi_raw\":");
        crate::rt::Dump::dump(&self.cgi_raw, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"rat\":");
        crate::rt::Dump::dump(&self.rat, o);
        o.push_str(",\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"word_14\":");
        crate::rt::Dump::dump(&self.word_14, o);
        o.push_str(",\"word_18\":");
        crate::rt::Dump::dump(&self.word_18, o);
        o.push_str(",\"prefix_raw\":");
        crate::rt::Dump::dump(&self.prefix_raw, o);
        o.push_str(",\"cell_count\":");
        crate::rt::Dump::dump(&self.cell_count, o);
        o.push_str(",\"count_pad_raw\":");
        crate::rt::Dump::dump(&self.count_pad_raw, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailer_raw\":");
        crate::rt::Dump::dump(&self.trailer_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V3dCell {
    #[deku(endian = "little")]
    pub cgi_raw: u64,
    #[deku(endian = "little")]
    pub arfcn: u32,
    #[deku(endian = "little")]
    pub pci: u32,
    #[deku(endian = "little")]
    pub rat: u32,
    #[deku(endian = "little")]
    pub band: u32,
    #[deku(endian = "little")]
    pub word_18: u32,
    #[deku(endian = "little")]
    pub word_1c: u32,
    #[deku(endian = "little")]
    pub word_20: i32,
    #[deku(endian = "little")]
    pub word_24: u32,
    #[deku(endian = "little")]
    pub word_28: u32,
    #[deku(endian = "little")]
    pub word_2c: u32,
}

impl crate::rt::Dump for V3dCell {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"cgi_raw\":");
        crate::rt::Dump::dump(&self.cgi_raw, o);
        o.push_str(",\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"rat\":");
        crate::rt::Dump::dump(&self.rat, o);
        o.push_str(",\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"word_18\":");
        crate::rt::Dump::dump(&self.word_18, o);
        o.push_str(",\"word_1c\":");
        crate::rt::Dump::dump(&self.word_1c, o);
        o.push_str(",\"word_20\":");
        crate::rt::Dump::dump(&self.word_20, o);
        o.push_str(",\"word_24\":");
        crate::rt::Dump::dump(&self.word_24, o);
        o.push_str(",\"word_28\":");
        crate::rt::Dump::dump(&self.word_28, o);
        o.push_str(",\"word_2c\":");
        crate::rt::Dump::dump(&self.word_2c, o);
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
