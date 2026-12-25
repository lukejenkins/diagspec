// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x158c.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x158c, 0")]
pub struct Diag0x158c {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x158cBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x158cBody {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x158cBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x158cBody::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0x158cBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x158c {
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
    pub sub_version: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved0: Vec<u8>,
    #[deku(endian = "little")]
    pub adc_channel: u32,
    #[deku(endian = "little")]
    pub physical: i32,
    #[deku(endian = "little")]
    pub percent: i32,
    #[deku(endian = "little")]
    pub microvolts: u32,
    #[deku(endian = "little")]
    pub adc_code: u32,
    #[deku(endian = "little")]
    pub ref_gnd_code: u32,
    #[deku(endian = "little")]
    pub ref_vdd_code: u32,
    #[deku(endian = "little")]
    pub ref_625mv_code: u32,
    #[deku(endian = "little")]
    pub ref_1250mv_code: u32,
    #[deku(endian = "little")]
    pub flags: u32,
    #[deku(endian = "little")]
    pub cal_present: u32,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sub_version\":");
        crate::rt::Dump::dump(&self.sub_version, o);
        o.push_str(",\"reserved0\":");
        crate::rt::Dump::dump(&self.reserved0, o);
        o.push_str(",\"adc_channel\":");
        crate::rt::Dump::dump(&self.adc_channel, o);
        o.push_str(",\"physical\":");
        crate::rt::Dump::dump(&self.physical, o);
        o.push_str(",\"percent\":");
        crate::rt::Dump::dump(&self.percent, o);
        o.push_str(",\"microvolts\":");
        crate::rt::Dump::dump(&self.microvolts, o);
        o.push_str(",\"adc_code\":");
        crate::rt::Dump::dump(&self.adc_code, o);
        o.push_str(",\"ref_gnd_code\":");
        crate::rt::Dump::dump(&self.ref_gnd_code, o);
        o.push_str(",\"ref_vdd_code\":");
        crate::rt::Dump::dump(&self.ref_vdd_code, o);
        o.push_str(",\"ref_625mv_code\":");
        crate::rt::Dump::dump(&self.ref_625mv_code, o);
        o.push_str(",\"ref_1250mv_code\":");
        crate::rt::Dump::dump(&self.ref_1250mv_code, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"cal_present\":");
        crate::rt::Dump::dump(&self.cal_present, o);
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
