// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1476.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1476, 0")]
pub struct Diag0x1476 {
    pub version: u8,
    #[deku(ctx = "*version as i64, 13_i64 as u8, 17_i64 as u8, 18_i64 as u8")]
    pub body: Diag0x1476Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64, arg0: u8, arg1: u8, arg2: u8", id = "id")]
pub enum Diag0x1476Body {
    #[deku(id = "0")]
    V00(V00),
    #[deku(id = "2")]
    V02(V02),
    #[deku(id = "4")]
    CompactId4(#[deku(ctx = "arg0")] Compact),
    #[deku(id = "6")]
    CompactId6(#[deku(ctx = "arg0")] Compact),
    #[deku(id = "7")]
    V07V08V0aId7(V07V08V0a),
    #[deku(id = "8")]
    V07V08V0aId8(V07V08V0a),
    #[deku(id = "10")]
    V07V08V0aIda(V07V08V0a),
    #[deku(id = "11")]
    CompactIdb(#[deku(ctx = "arg1")] Compact),
    #[deku(id = "12")]
    CompactIdc(#[deku(ctx = "arg2")] Compact),
    #[deku(id = "13")]
    V0d(V0d),
    #[deku(id = "21")]
    V15(V15),
    #[deku(id = "24")]
    V18V1aId18(V18V1a),
    #[deku(id = "26")]
    V18V1aId1a(V18V1a),
    #[deku(id = "30")]
    V18V1aId1e(V18V1a),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1476Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1476Body::V00(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::V02(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::CompactId4(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::CompactId6(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::V07V08V0aId7(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::V07V08V0aId8(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::V07V08V0aIda(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::CompactIdb(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::CompactIdc(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::V0d(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::V15(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::V18V1aId18(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::V18V1aId1a(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::V18V1aId1e(v) => crate::rt::Dump::dump(v, o),
            Diag0x1476Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1476 {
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
pub struct FixBlock {
    #[deku(endian = "little")]
    pub gps_tow_ms: u32,
    pub glo_four_year: u8,
    #[deku(endian = "little")]
    pub glo_days: u16,
    #[deku(endian = "little")]
    pub glo_tow_ms: u32,
    #[deku(endian = "little")]
    pub pos_count: u32,
    #[deku(endian = "little")]
    pub lat_rad: f64,
    #[deku(endian = "little")]
    pub lon_rad: f64,
    #[deku(endian = "little")]
    pub alt_m: f32,
    #[deku(endian = "little")]
    pub heading_rad: f32,
    #[deku(endian = "little")]
    pub heading_unc_rad: f32,
    #[deku(endian = "little")]
    pub vel_e: f32,
    #[deku(endian = "little")]
    pub vel_n: f32,
    #[deku(endian = "little")]
    pub vel_u: f32,
    #[deku(endian = "little")]
    pub vel_sigma_e: f32,
    #[deku(endian = "little")]
    pub vel_sigma_n: f32,
    #[deku(endian = "little")]
    pub vel_sigma_u: f32,
}

impl crate::rt::Dump for FixBlock {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"gps_tow_ms\":");
        crate::rt::Dump::dump(&self.gps_tow_ms, o);
        o.push_str(",\"glo_four_year\":");
        crate::rt::Dump::dump(&self.glo_four_year, o);
        o.push_str(",\"glo_days\":");
        crate::rt::Dump::dump(&self.glo_days, o);
        o.push_str(",\"glo_tow_ms\":");
        crate::rt::Dump::dump(&self.glo_tow_ms, o);
        o.push_str(",\"pos_count\":");
        crate::rt::Dump::dump(&self.pos_count, o);
        o.push_str(",\"lat_rad\":");
        crate::rt::Dump::dump(&self.lat_rad, o);
        o.push_str(",\"lon_rad\":");
        crate::rt::Dump::dump(&self.lon_rad, o);
        o.push_str(",\"alt_m\":");
        crate::rt::Dump::dump(&self.alt_m, o);
        o.push_str(",\"heading_rad\":");
        crate::rt::Dump::dump(&self.heading_rad, o);
        o.push_str(",\"heading_unc_rad\":");
        crate::rt::Dump::dump(&self.heading_unc_rad, o);
        o.push_str(",\"vel_e\":");
        crate::rt::Dump::dump(&self.vel_e, o);
        o.push_str(",\"vel_n\":");
        crate::rt::Dump::dump(&self.vel_n, o);
        o.push_str(",\"vel_u\":");
        crate::rt::Dump::dump(&self.vel_u, o);
        o.push_str(",\"vel_sigma_e\":");
        crate::rt::Dump::dump(&self.vel_sigma_e, o);
        o.push_str(",\"vel_sigma_n\":");
        crate::rt::Dump::dump(&self.vel_sigma_n, o);
        o.push_str(",\"vel_sigma_u\":");
        crate::rt::Dump::dump(&self.vel_sigma_u, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct PosTail {
    #[deku(count = "usize::try_from(37_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub ellipse_sensor_block: Vec<u8>,
    pub num_gps_svs: u8,
    pub total_gps_svs: u8,
    pub num_glo_svs: u8,
    pub total_glo_svs: u8,
    pub num_bds_svs: u8,
    pub total_bds_svs: u8,
}

impl crate::rt::Dump for PosTail {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ellipse_sensor_block\":");
        crate::rt::Dump::dump(&self.ellipse_sensor_block, o);
        o.push_str(",\"num_gps_svs\":");
        crate::rt::Dump::dump(&self.num_gps_svs, o);
        o.push_str(",\"total_gps_svs\":");
        crate::rt::Dump::dump(&self.total_gps_svs, o);
        o.push_str(",\"num_glo_svs\":");
        crate::rt::Dump::dump(&self.num_glo_svs, o);
        o.push_str(",\"total_glo_svs\":");
        crate::rt::Dump::dump(&self.total_glo_svs, o);
        o.push_str(",\"num_bds_svs\":");
        crate::rt::Dump::dump(&self.num_bds_svs, o);
        o.push_str(",\"total_bds_svs\":");
        crate::rt::Dump::dump(&self.total_bds_svs, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V00 {
    #[deku(endian = "little")]
    pub f_count: u32,
    pub pos_source: u8,
    #[deku(endian = "little")]
    pub reserved1: u32,
    #[deku(endian = "little")]
    pub pos_vel_flag: u16,
    #[deku(endian = "little")]
    pub pos_vel_flag2: u32,
    pub failure_code: u8,
    #[deku(endian = "little")]
    pub fix_events: u16,
    #[deku(endian = "little")]
    pub gps_week: u16,
    #[deku(endian = "little")]
    pub gps_tow_ms: u32,
    pub glo_four_year: u8,
    #[deku(endian = "little")]
    pub glo_days: u16,
    #[deku(endian = "little")]
    pub glo_tow_ms: u32,
    #[deku(endian = "little")]
    pub pos_count: u32,
    #[deku(endian = "little")]
    pub lat_rad: f64,
    #[deku(endian = "little")]
    pub lon_rad: f64,
    #[deku(endian = "little")]
    pub alt_m: f32,
    #[deku(read_all)]
    pub trailer: Vec<u8>,
}

impl crate::rt::Dump for V00 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"pos_source\":");
        crate::rt::Dump::dump(&self.pos_source, o);
        o.push_str(",\"reserved1\":");
        crate::rt::Dump::dump(&self.reserved1, o);
        o.push_str(",\"pos_vel_flag\":");
        crate::rt::Dump::dump(&self.pos_vel_flag, o);
        o.push_str(",\"pos_vel_flag2\":");
        crate::rt::Dump::dump(&self.pos_vel_flag2, o);
        o.push_str(",\"failure_code\":");
        crate::rt::Dump::dump(&self.failure_code, o);
        o.push_str(",\"fix_events\":");
        crate::rt::Dump::dump(&self.fix_events, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"gps_tow_ms\":");
        crate::rt::Dump::dump(&self.gps_tow_ms, o);
        o.push_str(",\"glo_four_year\":");
        crate::rt::Dump::dump(&self.glo_four_year, o);
        o.push_str(",\"glo_days\":");
        crate::rt::Dump::dump(&self.glo_days, o);
        o.push_str(",\"glo_tow_ms\":");
        crate::rt::Dump::dump(&self.glo_tow_ms, o);
        o.push_str(",\"pos_count\":");
        crate::rt::Dump::dump(&self.pos_count, o);
        o.push_str(",\"lat_rad\":");
        crate::rt::Dump::dump(&self.lat_rad, o);
        o.push_str(",\"lon_rad\":");
        crate::rt::Dump::dump(&self.lon_rad, o);
        o.push_str(",\"alt_m\":");
        crate::rt::Dump::dump(&self.alt_m, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V02 {
    #[deku(endian = "little")]
    pub f_count: u32,
    pub pos_source: u8,
    #[deku(endian = "little")]
    pub reserved1: u32,
    #[deku(endian = "little")]
    pub pos_vel_flag: u16,
    #[deku(endian = "little")]
    pub pos_vel_flag2: u32,
    pub failure_code: u8,
    #[deku(endian = "little")]
    pub fix_events: u16,
    #[deku(endian = "little")]
    pub word_19: u16,
    #[deku(ctx = "*word_19 as i64, *word_19 as i64 as u16")]
    pub form: V02Form,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64, arg0: u16", id = "id")]
pub enum V02Form {
    #[deku(id = "0")]
    PosFmt(PosFmt),
    #[deku(id_pat = "_", writer = "match self { Self::Mdm9600(v) => deku::DekuWriter::to_writer(v, deku::writer, arg0), _ => Ok(()) }")]
    Mdm9600(#[deku(ctx = "arg0")] Mdm9600),
}

impl crate::rt::Dump for V02Form {
    fn dump(&self, o: &mut String) {
        match self {
            V02Form::PosFmt(v) => crate::rt::Dump::dump(v, o),
            V02Form::Mdm9600(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V02 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"pos_source\":");
        crate::rt::Dump::dump(&self.pos_source, o);
        o.push_str(",\"reserved1\":");
        crate::rt::Dump::dump(&self.reserved1, o);
        o.push_str(",\"pos_vel_flag\":");
        crate::rt::Dump::dump(&self.pos_vel_flag, o);
        o.push_str(",\"pos_vel_flag2\":");
        crate::rt::Dump::dump(&self.pos_vel_flag2, o);
        o.push_str(",\"failure_code\":");
        crate::rt::Dump::dump(&self.failure_code, o);
        o.push_str(",\"fix_events\":");
        crate::rt::Dump::dump(&self.fix_events, o);
        o.push_str(",\"word_19\":");
        crate::rt::Dump::dump(&self.word_19, o);
        o.push_str(",\"form\":");
        crate::rt::Dump::dump(&self.form, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct PosFmt {
    #[deku(endian = "little")]
    pub fake_align_hi: u16,
    #[deku(endian = "little")]
    pub gps_week: u16,
    pub fix: FixBlock,
    #[deku(count = "usize::try_from(144_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub clock_block: Vec<u8>,
    #[deku(endian = "little")]
    pub pdop: f32,
    #[deku(endian = "little")]
    pub hdop: f32,
    #[deku(endian = "little")]
    pub vdop: f32,
    pub tail: PosTail,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for PosFmt {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"fake_align_hi\":");
        crate::rt::Dump::dump(&self.fake_align_hi, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"fix\":");
        crate::rt::Dump::dump(&self.fix, o);
        o.push_str(",\"clock_block\":");
        crate::rt::Dump::dump(&self.clock_block, o);
        o.push_str(",\"pdop\":");
        crate::rt::Dump::dump(&self.pdop, o);
        o.push_str(",\"hdop\":");
        crate::rt::Dump::dump(&self.hdop, o);
        o.push_str(",\"vdop\":");
        crate::rt::Dump::dump(&self.vdop, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "gps_week: u16")]
pub struct Mdm9600 {
    #[deku(skip, default = "gps_week")]
    pub gps_week: u16,
    pub fix: FixBlock,
    #[deku(count = "usize::try_from(56_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub uncertainty_block: Vec<u8>,
    #[deku(endian = "little")]
    pub pdop: f32,
    #[deku(endian = "little")]
    pub hdop: f32,
    #[deku(endian = "little")]
    pub vdop: f32,
    #[deku(count = "usize::try_from(42_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pre_sv_block: Vec<u8>,
    #[deku(read_all)]
    pub sv_slots: Vec<u8>,
}

impl crate::rt::Dump for Mdm9600 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"fix\":");
        crate::rt::Dump::dump(&self.fix, o);
        o.push_str(",\"uncertainty_block\":");
        crate::rt::Dump::dump(&self.uncertainty_block, o);
        o.push_str(",\"pdop\":");
        crate::rt::Dump::dump(&self.pdop, o);
        o.push_str(",\"hdop\":");
        crate::rt::Dump::dump(&self.hdop, o);
        o.push_str(",\"vdop\":");
        crate::rt::Dump::dump(&self.vdop, o);
        o.push_str(",\"pre_sv_block\":");
        crate::rt::Dump::dump(&self.pre_sv_block, o);
        o.push_str(",\"sv_slots\":");
        crate::rt::Dump::dump(&self.sv_slots, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V07V08V0a {
    #[deku(endian = "little")]
    pub f_count: u32,
    pub pos_source: u8,
    #[deku(endian = "little")]
    pub reserved1: u32,
    #[deku(endian = "little")]
    pub pos_vel_flag: u16,
    #[deku(endian = "little")]
    pub pos_vel_flag2: u32,
    pub failure_code: u8,
    #[deku(endian = "little")]
    pub fix_events: u16,
    #[deku(endian = "little")]
    pub fake_align: u32,
    #[deku(endian = "little")]
    pub gps_week: u16,
    pub fix: FixBlock,
    #[deku(count = "usize::try_from(136_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub clock_block: Vec<u8>,
    #[deku(endian = "little")]
    pub pdop: f32,
    #[deku(endian = "little")]
    pub hdop: f32,
    #[deku(endian = "little")]
    pub vdop: f32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub post_dop_block: Vec<u8>,
    pub tail: PosTail,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V07V08V0a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"pos_source\":");
        crate::rt::Dump::dump(&self.pos_source, o);
        o.push_str(",\"reserved1\":");
        crate::rt::Dump::dump(&self.reserved1, o);
        o.push_str(",\"pos_vel_flag\":");
        crate::rt::Dump::dump(&self.pos_vel_flag, o);
        o.push_str(",\"pos_vel_flag2\":");
        crate::rt::Dump::dump(&self.pos_vel_flag2, o);
        o.push_str(",\"failure_code\":");
        crate::rt::Dump::dump(&self.failure_code, o);
        o.push_str(",\"fix_events\":");
        crate::rt::Dump::dump(&self.fix_events, o);
        o.push_str(",\"fake_align\":");
        crate::rt::Dump::dump(&self.fake_align, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"fix\":");
        crate::rt::Dump::dump(&self.fix, o);
        o.push_str(",\"clock_block\":");
        crate::rt::Dump::dump(&self.clock_block, o);
        o.push_str(",\"pdop\":");
        crate::rt::Dump::dump(&self.pdop, o);
        o.push_str(",\"hdop\":");
        crate::rt::Dump::dump(&self.hdop, o);
        o.push_str(",\"vdop\":");
        crate::rt::Dump::dump(&self.vdop, o);
        o.push_str(",\"post_dop_block\":");
        crate::rt::Dump::dump(&self.post_dop_block, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "gap_len: u8")]
pub struct Compact {
    #[deku(skip, default = "gap_len")]
    pub gap_len: u8,
    #[deku(endian = "little")]
    pub f_count: u32,
    pub pos_source: u8,
    #[deku(count = "usize::try_from(*gap_len as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_gap: Vec<u8>,
    #[deku(endian = "little")]
    pub gps_week: u16,
    pub fix: FixBlock,
    #[deku(read_all)]
    pub rest: Vec<u8>,
}

impl crate::rt::Dump for Compact {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"pos_source\":");
        crate::rt::Dump::dump(&self.pos_source, o);
        o.push_str(",\"hdr_gap\":");
        crate::rt::Dump::dump(&self.hdr_gap, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"fix\":");
        crate::rt::Dump::dump(&self.fix, o);
        o.push_str(",\"rest\":");
        crate::rt::Dump::dump(&self.rest, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0d {
    #[deku(endian = "little")]
    pub f_count: u32,
    pub pos_source: u8,
    #[deku(count = "usize::try_from(26_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_gap: Vec<u8>,
    #[deku(endian = "little")]
    pub gps_week: u16,
    pub fix: FixBlock,
    #[deku(count = "usize::try_from(257_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub float_block: Vec<u8>,
    pub num_gps_svs: u8,
    pub total_gps_svs: u8,
    pub num_glo_svs: u8,
    pub total_glo_svs: u8,
    pub num_bds_svs: u8,
    pub total_bds_svs: u8,
    #[deku(read_all)]
    pub rest: Vec<u8>,
}

impl crate::rt::Dump for V0d {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"pos_source\":");
        crate::rt::Dump::dump(&self.pos_source, o);
        o.push_str(",\"hdr_gap\":");
        crate::rt::Dump::dump(&self.hdr_gap, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"fix\":");
        crate::rt::Dump::dump(&self.fix, o);
        o.push_str(",\"float_block\":");
        crate::rt::Dump::dump(&self.float_block, o);
        o.push_str(",\"num_gps_svs\":");
        crate::rt::Dump::dump(&self.num_gps_svs, o);
        o.push_str(",\"total_gps_svs\":");
        crate::rt::Dump::dump(&self.total_gps_svs, o);
        o.push_str(",\"num_glo_svs\":");
        crate::rt::Dump::dump(&self.num_glo_svs, o);
        o.push_str(",\"total_glo_svs\":");
        crate::rt::Dump::dump(&self.total_glo_svs, o);
        o.push_str(",\"num_bds_svs\":");
        crate::rt::Dump::dump(&self.num_bds_svs, o);
        o.push_str(",\"total_bds_svs\":");
        crate::rt::Dump::dump(&self.total_bds_svs, o);
        o.push_str(",\"rest\":");
        crate::rt::Dump::dump(&self.rest, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V15 {
    #[deku(endian = "little")]
    pub f_count: u32,
    pub pos_source: u8,
    #[deku(count = "usize::try_from(26_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_gap: Vec<u8>,
    #[deku(endian = "little")]
    pub gps_week: u16,
    pub fix: FixBlock,
    #[deku(count = "usize::try_from(380_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub float_block: Vec<u8>,
    #[deku(count = "usize::try_from(166_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail: Vec<u8>,
    #[deku(read_all)]
    pub sv_slots: Vec<u8>,
}

impl crate::rt::Dump for V15 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"pos_source\":");
        crate::rt::Dump::dump(&self.pos_source, o);
        o.push_str(",\"hdr_gap\":");
        crate::rt::Dump::dump(&self.hdr_gap, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"fix\":");
        crate::rt::Dump::dump(&self.fix, o);
        o.push_str(",\"float_block\":");
        crate::rt::Dump::dump(&self.float_block, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"sv_slots\":");
        crate::rt::Dump::dump(&self.sv_slots, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V18V1a {
    #[deku(endian = "little")]
    pub f_count: u32,
    pub pos_source: u8,
    #[deku(count = "usize::try_from(26_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_gap: Vec<u8>,
    #[deku(endian = "little")]
    pub gps_week: u16,
    pub fix: FixBlock,
    #[deku(count = "usize::try_from(464_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub float_block: Vec<u8>,
    pub num_gps_svs: u8,
    pub pad_566: u8,
    pub total_gps_svs: u8,
    #[deku(count = "usize::try_from(31_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub block_568: Vec<u8>,
    pub num_glo_svs: u8,
    pub pad_600: u8,
    pub total_glo_svs: u8,
    #[deku(count = "usize::try_from(9_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub block_602: Vec<u8>,
    pub num_bds_svs: u8,
    #[deku(count = "usize::try_from(603_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub block_612: Vec<u8>,
    #[deku(read_all)]
    pub sv_slots: Vec<u8>,
}

impl crate::rt::Dump for V18V1a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"pos_source\":");
        crate::rt::Dump::dump(&self.pos_source, o);
        o.push_str(",\"hdr_gap\":");
        crate::rt::Dump::dump(&self.hdr_gap, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"fix\":");
        crate::rt::Dump::dump(&self.fix, o);
        o.push_str(",\"float_block\":");
        crate::rt::Dump::dump(&self.float_block, o);
        o.push_str(",\"num_gps_svs\":");
        crate::rt::Dump::dump(&self.num_gps_svs, o);
        o.push_str(",\"pad_566\":");
        crate::rt::Dump::dump(&self.pad_566, o);
        o.push_str(",\"total_gps_svs\":");
        crate::rt::Dump::dump(&self.total_gps_svs, o);
        o.push_str(",\"block_568\":");
        crate::rt::Dump::dump(&self.block_568, o);
        o.push_str(",\"num_glo_svs\":");
        crate::rt::Dump::dump(&self.num_glo_svs, o);
        o.push_str(",\"pad_600\":");
        crate::rt::Dump::dump(&self.pad_600, o);
        o.push_str(",\"total_glo_svs\":");
        crate::rt::Dump::dump(&self.total_glo_svs, o);
        o.push_str(",\"block_602\":");
        crate::rt::Dump::dump(&self.block_602, o);
        o.push_str(",\"num_bds_svs\":");
        crate::rt::Dump::dump(&self.num_bds_svs, o);
        o.push_str(",\"block_612\":");
        crate::rt::Dump::dump(&self.block_612, o);
        o.push_str(",\"sv_slots\":");
        crate::rt::Dump::dump(&self.sv_slots, o);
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
