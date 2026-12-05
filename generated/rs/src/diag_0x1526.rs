// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1526.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1526, 0")]
pub struct Diag0x1526 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1526Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1526Body {
    #[deku(id = "2")]
    V02(V02),
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1526Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1526Body::V02(v) => crate::rt::Dump::dump(v, o),
            Diag0x1526Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0x1526Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1526 {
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
pub struct V02 {
    pub sv_id: u8,
    pub aux_b2_raw: u8,
    pub meas_task_id: u8,
    #[deku(endian = "little")]
    pub signal_marker: u16,
    #[deku(endian = "little")]
    pub meas_age_companion: u16,
    #[deku(count = "usize::try_from(16_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub aux_b8_23_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub meas_age_accum: u16,
    #[deku(endian = "little")]
    pub reserved_26: u16,
    #[deku(endian = "little")]
    pub meas_uncertainty: u16,
    #[deku(endian = "little")]
    pub reserved_30: u16,
    #[deku(endian = "little")]
    pub rcvr_time_lo: u32,
    #[deku(endian = "little")]
    pub rcvr_time_hi: u16,
    #[deku(endian = "little")]
    pub cn0_dbhz_raw: f32,
    #[deku(endian = "little")]
    pub cn0_adj_dbhz_raw: f32,
    #[deku(endian = "little")]
    pub cn0_sig2_dbhz_raw: f32,
    #[deku(endian = "little")]
    pub cn0_sig2_adj_dbhz_raw: f32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V02 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sv_id\":");
        crate::rt::Dump::dump(&self.sv_id, o);
        o.push_str(",\"aux_b2_raw\":");
        crate::rt::Dump::dump(&self.aux_b2_raw, o);
        o.push_str(",\"meas_task_id\":");
        crate::rt::Dump::dump(&self.meas_task_id, o);
        o.push_str(",\"signal_marker\":");
        crate::rt::Dump::dump(&self.signal_marker, o);
        o.push_str(",\"meas_age_companion\":");
        crate::rt::Dump::dump(&self.meas_age_companion, o);
        o.push_str(",\"aux_b8_23_raw\":");
        crate::rt::Dump::dump(&self.aux_b8_23_raw, o);
        o.push_str(",\"meas_age_accum\":");
        crate::rt::Dump::dump(&self.meas_age_accum, o);
        o.push_str(",\"reserved_26\":");
        crate::rt::Dump::dump(&self.reserved_26, o);
        o.push_str(",\"meas_uncertainty\":");
        crate::rt::Dump::dump(&self.meas_uncertainty, o);
        o.push_str(",\"reserved_30\":");
        crate::rt::Dump::dump(&self.reserved_30, o);
        o.push_str(",\"rcvr_time_lo\":");
        crate::rt::Dump::dump(&self.rcvr_time_lo, o);
        o.push_str(",\"rcvr_time_hi\":");
        crate::rt::Dump::dump(&self.rcvr_time_hi, o);
        o.push_str(",\"cn0_dbhz_raw\":");
        crate::rt::Dump::dump(&self.cn0_dbhz_raw, o);
        o.push_str(",\"cn0_adj_dbhz_raw\":");
        crate::rt::Dump::dump(&self.cn0_adj_dbhz_raw, o);
        o.push_str(",\"cn0_sig2_dbhz_raw\":");
        crate::rt::Dump::dump(&self.cn0_sig2_dbhz_raw, o);
        o.push_str(",\"cn0_sig2_adj_dbhz_raw\":");
        crate::rt::Dump::dump(&self.cn0_sig2_adj_dbhz_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01 {
    pub sv_id: u8,
    pub reserved_2: u8,
    pub meas_task_id: u8,
    #[deku(endian = "little")]
    pub signal_marker: u16,
    #[deku(endian = "little")]
    pub meas_age_companion: u16,
    #[deku(count = "usize::try_from(20_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub aux_b8_27_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub cn0_dbhz_raw: f32,
    #[deku(endian = "little")]
    pub cn0_adj_dbhz_raw: f32,
    #[deku(endian = "little")]
    pub cn0_sig2_dbhz_raw: f32,
    #[deku(endian = "little")]
    pub cn0_sig2_adj_dbhz_raw: f32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sv_id\":");
        crate::rt::Dump::dump(&self.sv_id, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"meas_task_id\":");
        crate::rt::Dump::dump(&self.meas_task_id, o);
        o.push_str(",\"signal_marker\":");
        crate::rt::Dump::dump(&self.signal_marker, o);
        o.push_str(",\"meas_age_companion\":");
        crate::rt::Dump::dump(&self.meas_age_companion, o);
        o.push_str(",\"aux_b8_27_raw\":");
        crate::rt::Dump::dump(&self.aux_b8_27_raw, o);
        o.push_str(",\"cn0_dbhz_raw\":");
        crate::rt::Dump::dump(&self.cn0_dbhz_raw, o);
        o.push_str(",\"cn0_adj_dbhz_raw\":");
        crate::rt::Dump::dump(&self.cn0_adj_dbhz_raw, o);
        o.push_str(",\"cn0_sig2_dbhz_raw\":");
        crate::rt::Dump::dump(&self.cn0_sig2_dbhz_raw, o);
        o.push_str(",\"cn0_sig2_adj_dbhz_raw\":");
        crate::rt::Dump::dump(&self.cn0_sig2_adj_dbhz_raw, o);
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
