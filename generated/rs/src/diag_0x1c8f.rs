// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1c8f.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1c8f, 0")]
pub struct Diag0x1c8f {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1c8fBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1c8fBody {
    #[deku(id = "10")]
    V0a(V0a),
    #[deku(id = "18")]
    V12(V12),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1c8fBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1c8fBody::V0a(v) => crate::rt::Dump::dump(v, o),
            Diag0x1c8fBody::V12(v) => crate::rt::Dump::dump(v, o),
            Diag0x1c8fBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1c8f {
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
pub struct V0a {
    pub motion_fix_state: u8,
    pub const_0x07: u8,
    #[deku(endian = "little")]
    pub utc_timestamp_ms: u64,
    #[deku(endian = "little")]
    pub latitude_deg: f64,
    #[deku(endian = "little")]
    pub longitude_deg: f64,
    #[deku(endian = "little")]
    pub altitude_ellipsoid_m: f64,
    #[deku(endian = "little")]
    pub speed_2d_mps: f32,
    #[deku(endian = "little")]
    pub heading_deg: f32,
    #[deku(endian = "little")]
    pub horizontal_unc_m: f32,
    #[deku(endian = "little")]
    pub vertical_unc_m: f32,
    #[deku(endian = "little")]
    pub speed_unc_mps: f32,
    #[deku(endian = "little")]
    pub heading_unc_deg: f32,
    #[deku(endian = "little")]
    pub tech_mask: u16,
    #[deku(endian = "little")]
    pub velocity_solution_marker: f32,
    #[deku(endian = "little")]
    pub u32_0x41: u32,
    #[deku(endian = "little")]
    pub altitude_msl_m: f32,
    #[deku(endian = "little")]
    pub pdop: f32,
    #[deku(endian = "little")]
    pub hdop: f32,
    #[deku(endian = "little")]
    pub vdop: f32,
    #[deku(endian = "little")]
    pub gdop: f32,
    #[deku(endian = "little")]
    pub tdop: f32,
    #[deku(endian = "little")]
    pub magnetic_deviation_deg: f32,
    #[deku(endian = "little")]
    pub horizontal_reliability: u32,
    #[deku(endian = "little")]
    pub vertical_reliability: u32,
    #[deku(endian = "little")]
    pub horiz_unc_semi_major_m: f32,
    #[deku(endian = "little")]
    pub horiz_unc_semi_minor_m: f32,
    #[deku(endian = "little")]
    pub horiz_unc_azimuth_deg: f32,
    #[deku(endian = "little")]
    pub horiz_unc_north_m: f32,
    #[deku(endian = "little")]
    pub horiz_unc_east_m: f32,
    #[deku(endian = "little")]
    pub vel_north_mps: f32,
    #[deku(endian = "little")]
    pub vel_east_mps: f32,
    #[deku(endian = "little")]
    pub vel_up_mps: f32,
    #[deku(endian = "little")]
    pub vel_unc_north_mps: f32,
    #[deku(endian = "little")]
    pub vel_unc_east_mps: f32,
    #[deku(endian = "little")]
    pub vel_unc_up_mps: f32,
    #[deku(endian = "little")]
    pub gps_svs_used_mask: u64,
    #[deku(endian = "little")]
    pub glonass_svs_used_mask: u64,
    #[deku(endian = "little")]
    pub galileo_svs_used_mask: u64,
    #[deku(endian = "little")]
    pub beidou_svs_used_mask: u64,
    #[deku(count = "usize::try_from(20_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_bds_qzss_navic: Vec<u8>,
    #[deku(endian = "little")]
    pub pos_tech_mask: u32,
    #[deku(count = "usize::try_from(76_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0xcd: Vec<u8>,
    #[deku(endian = "little")]
    pub u32_0x119: u32,
    #[deku(endian = "little")]
    pub u32_0x11d: u32,
    #[deku(endian = "little")]
    pub gps_week: u16,
    #[deku(endian = "little")]
    pub gps_tow_ms: u32,
    #[deku(endian = "little")]
    pub receiver_clock_bias_ms: f32,
    #[deku(endian = "little")]
    pub time_unc: f32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0x12f: Vec<u8>,
    pub stale_pad_byte: u8,
    pub n_sv_signal_entries: u8,
    #[deku(count = "usize::try_from(176_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub sv_signals: Vec<SvSignal>,
    pub gps_utc_leap_s: u8,
    #[deku(endian = "little")]
    pub time_unc_dup: f32,
    #[deku(endian = "little")]
    pub n_svs_used_in_fix: u32,
    pub pad_822: u8,
    #[deku(endian = "little")]
    pub time_since_boot_ns: u64,
    #[deku(endian = "little")]
    pub const_1_0x82b: u32,
    #[deku(endian = "little")]
    pub const_1_0x82f: u32,
    #[deku(endian = "little")]
    pub time_week_confidence: f32,
    #[deku(count = "usize::try_from(32_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0x837: Vec<u8>,
    #[deku(endian = "little")]
    pub qtimer_ticks_19p2mhz: u64,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0x85f: Vec<u8>,
    #[deku(count = "usize::try_from(16_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub loc_client_name_raw: Vec<u8>,
    #[deku(count = "usize::try_from(16_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub name_buffer_residue: Vec<u8>,
    pub report_class_flag: u8,
    pub const_0xff: u8,
    pub u8_after_ff: u8,
    #[deku(count = "usize::try_from(26_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0x88a: Vec<u8>,
    #[deku(endian = "little")]
    pub report_monotonic_ns: u64,
    #[deku(endian = "little")]
    pub clock_unc_ns: u64,
    #[deku(endian = "little")]
    pub engine_start_monotonic_ns: u64,
    #[deku(endian = "little")]
    pub const_2: u32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V0a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"motion_fix_state\":");
        crate::rt::Dump::dump(&self.motion_fix_state, o);
        o.push_str(",\"const_0x07\":");
        crate::rt::Dump::dump(&self.const_0x07, o);
        o.push_str(",\"utc_timestamp_ms\":");
        crate::rt::Dump::dump(&self.utc_timestamp_ms, o);
        o.push_str(",\"latitude_deg\":");
        crate::rt::Dump::dump(&self.latitude_deg, o);
        o.push_str(",\"longitude_deg\":");
        crate::rt::Dump::dump(&self.longitude_deg, o);
        o.push_str(",\"altitude_ellipsoid_m\":");
        crate::rt::Dump::dump(&self.altitude_ellipsoid_m, o);
        o.push_str(",\"speed_2d_mps\":");
        crate::rt::Dump::dump(&self.speed_2d_mps, o);
        o.push_str(",\"heading_deg\":");
        crate::rt::Dump::dump(&self.heading_deg, o);
        o.push_str(",\"horizontal_unc_m\":");
        crate::rt::Dump::dump(&self.horizontal_unc_m, o);
        o.push_str(",\"vertical_unc_m\":");
        crate::rt::Dump::dump(&self.vertical_unc_m, o);
        o.push_str(",\"speed_unc_mps\":");
        crate::rt::Dump::dump(&self.speed_unc_mps, o);
        o.push_str(",\"heading_unc_deg\":");
        crate::rt::Dump::dump(&self.heading_unc_deg, o);
        o.push_str(",\"tech_mask\":");
        crate::rt::Dump::dump(&self.tech_mask, o);
        o.push_str(",\"velocity_solution_marker\":");
        crate::rt::Dump::dump(&self.velocity_solution_marker, o);
        o.push_str(",\"u32_0x41\":");
        crate::rt::Dump::dump(&self.u32_0x41, o);
        o.push_str(",\"altitude_msl_m\":");
        crate::rt::Dump::dump(&self.altitude_msl_m, o);
        o.push_str(",\"pdop\":");
        crate::rt::Dump::dump(&self.pdop, o);
        o.push_str(",\"hdop\":");
        crate::rt::Dump::dump(&self.hdop, o);
        o.push_str(",\"vdop\":");
        crate::rt::Dump::dump(&self.vdop, o);
        o.push_str(",\"gdop\":");
        crate::rt::Dump::dump(&self.gdop, o);
        o.push_str(",\"tdop\":");
        crate::rt::Dump::dump(&self.tdop, o);
        o.push_str(",\"magnetic_deviation_deg\":");
        crate::rt::Dump::dump(&self.magnetic_deviation_deg, o);
        o.push_str(",\"horizontal_reliability\":");
        crate::rt::Dump::dump(&self.horizontal_reliability, o);
        o.push_str(",\"vertical_reliability\":");
        crate::rt::Dump::dump(&self.vertical_reliability, o);
        o.push_str(",\"horiz_unc_semi_major_m\":");
        crate::rt::Dump::dump(&self.horiz_unc_semi_major_m, o);
        o.push_str(",\"horiz_unc_semi_minor_m\":");
        crate::rt::Dump::dump(&self.horiz_unc_semi_minor_m, o);
        o.push_str(",\"horiz_unc_azimuth_deg\":");
        crate::rt::Dump::dump(&self.horiz_unc_azimuth_deg, o);
        o.push_str(",\"horiz_unc_north_m\":");
        crate::rt::Dump::dump(&self.horiz_unc_north_m, o);
        o.push_str(",\"horiz_unc_east_m\":");
        crate::rt::Dump::dump(&self.horiz_unc_east_m, o);
        o.push_str(",\"vel_north_mps\":");
        crate::rt::Dump::dump(&self.vel_north_mps, o);
        o.push_str(",\"vel_east_mps\":");
        crate::rt::Dump::dump(&self.vel_east_mps, o);
        o.push_str(",\"vel_up_mps\":");
        crate::rt::Dump::dump(&self.vel_up_mps, o);
        o.push_str(",\"vel_unc_north_mps\":");
        crate::rt::Dump::dump(&self.vel_unc_north_mps, o);
        o.push_str(",\"vel_unc_east_mps\":");
        crate::rt::Dump::dump(&self.vel_unc_east_mps, o);
        o.push_str(",\"vel_unc_up_mps\":");
        crate::rt::Dump::dump(&self.vel_unc_up_mps, o);
        o.push_str(",\"gps_svs_used_mask\":");
        crate::rt::Dump::dump(&self.gps_svs_used_mask, o);
        o.push_str(",\"glonass_svs_used_mask\":");
        crate::rt::Dump::dump(&self.glonass_svs_used_mask, o);
        o.push_str(",\"galileo_svs_used_mask\":");
        crate::rt::Dump::dump(&self.galileo_svs_used_mask, o);
        o.push_str(",\"beidou_svs_used_mask\":");
        crate::rt::Dump::dump(&self.beidou_svs_used_mask, o);
        o.push_str(",\"reserved_bds_qzss_navic\":");
        crate::rt::Dump::dump(&self.reserved_bds_qzss_navic, o);
        o.push_str(",\"pos_tech_mask\":");
        crate::rt::Dump::dump(&self.pos_tech_mask, o);
        o.push_str(",\"reserved_0xcd\":");
        crate::rt::Dump::dump(&self.reserved_0xcd, o);
        o.push_str(",\"u32_0x119\":");
        crate::rt::Dump::dump(&self.u32_0x119, o);
        o.push_str(",\"u32_0x11d\":");
        crate::rt::Dump::dump(&self.u32_0x11d, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"gps_tow_ms\":");
        crate::rt::Dump::dump(&self.gps_tow_ms, o);
        o.push_str(",\"receiver_clock_bias_ms\":");
        crate::rt::Dump::dump(&self.receiver_clock_bias_ms, o);
        o.push_str(",\"time_unc\":");
        crate::rt::Dump::dump(&self.time_unc, o);
        o.push_str(",\"reserved_0x12f\":");
        crate::rt::Dump::dump(&self.reserved_0x12f, o);
        o.push_str(",\"stale_pad_byte\":");
        crate::rt::Dump::dump(&self.stale_pad_byte, o);
        o.push_str(",\"n_sv_signal_entries\":");
        crate::rt::Dump::dump(&self.n_sv_signal_entries, o);
        o.push_str(",\"sv_signals\":");
        crate::rt::Dump::dump(&self.sv_signals, o);
        o.push_str(",\"gps_utc_leap_s\":");
        crate::rt::Dump::dump(&self.gps_utc_leap_s, o);
        o.push_str(",\"time_unc_dup\":");
        crate::rt::Dump::dump(&self.time_unc_dup, o);
        o.push_str(",\"n_svs_used_in_fix\":");
        crate::rt::Dump::dump(&self.n_svs_used_in_fix, o);
        o.push_str(",\"pad_822\":");
        crate::rt::Dump::dump(&self.pad_822, o);
        o.push_str(",\"time_since_boot_ns\":");
        crate::rt::Dump::dump(&self.time_since_boot_ns, o);
        o.push_str(",\"const_1_0x82b\":");
        crate::rt::Dump::dump(&self.const_1_0x82b, o);
        o.push_str(",\"const_1_0x82f\":");
        crate::rt::Dump::dump(&self.const_1_0x82f, o);
        o.push_str(",\"time_week_confidence\":");
        crate::rt::Dump::dump(&self.time_week_confidence, o);
        o.push_str(",\"reserved_0x837\":");
        crate::rt::Dump::dump(&self.reserved_0x837, o);
        o.push_str(",\"qtimer_ticks_19p2mhz\":");
        crate::rt::Dump::dump(&self.qtimer_ticks_19p2mhz, o);
        o.push_str(",\"reserved_0x85f\":");
        crate::rt::Dump::dump(&self.reserved_0x85f, o);
        o.push_str(",\"loc_client_name_raw\":");
        crate::rt::Dump::dump(&self.loc_client_name_raw, o);
        o.push_str(",\"name_buffer_residue\":");
        crate::rt::Dump::dump(&self.name_buffer_residue, o);
        o.push_str(",\"report_class_flag\":");
        crate::rt::Dump::dump(&self.report_class_flag, o);
        o.push_str(",\"const_0xff\":");
        crate::rt::Dump::dump(&self.const_0xff, o);
        o.push_str(",\"u8_after_ff\":");
        crate::rt::Dump::dump(&self.u8_after_ff, o);
        o.push_str(",\"reserved_0x88a\":");
        crate::rt::Dump::dump(&self.reserved_0x88a, o);
        o.push_str(",\"report_monotonic_ns\":");
        crate::rt::Dump::dump(&self.report_monotonic_ns, o);
        o.push_str(",\"clock_unc_ns\":");
        crate::rt::Dump::dump(&self.clock_unc_ns, o);
        o.push_str(",\"engine_start_monotonic_ns\":");
        crate::rt::Dump::dump(&self.engine_start_monotonic_ns, o);
        o.push_str(",\"const_2\":");
        crate::rt::Dump::dump(&self.const_2, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V12 {
    #[deku(endian = "little")]
    pub location_flags: u16,
    #[deku(endian = "little")]
    pub utc_timestamp_ms: u64,
    #[deku(endian = "little")]
    pub latitude_deg: f64,
    #[deku(endian = "little")]
    pub longitude_deg: f64,
    #[deku(endian = "little")]
    pub altitude_ellipsoid_m: f64,
    #[deku(endian = "little")]
    pub speed_2d_mps: f32,
    #[deku(endian = "little")]
    pub heading_deg: f32,
    #[deku(endian = "little")]
    pub horizontal_unc_m: f32,
    #[deku(endian = "little")]
    pub vertical_unc_m: f32,
    #[deku(endian = "little")]
    pub speed_unc_mps: f32,
    #[deku(endian = "little")]
    pub heading_unc_deg: f32,
    #[deku(endian = "little")]
    pub tech_mask: u16,
    #[deku(endian = "little")]
    pub info_flags_raw: u32,
    #[deku(endian = "little")]
    pub u32_0x41: u32,
    #[deku(endian = "little")]
    pub altitude_msl_m: f32,
    #[deku(endian = "little")]
    pub pdop: f32,
    #[deku(endian = "little")]
    pub hdop: f32,
    #[deku(endian = "little")]
    pub vdop: f32,
    #[deku(endian = "little")]
    pub gdop: f32,
    #[deku(endian = "little")]
    pub tdop: f32,
    #[deku(endian = "little")]
    pub magnetic_deviation_deg: f32,
    #[deku(endian = "little")]
    pub horizontal_reliability: u32,
    #[deku(endian = "little")]
    pub vertical_reliability: u32,
    #[deku(endian = "little")]
    pub horiz_unc_semi_major_m: f32,
    #[deku(endian = "little")]
    pub horiz_unc_semi_minor_m: f32,
    #[deku(endian = "little")]
    pub horiz_unc_azimuth_deg: f32,
    #[deku(endian = "little")]
    pub horiz_unc_north_m: f32,
    #[deku(endian = "little")]
    pub horiz_unc_east_m: f32,
    #[deku(endian = "little")]
    pub vel_north_mps: f32,
    #[deku(endian = "little")]
    pub vel_east_mps: f32,
    #[deku(endian = "little")]
    pub vel_up_mps: f32,
    #[deku(endian = "little")]
    pub vel_unc_north_mps: f32,
    #[deku(endian = "little")]
    pub vel_unc_east_mps: f32,
    #[deku(endian = "little")]
    pub vel_unc_up_mps: f32,
    #[deku(endian = "little")]
    pub gps_svs_used_mask: u64,
    #[deku(endian = "little")]
    pub glonass_svs_used_mask: u64,
    #[deku(endian = "little")]
    pub galileo_svs_used_mask: u64,
    #[deku(endian = "little")]
    pub beidou_svs_used_mask: u64,
    #[deku(count = "usize::try_from(20_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_bds_qzss_navic: Vec<u8>,
    #[deku(endian = "little")]
    pub pos_tech_mask: u32,
    #[deku(count = "usize::try_from(76_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0xcd: Vec<u8>,
    #[deku(endian = "little")]
    pub u32_0x119: u32,
    #[deku(endian = "little")]
    pub u32_0x11d: u32,
    #[deku(endian = "little")]
    pub gps_week: u16,
    #[deku(endian = "little")]
    pub gps_tow_ms: u32,
    #[deku(endian = "little")]
    pub receiver_clock_bias_ms: f32,
    #[deku(endian = "little")]
    pub time_unc: f32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0x12f: Vec<u8>,
    pub stale_pad_byte: u8,
    pub n_sv_signal_entries: u8,
    #[deku(count = "usize::try_from(176_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub sv_signals: Vec<SvSignal>,
    pub gps_utc_leap_s: u8,
    #[deku(endian = "little")]
    pub time_unc_dup: f32,
    #[deku(endian = "little")]
    pub n_svs_used_in_fix: u32,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pad_822: Vec<u8>,
    #[deku(endian = "little")]
    pub time_since_boot_ns: u64,
    #[deku(endian = "little")]
    pub u32_0x82d: u32,
    #[deku(endian = "little")]
    pub u32_0x831: u32,
    #[deku(endian = "little")]
    pub time_week_confidence: f32,
    #[deku(count = "usize::try_from(32_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0x839: Vec<u8>,
    #[deku(endian = "little")]
    pub qtimer_ticks_19p2mhz: u64,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0x861: Vec<u8>,
    #[deku(count = "usize::try_from(32_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub loc_client_name_raw: Vec<u8>,
    pub report_class_flag: u8,
    pub const_0xff: u8,
    pub u8_after_ff: u8,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0x88c: Vec<u8>,
    pub u8_0x892: u8,
    #[deku(count = "usize::try_from(19_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0x893: Vec<u8>,
    #[deku(endian = "little")]
    pub report_monotonic_ns: u64,
    #[deku(endian = "little")]
    pub clock_unc_ns: u64,
    #[deku(endian = "little")]
    pub engine_start_monotonic_ns: u64,
    #[deku(endian = "little")]
    pub const_2: u32,
    #[deku(count = "usize::try_from(45_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub v12_extension: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V12 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"location_flags\":");
        crate::rt::Dump::dump(&self.location_flags, o);
        o.push_str(",\"utc_timestamp_ms\":");
        crate::rt::Dump::dump(&self.utc_timestamp_ms, o);
        o.push_str(",\"latitude_deg\":");
        crate::rt::Dump::dump(&self.latitude_deg, o);
        o.push_str(",\"longitude_deg\":");
        crate::rt::Dump::dump(&self.longitude_deg, o);
        o.push_str(",\"altitude_ellipsoid_m\":");
        crate::rt::Dump::dump(&self.altitude_ellipsoid_m, o);
        o.push_str(",\"speed_2d_mps\":");
        crate::rt::Dump::dump(&self.speed_2d_mps, o);
        o.push_str(",\"heading_deg\":");
        crate::rt::Dump::dump(&self.heading_deg, o);
        o.push_str(",\"horizontal_unc_m\":");
        crate::rt::Dump::dump(&self.horizontal_unc_m, o);
        o.push_str(",\"vertical_unc_m\":");
        crate::rt::Dump::dump(&self.vertical_unc_m, o);
        o.push_str(",\"speed_unc_mps\":");
        crate::rt::Dump::dump(&self.speed_unc_mps, o);
        o.push_str(",\"heading_unc_deg\":");
        crate::rt::Dump::dump(&self.heading_unc_deg, o);
        o.push_str(",\"tech_mask\":");
        crate::rt::Dump::dump(&self.tech_mask, o);
        o.push_str(",\"info_flags_raw\":");
        crate::rt::Dump::dump(&self.info_flags_raw, o);
        o.push_str(",\"u32_0x41\":");
        crate::rt::Dump::dump(&self.u32_0x41, o);
        o.push_str(",\"altitude_msl_m\":");
        crate::rt::Dump::dump(&self.altitude_msl_m, o);
        o.push_str(",\"pdop\":");
        crate::rt::Dump::dump(&self.pdop, o);
        o.push_str(",\"hdop\":");
        crate::rt::Dump::dump(&self.hdop, o);
        o.push_str(",\"vdop\":");
        crate::rt::Dump::dump(&self.vdop, o);
        o.push_str(",\"gdop\":");
        crate::rt::Dump::dump(&self.gdop, o);
        o.push_str(",\"tdop\":");
        crate::rt::Dump::dump(&self.tdop, o);
        o.push_str(",\"magnetic_deviation_deg\":");
        crate::rt::Dump::dump(&self.magnetic_deviation_deg, o);
        o.push_str(",\"horizontal_reliability\":");
        crate::rt::Dump::dump(&self.horizontal_reliability, o);
        o.push_str(",\"vertical_reliability\":");
        crate::rt::Dump::dump(&self.vertical_reliability, o);
        o.push_str(",\"horiz_unc_semi_major_m\":");
        crate::rt::Dump::dump(&self.horiz_unc_semi_major_m, o);
        o.push_str(",\"horiz_unc_semi_minor_m\":");
        crate::rt::Dump::dump(&self.horiz_unc_semi_minor_m, o);
        o.push_str(",\"horiz_unc_azimuth_deg\":");
        crate::rt::Dump::dump(&self.horiz_unc_azimuth_deg, o);
        o.push_str(",\"horiz_unc_north_m\":");
        crate::rt::Dump::dump(&self.horiz_unc_north_m, o);
        o.push_str(",\"horiz_unc_east_m\":");
        crate::rt::Dump::dump(&self.horiz_unc_east_m, o);
        o.push_str(",\"vel_north_mps\":");
        crate::rt::Dump::dump(&self.vel_north_mps, o);
        o.push_str(",\"vel_east_mps\":");
        crate::rt::Dump::dump(&self.vel_east_mps, o);
        o.push_str(",\"vel_up_mps\":");
        crate::rt::Dump::dump(&self.vel_up_mps, o);
        o.push_str(",\"vel_unc_north_mps\":");
        crate::rt::Dump::dump(&self.vel_unc_north_mps, o);
        o.push_str(",\"vel_unc_east_mps\":");
        crate::rt::Dump::dump(&self.vel_unc_east_mps, o);
        o.push_str(",\"vel_unc_up_mps\":");
        crate::rt::Dump::dump(&self.vel_unc_up_mps, o);
        o.push_str(",\"gps_svs_used_mask\":");
        crate::rt::Dump::dump(&self.gps_svs_used_mask, o);
        o.push_str(",\"glonass_svs_used_mask\":");
        crate::rt::Dump::dump(&self.glonass_svs_used_mask, o);
        o.push_str(",\"galileo_svs_used_mask\":");
        crate::rt::Dump::dump(&self.galileo_svs_used_mask, o);
        o.push_str(",\"beidou_svs_used_mask\":");
        crate::rt::Dump::dump(&self.beidou_svs_used_mask, o);
        o.push_str(",\"reserved_bds_qzss_navic\":");
        crate::rt::Dump::dump(&self.reserved_bds_qzss_navic, o);
        o.push_str(",\"pos_tech_mask\":");
        crate::rt::Dump::dump(&self.pos_tech_mask, o);
        o.push_str(",\"reserved_0xcd\":");
        crate::rt::Dump::dump(&self.reserved_0xcd, o);
        o.push_str(",\"u32_0x119\":");
        crate::rt::Dump::dump(&self.u32_0x119, o);
        o.push_str(",\"u32_0x11d\":");
        crate::rt::Dump::dump(&self.u32_0x11d, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"gps_tow_ms\":");
        crate::rt::Dump::dump(&self.gps_tow_ms, o);
        o.push_str(",\"receiver_clock_bias_ms\":");
        crate::rt::Dump::dump(&self.receiver_clock_bias_ms, o);
        o.push_str(",\"time_unc\":");
        crate::rt::Dump::dump(&self.time_unc, o);
        o.push_str(",\"reserved_0x12f\":");
        crate::rt::Dump::dump(&self.reserved_0x12f, o);
        o.push_str(",\"stale_pad_byte\":");
        crate::rt::Dump::dump(&self.stale_pad_byte, o);
        o.push_str(",\"n_sv_signal_entries\":");
        crate::rt::Dump::dump(&self.n_sv_signal_entries, o);
        o.push_str(",\"sv_signals\":");
        crate::rt::Dump::dump(&self.sv_signals, o);
        o.push_str(",\"gps_utc_leap_s\":");
        crate::rt::Dump::dump(&self.gps_utc_leap_s, o);
        o.push_str(",\"time_unc_dup\":");
        crate::rt::Dump::dump(&self.time_unc_dup, o);
        o.push_str(",\"n_svs_used_in_fix\":");
        crate::rt::Dump::dump(&self.n_svs_used_in_fix, o);
        o.push_str(",\"pad_822\":");
        crate::rt::Dump::dump(&self.pad_822, o);
        o.push_str(",\"time_since_boot_ns\":");
        crate::rt::Dump::dump(&self.time_since_boot_ns, o);
        o.push_str(",\"u32_0x82d\":");
        crate::rt::Dump::dump(&self.u32_0x82d, o);
        o.push_str(",\"u32_0x831\":");
        crate::rt::Dump::dump(&self.u32_0x831, o);
        o.push_str(",\"time_week_confidence\":");
        crate::rt::Dump::dump(&self.time_week_confidence, o);
        o.push_str(",\"reserved_0x839\":");
        crate::rt::Dump::dump(&self.reserved_0x839, o);
        o.push_str(",\"qtimer_ticks_19p2mhz\":");
        crate::rt::Dump::dump(&self.qtimer_ticks_19p2mhz, o);
        o.push_str(",\"reserved_0x861\":");
        crate::rt::Dump::dump(&self.reserved_0x861, o);
        o.push_str(",\"loc_client_name_raw\":");
        crate::rt::Dump::dump(&self.loc_client_name_raw, o);
        o.push_str(",\"report_class_flag\":");
        crate::rt::Dump::dump(&self.report_class_flag, o);
        o.push_str(",\"const_0xff\":");
        crate::rt::Dump::dump(&self.const_0xff, o);
        o.push_str(",\"u8_after_ff\":");
        crate::rt::Dump::dump(&self.u8_after_ff, o);
        o.push_str(",\"reserved_0x88c\":");
        crate::rt::Dump::dump(&self.reserved_0x88c, o);
        o.push_str(",\"u8_0x892\":");
        crate::rt::Dump::dump(&self.u8_0x892, o);
        o.push_str(",\"reserved_0x893\":");
        crate::rt::Dump::dump(&self.reserved_0x893, o);
        o.push_str(",\"report_monotonic_ns\":");
        crate::rt::Dump::dump(&self.report_monotonic_ns, o);
        o.push_str(",\"clock_unc_ns\":");
        crate::rt::Dump::dump(&self.clock_unc_ns, o);
        o.push_str(",\"engine_start_monotonic_ns\":");
        crate::rt::Dump::dump(&self.engine_start_monotonic_ns, o);
        o.push_str(",\"const_2\":");
        crate::rt::Dump::dump(&self.const_2, o);
        o.push_str(",\"v12_extension\":");
        crate::rt::Dump::dump(&self.v12_extension, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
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

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SvSignal {
    #[deku(endian = "little")]
    pub signal_mask: u32,
    #[deku(endian = "little")]
    pub sv_system: u32,
    #[deku(endian = "little")]
    pub sv_id: u16,
}

impl crate::rt::Dump for SvSignal {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"signal_mask\":");
        crate::rt::Dump::dump(&self.signal_mask, o);
        o.push_str(",\"sv_system\":");
        crate::rt::Dump::dump(&self.sv_system, o);
        o.push_str(",\"sv_id\":");
        crate::rt::Dump::dump(&self.sv_id, o);
        o.push('}');
    }
}
