// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb825.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb825, 0")]
pub struct Diag0xb825 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb825Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb825Body {
    #[deku(id = "0")]
    Sdx55SsbId0(Sdx55Ssb),
    #[deku(id = "10")]
    Sdx55SsbIda(Sdx55Ssb),
    #[deku(id = "8")]
    Sdx55V08(Sdx55V08),
    #[deku(id = "3")]
    Sdx6xV03(Sdx6xV03),
    #[deku(id = "4")]
    Sdx6xV04(Sdx6xV04),
    #[deku(id = "6")]
    Sdx72V06(Sdx72V06),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb825Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb825Body::Sdx55SsbId0(v) => crate::rt::Dump::dump(v, o),
            Diag0xb825Body::Sdx55SsbIda(v) => crate::rt::Dump::dump(v, o),
            Diag0xb825Body::Sdx55V08(v) => crate::rt::Dump::dump(v, o),
            Diag0xb825Body::Sdx6xV03(v) => crate::rt::Dump::dump(v, o),
            Diag0xb825Body::Sdx6xV04(v) => crate::rt::Dump::dump(v, o),
            Diag0xb825Body::Sdx72V06(v) => crate::rt::Dump::dump(v, o),
            Diag0xb825Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb825 {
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
pub struct Sdx55Ssb {
    pub version_hi: u8,
    pub major: u8,
    pub major_hi: u8,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_4_raw: Vec<u8>,
    #[deku(count = "usize::try_from(50_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_8_57_raw: Vec<u8>,
    pub n_bands: u8,
    pub n_cells: u8,
    pub n_blocks: u8,
    #[deku(count = "usize::try_from(*n_bands as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub bands: Vec<BandEntry>,
    #[deku(count = "usize::try_from(*n_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", ctx = "5_i64 as u8")]
    pub cells: Vec<CellSsb>,
    #[deku(count = "usize::try_from(*n_blocks as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub blocks: Vec<Block18>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Sdx55Ssb {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_hi\":");
        crate::rt::Dump::dump(&self.version_hi, o);
        o.push_str(",\"major\":");
        crate::rt::Dump::dump(&self.major, o);
        o.push_str(",\"major_hi\":");
        crate::rt::Dump::dump(&self.major_hi, o);
        o.push_str(",\"hdr_4_raw\":");
        crate::rt::Dump::dump(&self.hdr_4_raw, o);
        o.push_str(",\"hdr_8_57_raw\":");
        crate::rt::Dump::dump(&self.hdr_8_57_raw, o);
        o.push_str(",\"n_bands\":");
        crate::rt::Dump::dump(&self.n_bands, o);
        o.push_str(",\"n_cells\":");
        crate::rt::Dump::dump(&self.n_cells, o);
        o.push_str(",\"n_blocks\":");
        crate::rt::Dump::dump(&self.n_blocks, o);
        o.push_str(",\"bands\":");
        crate::rt::Dump::dump(&self.bands, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"blocks\":");
        crate::rt::Dump::dump(&self.blocks, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Sdx55V08 {
    pub version_hi: u8,
    pub major: u8,
    pub major_hi: u8,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_4_raw: Vec<u8>,
    #[deku(count = "usize::try_from(50_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_8_57_raw: Vec<u8>,
    pub n_bands: u8,
    pub n_cells: u8,
    pub n_blocks: u8,
    #[deku(count = "usize::try_from(*n_bands as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub bands: Vec<BandEntry>,
    #[deku(count = "usize::try_from(*n_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<CellNossb>,
    #[deku(count = "usize::try_from(*n_blocks as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub blocks: Vec<Block18>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Sdx55V08 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_hi\":");
        crate::rt::Dump::dump(&self.version_hi, o);
        o.push_str(",\"major\":");
        crate::rt::Dump::dump(&self.major, o);
        o.push_str(",\"major_hi\":");
        crate::rt::Dump::dump(&self.major_hi, o);
        o.push_str(",\"hdr_4_raw\":");
        crate::rt::Dump::dump(&self.hdr_4_raw, o);
        o.push_str(",\"hdr_8_57_raw\":");
        crate::rt::Dump::dump(&self.hdr_8_57_raw, o);
        o.push_str(",\"n_bands\":");
        crate::rt::Dump::dump(&self.n_bands, o);
        o.push_str(",\"n_cells\":");
        crate::rt::Dump::dump(&self.n_cells, o);
        o.push_str(",\"n_blocks\":");
        crate::rt::Dump::dump(&self.n_blocks, o);
        o.push_str(",\"bands\":");
        crate::rt::Dump::dump(&self.bands, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"blocks\":");
        crate::rt::Dump::dump(&self.blocks, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Sdx6xV03 {
    pub version_hi: u8,
    pub major: u8,
    pub major_hi: u8,
    #[deku(endian = "little")]
    pub nci_word: u32,
    #[deku(endian = "little")]
    pub ncgi_word_raw: u32,
    #[deku(count = "usize::try_from(54_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_12_65_raw: Vec<u8>,
    pub n_bands: u8,
    pub reserved_67: u8,
    pub n_cells: u8,
    pub reserved_69: u8,
    pub n_blocks: u8,
    #[deku(count = "usize::try_from(*n_bands as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub bands: Vec<BandEntry>,
    #[deku(count = "usize::try_from(*n_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", ctx = "6_i64 as u8")]
    pub cells: Vec<CellSsb>,
    #[deku(count = "usize::try_from(*n_blocks as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub blocks: Vec<Block18>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Sdx6xV03 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_hi\":");
        crate::rt::Dump::dump(&self.version_hi, o);
        o.push_str(",\"major\":");
        crate::rt::Dump::dump(&self.major, o);
        o.push_str(",\"major_hi\":");
        crate::rt::Dump::dump(&self.major_hi, o);
        o.push_str(",\"nci_word\":");
        crate::rt::Dump::dump(&self.nci_word, o);
        o.push_str(",\"ncgi_word_raw\":");
        crate::rt::Dump::dump(&self.ncgi_word_raw, o);
        o.push_str(",\"hdr_12_65_raw\":");
        crate::rt::Dump::dump(&self.hdr_12_65_raw, o);
        o.push_str(",\"n_bands\":");
        crate::rt::Dump::dump(&self.n_bands, o);
        o.push_str(",\"reserved_67\":");
        crate::rt::Dump::dump(&self.reserved_67, o);
        o.push_str(",\"n_cells\":");
        crate::rt::Dump::dump(&self.n_cells, o);
        o.push_str(",\"reserved_69\":");
        crate::rt::Dump::dump(&self.reserved_69, o);
        o.push_str(",\"n_blocks\":");
        crate::rt::Dump::dump(&self.n_blocks, o);
        o.push_str(",\"bands\":");
        crate::rt::Dump::dump(&self.bands, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"blocks\":");
        crate::rt::Dump::dump(&self.blocks, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Sdx6xV04 {
    pub version_hi: u8,
    pub major: u8,
    pub major_hi: u8,
    #[deku(endian = "little")]
    pub nci_word: u32,
    #[deku(endian = "little")]
    pub ncgi_word_raw: u32,
    #[deku(count = "usize::try_from(55_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_12_66_raw: Vec<u8>,
    pub n_bands: u8,
    pub reserved_68: u8,
    pub n_cells: u8,
    pub reserved_70: u8,
    pub n_blocks: u8,
    #[deku(count = "usize::try_from(*n_bands as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub bands: Vec<BandEntry>,
    #[deku(count = "usize::try_from(*n_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", ctx = "6_i64 as u8")]
    pub cells: Vec<CellSsb>,
    #[deku(count = "usize::try_from(*n_blocks as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub blocks: Vec<Block18>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Sdx6xV04 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_hi\":");
        crate::rt::Dump::dump(&self.version_hi, o);
        o.push_str(",\"major\":");
        crate::rt::Dump::dump(&self.major, o);
        o.push_str(",\"major_hi\":");
        crate::rt::Dump::dump(&self.major_hi, o);
        o.push_str(",\"nci_word\":");
        crate::rt::Dump::dump(&self.nci_word, o);
        o.push_str(",\"ncgi_word_raw\":");
        crate::rt::Dump::dump(&self.ncgi_word_raw, o);
        o.push_str(",\"hdr_12_66_raw\":");
        crate::rt::Dump::dump(&self.hdr_12_66_raw, o);
        o.push_str(",\"n_bands\":");
        crate::rt::Dump::dump(&self.n_bands, o);
        o.push_str(",\"reserved_68\":");
        crate::rt::Dump::dump(&self.reserved_68, o);
        o.push_str(",\"n_cells\":");
        crate::rt::Dump::dump(&self.n_cells, o);
        o.push_str(",\"reserved_70\":");
        crate::rt::Dump::dump(&self.reserved_70, o);
        o.push_str(",\"n_blocks\":");
        crate::rt::Dump::dump(&self.n_blocks, o);
        o.push_str(",\"bands\":");
        crate::rt::Dump::dump(&self.bands, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"blocks\":");
        crate::rt::Dump::dump(&self.blocks, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Sdx72V06 {
    pub version_hi: u8,
    pub major: u8,
    pub major_hi: u8,
    #[deku(endian = "little")]
    pub nci_word: u32,
    #[deku(endian = "little")]
    pub ncgi_word_raw: u32,
    #[deku(count = "usize::try_from(55_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_12_66_raw: Vec<u8>,
    pub n_bands: u8,
    pub reserved_68: u8,
    pub n_cells: u8,
    pub reserved_70: u8,
    pub n_blocks: u8,
    #[deku(count = "usize::try_from(*n_bands as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub bands: Vec<BandEntry>,
    #[deku(count = "usize::try_from(*n_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", ctx = "8_i64 as u8")]
    pub cells: Vec<CellSsb>,
    #[deku(count = "usize::try_from(*n_blocks as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub blocks: Vec<Block18>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Sdx72V06 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_hi\":");
        crate::rt::Dump::dump(&self.version_hi, o);
        o.push_str(",\"major\":");
        crate::rt::Dump::dump(&self.major, o);
        o.push_str(",\"major_hi\":");
        crate::rt::Dump::dump(&self.major_hi, o);
        o.push_str(",\"nci_word\":");
        crate::rt::Dump::dump(&self.nci_word, o);
        o.push_str(",\"ncgi_word_raw\":");
        crate::rt::Dump::dump(&self.ncgi_word_raw, o);
        o.push_str(",\"hdr_12_66_raw\":");
        crate::rt::Dump::dump(&self.hdr_12_66_raw, o);
        o.push_str(",\"n_bands\":");
        crate::rt::Dump::dump(&self.n_bands, o);
        o.push_str(",\"reserved_68\":");
        crate::rt::Dump::dump(&self.reserved_68, o);
        o.push_str(",\"n_cells\":");
        crate::rt::Dump::dump(&self.n_cells, o);
        o.push_str(",\"reserved_70\":");
        crate::rt::Dump::dump(&self.reserved_70, o);
        o.push_str(",\"n_blocks\":");
        crate::rt::Dump::dump(&self.n_blocks, o);
        o.push_str(",\"bands\":");
        crate::rt::Dump::dump(&self.bands, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"blocks\":");
        crate::rt::Dump::dump(&self.blocks, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct BandEntry {
    #[deku(endian = "little")]
    pub band: u16,
    pub b2_raw: u8,
    pub b3_raw: u8,
}

impl crate::rt::Dump for BandEntry {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"b2_raw\":");
        crate::rt::Dump::dump(&self.b2_raw, o);
        o.push_str(",\"b3_raw\":");
        crate::rt::Dump::dump(&self.b3_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "trailer_len: u8")]
pub struct CellSsb {
    #[deku(skip, default = "trailer_len")]
    pub trailer_len: u8,
    pub serv_cell_index: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub dl_word: u32,
    #[deku(endian = "little")]
    pub ul_word: u32,
    #[deku(endian = "little")]
    pub ssb_arfcn: u32,
    #[deku(endian = "little")]
    pub band: u16,
    #[deku(count = "usize::try_from(*trailer_len as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub trailer_raw: Vec<u8>,
}

impl crate::rt::Dump for CellSsb {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"serv_cell_index\":");
        crate::rt::Dump::dump(&self.serv_cell_index, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"dl_word\":");
        crate::rt::Dump::dump(&self.dl_word, o);
        o.push_str(",\"ul_word\":");
        crate::rt::Dump::dump(&self.ul_word, o);
        o.push_str(",\"ssb_arfcn\":");
        crate::rt::Dump::dump(&self.ssb_arfcn, o);
        o.push_str(",\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"trailer_raw\":");
        crate::rt::Dump::dump(&self.trailer_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CellNossb {
    pub serv_cell_index: u8,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub dl_word: u32,
    #[deku(endian = "little")]
    pub ul_word: u32,
    #[deku(endian = "little")]
    pub band: u16,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub trailer_raw: Vec<u8>,
}

impl crate::rt::Dump for CellNossb {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"serv_cell_index\":");
        crate::rt::Dump::dump(&self.serv_cell_index, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"dl_word\":");
        crate::rt::Dump::dump(&self.dl_word, o);
        o.push_str(",\"ul_word\":");
        crate::rt::Dump::dump(&self.ul_word, o);
        o.push_str(",\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"trailer_raw\":");
        crate::rt::Dump::dump(&self.trailer_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Block18 {
    #[deku(count = "usize::try_from(18_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for Block18 {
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
