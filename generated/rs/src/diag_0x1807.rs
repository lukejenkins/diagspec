// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1807.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1807, 0")]
pub struct Diag0x1807 {
    pub version: u8,
    #[deku(ctx = "*version as i64, *version as i64 as u8")]
    pub body: Diag0x1807Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64, arg0: u8", id = "id")]
pub enum Diag0x1807Body {
    #[deku(id = "1")]
    RecordId1(#[deku(ctx = "arg0")] Record),
    #[deku(id = "3")]
    RecordId3(#[deku(ctx = "arg0")] Record),
    #[deku(id = "4")]
    RecordId4(#[deku(ctx = "arg0")] Record),
    #[deku(id = "5")]
    RecordId5(#[deku(ctx = "arg0")] Record),
    #[deku(id = "6")]
    RecordId6(#[deku(ctx = "arg0")] Record),
    #[deku(id = "9")]
    RecordId9(#[deku(ctx = "arg0")] Record),
    #[deku(id = "10")]
    RecordIda(#[deku(ctx = "arg0")] Record),
    #[deku(id = "11")]
    RecordIdb(#[deku(ctx = "arg0")] Record),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1807Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1807Body::RecordId1(v) => crate::rt::Dump::dump(v, o),
            Diag0x1807Body::RecordId3(v) => crate::rt::Dump::dump(v, o),
            Diag0x1807Body::RecordId4(v) => crate::rt::Dump::dump(v, o),
            Diag0x1807Body::RecordId5(v) => crate::rt::Dump::dump(v, o),
            Diag0x1807Body::RecordId6(v) => crate::rt::Dump::dump(v, o),
            Diag0x1807Body::RecordId9(v) => crate::rt::Dump::dump(v, o),
            Diag0x1807Body::RecordIda(v) => crate::rt::Dump::dump(v, o),
            Diag0x1807Body::RecordIdb(v) => crate::rt::Dump::dump(v, o),
            Diag0x1807Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1807 {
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
#[deku(ctx = "version: u8")]
pub struct Record {
    #[deku(skip, default = "version")]
    pub version: u8,
    pub subtag: u8,
    pub subtype: u8,
    #[deku(endian = "little")]
    pub valid_len: u16,
    #[deku(ctx = "*subtype as i64, *version as i64 as u8")]
    pub form: RecordForm,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64, arg0: u8", id = "id")]
pub enum RecordForm {
    #[deku(id = "1")]
    LargeType1(#[deku(ctx = "arg0")] LargeType1),
    #[deku(id = "2")]
    FineType2(FineType2),
    #[deku(id = "3")]
    Medium(Medium),
    #[deku(id = "4")]
    Heartbeat(Heartbeat),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownSubtype(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownSubtype(UnknownSubtype),
}

impl crate::rt::Dump for RecordForm {
    fn dump(&self, o: &mut String) {
        match self {
            RecordForm::LargeType1(v) => crate::rt::Dump::dump(v, o),
            RecordForm::FineType2(v) => crate::rt::Dump::dump(v, o),
            RecordForm::Medium(v) => crate::rt::Dump::dump(v, o),
            RecordForm::Heartbeat(v) => crate::rt::Dump::dump(v, o),
            RecordForm::UnknownSubtype(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Record {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"subtag\":");
        crate::rt::Dump::dump(&self.subtag, o);
        o.push_str(",\"subtype\":");
        crate::rt::Dump::dump(&self.subtype, o);
        o.push_str(",\"valid_len\":");
        crate::rt::Dump::dump(&self.valid_len, o);
        o.push_str(",\"form\":");
        crate::rt::Dump::dump(&self.form, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Heartbeat {
    #[deku(endian = "little")]
    pub tick_ms: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_9: Vec<u8>,
    #[deku(endian = "little")]
    pub sys_time_a: u64,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub marker_a: Vec<u8>,
    #[deku(endian = "little")]
    pub sys_time_b: u64,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub marker_b: Vec<u8>,
    #[deku(endian = "little")]
    pub hb_trailer_f: f32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Heartbeat {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"tick_ms\":");
        crate::rt::Dump::dump(&self.tick_ms, o);
        o.push_str(",\"reserved_9\":");
        crate::rt::Dump::dump(&self.reserved_9, o);
        o.push_str(",\"sys_time_a\":");
        crate::rt::Dump::dump(&self.sys_time_a, o);
        o.push_str(",\"marker_a\":");
        crate::rt::Dump::dump(&self.marker_a, o);
        o.push_str(",\"sys_time_b\":");
        crate::rt::Dump::dump(&self.sys_time_b, o);
        o.push_str(",\"marker_b\":");
        crate::rt::Dump::dump(&self.marker_b, o);
        o.push_str(",\"hb_trailer_f\":");
        crate::rt::Dump::dump(&self.hb_trailer_f, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Medium {
    #[deku(endian = "little")]
    pub ts0_gps_ms: u64,
    #[deku(endian = "little")]
    pub local_ms_ctr: u32,
    #[deku(endian = "little")]
    pub gps_week: u16,
    #[deku(endian = "little")]
    pub gps_ms_of_week: u32,
    #[deku(endian = "little")]
    pub medium_word_23: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub medium_b27_raw: Vec<u8>,
    pub medium_fmt_b31: u8,
    pub medium_fmt_b32: u8,
    #[deku(read_all)]
    pub body_raw: Vec<u8>,
}

impl crate::rt::Dump for Medium {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ts0_gps_ms\":");
        crate::rt::Dump::dump(&self.ts0_gps_ms, o);
        o.push_str(",\"local_ms_ctr\":");
        crate::rt::Dump::dump(&self.local_ms_ctr, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"gps_ms_of_week\":");
        crate::rt::Dump::dump(&self.gps_ms_of_week, o);
        o.push_str(",\"medium_word_23\":");
        crate::rt::Dump::dump(&self.medium_word_23, o);
        o.push_str(",\"medium_b27_raw\":");
        crate::rt::Dump::dump(&self.medium_b27_raw, o);
        o.push_str(",\"medium_fmt_b31\":");
        crate::rt::Dump::dump(&self.medium_fmt_b31, o);
        o.push_str(",\"medium_fmt_b32\":");
        crate::rt::Dump::dump(&self.medium_fmt_b32, o);
        o.push_str(",\"body_raw\":");
        crate::rt::Dump::dump(&self.body_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "version: u8")]
pub struct LargeType1 {
    #[deku(skip, default = "version")]
    pub version: u8,
    #[deku(endian = "little")]
    pub ts0_gps_ms: u64,
    #[deku(endian = "little")]
    pub ts1_gps_ms: u64,
    #[deku(endian = "little")]
    pub ts2_gps_ms: u64,
    pub phase_flag: u8,
    pub fmt_b30: u8,
    pub fw_fmt_flag: u8,
    #[deku(count = "usize::try_from(if (*version as i64) == 4_i64 { 27_i64 } else { 16_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_tail_raw: Vec<u8>,
    #[deku(read_all)]
    pub rows_raw: Vec<u8>,
}

impl crate::rt::Dump for LargeType1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ts0_gps_ms\":");
        crate::rt::Dump::dump(&self.ts0_gps_ms, o);
        o.push_str(",\"ts1_gps_ms\":");
        crate::rt::Dump::dump(&self.ts1_gps_ms, o);
        o.push_str(",\"ts2_gps_ms\":");
        crate::rt::Dump::dump(&self.ts2_gps_ms, o);
        o.push_str(",\"phase_flag\":");
        crate::rt::Dump::dump(&self.phase_flag, o);
        o.push_str(",\"fmt_b30\":");
        crate::rt::Dump::dump(&self.fmt_b30, o);
        o.push_str(",\"fw_fmt_flag\":");
        crate::rt::Dump::dump(&self.fw_fmt_flag, o);
        o.push_str(",\"hdr_tail_raw\":");
        crate::rt::Dump::dump(&self.hdr_tail_raw, o);
        o.push_str(",\"rows_raw\":");
        crate::rt::Dump::dump(&self.rows_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct FineType2 {
    #[deku(endian = "little")]
    pub ts0_gps_ms: u64,
    #[deku(endian = "little")]
    pub ts1_gps_ms: u64,
    #[deku(endian = "little")]
    pub ts2_gps_ms: u64,
    #[deku(read_all)]
    pub cells_raw: Vec<u8>,
}

impl crate::rt::Dump for FineType2 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ts0_gps_ms\":");
        crate::rt::Dump::dump(&self.ts0_gps_ms, o);
        o.push_str(",\"ts1_gps_ms\":");
        crate::rt::Dump::dump(&self.ts1_gps_ms, o);
        o.push_str(",\"ts2_gps_ms\":");
        crate::rt::Dump::dump(&self.ts2_gps_ms, o);
        o.push_str(",\"cells_raw\":");
        crate::rt::Dump::dump(&self.cells_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct UnknownSubtype {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for UnknownSubtype {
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
