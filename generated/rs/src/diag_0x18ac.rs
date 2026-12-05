// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x18ac.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x18ac, 0")]
pub struct Diag0x18ac {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x18acBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x18acBody {
    #[deku(id = "4")]
    V04(V04),
    #[deku(id = "1")]
    V01Id1(V01),
    #[deku(id = "0")]
    V01Id0(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x18acBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x18acBody::V04(v) => crate::rt::Dump::dump(v, o),
            Diag0x18acBody::V01Id1(v) => crate::rt::Dump::dump(v, o),
            Diag0x18acBody::V01Id0(v) => crate::rt::Dump::dump(v, o),
            Diag0x18acBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x18ac {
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
pub struct V04 {
    pub num_carriers: u8,
    pub num_cells: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<CellV4>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V04 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_carriers\":");
        crate::rt::Dump::dump(&self.num_carriers, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01 {
    pub num_carriers: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<CellV1>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_carriers\":");
        crate::rt::Dump::dump(&self.num_carriers, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CellV4 {
    pub valid_flag: u8,
    pub tsrc: u8,
    #[deku(endian = "little")]
    pub gps_week: u16,
    #[deku(endian = "little")]
    pub gps_ms: u32,
    #[deku(endian = "little")]
    pub meas_word: u32,
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap1: Vec<u8>,
    pub state_byte_19: u8,
    pub magic_b: u8,
    #[deku(endian = "little")]
    pub u64_21: u64,
    #[deku(count = "usize::try_from(29_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail: Vec<u8>,
}

impl CellV4 {
    pub fn magic_a(&self) -> i64 {
        (self.gps_week as i64) >> 8_i64
    }
    pub fn meas_high_byte(&self) -> i64 {
        (self.meas_word as i64) >> 24_i64
    }
}

impl crate::rt::Dump for CellV4 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"valid_flag\":");
        crate::rt::Dump::dump(&self.valid_flag, o);
        o.push_str(",\"tsrc\":");
        crate::rt::Dump::dump(&self.tsrc, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"gps_ms\":");
        crate::rt::Dump::dump(&self.gps_ms, o);
        o.push_str(",\"meas_word\":");
        crate::rt::Dump::dump(&self.meas_word, o);
        o.push_str(",\"gap1\":");
        crate::rt::Dump::dump(&self.gap1, o);
        o.push_str(",\"state_byte_19\":");
        crate::rt::Dump::dump(&self.state_byte_19, o);
        o.push_str(",\"magic_b\":");
        crate::rt::Dump::dump(&self.magic_b, o);
        o.push_str(",\"u64_21\":");
        crate::rt::Dump::dump(&self.u64_21, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"magic_a\":");
        crate::rt::Dump::dump(&self.magic_a(), o);
        o.push_str(",\"meas_high_byte\":");
        crate::rt::Dump::dump(&self.meas_high_byte(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CellV1 {
    pub entry_marker: u8,
    pub tsrc: u8,
    #[deku(endian = "little")]
    pub gps_week: u16,
    #[deku(endian = "little")]
    pub gps_ms: u32,
    #[deku(endian = "little")]
    pub meas_word: u32,
    #[deku(endian = "little")]
    pub tunc_word: u32,
    pub magic_b: u8,
    #[deku(endian = "little")]
    pub qtimer_19m2: u64,
    #[deku(endian = "little")]
    pub aux_word: u32,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail: Vec<u8>,
}

impl CellV1 {
    pub fn magic_a(&self) -> i64 {
        (self.gps_week as i64) >> 8_i64
    }
    pub fn meas_high_byte(&self) -> i64 {
        (self.meas_word as i64) >> 24_i64
    }
}

impl crate::rt::Dump for CellV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"entry_marker\":");
        crate::rt::Dump::dump(&self.entry_marker, o);
        o.push_str(",\"tsrc\":");
        crate::rt::Dump::dump(&self.tsrc, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"gps_ms\":");
        crate::rt::Dump::dump(&self.gps_ms, o);
        o.push_str(",\"meas_word\":");
        crate::rt::Dump::dump(&self.meas_word, o);
        o.push_str(",\"tunc_word\":");
        crate::rt::Dump::dump(&self.tunc_word, o);
        o.push_str(",\"magic_b\":");
        crate::rt::Dump::dump(&self.magic_b, o);
        o.push_str(",\"qtimer_19m2\":");
        crate::rt::Dump::dump(&self.qtimer_19m2, o);
        o.push_str(",\"aux_word\":");
        crate::rt::Dump::dump(&self.aux_word, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"magic_a\":");
        crate::rt::Dump::dump(&self.magic_a(), o);
        o.push_str(",\"meas_high_byte\":");
        crate::rt::Dump::dump(&self.meas_high_byte(), o);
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
