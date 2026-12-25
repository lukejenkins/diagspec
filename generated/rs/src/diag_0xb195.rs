// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb195.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb195, 0")]
pub struct Diag0xb195 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb195Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb195Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb195Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb195Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb195Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb195 {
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
    pub num_subpackets: u8,
    #[deku(endian = "little")]
    pub counter: u16,
    #[deku(count = "usize::try_from(*num_subpackets as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub subpackets: Vec<Subpacket>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_subpackets\":");
        crate::rt::Dump::dump(&self.num_subpackets, o);
        o.push_str(",\"counter\":");
        crate::rt::Dump::dump(&self.counter, o);
        o.push_str(",\"subpackets\":");
        crate::rt::Dump::dump(&self.subpackets, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Subpacket {
    pub sp_id: u8,
    pub sp_ver: u8,
    #[deku(endian = "little")]
    pub sp_size: u16,
    #[deku(reader = "if (*sp_size as i64) >= 4_i64 { crate::rt::read_sized(deku::reader, usize::try_from((*sp_size as i64) - 4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, (if ((*sp_id as i64) == 30_i64) && (((*sp_ver as i64) == 1_i64) || ((*sp_ver as i64) == 2_i64)) { 7682_i64 } else { if ((*sp_id as i64) == 31_i64) && (((*sp_ver as i64) == 2_i64) || ((*sp_ver as i64) == 3_i64)) { 7939_i64 } else { if ((*sp_id as i64) == 31_i64) && ((*sp_ver as i64) == 1_i64) { 7937_i64 } else { *sp_id as i64 } } }, *sp_size as i64 as u16)).map(Some) } else { Ok(None) }", writer = "match body { Some(v) => crate::rt::write_sized(deku::writer, usize::try_from((*sp_size as i64) - 4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, v, (if ((*sp_id as i64) == 30_i64) && (((*sp_ver as i64) == 1_i64) || ((*sp_ver as i64) == 2_i64)) { 7682_i64 } else { if ((*sp_id as i64) == 31_i64) && (((*sp_ver as i64) == 2_i64) || ((*sp_ver as i64) == 3_i64)) { 7939_i64 } else { if ((*sp_id as i64) == 31_i64) && ((*sp_ver as i64) == 1_i64) { 7937_i64 } else { *sp_id as i64 } } }, *sp_size as i64 as u16)), None => Ok(()) }")]
    pub body: Option<SubpacketBody>,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64, arg0: u16", id = "id")]
pub enum SubpacketBody {
    #[deku(id = "7682")]
    RequestHdr8(#[deku(ctx = "arg0")] RequestHdr8),
    #[deku(id = "30")]
    RequestHdr12(#[deku(ctx = "arg0")] RequestHdr12),
    #[deku(id = "7937")]
    ResponseHdr4Packed(#[deku(ctx = "arg0")] ResponseHdr4Packed),
    #[deku(id = "7939")]
    ResponseHdr4(#[deku(ctx = "arg0")] ResponseHdr4),
    #[deku(id = "31")]
    ResponseHdr8(#[deku(ctx = "arg0")] ResponseHdr8),
    #[deku(id_pat = "_", writer = "match self { Self::Opaque(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    Opaque(Opaque),
}

impl crate::rt::Dump for SubpacketBody {
    fn dump(&self, o: &mut String) {
        match self {
            SubpacketBody::RequestHdr8(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::RequestHdr12(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::ResponseHdr4Packed(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::ResponseHdr4(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::ResponseHdr8(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::Opaque(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Subpacket {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sp_id\":");
        crate::rt::Dump::dump(&self.sp_id, o);
        o.push_str(",\"sp_ver\":");
        crate::rt::Dump::dump(&self.sp_ver, o);
        o.push_str(",\"sp_size\":");
        crate::rt::Dump::dump(&self.sp_size, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "sp_size: u16")]
pub struct RequestHdr8 {
    #[deku(skip, default = "sp_size")]
    pub sp_size: u16,
    #[deku(count = "usize::try_from(if (*sp_size as i64) >= 12_i64 { 8_i64 } else { if (*sp_size as i64) >= 4_i64 { (*sp_size as i64) - 4_i64 } else { 0_i64 } }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub header: Vec<u8>,
    #[deku(reader = "{ let n = usize::try_from(if (*sp_size as i64) >= 12_i64 { ((*sp_size as i64) - 12_i64) / 16_i64 } else { 0_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(RequestCell::from_reader_with_ctx(deku::reader, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in cells.iter() { deku::DekuWriter::to_writer(x, deku::writer, ())?; } Ok::<_, DekuError>(()) }")]
    pub cells: Vec<RequestCell>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for RequestHdr8 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header\":");
        crate::rt::Dump::dump(&self.header, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "sp_size: u16")]
pub struct RequestHdr12 {
    #[deku(skip, default = "sp_size")]
    pub sp_size: u16,
    #[deku(count = "usize::try_from(if (*sp_size as i64) >= 16_i64 { 12_i64 } else { if (*sp_size as i64) >= 4_i64 { (*sp_size as i64) - 4_i64 } else { 0_i64 } }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub header: Vec<u8>,
    #[deku(reader = "{ let n = usize::try_from(if (*sp_size as i64) >= 16_i64 { ((*sp_size as i64) - 16_i64) / 16_i64 } else { 0_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(RequestCell::from_reader_with_ctx(deku::reader, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in cells.iter() { deku::DekuWriter::to_writer(x, deku::writer, ())?; } Ok::<_, DekuError>(()) }")]
    pub cells: Vec<RequestCell>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for RequestHdr12 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header\":");
        crate::rt::Dump::dump(&self.header, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RequestCell {
    #[deku(endian = "little")]
    pub pci_raw: u32,
    #[deku(endian = "little")]
    pub timing0: u32,
    #[deku(endian = "little")]
    pub timing1: u32,
    #[deku(endian = "little")]
    pub reserved: u32,
}

impl RequestCell {
    pub fn pci(&self) -> i64 {
        (self.pci_raw as i64) & 511_i64
    }
    pub fn pci_flags(&self) -> i64 {
        (self.pci_raw as i64) >> 9_i64
    }
}

impl crate::rt::Dump for RequestCell {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_raw\":");
        crate::rt::Dump::dump(&self.pci_raw, o);
        o.push_str(",\"timing0\":");
        crate::rt::Dump::dump(&self.timing0, o);
        o.push_str(",\"timing1\":");
        crate::rt::Dump::dump(&self.timing1, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"pci_flags\":");
        crate::rt::Dump::dump(&self.pci_flags(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "sp_size: u16")]
pub struct ResponseHdr4Packed {
    #[deku(skip, default = "sp_size")]
    pub sp_size: u16,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub num_cells_word: u16,
    #[deku(reader = "{ let n = usize::try_from(if ((*num_cells_word as i64) & 31_i64) < (if (*sp_size as i64) >= 8_i64 { ((*sp_size as i64) - 8_i64) / 40_i64 } else { 0_i64 }) { (*num_cells_word as i64) & 31_i64 } else { if (*sp_size as i64) >= 8_i64 { ((*sp_size as i64) - 8_i64) / 40_i64 } else { 0_i64 } }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(PackedCell::from_reader_with_ctx(deku::reader, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in cells.iter() { deku::DekuWriter::to_writer(x, deku::writer, ())?; } Ok::<_, DekuError>(()) }")]
    pub cells: Vec<PackedCell>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl ResponseHdr4Packed {
    pub fn cells_claimed(&self) -> i64 {
        (self.num_cells_word as i64) & 31_i64
    }
    pub fn cells_fit(&self) -> i64 {
        if (self.sp_size as i64) >= 8_i64 { ((self.sp_size as i64) - 8_i64) / 40_i64 } else { 0_i64 }
    }
    pub fn num_cells(&self) -> i64 {
        if self.cells_claimed() < self.cells_fit() { self.cells_claimed() } else { self.cells_fit() }
    }
}

impl crate::rt::Dump for ResponseHdr4Packed {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"num_cells_word\":");
        crate::rt::Dump::dump(&self.num_cells_word, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"cells_claimed\":");
        crate::rt::Dump::dump(&self.cells_claimed(), o);
        o.push_str(",\"cells_fit\":");
        crate::rt::Dump::dump(&self.cells_fit(), o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "sp_size: u16")]
pub struct ResponseHdr4 {
    #[deku(skip, default = "sp_size")]
    pub sp_size: u16,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub num_cells_word: u16,
    #[deku(reader = "{ let n = usize::try_from(if ((*num_cells_word as i64) & 31_i64) < (if (*sp_size as i64) >= 8_i64 { ((*sp_size as i64) - 8_i64) / 52_i64 } else { 0_i64 }) { (*num_cells_word as i64) & 31_i64 } else { if (*sp_size as i64) >= 8_i64 { ((*sp_size as i64) - 8_i64) / 52_i64 } else { 0_i64 } }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(ResponseCell::from_reader_with_ctx(deku::reader, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in cells.iter() { deku::DekuWriter::to_writer(x, deku::writer, ())?; } Ok::<_, DekuError>(()) }")]
    pub cells: Vec<ResponseCell>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl ResponseHdr4 {
    pub fn cells_claimed(&self) -> i64 {
        (self.num_cells_word as i64) & 31_i64
    }
    pub fn cells_fit(&self) -> i64 {
        if (self.sp_size as i64) >= 8_i64 { ((self.sp_size as i64) - 8_i64) / 52_i64 } else { 0_i64 }
    }
    pub fn num_cells(&self) -> i64 {
        if self.cells_claimed() < self.cells_fit() { self.cells_claimed() } else { self.cells_fit() }
    }
}

impl crate::rt::Dump for ResponseHdr4 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"num_cells_word\":");
        crate::rt::Dump::dump(&self.num_cells_word, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"cells_claimed\":");
        crate::rt::Dump::dump(&self.cells_claimed(), o);
        o.push_str(",\"cells_fit\":");
        crate::rt::Dump::dump(&self.cells_fit(), o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "sp_size: u16")]
pub struct ResponseHdr8 {
    #[deku(skip, default = "sp_size")]
    pub sp_size: u16,
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells_word: u16,
    #[deku(endian = "little")]
    pub sf_counter: u16,
    #[deku(reader = "{ let n = usize::try_from(if ((*num_cells_word as i64) & 127_i64) < (if (*sp_size as i64) >= 12_i64 { ((*sp_size as i64) - 12_i64) / 52_i64 } else { 0_i64 }) { (*num_cells_word as i64) & 127_i64 } else { if (*sp_size as i64) >= 12_i64 { ((*sp_size as i64) - 12_i64) / 52_i64 } else { 0_i64 } }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(ResponseCell::from_reader_with_ctx(deku::reader, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in cells.iter() { deku::DekuWriter::to_writer(x, deku::writer, ())?; } Ok::<_, DekuError>(()) }")]
    pub cells: Vec<ResponseCell>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl ResponseHdr8 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
    pub fn cells_claimed(&self) -> i64 {
        (self.num_cells_word as i64) & 127_i64
    }
    pub fn cells_fit(&self) -> i64 {
        if (self.sp_size as i64) >= 12_i64 { ((self.sp_size as i64) - 12_i64) / 52_i64 } else { 0_i64 }
    }
    pub fn num_cells(&self) -> i64 {
        if self.cells_claimed() < self.cells_fit() { self.cells_claimed() } else { self.cells_fit() }
    }
}

impl crate::rt::Dump for ResponseHdr8 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells_word\":");
        crate::rt::Dump::dump(&self.num_cells_word, o);
        o.push_str(",\"sf_counter\":");
        crate::rt::Dump::dump(&self.sf_counter, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push_str(",\"cells_claimed\":");
        crate::rt::Dump::dump(&self.cells_claimed(), o);
        o.push_str(",\"cells_fit\":");
        crate::rt::Dump::dump(&self.cells_fit(), o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct PackedCell {
    #[deku(endian = "little")]
    pub pci_raw: u32,
    #[deku(endian = "little")]
    pub word_4: u32,
    #[deku(endian = "little")]
    pub word_8: u32,
    #[deku(endian = "little")]
    pub word_12: u32,
    #[deku(endian = "little")]
    pub word_16: u32,
    #[deku(endian = "little")]
    pub reserved0: u32,
    #[deku(endian = "little")]
    pub aux0: u16,
    #[deku(endian = "little")]
    pub aux1: u16,
    #[deku(endian = "little")]
    pub timing0: u32,
    #[deku(endian = "little")]
    pub timing1: u32,
    #[deku(endian = "little")]
    pub reserved1: u32,
}

impl PackedCell {
    pub fn pci(&self) -> i64 {
        (self.pci_raw as i64) & 511_i64
    }
    pub fn pci_flags(&self) -> i64 {
        (self.pci_raw as i64) >> 9_i64
    }
}

impl crate::rt::Dump for PackedCell {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_raw\":");
        crate::rt::Dump::dump(&self.pci_raw, o);
        o.push_str(",\"word_4\":");
        crate::rt::Dump::dump(&self.word_4, o);
        o.push_str(",\"word_8\":");
        crate::rt::Dump::dump(&self.word_8, o);
        o.push_str(",\"word_12\":");
        crate::rt::Dump::dump(&self.word_12, o);
        o.push_str(",\"word_16\":");
        crate::rt::Dump::dump(&self.word_16, o);
        o.push_str(",\"reserved0\":");
        crate::rt::Dump::dump(&self.reserved0, o);
        o.push_str(",\"aux0\":");
        crate::rt::Dump::dump(&self.aux0, o);
        o.push_str(",\"aux1\":");
        crate::rt::Dump::dump(&self.aux1, o);
        o.push_str(",\"timing0\":");
        crate::rt::Dump::dump(&self.timing0, o);
        o.push_str(",\"timing1\":");
        crate::rt::Dump::dump(&self.timing1, o);
        o.push_str(",\"reserved1\":");
        crate::rt::Dump::dump(&self.reserved1, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"pci_flags\":");
        crate::rt::Dump::dump(&self.pci_flags(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct ResponseCell {
    #[deku(endian = "little")]
    pub pci_raw: u32,
    #[deku(endian = "little")]
    pub energy0: u32,
    #[deku(endian = "little")]
    pub energy1: u32,
    #[deku(endian = "little")]
    pub energy2: u32,
    #[deku(endian = "little")]
    pub energy_wide0: u32,
    #[deku(endian = "little")]
    pub energy_wide1: u32,
    #[deku(endian = "little")]
    pub meas_index: u16,
    #[deku(endian = "little")]
    pub reserved0: u16,
    #[deku(endian = "little")]
    pub energy_filt: u32,
    #[deku(endian = "little")]
    pub reserved1: u32,
    #[deku(endian = "little")]
    pub aux0: u16,
    #[deku(endian = "little")]
    pub aux1: u16,
    #[deku(endian = "little")]
    pub timing0: u32,
    #[deku(endian = "little")]
    pub timing1: u32,
    #[deku(endian = "little")]
    pub reserved2: u32,
}

impl ResponseCell {
    pub fn pci(&self) -> i64 {
        (self.pci_raw as i64) & 511_i64
    }
    pub fn pci_flags(&self) -> i64 {
        (self.pci_raw as i64) >> 9_i64
    }
}

impl crate::rt::Dump for ResponseCell {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_raw\":");
        crate::rt::Dump::dump(&self.pci_raw, o);
        o.push_str(",\"energy0\":");
        crate::rt::Dump::dump(&self.energy0, o);
        o.push_str(",\"energy1\":");
        crate::rt::Dump::dump(&self.energy1, o);
        o.push_str(",\"energy2\":");
        crate::rt::Dump::dump(&self.energy2, o);
        o.push_str(",\"energy_wide0\":");
        crate::rt::Dump::dump(&self.energy_wide0, o);
        o.push_str(",\"energy_wide1\":");
        crate::rt::Dump::dump(&self.energy_wide1, o);
        o.push_str(",\"meas_index\":");
        crate::rt::Dump::dump(&self.meas_index, o);
        o.push_str(",\"reserved0\":");
        crate::rt::Dump::dump(&self.reserved0, o);
        o.push_str(",\"energy_filt\":");
        crate::rt::Dump::dump(&self.energy_filt, o);
        o.push_str(",\"reserved1\":");
        crate::rt::Dump::dump(&self.reserved1, o);
        o.push_str(",\"aux0\":");
        crate::rt::Dump::dump(&self.aux0, o);
        o.push_str(",\"aux1\":");
        crate::rt::Dump::dump(&self.aux1, o);
        o.push_str(",\"timing0\":");
        crate::rt::Dump::dump(&self.timing0, o);
        o.push_str(",\"timing1\":");
        crate::rt::Dump::dump(&self.timing1, o);
        o.push_str(",\"reserved2\":");
        crate::rt::Dump::dump(&self.reserved2, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"pci_flags\":");
        crate::rt::Dump::dump(&self.pci_flags(), o);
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
