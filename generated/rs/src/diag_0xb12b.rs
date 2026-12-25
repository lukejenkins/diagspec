// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb12b.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb12b, 0")]
pub struct Diag0xb12b {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb12bBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb12bBody {
    #[deku(id = "22")]
    V16V17Id16(V16V17),
    #[deku(id = "23")]
    V16V17Id17(V16V17),
    #[deku(id = "41")]
    V29(V29),
    #[deku(id = "101")]
    V65(V65),
    #[deku(id = "121")]
    V79V7aId79(V79V7a),
    #[deku(id = "122")]
    V79V7aId7a(V79V7a),
    #[deku(id = "163")]
    VaIda3(Va),
    #[deku(id = "164")]
    VaIda4(Va),
    #[deku(id = "165")]
    VaIda5(Va),
    #[deku(id = "166")]
    VaIda6(Va),
    #[deku(id = "172")]
    Vac(Vac),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb12bBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb12bBody::V16V17Id16(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::V16V17Id17(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::V29(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::V65(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::V79V7aId79(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::V79V7aId7a(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::VaIda3(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::VaIda4(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::VaIda5(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::VaIda6(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::Vac(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12bBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb12b {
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
pub struct V16V17 {
    #[deku(endian = "little")]
    pub header_word: u16,
    pub header_byte3: u8,
    #[deku(endian = "little", count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub head_words: Vec<u32>,
    #[deku(endian = "little")]
    pub word_32: u32,
    #[deku(endian = "little")]
    pub word_36: u32,
    #[deku(endian = "little", count = "usize::try_from(33_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_words: Vec<u32>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V16V17 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_word\":");
        crate::rt::Dump::dump(&self.header_word, o);
        o.push_str(",\"header_byte3\":");
        crate::rt::Dump::dump(&self.header_byte3, o);
        o.push_str(",\"head_words\":");
        crate::rt::Dump::dump(&self.head_words, o);
        o.push_str(",\"word_32\":");
        crate::rt::Dump::dump(&self.word_32, o);
        o.push_str(",\"word_36\":");
        crate::rt::Dump::dump(&self.word_36, o);
        o.push_str(",\"tail_words\":");
        crate::rt::Dump::dump(&self.tail_words, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V29 {
    #[deku(endian = "little")]
    pub header_word: u16,
    pub header_byte3: u8,
    #[deku(count = "usize::try_from(10_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub subframes: Vec<SubframeV29>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V29 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_word\":");
        crate::rt::Dump::dump(&self.header_word, o);
        o.push_str(",\"header_byte3\":");
        crate::rt::Dump::dump(&self.header_byte3, o);
        o.push_str(",\"subframes\":");
        crate::rt::Dump::dump(&self.subframes, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SubframeV29 {
    #[deku(endian = "little")]
    pub code_word: u32,
    #[deku(endian = "little")]
    pub word4: u32,
}

impl crate::rt::Dump for SubframeV29 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"code_word\":");
        crate::rt::Dump::dump(&self.code_word, o);
        o.push_str(",\"word4\":");
        crate::rt::Dump::dump(&self.word4, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V65 {
    #[deku(endian = "little")]
    pub header_word: u16,
    pub header_byte3: u8,
    pub first: Subframe20,
    #[deku(endian = "little")]
    pub word_24: u32,
    #[deku(ctx = "*word_24 as i64")]
    pub rest: V65Rest,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V65Rest {
    #[deku(id = "0")]
    V65Rest28(V65Rest28),
    #[deku(id_pat = "_", writer = "match self { Self::V65Rest20(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    V65Rest20(V65Rest20),
}

impl crate::rt::Dump for V65Rest {
    fn dump(&self, o: &mut String) {
        match self {
            V65Rest::V65Rest28(v) => crate::rt::Dump::dump(v, o),
            V65Rest::V65Rest20(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V65 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_word\":");
        crate::rt::Dump::dump(&self.header_word, o);
        o.push_str(",\"header_byte3\":");
        crate::rt::Dump::dump(&self.header_byte3, o);
        o.push_str(",\"first\":");
        crate::rt::Dump::dump(&self.first, o);
        o.push_str(",\"word_24\":");
        crate::rt::Dump::dump(&self.word_24, o);
        o.push_str(",\"rest\":");
        crate::rt::Dump::dump(&self.rest, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V65Rest20 {
    #[deku(endian = "little")]
    pub word4: u32,
    #[deku(endian = "little")]
    pub word8: i32,
    #[deku(endian = "little")]
    pub word12: i32,
    #[deku(endian = "little")]
    pub word16: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub subframes: Vec<Subframe20>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V65Rest20 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"word4\":");
        crate::rt::Dump::dump(&self.word4, o);
        o.push_str(",\"word8\":");
        crate::rt::Dump::dump(&self.word8, o);
        o.push_str(",\"word12\":");
        crate::rt::Dump::dump(&self.word12, o);
        o.push_str(",\"word16\":");
        crate::rt::Dump::dump(&self.word16, o);
        o.push_str(",\"subframes\":");
        crate::rt::Dump::dump(&self.subframes, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V65Rest28 {
    #[deku(endian = "little")]
    pub word_28: u32,
    #[deku(count = "usize::try_from(9_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub subframes: Vec<Subframe28>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V65Rest28 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"word_28\":");
        crate::rt::Dump::dump(&self.word_28, o);
        o.push_str(",\"subframes\":");
        crate::rt::Dump::dump(&self.subframes, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Subframe20 {
    #[deku(endian = "little")]
    pub code_word: u32,
    #[deku(endian = "little")]
    pub word4: u32,
    #[deku(endian = "little")]
    pub word8: i32,
    #[deku(endian = "little")]
    pub word12: i32,
    #[deku(endian = "little")]
    pub word16: u32,
}

impl crate::rt::Dump for Subframe20 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"code_word\":");
        crate::rt::Dump::dump(&self.code_word, o);
        o.push_str(",\"word4\":");
        crate::rt::Dump::dump(&self.word4, o);
        o.push_str(",\"word8\":");
        crate::rt::Dump::dump(&self.word8, o);
        o.push_str(",\"word12\":");
        crate::rt::Dump::dump(&self.word12, o);
        o.push_str(",\"word16\":");
        crate::rt::Dump::dump(&self.word16, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Subframe28 {
    #[deku(endian = "little")]
    pub code_word: u32,
    #[deku(endian = "little")]
    pub word4: u32,
    #[deku(endian = "little")]
    pub word8: i32,
    #[deku(endian = "little")]
    pub word12: i32,
    #[deku(endian = "little", count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_words: Vec<u32>,
}

impl crate::rt::Dump for Subframe28 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"code_word\":");
        crate::rt::Dump::dump(&self.code_word, o);
        o.push_str(",\"word4\":");
        crate::rt::Dump::dump(&self.word4, o);
        o.push_str(",\"word8\":");
        crate::rt::Dump::dump(&self.word8, o);
        o.push_str(",\"word12\":");
        crate::rt::Dump::dump(&self.word12, o);
        o.push_str(",\"tail_words\":");
        crate::rt::Dump::dump(&self.tail_words, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V79V7a {
    #[deku(endian = "little")]
    pub header_word: u16,
    pub header_byte3: u8,
    #[deku(endian = "little")]
    pub mask_word: u32,
    #[deku(endian = "little")]
    pub code_word: u32,
    #[deku(endian = "little")]
    pub word_12: u32,
    #[deku(endian = "little")]
    pub word_16: i32,
    #[deku(endian = "little")]
    pub word_20: i32,
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub slots: Vec<Slot>,
    #[deku(endian = "little", count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_words: Vec<u32>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V79V7a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_word\":");
        crate::rt::Dump::dump(&self.header_word, o);
        o.push_str(",\"header_byte3\":");
        crate::rt::Dump::dump(&self.header_byte3, o);
        o.push_str(",\"mask_word\":");
        crate::rt::Dump::dump(&self.mask_word, o);
        o.push_str(",\"code_word\":");
        crate::rt::Dump::dump(&self.code_word, o);
        o.push_str(",\"word_12\":");
        crate::rt::Dump::dump(&self.word_12, o);
        o.push_str(",\"word_16\":");
        crate::rt::Dump::dump(&self.word_16, o);
        o.push_str(",\"word_20\":");
        crate::rt::Dump::dump(&self.word_20, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"tail_words\":");
        crate::rt::Dump::dump(&self.tail_words, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Slot {
    #[deku(endian = "little")]
    pub valid: u32,
    #[deku(endian = "little")]
    pub value: u32,
}

impl crate::rt::Dump for Slot {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"valid\":");
        crate::rt::Dump::dump(&self.valid, o);
        o.push_str(",\"value\":");
        crate::rt::Dump::dump(&self.value, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Va {
    #[deku(endian = "little")]
    pub header_word: u16,
    pub header_byte3: u8,
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carrier_config: Vec<Words16>,
    #[deku(endian = "little", count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_116: Vec<u32>,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carrier_timers: Vec<Timers12>,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub spans: Vec<Span>,
    #[deku(endian = "little", count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carrier_start_raw: Vec<u32>,
    #[deku(endian = "little")]
    pub flags_word: u32,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub blocks: Vec<Block>,
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carrier_status: Vec<Words16>,
    #[deku(endian = "little", read_all)]
    pub tail_words: Vec<u32>,
}

impl crate::rt::Dump for Va {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_word\":");
        crate::rt::Dump::dump(&self.header_word, o);
        o.push_str(",\"header_byte3\":");
        crate::rt::Dump::dump(&self.header_byte3, o);
        o.push_str(",\"carrier_config\":");
        crate::rt::Dump::dump(&self.carrier_config, o);
        o.push_str(",\"reserved_116\":");
        crate::rt::Dump::dump(&self.reserved_116, o);
        o.push_str(",\"carrier_timers\":");
        crate::rt::Dump::dump(&self.carrier_timers, o);
        o.push_str(",\"spans\":");
        crate::rt::Dump::dump(&self.spans, o);
        o.push_str(",\"carrier_start_raw\":");
        crate::rt::Dump::dump(&self.carrier_start_raw, o);
        o.push_str(",\"flags_word\":");
        crate::rt::Dump::dump(&self.flags_word, o);
        o.push_str(",\"blocks\":");
        crate::rt::Dump::dump(&self.blocks, o);
        o.push_str(",\"carrier_status\":");
        crate::rt::Dump::dump(&self.carrier_status, o);
        o.push_str(",\"tail_words\":");
        crate::rt::Dump::dump(&self.tail_words, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Vac {
    #[deku(endian = "little")]
    pub header_word: u16,
    pub header_byte3: u8,
    #[deku(endian = "little")]
    pub block1_timer_a_raw: u32,
    #[deku(endian = "little")]
    pub block1_timer_b_raw: u32,
    #[deku(endian = "little")]
    pub span_start_raw: u32,
    #[deku(endian = "little")]
    pub span_end_raw: u32,
    #[deku(endian = "little")]
    pub span_flag_word: u32,
    #[deku(endian = "little")]
    pub flags_word: u32,
    #[deku(endian = "little")]
    pub block0_timer_a_raw: u32,
    #[deku(endian = "little")]
    pub count_word: u32,
    #[deku(count = "usize::try_from(((*count_word as i64) >> 25_i64) & 127_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carrier_config: Vec<Words16>,
    #[deku(endian = "little", count = "usize::try_from(((*count_word as i64) >> 25_i64) & 127_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carrier_marks: Vec<u32>,
    #[deku(count = "usize::try_from(((*count_word as i64) >> 25_i64) & 127_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carrier_timers: Vec<Timers12>,
    #[deku(count = "usize::try_from(((*count_word as i64) >> 25_i64) & 127_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carrier_status: Vec<Words16>,
    #[deku(count = "usize::try_from(((*count_word as i64) >> 25_i64) & 127_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carrier_start: Vec<Start8>,
    #[deku(endian = "little", count = "usize::try_from(((*count_word as i64) >> 25_i64) & 127_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub block0_carrier_ts_raw: Vec<u32>,
    #[deku(endian = "little", count = "usize::try_from(((*count_word as i64) >> 25_i64) & 127_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub block1_carrier_ts_raw: Vec<u32>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl Vac {
    pub fn num_carriers(&self) -> i64 {
        ((self.count_word as i64) >> 25_i64) & 127_i64
    }
    pub fn block0_timer_b_raw(&self) -> i64 {
        (self.count_word as i64) & 33554431_i64
    }
}

impl crate::rt::Dump for Vac {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_word\":");
        crate::rt::Dump::dump(&self.header_word, o);
        o.push_str(",\"header_byte3\":");
        crate::rt::Dump::dump(&self.header_byte3, o);
        o.push_str(",\"block1_timer_a_raw\":");
        crate::rt::Dump::dump(&self.block1_timer_a_raw, o);
        o.push_str(",\"block1_timer_b_raw\":");
        crate::rt::Dump::dump(&self.block1_timer_b_raw, o);
        o.push_str(",\"span_start_raw\":");
        crate::rt::Dump::dump(&self.span_start_raw, o);
        o.push_str(",\"span_end_raw\":");
        crate::rt::Dump::dump(&self.span_end_raw, o);
        o.push_str(",\"span_flag_word\":");
        crate::rt::Dump::dump(&self.span_flag_word, o);
        o.push_str(",\"flags_word\":");
        crate::rt::Dump::dump(&self.flags_word, o);
        o.push_str(",\"block0_timer_a_raw\":");
        crate::rt::Dump::dump(&self.block0_timer_a_raw, o);
        o.push_str(",\"count_word\":");
        crate::rt::Dump::dump(&self.count_word, o);
        o.push_str(",\"carrier_config\":");
        crate::rt::Dump::dump(&self.carrier_config, o);
        o.push_str(",\"carrier_marks\":");
        crate::rt::Dump::dump(&self.carrier_marks, o);
        o.push_str(",\"carrier_timers\":");
        crate::rt::Dump::dump(&self.carrier_timers, o);
        o.push_str(",\"carrier_status\":");
        crate::rt::Dump::dump(&self.carrier_status, o);
        o.push_str(",\"carrier_start\":");
        crate::rt::Dump::dump(&self.carrier_start, o);
        o.push_str(",\"block0_carrier_ts_raw\":");
        crate::rt::Dump::dump(&self.block0_carrier_ts_raw, o);
        o.push_str(",\"block1_carrier_ts_raw\":");
        crate::rt::Dump::dump(&self.block1_carrier_ts_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"num_carriers\":");
        crate::rt::Dump::dump(&self.num_carriers(), o);
        o.push_str(",\"block0_timer_b_raw\":");
        crate::rt::Dump::dump(&self.block0_timer_b_raw(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Words16 {
    #[deku(endian = "little")]
    pub word0: u32,
    #[deku(endian = "little")]
    pub word4: u32,
    #[deku(endian = "little")]
    pub word8: u32,
    #[deku(endian = "little")]
    pub word12: u32,
}

impl crate::rt::Dump for Words16 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"word0\":");
        crate::rt::Dump::dump(&self.word0, o);
        o.push_str(",\"word4\":");
        crate::rt::Dump::dump(&self.word4, o);
        o.push_str(",\"word8\":");
        crate::rt::Dump::dump(&self.word8, o);
        o.push_str(",\"word12\":");
        crate::rt::Dump::dump(&self.word12, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Timers12 {
    #[deku(endian = "little")]
    pub timer_a_raw: u32,
    #[deku(endian = "little")]
    pub timer_b_raw: u32,
    #[deku(endian = "little")]
    pub sf_bound_raw: u32,
}

impl crate::rt::Dump for Timers12 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"timer_a_raw\":");
        crate::rt::Dump::dump(&self.timer_a_raw, o);
        o.push_str(",\"timer_b_raw\":");
        crate::rt::Dump::dump(&self.timer_b_raw, o);
        o.push_str(",\"sf_bound_raw\":");
        crate::rt::Dump::dump(&self.sf_bound_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Span {
    #[deku(endian = "little")]
    pub start_raw: u32,
    #[deku(endian = "little")]
    pub end_raw: u32,
    #[deku(endian = "little")]
    pub flag_word: u32,
    #[deku(count = "usize::try_from(16_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub marks: Vec<u8>,
}

impl crate::rt::Dump for Span {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"start_raw\":");
        crate::rt::Dump::dump(&self.start_raw, o);
        o.push_str(",\"end_raw\":");
        crate::rt::Dump::dump(&self.end_raw, o);
        o.push_str(",\"flag_word\":");
        crate::rt::Dump::dump(&self.flag_word, o);
        o.push_str(",\"marks\":");
        crate::rt::Dump::dump(&self.marks, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Block {
    #[deku(endian = "little", count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carrier_ts_raw: Vec<u32>,
    #[deku(endian = "little")]
    pub timer_a_raw: u32,
    #[deku(endian = "little")]
    pub timer_b_raw: u32,
    #[deku(count = "usize::try_from(16_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub marks: Vec<u8>,
}

impl crate::rt::Dump for Block {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"carrier_ts_raw\":");
        crate::rt::Dump::dump(&self.carrier_ts_raw, o);
        o.push_str(",\"timer_a_raw\":");
        crate::rt::Dump::dump(&self.timer_a_raw, o);
        o.push_str(",\"timer_b_raw\":");
        crate::rt::Dump::dump(&self.timer_b_raw, o);
        o.push_str(",\"marks\":");
        crate::rt::Dump::dump(&self.marks, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Start8 {
    #[deku(endian = "little")]
    pub carrier_idx: u32,
    #[deku(endian = "little")]
    pub start_raw: u32,
}

impl crate::rt::Dump for Start8 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"carrier_idx\":");
        crate::rt::Dump::dump(&self.carrier_idx, o);
        o.push_str(",\"start_raw\":");
        crate::rt::Dump::dump(&self.start_raw, o);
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
