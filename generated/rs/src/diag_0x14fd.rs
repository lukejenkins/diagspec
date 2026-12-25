// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x14fd.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x14fd, 0")]
pub struct Diag0x14fd {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x14fdBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x14fdBody {
    #[deku(id = "8")]
    V08(V08),
    #[deku(id = "3")]
    V03(V03),
    #[deku(id = "1")]
    V01(V01),
    #[deku(id = "10")]
    V0a(V0a),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x14fdBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x14fdBody::V08(v) => crate::rt::Dump::dump(v, o),
            Diag0x14fdBody::V03(v) => crate::rt::Dump::dump(v, o),
            Diag0x14fdBody::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0x14fdBody::V0a(v) => crate::rt::Dump::dump(v, o),
            Diag0x14fdBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x14fd {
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
pub struct CellHead {
    pub state: u8,
    pub byte2: u8,
    pub byte3: u8,
    #[deku(endian = "little")]
    pub mcc: u16,
    #[deku(endian = "little")]
    pub mnc: u16,
    #[deku(endian = "little")]
    pub tac_lac: u16,
    pub rat: u8,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_11: Vec<u8>,
    #[deku(endian = "little")]
    pub cell_id: u32,
    #[deku(count = "usize::try_from(10_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_16: Vec<u8>,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_26: Vec<u8>,
    #[deku(ctx = "*rat as i64")]
    pub rat_body: CellHeadRatBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum CellHeadRatBody {
    #[deku(id = "3")]
    LteCell(LteCell),
    #[deku(id = "1")]
    GsmCell(GsmCell),
    #[deku(id_pat = "_", writer = "match self { Self::RatRaw(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    RatRaw(RatRaw),
}

impl crate::rt::Dump for CellHeadRatBody {
    fn dump(&self, o: &mut String) {
        match self {
            CellHeadRatBody::LteCell(v) => crate::rt::Dump::dump(v, o),
            CellHeadRatBody::GsmCell(v) => crate::rt::Dump::dump(v, o),
            CellHeadRatBody::RatRaw(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for CellHead {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"state\":");
        crate::rt::Dump::dump(&self.state, o);
        o.push_str(",\"byte2\":");
        crate::rt::Dump::dump(&self.byte2, o);
        o.push_str(",\"byte3\":");
        crate::rt::Dump::dump(&self.byte3, o);
        o.push_str(",\"mcc\":");
        crate::rt::Dump::dump(&self.mcc, o);
        o.push_str(",\"mnc\":");
        crate::rt::Dump::dump(&self.mnc, o);
        o.push_str(",\"tac_lac\":");
        crate::rt::Dump::dump(&self.tac_lac, o);
        o.push_str(",\"rat\":");
        crate::rt::Dump::dump(&self.rat, o);
        o.push_str(",\"raw_11\":");
        crate::rt::Dump::dump(&self.raw_11, o);
        o.push_str(",\"cell_id\":");
        crate::rt::Dump::dump(&self.cell_id, o);
        o.push_str(",\"reserved_16\":");
        crate::rt::Dump::dump(&self.reserved_16, o);
        o.push_str(",\"raw_26\":");
        crate::rt::Dump::dump(&self.raw_26, o);
        o.push_str(",\"rat_body\":");
        crate::rt::Dump::dump(&self.rat_body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct LteCell {
    #[deku(endian = "little")]
    pub pci: u32,
    #[deku(endian = "little")]
    pub earfcn: u32,
}

impl crate::rt::Dump for LteCell {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct GsmCell {
    #[deku(endian = "little")]
    pub arfcn: u16,
    pub bsic: u8,
    pub gsm_band: u8,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_34: Vec<u8>,
}

impl crate::rt::Dump for GsmCell {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"arfcn\":");
        crate::rt::Dump::dump(&self.arfcn, o);
        o.push_str(",\"bsic\":");
        crate::rt::Dump::dump(&self.bsic, o);
        o.push_str(",\"gsm_band\":");
        crate::rt::Dump::dump(&self.gsm_band, o);
        o.push_str(",\"raw_34\":");
        crate::rt::Dump::dump(&self.raw_34, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RatRaw {
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_30: Vec<u8>,
}

impl crate::rt::Dump for RatRaw {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_30\":");
        crate::rt::Dump::dump(&self.raw_30, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CellPos {
    #[deku(endian = "little")]
    pub lat_raw: i32,
    #[deku(endian = "little")]
    pub lon_raw: i32,
    #[deku(endian = "little")]
    pub alt_m: i16,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_10: Vec<u8>,
    pub time_type: u8,
    #[deku(endian = "little")]
    pub time_ms: u32,
    #[deku(endian = "little")]
    pub gps_week: u16,
}

impl crate::rt::Dump for CellPos {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"lat_raw\":");
        crate::rt::Dump::dump(&self.lat_raw, o);
        o.push_str(",\"lon_raw\":");
        crate::rt::Dump::dump(&self.lon_raw, o);
        o.push_str(",\"alt_m\":");
        crate::rt::Dump::dump(&self.alt_m, o);
        o.push_str(",\"raw_10\":");
        crate::rt::Dump::dump(&self.raw_10, o);
        o.push_str(",\"time_type\":");
        crate::rt::Dump::dump(&self.time_type, o);
        o.push_str(",\"time_ms\":");
        crate::rt::Dump::dump(&self.time_ms, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct AuxTime {
    pub time_type: u8,
    #[deku(endian = "little")]
    pub time_ms: u32,
    #[deku(endian = "little")]
    pub gps_week: u16,
}

impl crate::rt::Dump for AuxTime {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"time_type\":");
        crate::rt::Dump::dump(&self.time_type, o);
        o.push_str(",\"time_ms\":");
        crate::rt::Dump::dump(&self.time_ms, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V08 {
    pub head: CellHead,
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_38: Vec<u8>,
    #[deku(endian = "little")]
    pub time_anchor_gps_ms: u32,
    #[deku(endian = "little")]
    pub time_anchor_gps_week: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_51: Vec<u8>,
    #[deku(endian = "little")]
    pub time_anchor_unc_ns: u32,
    #[deku(count = "usize::try_from(15_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_59: Vec<u8>,
    #[deku(endian = "little")]
    pub time_anchor_slow_clock: u32,
    #[deku(count = "usize::try_from(10_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_78: Vec<u8>,
    pub cell_pos: CellPos,
    #[deku(count = "usize::try_from(49_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_108: Vec<u8>,
    #[deku(endian = "little")]
    pub aux1_lat_raw: i32,
    #[deku(endian = "little")]
    pub aux2_lat_raw: i32,
    #[deku(endian = "little")]
    pub aux1_lon_raw: i32,
    #[deku(endian = "little")]
    pub aux2_lon_raw: i32,
    #[deku(count = "usize::try_from(14_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_173: Vec<u8>,
    pub aux_time: AuxTime,
    #[deku(count = "usize::try_from(13_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_194: Vec<u8>,
    #[deku(endian = "little")]
    pub aux_tac_lac: u16,
    #[deku(count = "usize::try_from(9_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_209: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V08 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head\":");
        crate::rt::Dump::dump(&self.head, o);
        o.push_str(",\"raw_38\":");
        crate::rt::Dump::dump(&self.raw_38, o);
        o.push_str(",\"time_anchor_gps_ms\":");
        crate::rt::Dump::dump(&self.time_anchor_gps_ms, o);
        o.push_str(",\"time_anchor_gps_week\":");
        crate::rt::Dump::dump(&self.time_anchor_gps_week, o);
        o.push_str(",\"raw_51\":");
        crate::rt::Dump::dump(&self.raw_51, o);
        o.push_str(",\"time_anchor_unc_ns\":");
        crate::rt::Dump::dump(&self.time_anchor_unc_ns, o);
        o.push_str(",\"raw_59\":");
        crate::rt::Dump::dump(&self.raw_59, o);
        o.push_str(",\"time_anchor_slow_clock\":");
        crate::rt::Dump::dump(&self.time_anchor_slow_clock, o);
        o.push_str(",\"raw_78\":");
        crate::rt::Dump::dump(&self.raw_78, o);
        o.push_str(",\"cell_pos\":");
        crate::rt::Dump::dump(&self.cell_pos, o);
        o.push_str(",\"raw_108\":");
        crate::rt::Dump::dump(&self.raw_108, o);
        o.push_str(",\"aux1_lat_raw\":");
        crate::rt::Dump::dump(&self.aux1_lat_raw, o);
        o.push_str(",\"aux2_lat_raw\":");
        crate::rt::Dump::dump(&self.aux2_lat_raw, o);
        o.push_str(",\"aux1_lon_raw\":");
        crate::rt::Dump::dump(&self.aux1_lon_raw, o);
        o.push_str(",\"aux2_lon_raw\":");
        crate::rt::Dump::dump(&self.aux2_lon_raw, o);
        o.push_str(",\"raw_173\":");
        crate::rt::Dump::dump(&self.raw_173, o);
        o.push_str(",\"aux_time\":");
        crate::rt::Dump::dump(&self.aux_time, o);
        o.push_str(",\"raw_194\":");
        crate::rt::Dump::dump(&self.raw_194, o);
        o.push_str(",\"aux_tac_lac\":");
        crate::rt::Dump::dump(&self.aux_tac_lac, o);
        o.push_str(",\"raw_209\":");
        crate::rt::Dump::dump(&self.raw_209, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V03 {
    pub head: CellHead,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_38: Vec<u8>,
    #[deku(count = "usize::try_from(41_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_43: Vec<u8>,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_84: Vec<u8>,
    pub cell_pos: CellPos,
    #[deku(count = "usize::try_from(67_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_106: Vec<u8>,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_173: Vec<u8>,
    pub aux_time: AuxTime,
    #[deku(count = "usize::try_from(13_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_184: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V03 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head\":");
        crate::rt::Dump::dump(&self.head, o);
        o.push_str(",\"raw_38\":");
        crate::rt::Dump::dump(&self.raw_38, o);
        o.push_str(",\"raw_43\":");
        crate::rt::Dump::dump(&self.raw_43, o);
        o.push_str(",\"raw_84\":");
        crate::rt::Dump::dump(&self.raw_84, o);
        o.push_str(",\"cell_pos\":");
        crate::rt::Dump::dump(&self.cell_pos, o);
        o.push_str(",\"raw_106\":");
        crate::rt::Dump::dump(&self.raw_106, o);
        o.push_str(",\"raw_173\":");
        crate::rt::Dump::dump(&self.raw_173, o);
        o.push_str(",\"aux_time\":");
        crate::rt::Dump::dump(&self.aux_time, o);
        o.push_str(",\"raw_184\":");
        crate::rt::Dump::dump(&self.raw_184, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01 {
    pub head: CellHead,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_38: Vec<u8>,
    #[deku(count = "usize::try_from(40_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_42: Vec<u8>,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_82: Vec<u8>,
    pub cell_pos: CellPos,
    #[deku(count = "usize::try_from(48_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_104: Vec<u8>,
    #[deku(endian = "little")]
    pub aux1_lat_raw: i32,
    #[deku(endian = "little")]
    pub aux2_lat_raw: i32,
    #[deku(endian = "little")]
    pub aux1_lon_raw: i32,
    #[deku(endian = "little")]
    pub aux2_lon_raw: i32,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_168: Vec<u8>,
    pub aux_time: AuxTime,
    #[deku(count = "usize::try_from(13_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_181: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head\":");
        crate::rt::Dump::dump(&self.head, o);
        o.push_str(",\"raw_38\":");
        crate::rt::Dump::dump(&self.raw_38, o);
        o.push_str(",\"raw_42\":");
        crate::rt::Dump::dump(&self.raw_42, o);
        o.push_str(",\"raw_82\":");
        crate::rt::Dump::dump(&self.raw_82, o);
        o.push_str(",\"cell_pos\":");
        crate::rt::Dump::dump(&self.cell_pos, o);
        o.push_str(",\"raw_104\":");
        crate::rt::Dump::dump(&self.raw_104, o);
        o.push_str(",\"aux1_lat_raw\":");
        crate::rt::Dump::dump(&self.aux1_lat_raw, o);
        o.push_str(",\"aux2_lat_raw\":");
        crate::rt::Dump::dump(&self.aux2_lat_raw, o);
        o.push_str(",\"aux1_lon_raw\":");
        crate::rt::Dump::dump(&self.aux1_lon_raw, o);
        o.push_str(",\"aux2_lon_raw\":");
        crate::rt::Dump::dump(&self.aux2_lon_raw, o);
        o.push_str(",\"raw_168\":");
        crate::rt::Dump::dump(&self.raw_168, o);
        o.push_str(",\"aux_time\":");
        crate::rt::Dump::dump(&self.aux_time, o);
        o.push_str(",\"raw_181\":");
        crate::rt::Dump::dump(&self.raw_181, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0a {
    pub state: u8,
    #[deku(endian = "little")]
    pub mcc: u16,
    #[deku(endian = "little")]
    pub mnc: u16,
    #[deku(endian = "little")]
    pub tac_lac: u16,
    #[deku(endian = "little")]
    pub cell_id: u32,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_12: Vec<u8>,
    #[deku(count = "usize::try_from(22_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_13: Vec<u8>,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_37: Vec<u8>,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub latitude_deg: f32,
    #[deku(endian = "little")]
    pub longitude_deg: f32,
    #[deku(endian = "little")]
    pub altitude_m: f32,
    #[deku(endian = "little")]
    pub hor_unc_m: f32,
    #[deku(endian = "little")]
    pub vert_unc_m: f32,
    pub fix_valid_mask: u8,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_64: Vec<u8>,
    #[deku(endian = "little")]
    pub speed_mps: f32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_69: Vec<u8>,
    #[deku(endian = "little")]
    pub heading_rad: f32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_77: Vec<u8>,
    #[deku(endian = "little")]
    pub fix_gps_week: u16,
    #[deku(endian = "little")]
    pub fix_gps_ms: u32,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_87: Vec<u8>,
    #[deku(count = "usize::try_from(14_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub contrib_pct: Vec<u8>,
    pub leap_seconds: u8,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_104: Vec<u8>,
    #[deku(read_all)]
    pub tail_112: Vec<u8>,
}

impl crate::rt::Dump for V0a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"state\":");
        crate::rt::Dump::dump(&self.state, o);
        o.push_str(",\"mcc\":");
        crate::rt::Dump::dump(&self.mcc, o);
        o.push_str(",\"mnc\":");
        crate::rt::Dump::dump(&self.mnc, o);
        o.push_str(",\"tac_lac\":");
        crate::rt::Dump::dump(&self.tac_lac, o);
        o.push_str(",\"cell_id\":");
        crate::rt::Dump::dump(&self.cell_id, o);
        o.push_str(",\"raw_12\":");
        crate::rt::Dump::dump(&self.raw_12, o);
        o.push_str(",\"reserved_13\":");
        crate::rt::Dump::dump(&self.reserved_13, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"raw_37\":");
        crate::rt::Dump::dump(&self.raw_37, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"latitude_deg\":");
        crate::rt::Dump::dump(&self.latitude_deg, o);
        o.push_str(",\"longitude_deg\":");
        crate::rt::Dump::dump(&self.longitude_deg, o);
        o.push_str(",\"altitude_m\":");
        crate::rt::Dump::dump(&self.altitude_m, o);
        o.push_str(",\"hor_unc_m\":");
        crate::rt::Dump::dump(&self.hor_unc_m, o);
        o.push_str(",\"vert_unc_m\":");
        crate::rt::Dump::dump(&self.vert_unc_m, o);
        o.push_str(",\"fix_valid_mask\":");
        crate::rt::Dump::dump(&self.fix_valid_mask, o);
        o.push_str(",\"raw_64\":");
        crate::rt::Dump::dump(&self.raw_64, o);
        o.push_str(",\"speed_mps\":");
        crate::rt::Dump::dump(&self.speed_mps, o);
        o.push_str(",\"raw_69\":");
        crate::rt::Dump::dump(&self.raw_69, o);
        o.push_str(",\"heading_rad\":");
        crate::rt::Dump::dump(&self.heading_rad, o);
        o.push_str(",\"raw_77\":");
        crate::rt::Dump::dump(&self.raw_77, o);
        o.push_str(",\"fix_gps_week\":");
        crate::rt::Dump::dump(&self.fix_gps_week, o);
        o.push_str(",\"fix_gps_ms\":");
        crate::rt::Dump::dump(&self.fix_gps_ms, o);
        o.push_str(",\"raw_87\":");
        crate::rt::Dump::dump(&self.raw_87, o);
        o.push_str(",\"contrib_pct\":");
        crate::rt::Dump::dump(&self.contrib_pct, o);
        o.push_str(",\"leap_seconds\":");
        crate::rt::Dump::dump(&self.leap_seconds, o);
        o.push_str(",\"raw_104\":");
        crate::rt::Dump::dump(&self.raw_104, o);
        o.push_str(",\"tail_112\":");
        crate::rt::Dump::dump(&self.tail_112, o);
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
