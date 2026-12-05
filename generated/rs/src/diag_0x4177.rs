// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x4177.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x4177, 0")]
pub struct Diag0x4177 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x4177Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x4177Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id = "5")]
    V05(V05),
    #[deku(id = "7")]
    V07(V07),
    #[deku(id = "8")]
    V08(V08),
    #[deku(id = "11")]
    V0b(V0b),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x4177Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x4177Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0x4177Body::V05(v) => crate::rt::Dump::dump(v, o),
            Diag0x4177Body::V07(v) => crate::rt::Dump::dump(v, o),
            Diag0x4177Body::V08(v) => crate::rt::Dump::dump(v, o),
            Diag0x4177Body::V0b(v) => crate::rt::Dump::dump(v, o),
            Diag0x4177Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x4177 {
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
    pub lead_1: u8,
    #[deku(endian = "little")]
    pub hdr_i16_at2: i16,
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub const_4_11: Vec<u8>,
    #[deku(endian = "little")]
    pub freq_word_prev: u16,
    #[deku(endian = "little")]
    pub freq_word: u16,
    #[deku(endian = "little")]
    pub zero_15: u16,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub segment: Vec<u8>,
    #[deku(endian = "little")]
    pub num_peaks: u16,
    #[deku(read_all)]
    pub peaks: Vec<Step1Peak>,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"lead_1\":");
        crate::rt::Dump::dump(&self.lead_1, o);
        o.push_str(",\"hdr_i16_at2\":");
        crate::rt::Dump::dump(&self.hdr_i16_at2, o);
        o.push_str(",\"const_4_11\":");
        crate::rt::Dump::dump(&self.const_4_11, o);
        o.push_str(",\"freq_word_prev\":");
        crate::rt::Dump::dump(&self.freq_word_prev, o);
        o.push_str(",\"freq_word\":");
        crate::rt::Dump::dump(&self.freq_word, o);
        o.push_str(",\"zero_15\":");
        crate::rt::Dump::dump(&self.zero_15, o);
        o.push_str(",\"segment\":");
        crate::rt::Dump::dump(&self.segment, o);
        o.push_str(",\"num_peaks\":");
        crate::rt::Dump::dump(&self.num_peaks, o);
        o.push_str(",\"peaks\":");
        crate::rt::Dump::dump(&self.peaks, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V05 {
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub lead: Vec<u8>,
    pub core: CoreA,
    #[deku(read_all)]
    pub cells: Vec<Cell6>,
}

impl crate::rt::Dump for V05 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"lead\":");
        crate::rt::Dump::dump(&self.lead, o);
        o.push_str(",\"core\":");
        crate::rt::Dump::dump(&self.core, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V07 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub lead: Vec<u8>,
    pub core: CoreA,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub const_tail: Vec<u8>,
    #[deku(read_all)]
    pub cells: Vec<Cell7>,
}

impl crate::rt::Dump for V07 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"lead\":");
        crate::rt::Dump::dump(&self.lead, o);
        o.push_str(",\"core\":");
        crate::rt::Dump::dump(&self.core, o);
        o.push_str(",\"const_tail\":");
        crate::rt::Dump::dump(&self.const_tail, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V08 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub lead: Vec<u8>,
    pub core: CoreA,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub const_tail: Vec<u8>,
    #[deku(endian = "little")]
    pub hdr_u16_at34: u16,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub const_ff: Vec<u8>,
    #[deku(read_all)]
    pub cells: Vec<Cell7>,
}

impl crate::rt::Dump for V08 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"lead\":");
        crate::rt::Dump::dump(&self.lead, o);
        o.push_str(",\"core\":");
        crate::rt::Dump::dump(&self.core, o);
        o.push_str(",\"const_tail\":");
        crate::rt::Dump::dump(&self.const_tail, o);
        o.push_str(",\"hdr_u16_at34\":");
        crate::rt::Dump::dump(&self.hdr_u16_at34, o);
        o.push_str(",\"const_ff\":");
        crate::rt::Dump::dump(&self.const_ff, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0b {
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub lead: Vec<u8>,
    #[deku(endian = "little")]
    pub hdr_s16: i16,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub const_run: Vec<u8>,
    #[deku(endian = "little")]
    pub hdr_u16_at8: u16,
    #[deku(endian = "little")]
    pub hdr_word: u16,
    #[deku(endian = "little")]
    pub zero_pair: u16,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub segment: Vec<u8>,
    #[deku(endian = "little")]
    pub hdr_count: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub const_tail: Vec<u8>,
    #[deku(endian = "little")]
    pub hdr_u16_at23: u16,
    #[deku(read_all)]
    pub cells: Vec<Cell5>,
}

impl crate::rt::Dump for V0b {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"lead\":");
        crate::rt::Dump::dump(&self.lead, o);
        o.push_str(",\"hdr_s16\":");
        crate::rt::Dump::dump(&self.hdr_s16, o);
        o.push_str(",\"const_run\":");
        crate::rt::Dump::dump(&self.const_run, o);
        o.push_str(",\"hdr_u16_at8\":");
        crate::rt::Dump::dump(&self.hdr_u16_at8, o);
        o.push_str(",\"hdr_word\":");
        crate::rt::Dump::dump(&self.hdr_word, o);
        o.push_str(",\"zero_pair\":");
        crate::rt::Dump::dump(&self.zero_pair, o);
        o.push_str(",\"segment\":");
        crate::rt::Dump::dump(&self.segment, o);
        o.push_str(",\"hdr_count\":");
        crate::rt::Dump::dump(&self.hdr_count, o);
        o.push_str(",\"const_tail\":");
        crate::rt::Dump::dump(&self.const_tail, o);
        o.push_str(",\"hdr_u16_at23\":");
        crate::rt::Dump::dump(&self.hdr_u16_at23, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CoreA {
    #[deku(endian = "little")]
    pub hdr_s16: i16,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub const_run: Vec<u8>,
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_var_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub hdr_word: u16,
    #[deku(endian = "little")]
    pub zero_pair: u16,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub segment: Vec<u8>,
    #[deku(endian = "little")]
    pub hdr_count: u16,
}

impl crate::rt::Dump for CoreA {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_s16\":");
        crate::rt::Dump::dump(&self.hdr_s16, o);
        o.push_str(",\"const_run\":");
        crate::rt::Dump::dump(&self.const_run, o);
        o.push_str(",\"hdr_var_raw\":");
        crate::rt::Dump::dump(&self.hdr_var_raw, o);
        o.push_str(",\"hdr_word\":");
        crate::rt::Dump::dump(&self.hdr_word, o);
        o.push_str(",\"zero_pair\":");
        crate::rt::Dump::dump(&self.zero_pair, o);
        o.push_str(",\"segment\":");
        crate::rt::Dump::dump(&self.segment, o);
        o.push_str(",\"hdr_count\":");
        crate::rt::Dump::dump(&self.hdr_count, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Step1Peak {
    #[deku(endian = "little")]
    pub peak_pos_cx8: u16,
    #[deku(endian = "little")]
    pub peak_energy: u16,
    pub flag: u8,
}

impl crate::rt::Dump for Step1Peak {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"peak_pos_cx8\":");
        crate::rt::Dump::dump(&self.peak_pos_cx8, o);
        o.push_str(",\"peak_energy\":");
        crate::rt::Dump::dump(&self.peak_energy, o);
        o.push_str(",\"flag\":");
        crate::rt::Dump::dump(&self.flag, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Cell5 {
    #[deku(endian = "little")]
    pub cell_id: u16,
    #[deku(endian = "little")]
    pub signal_quality: u16,
    pub flag: u8,
}

impl crate::rt::Dump for Cell5 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"cell_id\":");
        crate::rt::Dump::dump(&self.cell_id, o);
        o.push_str(",\"signal_quality\":");
        crate::rt::Dump::dump(&self.signal_quality, o);
        o.push_str(",\"flag\":");
        crate::rt::Dump::dump(&self.flag, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Cell6 {
    #[deku(endian = "little")]
    pub cell_id: u16,
    #[deku(endian = "little")]
    pub signal_quality: u16,
    pub flag: u8,
    pub pad_5: u8,
}

impl crate::rt::Dump for Cell6 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"cell_id\":");
        crate::rt::Dump::dump(&self.cell_id, o);
        o.push_str(",\"signal_quality\":");
        crate::rt::Dump::dump(&self.signal_quality, o);
        o.push_str(",\"flag\":");
        crate::rt::Dump::dump(&self.flag, o);
        o.push_str(",\"pad_5\":");
        crate::rt::Dump::dump(&self.pad_5, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Cell7 {
    #[deku(endian = "little")]
    pub cell_id: u16,
    #[deku(endian = "little")]
    pub signal_quality: u16,
    pub flag: u8,
    #[deku(endian = "little")]
    pub pad_5_6: u16,
}

impl crate::rt::Dump for Cell7 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"cell_id\":");
        crate::rt::Dump::dump(&self.cell_id, o);
        o.push_str(",\"signal_quality\":");
        crate::rt::Dump::dump(&self.signal_quality, o);
        o.push_str(",\"flag\":");
        crate::rt::Dump::dump(&self.flag, o);
        o.push_str(",\"pad_5_6\":");
        crate::rt::Dump::dump(&self.pad_5_6, o);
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
