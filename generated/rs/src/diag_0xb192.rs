// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb192.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct Diag0xb192 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb192Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, id: i64", id = "id", endian = "endian")]
pub enum Diag0xb192Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb192Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb192Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb192Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb192 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct V01 {
    pub num_subpackets: u8,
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

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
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

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Subpacket {
    pub sp_id: u8,
    pub sp_ver: u8,
    pub sp_size: u16,
    #[deku(reader = "if (*sp_size as i64) >= 4_i64 { crate::rt::read_sized(deku::reader, usize::try_from((*sp_size as i64) - 4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, (deku::ctx::Endian::Little, if ((*sp_id as i64) == 26_i64) && ((*sp_ver as i64) == 1_i64) { 6657_i64 } else { if ((*sp_id as i64) == 27_i64) && ((*sp_ver as i64) == 2_i64) { 6914_i64 } else { *sp_id as i64 } }, *sp_size as i64 as u16)).map(Some) } else { Ok(None) }")]
    pub body: Option<SubpacketBody>,
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, id: i64, arg0: u16", id = "id", endian = "endian")]
pub enum SubpacketBody {
    #[deku(id = "6657")]
    RequestV1(#[deku(ctx = "arg0")] RequestV1),
    #[deku(id = "26")]
    RequestModern(#[deku(ctx = "arg0")] RequestModern),
    #[deku(id = "6914")]
    ResponseV2(#[deku(ctx = "arg0")] ResponseV2),
    #[deku(id = "27")]
    ResponseModern(#[deku(ctx = "arg0")] ResponseModern),
    #[deku(id_pat = "_")]
    Opaque(Opaque),
}

impl crate::rt::Dump for SubpacketBody {
    fn dump(&self, o: &mut String) {
        match self {
            SubpacketBody::RequestV1(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::RequestModern(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::ResponseV2(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::ResponseModern(v) => crate::rt::Dump::dump(v, o),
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

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, sp_size: u16", endian = "endian")]
pub struct ResponseV2 {
    #[deku(skip, default = "sp_size")]
    pub sp_size: u16,
    pub earfcn: u16,
    pub num_cells: u16,
    #[deku(count = "usize::try_from(if (*num_cells as i64) < (if (*sp_size as i64) >= 8_i64 { ((*sp_size as i64) - 8_i64) / 52_i64 } else { 0_i64 }) { *num_cells as i64 } else { if (*sp_size as i64) >= 8_i64 { ((*sp_size as i64) - 8_i64) / 52_i64 } else { 0_i64 } }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<ResponseCell>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl ResponseV2 {
    pub fn cells_fit(&self) -> i64 {
        if (self.sp_size as i64) >= 8_i64 { ((self.sp_size as i64) - 8_i64) / 52_i64 } else { 0_i64 }
    }
    pub fn n_cells(&self) -> i64 {
        if (self.num_cells as i64) < self.cells_fit() { self.num_cells as i64 } else { self.cells_fit() }
    }
}

impl crate::rt::Dump for ResponseV2 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"cells_fit\":");
        crate::rt::Dump::dump(&self.cells_fit(), o);
        o.push_str(",\"n_cells\":");
        crate::rt::Dump::dump(&self.n_cells(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, sp_size: u16", endian = "endian")]
pub struct ResponseModern {
    #[deku(skip, default = "sp_size")]
    pub sp_size: u16,
    pub earfcn_raw: u32,
    pub num_cells: u16,
    pub reserved: u16,
    #[deku(count = "usize::try_from(if (*num_cells as i64) < (if (*sp_size as i64) >= 12_i64 { ((*sp_size as i64) - 12_i64) / 52_i64 } else { 0_i64 }) { *num_cells as i64 } else { if (*sp_size as i64) >= 12_i64 { ((*sp_size as i64) - 12_i64) / 52_i64 } else { 0_i64 } }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<ResponseCell>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl ResponseModern {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
    pub fn cells_fit(&self) -> i64 {
        if (self.sp_size as i64) >= 12_i64 { ((self.sp_size as i64) - 12_i64) / 52_i64 } else { 0_i64 }
    }
    pub fn n_cells(&self) -> i64 {
        if (self.num_cells as i64) < self.cells_fit() { self.num_cells as i64 } else { self.cells_fit() }
    }
}

impl crate::rt::Dump for ResponseModern {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push_str(",\"cells_fit\":");
        crate::rt::Dump::dump(&self.cells_fit(), o);
        o.push_str(",\"n_cells\":");
        crate::rt::Dump::dump(&self.n_cells(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct ResponseCell {
    pub pci_raw: u32,
    pub energy0: u32,
    pub energy1: u32,
    pub energy2: u32,
    pub energy_wide0: u32,
    pub energy_wide1: u32,
    pub meas_index: u16,
    pub reserved0: u16,
    pub energy_filt: u32,
    pub reserved1: u32,
    pub aux0: u16,
    pub aux1: u16,
    pub timing0: u32,
    pub timing1: u32,
    pub reserved2: u32,
}

impl ResponseCell {
    pub fn pci(&self) -> i64 {
        (self.pci_raw as i64) & 511_i64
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
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, sp_size: u16", endian = "endian")]
pub struct RequestV1 {
    #[deku(skip, default = "sp_size")]
    pub sp_size: u16,
    #[deku(cond = "(*sp_size as i64) >= 8_i64")]
    pub hdr: Option<RequestHdrV1>,
    #[deku(count = "usize::try_from(if (*sp_size as i64) >= 8_i64 { ((*sp_size as i64) - 8_i64) / 16_i64 } else { 0_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<RequestCell>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for RequestV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr\":");
        crate::rt::Dump::dump(&self.hdr, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, sp_size: u16", endian = "endian")]
pub struct RequestModern {
    #[deku(skip, default = "sp_size")]
    pub sp_size: u16,
    #[deku(cond = "(*sp_size as i64) >= 12_i64")]
    pub hdr: Option<RequestHdrModern>,
    #[deku(count = "usize::try_from(if (*sp_size as i64) >= 12_i64 { ((*sp_size as i64) - 12_i64) / 16_i64 } else { 0_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<RequestCell>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for RequestModern {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr\":");
        crate::rt::Dump::dump(&self.hdr, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct RequestHdrV1 {
    pub earfcn: u16,
    pub num_cells_flag: u16,
}

impl crate::rt::Dump for RequestHdrV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"num_cells_flag\":");
        crate::rt::Dump::dump(&self.num_cells_flag, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct RequestHdrModern {
    pub earfcn_raw: u32,
    pub num_cells_flag: u16,
    pub reserved: u16,
}

impl RequestHdrModern {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
}

impl crate::rt::Dump for RequestHdrModern {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells_flag\":");
        crate::rt::Dump::dump(&self.num_cells_flag, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct RequestCell {
    pub pci_raw: u32,
    pub timing0: u32,
    pub timing1: u32,
    pub reserved: u32,
}

impl RequestCell {
    pub fn pci(&self) -> i64 {
        (self.pci_raw as i64) & 511_i64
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
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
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
