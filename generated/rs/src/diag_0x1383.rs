// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1383.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1383, 0")]
pub struct Diag0x1383 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1383Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1383Body {
    #[deku(id = "8")]
    V08(V08),
    #[deku(id = "7")]
    V07(V07),
    #[deku(id = "5")]
    V05(V05),
    #[deku(id = "50")]
    V32(V32),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1383Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1383Body::V08(v) => crate::rt::Dump::dump(v, o),
            Diag0x1383Body::V07(v) => crate::rt::Dump::dump(v, o),
            Diag0x1383Body::V05(v) => crate::rt::Dump::dump(v, o),
            Diag0x1383Body::V32(v) => crate::rt::Dump::dump(v, o),
            Diag0x1383Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1383 {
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
pub struct Common {
    #[deku(endian = "little")]
    pub client_id: u32,
    #[deku(endian = "little")]
    pub lat_is801: i32,
    #[deku(endian = "little")]
    pub lon_is801: i32,
    #[deku(endian = "little")]
    pub time_stamp_s: u32,
    pub loc_unc_ang: u8,
    pub loc_unc_a: u8,
    pub loc_unc_p: u8,
    pub opt_field_mask: u8,
    #[deku(endian = "little")]
    pub altitude_raw: i16,
    #[deku(endian = "little")]
    pub heading_raw: u16,
    #[deku(endian = "little")]
    pub velocity_hor_raw: u16,
    pub byte_27: u8,
    pub velocity_ver_raw: i8,
    pub loc_unc_v: u8,
    pub byte_30: u8,
    pub byte_31: u8,
    pub byte_32: u8,
    pub byte_33: u8,
    pub utc_leap_s: u8,
    #[deku(endian = "little")]
    pub lat_ext: i32,
    #[deku(endian = "little")]
    pub lon_ext: i32,
    #[deku(endian = "little")]
    pub ext_unc_a_m: u16,
    #[deku(endian = "little")]
    pub ext_unc_p_m: u16,
    #[deku(endian = "little")]
    pub speed_hor_cms: i32,
    #[deku(endian = "little")]
    pub vel_ver_cms: i32,
    #[deku(endian = "little")]
    pub gps_tow_ms: u32,
    #[deku(endian = "little")]
    pub gps_week: u16,
    #[deku(count = "usize::try_from(14_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_61: Vec<u8>,
    #[deku(endian = "little")]
    pub hdop_x10: u32,
    #[deku(endian = "little")]
    pub pdop_x10: u32,
    #[deku(endian = "little")]
    pub vdop_x10: u32,
}

impl crate::rt::Dump for Common {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"client_id\":");
        crate::rt::Dump::dump(&self.client_id, o);
        o.push_str(",\"lat_is801\":");
        crate::rt::Dump::dump(&self.lat_is801, o);
        o.push_str(",\"lon_is801\":");
        crate::rt::Dump::dump(&self.lon_is801, o);
        o.push_str(",\"time_stamp_s\":");
        crate::rt::Dump::dump(&self.time_stamp_s, o);
        o.push_str(",\"loc_unc_ang\":");
        crate::rt::Dump::dump(&self.loc_unc_ang, o);
        o.push_str(",\"loc_unc_a\":");
        crate::rt::Dump::dump(&self.loc_unc_a, o);
        o.push_str(",\"loc_unc_p\":");
        crate::rt::Dump::dump(&self.loc_unc_p, o);
        o.push_str(",\"opt_field_mask\":");
        crate::rt::Dump::dump(&self.opt_field_mask, o);
        o.push_str(",\"altitude_raw\":");
        crate::rt::Dump::dump(&self.altitude_raw, o);
        o.push_str(",\"heading_raw\":");
        crate::rt::Dump::dump(&self.heading_raw, o);
        o.push_str(",\"velocity_hor_raw\":");
        crate::rt::Dump::dump(&self.velocity_hor_raw, o);
        o.push_str(",\"byte_27\":");
        crate::rt::Dump::dump(&self.byte_27, o);
        o.push_str(",\"velocity_ver_raw\":");
        crate::rt::Dump::dump(&self.velocity_ver_raw, o);
        o.push_str(",\"loc_unc_v\":");
        crate::rt::Dump::dump(&self.loc_unc_v, o);
        o.push_str(",\"byte_30\":");
        crate::rt::Dump::dump(&self.byte_30, o);
        o.push_str(",\"byte_31\":");
        crate::rt::Dump::dump(&self.byte_31, o);
        o.push_str(",\"byte_32\":");
        crate::rt::Dump::dump(&self.byte_32, o);
        o.push_str(",\"byte_33\":");
        crate::rt::Dump::dump(&self.byte_33, o);
        o.push_str(",\"utc_leap_s\":");
        crate::rt::Dump::dump(&self.utc_leap_s, o);
        o.push_str(",\"lat_ext\":");
        crate::rt::Dump::dump(&self.lat_ext, o);
        o.push_str(",\"lon_ext\":");
        crate::rt::Dump::dump(&self.lon_ext, o);
        o.push_str(",\"ext_unc_a_m\":");
        crate::rt::Dump::dump(&self.ext_unc_a_m, o);
        o.push_str(",\"ext_unc_p_m\":");
        crate::rt::Dump::dump(&self.ext_unc_p_m, o);
        o.push_str(",\"speed_hor_cms\":");
        crate::rt::Dump::dump(&self.speed_hor_cms, o);
        o.push_str(",\"vel_ver_cms\":");
        crate::rt::Dump::dump(&self.vel_ver_cms, o);
        o.push_str(",\"gps_tow_ms\":");
        crate::rt::Dump::dump(&self.gps_tow_ms, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"tail_61\":");
        crate::rt::Dump::dump(&self.tail_61, o);
        o.push_str(",\"hdop_x10\":");
        crate::rt::Dump::dump(&self.hdop_x10, o);
        o.push_str(",\"pdop_x10\":");
        crate::rt::Dump::dump(&self.pdop_x10, o);
        o.push_str(",\"vdop_x10\":");
        crate::rt::Dump::dump(&self.vdop_x10, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct UtcTime {
    pub hour: u8,
    pub minute: u8,
    #[deku(endian = "little")]
    pub sec_x100: u16,
    #[deku(endian = "little")]
    pub date: u32,
}

impl crate::rt::Dump for UtcTime {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hour\":");
        crate::rt::Dump::dump(&self.hour, o);
        o.push_str(",\"minute\":");
        crate::rt::Dump::dump(&self.minute, o);
        o.push_str(",\"sec_x100\":");
        crate::rt::Dump::dump(&self.sec_x100, o);
        o.push_str(",\"date\":");
        crate::rt::Dump::dump(&self.date, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V08 {
    pub common: Common,
    #[deku(endian = "little")]
    pub tdop_x10: u32,
    #[deku(endian = "little")]
    pub gdop_x10: u32,
    pub utc: UtcTime,
    #[deku(count = "usize::try_from(47_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V08 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"common\":");
        crate::rt::Dump::dump(&self.common, o);
        o.push_str(",\"tdop_x10\":");
        crate::rt::Dump::dump(&self.tdop_x10, o);
        o.push_str(",\"gdop_x10\":");
        crate::rt::Dump::dump(&self.gdop_x10, o);
        o.push_str(",\"utc\":");
        crate::rt::Dump::dump(&self.utc, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V07 {
    pub common: Common,
    pub utc: UtcTime,
    #[deku(count = "usize::try_from(47_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V07 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"common\":");
        crate::rt::Dump::dump(&self.common, o);
        o.push_str(",\"utc\":");
        crate::rt::Dump::dump(&self.utc, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V05 {
    pub common: Common,
    pub utc: UtcTime,
    #[deku(count = "usize::try_from(46_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V05 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"common\":");
        crate::rt::Dump::dump(&self.common, o);
        o.push_str(",\"utc\":");
        crate::rt::Dump::dump(&self.utc, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V32 {
    pub common: Common,
    pub utc: UtcTime,
    #[deku(count = "usize::try_from(30_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V32 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"common\":");
        crate::rt::Dump::dump(&self.common, o);
        o.push_str(",\"utc\":");
        crate::rt::Dump::dump(&self.utc, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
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
