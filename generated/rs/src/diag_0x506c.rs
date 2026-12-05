// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x506c.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x506c, 0")]
pub struct Diag0x506c {
    pub header_byte0: u8,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub slots: Vec<BurstSlot>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Diag0x506c {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_byte0\":");
        crate::rt::Dump::dump(&self.header_byte0, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct BurstSlot {
    #[deku(endian = "little")]
    pub frame_number: u32,
    #[deku(endian = "little")]
    pub arfcn_raw: u16,
    #[deku(endian = "little")]
    pub rssi: u32,
    #[deku(endian = "little")]
    pub rx_power_dbm_x16: i16,
    #[deku(endian = "little")]
    pub word_12: i16,
    #[deku(endian = "little")]
    pub word_14: i16,
    #[deku(endian = "little")]
    pub word_16: i16,
    #[deku(endian = "little")]
    pub word_18: i16,
    #[deku(endian = "little")]
    pub word_20: u16,
    pub gain_range_index: u8,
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
        o.push_str(",\"word_12\":");
        crate::rt::Dump::dump(&self.word_12, o);
        o.push_str(",\"word_14\":");
        crate::rt::Dump::dump(&self.word_14, o);
        o.push_str(",\"word_16\":");
        crate::rt::Dump::dump(&self.word_16, o);
        o.push_str(",\"word_18\":");
        crate::rt::Dump::dump(&self.word_18, o);
        o.push_str(",\"word_20\":");
        crate::rt::Dump::dump(&self.word_20, o);
        o.push_str(",\"gain_range_index\":");
        crate::rt::Dump::dump(&self.gain_range_index, o);
        o.push('}');
    }
}
