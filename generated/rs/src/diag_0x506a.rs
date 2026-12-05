// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x506a.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct Diag0x506a {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x506aBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, id: i64", id = "id", endian = "endian")]
pub enum Diag0x506aBody {
    #[deku(id = "4")]
    V04(V04),
    #[deku(id_pat = "_")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x506aBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x506aBody::V04(v) => crate::rt::Dump::dump(v, o),
            Diag0x506aBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x506a {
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
pub struct V04 {
    pub header_byte1: u8,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub slots: Vec<BurstSlot>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V04 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_byte1\":");
        crate::rt::Dump::dump(&self.header_byte1, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct BurstSlot {
    pub frame_number: u32,
    pub arfcn_raw: u16,
    pub rssi: u32,
    pub rx_power_dbm_x16: i16,
    pub dc_offset_i: i16,
    pub dc_offset_q: i16,
    pub freq_offset: i16,
    pub timing_offset: i16,
    pub snr: u16,
    pub gain_state: u8,
    pub field_23: u8,
    pub word_24: u16,
    pub snr_coarse: u8,
    pub reserved: u8,
    pub field_28: u8,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
}

impl crate::rt::Dump for BurstSlot {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"frame_number\":");
        crate::rt::Dump::dump(&self.frame_number, o);
        o.push_str(",\"arfcn_raw\":");
        crate::rt::Dump::dump(&self.arfcn_raw, o);
        o.push_str(",\"rssi\":");
        crate::rt::Dump::dump(&self.rssi, o);
        o.push_str(",\"rx_power_dbm_x16\":");
        crate::rt::Dump::dump(&self.rx_power_dbm_x16, o);
        o.push_str(",\"dc_offset_i\":");
        crate::rt::Dump::dump(&self.dc_offset_i, o);
        o.push_str(",\"dc_offset_q\":");
        crate::rt::Dump::dump(&self.dc_offset_q, o);
        o.push_str(",\"freq_offset\":");
        crate::rt::Dump::dump(&self.freq_offset, o);
        o.push_str(",\"timing_offset\":");
        crate::rt::Dump::dump(&self.timing_offset, o);
        o.push_str(",\"snr\":");
        crate::rt::Dump::dump(&self.snr, o);
        o.push_str(",\"gain_state\":");
        crate::rt::Dump::dump(&self.gain_state, o);
        o.push_str(",\"field_23\":");
        crate::rt::Dump::dump(&self.field_23, o);
        o.push_str(",\"word_24\":");
        crate::rt::Dump::dump(&self.word_24, o);
        o.push_str(",\"snr_coarse\":");
        crate::rt::Dump::dump(&self.snr_coarse, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"field_28\":");
        crate::rt::Dump::dump(&self.field_28, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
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
