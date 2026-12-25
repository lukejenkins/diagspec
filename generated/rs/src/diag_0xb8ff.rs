// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb8ff.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb8ff, 0")]
pub struct Diag0xb8ff {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb8ffBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb8ffBody {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id = "8")]
    V08(V08),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb8ffBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb8ffBody::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8ffBody::V08(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8ffBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb8ff {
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
pub struct RxCore {
    #[deku(count = "usize::try_from(48_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_8: Vec<u8>,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub word_58: u16,
    #[deku(endian = "little")]
    pub reserved_60: u16,
    pub cell_bw_index: u8,
    pub reserved_63: u8,
    #[deku(endian = "little")]
    pub meas_word: u32,
    #[deku(count = "usize::try_from(32_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_68: Vec<u8>,
    #[deku(endian = "little")]
    pub scrambling_state: u32,
    #[deku(endian = "little")]
    pub word_104: u32,
    #[deku(endian = "little")]
    pub reserved_108: u32,
    #[deku(endian = "little")]
    pub scrambling_state_dup: u32,
    #[deku(endian = "little")]
    pub word_116: u32,
    #[deku(endian = "little")]
    pub reserved_120: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_124: Vec<u8>,
}

impl crate::rt::Dump for RxCore {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_8\":");
        crate::rt::Dump::dump(&self.raw_8, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"word_58\":");
        crate::rt::Dump::dump(&self.word_58, o);
        o.push_str(",\"reserved_60\":");
        crate::rt::Dump::dump(&self.reserved_60, o);
        o.push_str(",\"cell_bw_index\":");
        crate::rt::Dump::dump(&self.cell_bw_index, o);
        o.push_str(",\"reserved_63\":");
        crate::rt::Dump::dump(&self.reserved_63, o);
        o.push_str(",\"meas_word\":");
        crate::rt::Dump::dump(&self.meas_word, o);
        o.push_str(",\"raw_68\":");
        crate::rt::Dump::dump(&self.raw_68, o);
        o.push_str(",\"scrambling_state\":");
        crate::rt::Dump::dump(&self.scrambling_state, o);
        o.push_str(",\"word_104\":");
        crate::rt::Dump::dump(&self.word_104, o);
        o.push_str(",\"reserved_108\":");
        crate::rt::Dump::dump(&self.reserved_108, o);
        o.push_str(",\"scrambling_state_dup\":");
        crate::rt::Dump::dump(&self.scrambling_state_dup, o);
        o.push_str(",\"word_116\":");
        crate::rt::Dump::dump(&self.word_116, o);
        o.push_str(",\"reserved_120\":");
        crate::rt::Dump::dump(&self.reserved_120, o);
        o.push_str(",\"raw_124\":");
        crate::rt::Dump::dump(&self.raw_124, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RxCarrier {
    #[deku(count = "usize::try_from(48_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_132: Vec<u8>,
    pub raw_180: u8,
    pub rx_bw_index: u8,
    #[deku(endian = "little")]
    pub reserved_182: u16,
    #[deku(endian = "little")]
    pub rx_center_khz: u32,
}

impl crate::rt::Dump for RxCarrier {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_132\":");
        crate::rt::Dump::dump(&self.raw_132, o);
        o.push_str(",\"raw_180\":");
        crate::rt::Dump::dump(&self.raw_180, o);
        o.push_str(",\"rx_bw_index\":");
        crate::rt::Dump::dump(&self.rx_bw_index, o);
        o.push_str(",\"reserved_182\":");
        crate::rt::Dump::dump(&self.reserved_182, o);
        o.push_str(",\"rx_center_khz\":");
        crate::rt::Dump::dump(&self.rx_center_khz, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RxBlock {
    #[deku(endian = "little")]
    pub marker: u32,
    #[deku(endian = "little")]
    pub time_word: u32,
    pub core: RxCore,
    #[deku(count = "usize::try_from(236_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_132: Vec<u8>,
}

impl crate::rt::Dump for RxBlock {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"marker\":");
        crate::rt::Dump::dump(&self.marker, o);
        o.push_str(",\"time_word\":");
        crate::rt::Dump::dump(&self.time_word, o);
        o.push_str(",\"core\":");
        crate::rt::Dump::dump(&self.core, o);
        o.push_str(",\"raw_132\":");
        crate::rt::Dump::dump(&self.raw_132, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CompactHead {
    #[deku(endian = "little")]
    pub time_word: u32,
    pub config_mask: u8,
    pub reserved_9: u8,
    pub hdr_b10: u8,
    pub hdr_b11: u8,
    #[deku(endian = "little")]
    pub config_time: u32,
    pub core: RxCore,
    pub carrier: RxCarrier,
}

impl CompactHead {
    pub fn sfn(&self) -> i64 {
        (self.time_word as i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        ((self.time_word as i64) >> 10_i64) & 15_i64
    }
    pub fn config_sfn(&self) -> i64 {
        ((self.config_time as i64) >> 4_i64) & 1023_i64
    }
    pub fn config_half_ms(&self) -> i64 {
        ((self.config_time as i64) >> 16_i64) & 31_i64
    }
}

impl crate::rt::Dump for CompactHead {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"time_word\":");
        crate::rt::Dump::dump(&self.time_word, o);
        o.push_str(",\"config_mask\":");
        crate::rt::Dump::dump(&self.config_mask, o);
        o.push_str(",\"reserved_9\":");
        crate::rt::Dump::dump(&self.reserved_9, o);
        o.push_str(",\"hdr_b10\":");
        crate::rt::Dump::dump(&self.hdr_b10, o);
        o.push_str(",\"hdr_b11\":");
        crate::rt::Dump::dump(&self.hdr_b11, o);
        o.push_str(",\"config_time\":");
        crate::rt::Dump::dump(&self.config_time, o);
        o.push_str(",\"core\":");
        crate::rt::Dump::dump(&self.core, o);
        o.push_str(",\"carrier\":");
        crate::rt::Dump::dump(&self.carrier, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"config_sfn\":");
        crate::rt::Dump::dump(&self.config_sfn(), o);
        o.push_str(",\"config_half_ms\":");
        crate::rt::Dump::dump(&self.config_half_ms(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01 {
    pub version_hi: u8,
    #[deku(endian = "little")]
    pub version_major: u16,
    #[deku(ctx = "((*version_hi as i64) << 16_i64) | (*version_major as i64)")]
    pub layout: V01Layout,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V01Layout {
    #[deku(id = "0")]
    V01Blocks(V01Blocks),
    #[deku(id = "2")]
    V01CompactR2(V01CompactR2),
    #[deku(id = "3")]
    V01CompactR3(V01CompactR3),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownLayout(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownLayout(UnknownLayout),
}

impl crate::rt::Dump for V01Layout {
    fn dump(&self, o: &mut String) {
        match self {
            V01Layout::V01Blocks(v) => crate::rt::Dump::dump(v, o),
            V01Layout::V01CompactR2(v) => crate::rt::Dump::dump(v, o),
            V01Layout::V01CompactR3(v) => crate::rt::Dump::dump(v, o),
            V01Layout::UnknownLayout(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_hi\":");
        crate::rt::Dump::dump(&self.version_hi, o);
        o.push_str(",\"version_major\":");
        crate::rt::Dump::dump(&self.version_major, o);
        o.push_str(",\"layout\":");
        crate::rt::Dump::dump(&self.layout, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01Blocks {
    #[deku(endian = "little")]
    pub time_word: u32,
    pub core: RxCore,
    #[deku(count = "usize::try_from(236_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_132: Vec<u8>,
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub blocks: Vec<RxBlock>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V01Blocks {
    pub fn sfn(&self) -> i64 {
        (self.time_word as i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        ((self.time_word as i64) >> 10_i64) & 15_i64
    }
}

impl crate::rt::Dump for V01Blocks {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"time_word\":");
        crate::rt::Dump::dump(&self.time_word, o);
        o.push_str(",\"core\":");
        crate::rt::Dump::dump(&self.core, o);
        o.push_str(",\"raw_132\":");
        crate::rt::Dump::dump(&self.raw_132, o);
        o.push_str(",\"blocks\":");
        crate::rt::Dump::dump(&self.blocks, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01CompactR2 {
    pub head: CompactHead,
    #[deku(endian = "little")]
    pub reserved_188: u32,
    #[deku(count = "usize::try_from(220_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_192: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V01CompactR2 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head\":");
        crate::rt::Dump::dump(&self.head, o);
        o.push_str(",\"reserved_188\":");
        crate::rt::Dump::dump(&self.reserved_188, o);
        o.push_str(",\"raw_192\":");
        crate::rt::Dump::dump(&self.raw_192, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01CompactR3 {
    pub head: CompactHead,
    #[deku(endian = "little")]
    pub reserved_188: u32,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_192: Vec<u8>,
    #[deku(count = "usize::try_from(268_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_204: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V01CompactR3 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head\":");
        crate::rt::Dump::dump(&self.head, o);
        o.push_str(",\"reserved_188\":");
        crate::rt::Dump::dump(&self.reserved_188, o);
        o.push_str(",\"raw_192\":");
        crate::rt::Dump::dump(&self.raw_192, o);
        o.push_str(",\"raw_204\":");
        crate::rt::Dump::dump(&self.raw_204, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V08 {
    pub version_hi: u8,
    #[deku(endian = "little")]
    pub version_major: u16,
    #[deku(ctx = "((*version_hi as i64) << 16_i64) | (*version_major as i64)")]
    pub layout: V08Layout,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V08Layout {
    #[deku(id = "3")]
    V08R3(V08R3),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownLayout(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownLayout(UnknownLayout),
}

impl crate::rt::Dump for V08Layout {
    fn dump(&self, o: &mut String) {
        match self {
            V08Layout::V08R3(v) => crate::rt::Dump::dump(v, o),
            V08Layout::UnknownLayout(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V08 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_hi\":");
        crate::rt::Dump::dump(&self.version_hi, o);
        o.push_str(",\"version_major\":");
        crate::rt::Dump::dump(&self.version_major, o);
        o.push_str(",\"layout\":");
        crate::rt::Dump::dump(&self.layout, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V08R3 {
    #[deku(endian = "little")]
    pub time_word: u32,
    #[deku(endian = "little")]
    pub event_mask: u32,
    #[deku(endian = "little")]
    pub config_mask: u32,
    #[deku(count = "usize::try_from(116_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_16: Vec<u8>,
    #[deku(count = "usize::try_from(396_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_132: Vec<u8>,
    #[deku(endian = "little")]
    pub reserved_528: u32,
    #[deku(endian = "little")]
    pub config_time: u32,
    pub core: RxCore,
    pub carrier: RxCarrier,
    #[deku(endian = "little")]
    pub reserved_188: u32,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_192: Vec<u8>,
    #[deku(count = "usize::try_from(268_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_204: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V08R3 {
    pub fn sfn(&self) -> i64 {
        (self.time_word as i64) & 1023_i64
    }
    pub fn subframe(&self) -> i64 {
        ((self.time_word as i64) >> 10_i64) & 15_i64
    }
    pub fn config_sfn(&self) -> i64 {
        ((self.config_time as i64) >> 4_i64) & 1023_i64
    }
    pub fn config_half_ms(&self) -> i64 {
        ((self.config_time as i64) >> 16_i64) & 31_i64
    }
}

impl crate::rt::Dump for V08R3 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"time_word\":");
        crate::rt::Dump::dump(&self.time_word, o);
        o.push_str(",\"event_mask\":");
        crate::rt::Dump::dump(&self.event_mask, o);
        o.push_str(",\"config_mask\":");
        crate::rt::Dump::dump(&self.config_mask, o);
        o.push_str(",\"raw_16\":");
        crate::rt::Dump::dump(&self.raw_16, o);
        o.push_str(",\"reserved_132\":");
        crate::rt::Dump::dump(&self.reserved_132, o);
        o.push_str(",\"reserved_528\":");
        crate::rt::Dump::dump(&self.reserved_528, o);
        o.push_str(",\"config_time\":");
        crate::rt::Dump::dump(&self.config_time, o);
        o.push_str(",\"core\":");
        crate::rt::Dump::dump(&self.core, o);
        o.push_str(",\"carrier\":");
        crate::rt::Dump::dump(&self.carrier, o);
        o.push_str(",\"reserved_188\":");
        crate::rt::Dump::dump(&self.reserved_188, o);
        o.push_str(",\"raw_192\":");
        crate::rt::Dump::dump(&self.raw_192, o);
        o.push_str(",\"raw_204\":");
        crate::rt::Dump::dump(&self.raw_204, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"config_sfn\":");
        crate::rt::Dump::dump(&self.config_sfn(), o);
        o.push_str(",\"config_half_ms\":");
        crate::rt::Dump::dump(&self.config_half_ms(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct UnknownLayout {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for UnknownLayout {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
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
