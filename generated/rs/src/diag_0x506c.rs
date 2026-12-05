// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x506c.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct Diag0x506c {
    pub channel: u8,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub slots: Vec<BurstSlot>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Diag0x506c {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"channel\":");
        crate::rt::Dump::dump(&self.channel, o);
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
        o.push('}');
    }
}
