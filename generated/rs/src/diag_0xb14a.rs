// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb14a.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb14a, 0")]
pub struct Diag0xb14a {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb14aBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb14aBody {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id = "22")]
    V16V65Id16(V16V65),
    #[deku(id = "101")]
    V16V65Id65(V16V65),
    #[deku(id = "142")]
    V8e(V8e),
    #[deku(id = "161")]
    Va1(Va1),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb14aBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb14aBody::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb14aBody::V16V65Id16(v) => crate::rt::Dump::dump(v, o),
            Diag0xb14aBody::V16V65Id65(v) => crate::rt::Dump::dump(v, o),
            Diag0xb14aBody::V8e(v) => crate::rt::Dump::dump(v, o),
            Diag0xb14aBody::Va1(v) => crate::rt::Dump::dump(v, o),
            Diag0xb14aBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb14a {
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
    #[deku(endian = "little")]
    pub hdr_word: u16,
    pub num_rb_raw: u8,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(read_all)]
    pub rbg_rows: Vec<RbgRow>,
}

impl V01 {
    pub fn sfn(&self) -> i64 {
        ((self.hdr_word as i64) >> 4_i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.hdr_word as i64) & 15_i64
    }
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_word\":");
        crate::rt::Dump::dump(&self.hdr_word, o);
        o.push_str(",\"num_rb_raw\":");
        crate::rt::Dump::dump(&self.num_rb_raw, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"rbg_rows\":");
        crate::rt::Dump::dump(&self.rbg_rows, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V16V65 {
    #[deku(endian = "little")]
    pub hdr_word: u16,
    pub num_rb_raw: u8,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(count = "usize::try_from(25_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub rbg_rows: Vec<RbgRow>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V16V65 {
    pub fn sfn(&self) -> i64 {
        ((self.hdr_word as i64) >> 4_i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.hdr_word as i64) & 15_i64
    }
}

impl crate::rt::Dump for V16V65 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_word\":");
        crate::rt::Dump::dump(&self.hdr_word, o);
        o.push_str(",\"num_rb_raw\":");
        crate::rt::Dump::dump(&self.num_rb_raw, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"rbg_rows\":");
        crate::rt::Dump::dump(&self.rbg_rows, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RbgRow {
    #[deku(endian = "little", count = "usize::try_from(16_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub values: Vec<u16>,
}

impl crate::rt::Dump for RbgRow {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"values\":");
        crate::rt::Dump::dump(&self.values, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V8e {
    pub ranks: RankBody,
    #[deku(count = "usize::try_from(90_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V8e {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ranks\":");
        crate::rt::Dump::dump(&self.ranks, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Va1 {
    pub ranks: RankBody,
    #[deku(count = "usize::try_from(94_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Va1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ranks\":");
        crate::rt::Dump::dump(&self.ranks, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RankBody {
    #[deku(endian = "little")]
    pub hdr_word: u16,
    pub carrier_hi: u8,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub rank_valid: Vec<u8>,
    #[deku(endian = "little", count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub wideband_raw: Vec<u16>,
    #[deku(count = "usize::try_from(14_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub aux_raw: Vec<u8>,
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub csf_tables: Vec<CsfTable>,
}

impl RankBody {
    pub fn sfn(&self) -> i64 {
        ((self.hdr_word as i64) >> 4_i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.hdr_word as i64) & 15_i64
    }
    pub fn carrier_idx(&self) -> i64 {
        ((self.hdr_word as i64) >> 14_i64) | ((self.carrier_hi as i64) << 2_i64)
    }
}

impl crate::rt::Dump for RankBody {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_word\":");
        crate::rt::Dump::dump(&self.hdr_word, o);
        o.push_str(",\"carrier_hi\":");
        crate::rt::Dump::dump(&self.carrier_hi, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"rank_valid\":");
        crate::rt::Dump::dump(&self.rank_valid, o);
        o.push_str(",\"wideband_raw\":");
        crate::rt::Dump::dump(&self.wideband_raw, o);
        o.push_str(",\"aux_raw\":");
        crate::rt::Dump::dump(&self.aux_raw, o);
        o.push_str(",\"csf_tables\":");
        crate::rt::Dump::dump(&self.csf_tables, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"carrier_idx\":");
        crate::rt::Dump::dump(&self.carrier_idx(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CsfTable {
    #[deku(endian = "little", count = "usize::try_from(13_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub slots: Vec<u16>,
}

impl crate::rt::Dump for CsfTable {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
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
