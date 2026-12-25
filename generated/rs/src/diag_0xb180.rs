// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb180.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb180, 0")]
pub struct Diag0xb180 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb180Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb180Body {
    #[deku(id = "5")]
    V05(V05),
    #[deku(id = "4")]
    V04(V04),
    #[deku(id = "2")]
    V02(V02),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb180Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb180Body::V05(v) => crate::rt::Dump::dump(v, o),
            Diag0xb180Body::V04(v) => crate::rt::Dump::dump(v, o),
            Diag0xb180Body::V02(v) => crate::rt::Dump::dump(v, o),
            Diag0xb180Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb180 {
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
pub struct V05 {
    pub subtag: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub cell_count_field: u16,
    #[deku(endian = "little")]
    pub reserved_10: u16,
    #[deku(read_all)]
    pub blocks: Vec<Block>,
}

impl V05 {
    pub fn count_n(&self) -> i64 {
        (self.cell_count_field as i64) >> 6_i64
    }
    pub fn count_low6(&self) -> i64 {
        (self.cell_count_field as i64) & 63_i64
    }
}

impl crate::rt::Dump for V05 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"subtag\":");
        crate::rt::Dump::dump(&self.subtag, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"cell_count_field\":");
        crate::rt::Dump::dump(&self.cell_count_field, o);
        o.push_str(",\"reserved_10\":");
        crate::rt::Dump::dump(&self.reserved_10, o);
        o.push_str(",\"blocks\":");
        crate::rt::Dump::dump(&self.blocks, o);
        o.push_str(",\"count_n\":");
        crate::rt::Dump::dump(&self.count_n(), o);
        o.push_str(",\"count_low6\":");
        crate::rt::Dump::dump(&self.count_low6(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V04 {
    pub subtag: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(endian = "little")]
    pub earfcn: u16,
    pub cell_count_field: u8,
    pub reserved_7: u8,
    #[deku(ctx = "*subtag as i64")]
    pub layout: V04Layout,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V04Layout {
    #[deku(id = "1")]
    Blocks32(Blocks32),
    #[deku(id = "0")]
    Mc7700Shaped(Mc7700Shaped),
    #[deku(id_pat = "_", writer = "match self { Self::OpaqueTail(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    OpaqueTail(OpaqueTail),
}

impl crate::rt::Dump for V04Layout {
    fn dump(&self, o: &mut String) {
        match self {
            V04Layout::Blocks32(v) => crate::rt::Dump::dump(v, o),
            V04Layout::Mc7700Shaped(v) => crate::rt::Dump::dump(v, o),
            V04Layout::OpaqueTail(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V04 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"subtag\":");
        crate::rt::Dump::dump(&self.subtag, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"cell_count_field\":");
        crate::rt::Dump::dump(&self.cell_count_field, o);
        o.push_str(",\"reserved_7\":");
        crate::rt::Dump::dump(&self.reserved_7, o);
        o.push_str(",\"layout\":");
        crate::rt::Dump::dump(&self.layout, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V02 {
    pub subtag: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub cell_count_field: u16,
    #[deku(read_all)]
    pub slots: Vec<Block20>,
}

impl V02 {
    pub fn count_n(&self) -> i64 {
        (self.cell_count_field as i64) >> 6_i64
    }
    pub fn count_low6(&self) -> i64 {
        (self.cell_count_field as i64) & 63_i64
    }
}

impl crate::rt::Dump for V02 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"subtag\":");
        crate::rt::Dump::dump(&self.subtag, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"cell_count_field\":");
        crate::rt::Dump::dump(&self.cell_count_field, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"count_n\":");
        crate::rt::Dump::dump(&self.count_n(), o);
        o.push_str(",\"count_low6\":");
        crate::rt::Dump::dump(&self.count_low6(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Block20 {
    #[deku(endian = "little")]
    pub w0: u32,
    #[deku(endian = "little")]
    pub w1: u32,
    #[deku(endian = "little")]
    pub w2: u32,
    #[deku(endian = "little")]
    pub w3: u32,
    #[deku(endian = "little")]
    pub w4: u32,
}

impl Block20 {
    pub fn pci(&self) -> i64 {
        (self.w0 as i64) & 511_i64
    }
    pub fn w0_flags_raw(&self) -> i64 {
        ((self.w0 as i64) >> 15_i64) & 3_i64
    }
    pub fn rsrp_raw(&self) -> i64 {
        (self.w1 as i64) & 511_i64
    }
    pub fn rsrq_raw(&self) -> i64 {
        ((self.w1 as i64) >> 9_i64) & 127_i64
    }
    pub fn rsrp_coarse_raw(&self) -> i64 {
        ((self.w1 as i64) >> 23_i64) & 31_i64
    }
    pub fn w1_hi_raw(&self) -> i64 {
        ((self.w1 as i64) >> 28_i64) & 15_i64
    }
    pub fn ttl_ref_time_ant0(&self) -> i64 {
        ((self.w3 as i64) >> 11_i64) & 524287_i64
    }
    pub fn ttl_ref_time_ant1(&self) -> i64 {
        ((self.w4 as i64) >> 11_i64) & 524287_i64
    }
}

impl crate::rt::Dump for Block20 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"w0\":");
        crate::rt::Dump::dump(&self.w0, o);
        o.push_str(",\"w1\":");
        crate::rt::Dump::dump(&self.w1, o);
        o.push_str(",\"w2\":");
        crate::rt::Dump::dump(&self.w2, o);
        o.push_str(",\"w3\":");
        crate::rt::Dump::dump(&self.w3, o);
        o.push_str(",\"w4\":");
        crate::rt::Dump::dump(&self.w4, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"w0_flags_raw\":");
        crate::rt::Dump::dump(&self.w0_flags_raw(), o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw(), o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw(), o);
        o.push_str(",\"rsrp_coarse_raw\":");
        crate::rt::Dump::dump(&self.rsrp_coarse_raw(), o);
        o.push_str(",\"w1_hi_raw\":");
        crate::rt::Dump::dump(&self.w1_hi_raw(), o);
        o.push_str(",\"ttl_ref_time_ant0\":");
        crate::rt::Dump::dump(&self.ttl_ref_time_ant0(), o);
        o.push_str(",\"ttl_ref_time_ant1\":");
        crate::rt::Dump::dump(&self.ttl_ref_time_ant1(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Blocks32 {
    #[deku(read_all)]
    pub blocks: Vec<Block>,
}

impl crate::rt::Dump for Blocks32 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"blocks\":");
        crate::rt::Dump::dump(&self.blocks, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Mc7700Shaped {
    #[deku(read_all)]
    pub rest: Vec<u8>,
}

impl crate::rt::Dump for Mc7700Shaped {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rest\":");
        crate::rt::Dump::dump(&self.rest, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct OpaqueTail {
    #[deku(read_all)]
    pub rest: Vec<u8>,
}

impl crate::rt::Dump for OpaqueTail {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rest\":");
        crate::rt::Dump::dump(&self.rest, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Block {
    #[deku(endian = "little")]
    pub w0: u32,
    #[deku(endian = "little")]
    pub w1: u32,
    #[deku(endian = "little")]
    pub w2: u32,
    #[deku(endian = "little")]
    pub w3: u32,
    #[deku(endian = "little")]
    pub ftl_off: i16,
    #[deku(endian = "little")]
    pub w4_hi: u16,
    #[deku(endian = "little")]
    pub w5: u32,
    #[deku(endian = "little")]
    pub w6: u32,
    #[deku(endian = "little")]
    pub w7: u32,
}

impl Block {
    pub fn pci(&self) -> i64 {
        (self.w0 as i64) & 511_i64
    }
    pub fn rssi_raw(&self) -> i64 {
        ((self.w0 as i64) >> 9_i64) & 2047_i64
    }
    pub fn rsrp_raw(&self) -> i64 {
        ((self.w0 as i64) >> 20_i64) & 4095_i64
    }
    pub fn rsrp_alt_raw(&self) -> i64 {
        ((self.w1 as i64) >> 12_i64) & 4095_i64
    }
    pub fn rsrq_raw(&self) -> i64 {
        ((self.w2 as i64) >> 12_i64) & 1023_i64
    }
    pub fn rsrq_alt_raw(&self) -> i64 {
        (self.w3 as i64) & 1023_i64
    }
    pub fn w3_hi_raw(&self) -> i64 {
        ((self.w3 as i64) >> 20_i64) & 4095_i64
    }
    pub fn ttl_ref_time_ant0(&self) -> i64 {
        ((self.w5 as i64) >> 11_i64) & 524287_i64
    }
    pub fn ttl_ref_time_ant1(&self) -> i64 {
        ((self.w6 as i64) >> 11_i64) & 524287_i64
    }
}

impl crate::rt::Dump for Block {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"w0\":");
        crate::rt::Dump::dump(&self.w0, o);
        o.push_str(",\"w1\":");
        crate::rt::Dump::dump(&self.w1, o);
        o.push_str(",\"w2\":");
        crate::rt::Dump::dump(&self.w2, o);
        o.push_str(",\"w3\":");
        crate::rt::Dump::dump(&self.w3, o);
        o.push_str(",\"ftl_off\":");
        crate::rt::Dump::dump(&self.ftl_off, o);
        o.push_str(",\"w4_hi\":");
        crate::rt::Dump::dump(&self.w4_hi, o);
        o.push_str(",\"w5\":");
        crate::rt::Dump::dump(&self.w5, o);
        o.push_str(",\"w6\":");
        crate::rt::Dump::dump(&self.w6, o);
        o.push_str(",\"w7\":");
        crate::rt::Dump::dump(&self.w7, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"rssi_raw\":");
        crate::rt::Dump::dump(&self.rssi_raw(), o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw(), o);
        o.push_str(",\"rsrp_alt_raw\":");
        crate::rt::Dump::dump(&self.rsrp_alt_raw(), o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw(), o);
        o.push_str(",\"rsrq_alt_raw\":");
        crate::rt::Dump::dump(&self.rsrq_alt_raw(), o);
        o.push_str(",\"w3_hi_raw\":");
        crate::rt::Dump::dump(&self.w3_hi_raw(), o);
        o.push_str(",\"ttl_ref_time_ant0\":");
        crate::rt::Dump::dump(&self.ttl_ref_time_ant0(), o);
        o.push_str(",\"ttl_ref_time_ant1\":");
        crate::rt::Dump::dump(&self.ttl_ref_time_ant1(), o);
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
