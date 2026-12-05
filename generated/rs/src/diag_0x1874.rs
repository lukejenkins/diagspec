// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1874.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1874, 0")]
pub struct Diag0x1874 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1874Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1874Body {
    #[deku(id = "12")]
    V0cIdc(V0c),
    #[deku(id = "11")]
    V0cIdb(V0c),
    #[deku(id = "13")]
    V0d(V0d),
    #[deku(id = "6")]
    V06(V06),
    #[deku(id = "4")]
    V04(V04),
    #[deku(id = "5")]
    V05(V05),
    #[deku(id = "17")]
    V11(V11),
    #[deku(id = "107")]
    V6b(V6b),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1874Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1874Body::V0cIdc(v) => crate::rt::Dump::dump(v, o),
            Diag0x1874Body::V0cIdb(v) => crate::rt::Dump::dump(v, o),
            Diag0x1874Body::V0d(v) => crate::rt::Dump::dump(v, o),
            Diag0x1874Body::V06(v) => crate::rt::Dump::dump(v, o),
            Diag0x1874Body::V04(v) => crate::rt::Dump::dump(v, o),
            Diag0x1874Body::V05(v) => crate::rt::Dump::dump(v, o),
            Diag0x1874Body::V11(v) => crate::rt::Dump::dump(v, o),
            Diag0x1874Body::V6b(v) => crate::rt::Dump::dump(v, o),
            Diag0x1874Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1874 {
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
pub struct V0c {
    #[deku(endian = "little")]
    pub header_filler: u16,
    pub band_or_subtype: u8,
    pub entry_count: u8,
    pub reserved_5: u8,
    pub flag_6: u8,
    pub subtype_a: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_8: Vec<u8>,
    pub flags: u8,
    pub flag_11: u8,
    pub reserved_12: u8,
    pub subtype_b: u8,
    pub reserved_14: u8,
    pub rare_flag: u8,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_16: Vec<u8>,
    #[deku(endian = "little")]
    pub freq_field: u16,
    pub reserved_24: u8,
    #[deku(endian = "little")]
    pub measurement_a: u32,
    pub reserved_29: u8,
    #[deku(endian = "little")]
    pub measurement_b: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_32: Vec<u8>,
    #[deku(endian = "little")]
    pub window_start: u64,
    #[deku(endian = "little")]
    pub window_end: u64,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V0c {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_filler\":");
        crate::rt::Dump::dump(&self.header_filler, o);
        o.push_str(",\"band_or_subtype\":");
        crate::rt::Dump::dump(&self.band_or_subtype, o);
        o.push_str(",\"entry_count\":");
        crate::rt::Dump::dump(&self.entry_count, o);
        o.push_str(",\"reserved_5\":");
        crate::rt::Dump::dump(&self.reserved_5, o);
        o.push_str(",\"flag_6\":");
        crate::rt::Dump::dump(&self.flag_6, o);
        o.push_str(",\"subtype_a\":");
        crate::rt::Dump::dump(&self.subtype_a, o);
        o.push_str(",\"reserved_8\":");
        crate::rt::Dump::dump(&self.reserved_8, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"flag_11\":");
        crate::rt::Dump::dump(&self.flag_11, o);
        o.push_str(",\"reserved_12\":");
        crate::rt::Dump::dump(&self.reserved_12, o);
        o.push_str(",\"subtype_b\":");
        crate::rt::Dump::dump(&self.subtype_b, o);
        o.push_str(",\"reserved_14\":");
        crate::rt::Dump::dump(&self.reserved_14, o);
        o.push_str(",\"rare_flag\":");
        crate::rt::Dump::dump(&self.rare_flag, o);
        o.push_str(",\"reserved_16\":");
        crate::rt::Dump::dump(&self.reserved_16, o);
        o.push_str(",\"freq_field\":");
        crate::rt::Dump::dump(&self.freq_field, o);
        o.push_str(",\"reserved_24\":");
        crate::rt::Dump::dump(&self.reserved_24, o);
        o.push_str(",\"measurement_a\":");
        crate::rt::Dump::dump(&self.measurement_a, o);
        o.push_str(",\"reserved_29\":");
        crate::rt::Dump::dump(&self.reserved_29, o);
        o.push_str(",\"measurement_b\":");
        crate::rt::Dump::dump(&self.measurement_b, o);
        o.push_str(",\"reserved_32\":");
        crate::rt::Dump::dump(&self.reserved_32, o);
        o.push_str(",\"window_start\":");
        crate::rt::Dump::dump(&self.window_start, o);
        o.push_str(",\"window_end\":");
        crate::rt::Dump::dump(&self.window_end, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0d {
    #[deku(endian = "little")]
    pub header_filler: u16,
    pub band_or_subtype: u8,
    pub entry_count: u8,
    pub reserved_5: u8,
    pub flag_6: u8,
    pub subtype_a: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_8: Vec<u8>,
    pub flags: u8,
    pub flag_11: u8,
    pub reserved_12: u8,
    pub subtype_b: u8,
    pub reserved_14: u8,
    pub rare_flag: u8,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_16: Vec<u8>,
    #[deku(endian = "little")]
    pub freq_field: u16,
    pub reserved_24: u8,
    #[deku(endian = "little")]
    pub measurement_a: u32,
    pub reserved_29: u8,
    #[deku(endian = "little")]
    pub measurement_b: u16,
    pub reserved_32: u8,
    pub body_type: u8,
    #[deku(endian = "little")]
    pub window_start: u64,
    #[deku(endian = "little")]
    pub window_end: u64,
    #[deku(ctx = "*body_type as i64")]
    pub tail: V0dTail,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V0dTail {
    #[deku(id = "4")]
    V0dT4(V0dT4),
    #[deku(id = "6")]
    V0dT6(V0dT6),
    #[deku(id = "7")]
    V0dT7(V0dT7),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownTail(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownTail(UnknownTail),
}

impl crate::rt::Dump for V0dTail {
    fn dump(&self, o: &mut String) {
        match self {
            V0dTail::V0dT4(v) => crate::rt::Dump::dump(v, o),
            V0dTail::V0dT6(v) => crate::rt::Dump::dump(v, o),
            V0dTail::V0dT7(v) => crate::rt::Dump::dump(v, o),
            V0dTail::UnknownTail(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V0d {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_filler\":");
        crate::rt::Dump::dump(&self.header_filler, o);
        o.push_str(",\"band_or_subtype\":");
        crate::rt::Dump::dump(&self.band_or_subtype, o);
        o.push_str(",\"entry_count\":");
        crate::rt::Dump::dump(&self.entry_count, o);
        o.push_str(",\"reserved_5\":");
        crate::rt::Dump::dump(&self.reserved_5, o);
        o.push_str(",\"flag_6\":");
        crate::rt::Dump::dump(&self.flag_6, o);
        o.push_str(",\"subtype_a\":");
        crate::rt::Dump::dump(&self.subtype_a, o);
        o.push_str(",\"reserved_8\":");
        crate::rt::Dump::dump(&self.reserved_8, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"flag_11\":");
        crate::rt::Dump::dump(&self.flag_11, o);
        o.push_str(",\"reserved_12\":");
        crate::rt::Dump::dump(&self.reserved_12, o);
        o.push_str(",\"subtype_b\":");
        crate::rt::Dump::dump(&self.subtype_b, o);
        o.push_str(",\"reserved_14\":");
        crate::rt::Dump::dump(&self.reserved_14, o);
        o.push_str(",\"rare_flag\":");
        crate::rt::Dump::dump(&self.rare_flag, o);
        o.push_str(",\"reserved_16\":");
        crate::rt::Dump::dump(&self.reserved_16, o);
        o.push_str(",\"freq_field\":");
        crate::rt::Dump::dump(&self.freq_field, o);
        o.push_str(",\"reserved_24\":");
        crate::rt::Dump::dump(&self.reserved_24, o);
        o.push_str(",\"measurement_a\":");
        crate::rt::Dump::dump(&self.measurement_a, o);
        o.push_str(",\"reserved_29\":");
        crate::rt::Dump::dump(&self.reserved_29, o);
        o.push_str(",\"measurement_b\":");
        crate::rt::Dump::dump(&self.measurement_b, o);
        o.push_str(",\"reserved_32\":");
        crate::rt::Dump::dump(&self.reserved_32, o);
        o.push_str(",\"body_type\":");
        crate::rt::Dump::dump(&self.body_type, o);
        o.push_str(",\"window_start\":");
        crate::rt::Dump::dump(&self.window_start, o);
        o.push_str(",\"window_end\":");
        crate::rt::Dump::dump(&self.window_end, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0dT4 {
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V0dT4 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0dT6 {
    pub sub_version: u8,
    #[deku(endian = "little")]
    pub block_mask_lo: u16,
    pub block_mask_hi: u8,
    #[deku(count = "usize::try_from(95_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub block: Vec<u8>,
    #[deku(endian = "little")]
    pub entry_count: u32,
    #[deku(read_all)]
    pub entries: Vec<V0dT6Entry>,
}

impl V0dT6 {
    pub fn block_mask(&self) -> i64 {
        (self.block_mask_lo as i64) | ((self.block_mask_hi as i64) << 16_i64)
    }
}

impl crate::rt::Dump for V0dT6 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sub_version\":");
        crate::rt::Dump::dump(&self.sub_version, o);
        o.push_str(",\"block_mask_lo\":");
        crate::rt::Dump::dump(&self.block_mask_lo, o);
        o.push_str(",\"block_mask_hi\":");
        crate::rt::Dump::dump(&self.block_mask_hi, o);
        o.push_str(",\"block\":");
        crate::rt::Dump::dump(&self.block, o);
        o.push_str(",\"entry_count\":");
        crate::rt::Dump::dump(&self.entry_count, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"block_mask\":");
        crate::rt::Dump::dump(&self.block_mask(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0dT6Entry {
    #[deku(count = "usize::try_from(13_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for V0dT6Entry {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0dT7 {
    #[deku(count = "usize::try_from(126_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub block_pre: Vec<u8>,
    pub entry_count: u8,
    #[deku(count = "usize::try_from(71_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub block_post: Vec<u8>,
    #[deku(count = "usize::try_from(*entry_count as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<V0dT7Entry>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V0dT7 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"block_pre\":");
        crate::rt::Dump::dump(&self.block_pre, o);
        o.push_str(",\"entry_count\":");
        crate::rt::Dump::dump(&self.entry_count, o);
        o.push_str(",\"block_post\":");
        crate::rt::Dump::dump(&self.block_post, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0dT7Entry {
    #[deku(count = "usize::try_from(41_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for V0dT7Entry {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V06 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_1: Vec<u8>,
    pub num_entries: u8,
    pub band_or_subtype: u8,
    pub cell_info: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_7: Vec<u8>,
    #[deku(endian = "little")]
    pub freq_field: u16,
    pub reserved_11: u8,
    #[deku(endian = "little")]
    pub measurement_a: u32,
    #[deku(endian = "little")]
    pub measurement_b: u32,
    #[deku(count = "usize::try_from(211_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub body_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub window_start: u64,
    #[deku(endian = "little")]
    pub window_end: u64,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V06 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_1\":");
        crate::rt::Dump::dump(&self.reserved_1, o);
        o.push_str(",\"num_entries\":");
        crate::rt::Dump::dump(&self.num_entries, o);
        o.push_str(",\"band_or_subtype\":");
        crate::rt::Dump::dump(&self.band_or_subtype, o);
        o.push_str(",\"cell_info\":");
        crate::rt::Dump::dump(&self.cell_info, o);
        o.push_str(",\"reserved_7\":");
        crate::rt::Dump::dump(&self.reserved_7, o);
        o.push_str(",\"freq_field\":");
        crate::rt::Dump::dump(&self.freq_field, o);
        o.push_str(",\"reserved_11\":");
        crate::rt::Dump::dump(&self.reserved_11, o);
        o.push_str(",\"measurement_a\":");
        crate::rt::Dump::dump(&self.measurement_a, o);
        o.push_str(",\"measurement_b\":");
        crate::rt::Dump::dump(&self.measurement_b, o);
        o.push_str(",\"body_raw\":");
        crate::rt::Dump::dump(&self.body_raw, o);
        o.push_str(",\"window_start\":");
        crate::rt::Dump::dump(&self.window_start, o);
        o.push_str(",\"window_end\":");
        crate::rt::Dump::dump(&self.window_end, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V04 {
    #[deku(endian = "little")]
    pub header_counter_lo: u16,
    pub header_counter_hi: u8,
    pub sub_count: u8,
    pub valid_flag: u8,
    pub cell_info: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_7: Vec<u8>,
    #[deku(endian = "little")]
    pub freq_field: u16,
    pub reserved_11: u8,
    #[deku(endian = "little")]
    pub measurement_a: u32,
    #[deku(endian = "little")]
    pub measurement_b: u32,
    #[deku(endian = "little")]
    pub measurement_c: u32,
    #[deku(endian = "little")]
    pub measurement_d: u32,
    #[deku(endian = "little")]
    pub measurement_e: u32,
    #[deku(endian = "little")]
    pub word_32: u32,
    #[deku(endian = "little")]
    pub window_start: u64,
    #[deku(endian = "little")]
    pub window_end: u64,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V04 {
    pub fn header_counter(&self) -> i64 {
        (self.header_counter_lo as i64) | ((self.header_counter_hi as i64) << 16_i64)
    }
}

impl crate::rt::Dump for V04 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_counter_lo\":");
        crate::rt::Dump::dump(&self.header_counter_lo, o);
        o.push_str(",\"header_counter_hi\":");
        crate::rt::Dump::dump(&self.header_counter_hi, o);
        o.push_str(",\"sub_count\":");
        crate::rt::Dump::dump(&self.sub_count, o);
        o.push_str(",\"valid_flag\":");
        crate::rt::Dump::dump(&self.valid_flag, o);
        o.push_str(",\"cell_info\":");
        crate::rt::Dump::dump(&self.cell_info, o);
        o.push_str(",\"reserved_7\":");
        crate::rt::Dump::dump(&self.reserved_7, o);
        o.push_str(",\"freq_field\":");
        crate::rt::Dump::dump(&self.freq_field, o);
        o.push_str(",\"reserved_11\":");
        crate::rt::Dump::dump(&self.reserved_11, o);
        o.push_str(",\"measurement_a\":");
        crate::rt::Dump::dump(&self.measurement_a, o);
        o.push_str(",\"measurement_b\":");
        crate::rt::Dump::dump(&self.measurement_b, o);
        o.push_str(",\"measurement_c\":");
        crate::rt::Dump::dump(&self.measurement_c, o);
        o.push_str(",\"measurement_d\":");
        crate::rt::Dump::dump(&self.measurement_d, o);
        o.push_str(",\"measurement_e\":");
        crate::rt::Dump::dump(&self.measurement_e, o);
        o.push_str(",\"word_32\":");
        crate::rt::Dump::dump(&self.word_32, o);
        o.push_str(",\"window_start\":");
        crate::rt::Dump::dump(&self.window_start, o);
        o.push_str(",\"window_end\":");
        crate::rt::Dump::dump(&self.window_end, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"header_counter\":");
        crate::rt::Dump::dump(&self.header_counter(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V05 {
    #[deku(endian = "little")]
    pub header_counter_lo: u16,
    pub header_counter_hi: u8,
    pub sub_count: u8,
    pub flag_5: u8,
    pub cell_info: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_7: Vec<u8>,
    #[deku(endian = "little")]
    pub freq_field: u16,
    pub reserved_11: u8,
    #[deku(endian = "little")]
    pub measurement_a: u32,
    #[deku(endian = "little")]
    pub measurement_b: u32,
    #[deku(endian = "little")]
    pub measurement_c: u32,
    #[deku(endian = "little")]
    pub measurement_d: u32,
    #[deku(endian = "little")]
    pub measurement_e: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_32: Vec<u8>,
    #[deku(endian = "little")]
    pub aux_36: u32,
    #[deku(endian = "little")]
    pub aux_40: u32,
    #[deku(endian = "little")]
    pub aux_44: u32,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_48: Vec<u8>,
    #[deku(endian = "little")]
    pub freq_field_2: u16,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_55: Vec<u8>,
    #[deku(endian = "little")]
    pub window_start: u64,
    #[deku(endian = "little")]
    pub window_end: u64,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V05 {
    pub fn header_counter(&self) -> i64 {
        (self.header_counter_lo as i64) | ((self.header_counter_hi as i64) << 16_i64)
    }
}

impl crate::rt::Dump for V05 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_counter_lo\":");
        crate::rt::Dump::dump(&self.header_counter_lo, o);
        o.push_str(",\"header_counter_hi\":");
        crate::rt::Dump::dump(&self.header_counter_hi, o);
        o.push_str(",\"sub_count\":");
        crate::rt::Dump::dump(&self.sub_count, o);
        o.push_str(",\"flag_5\":");
        crate::rt::Dump::dump(&self.flag_5, o);
        o.push_str(",\"cell_info\":");
        crate::rt::Dump::dump(&self.cell_info, o);
        o.push_str(",\"reserved_7\":");
        crate::rt::Dump::dump(&self.reserved_7, o);
        o.push_str(",\"freq_field\":");
        crate::rt::Dump::dump(&self.freq_field, o);
        o.push_str(",\"reserved_11\":");
        crate::rt::Dump::dump(&self.reserved_11, o);
        o.push_str(",\"measurement_a\":");
        crate::rt::Dump::dump(&self.measurement_a, o);
        o.push_str(",\"measurement_b\":");
        crate::rt::Dump::dump(&self.measurement_b, o);
        o.push_str(",\"measurement_c\":");
        crate::rt::Dump::dump(&self.measurement_c, o);
        o.push_str(",\"measurement_d\":");
        crate::rt::Dump::dump(&self.measurement_d, o);
        o.push_str(",\"measurement_e\":");
        crate::rt::Dump::dump(&self.measurement_e, o);
        o.push_str(",\"reserved_32\":");
        crate::rt::Dump::dump(&self.reserved_32, o);
        o.push_str(",\"aux_36\":");
        crate::rt::Dump::dump(&self.aux_36, o);
        o.push_str(",\"aux_40\":");
        crate::rt::Dump::dump(&self.aux_40, o);
        o.push_str(",\"aux_44\":");
        crate::rt::Dump::dump(&self.aux_44, o);
        o.push_str(",\"reserved_48\":");
        crate::rt::Dump::dump(&self.reserved_48, o);
        o.push_str(",\"freq_field_2\":");
        crate::rt::Dump::dump(&self.freq_field_2, o);
        o.push_str(",\"reserved_55\":");
        crate::rt::Dump::dump(&self.reserved_55, o);
        o.push_str(",\"window_start\":");
        crate::rt::Dump::dump(&self.window_start, o);
        o.push_str(",\"window_end\":");
        crate::rt::Dump::dump(&self.window_end, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"header_counter\":");
        crate::rt::Dump::dump(&self.header_counter(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V11 {
    #[deku(endian = "little")]
    pub header_filler: u16,
    pub band_or_subtype: u8,
    pub entry_count: u8,
    #[deku(count = "usize::try_from(15_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_5: Vec<u8>,
    pub rare_flag: u8,
    pub reserved_21: u8,
    pub flag_22: u8,
    pub subtype_a: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_24: Vec<u8>,
    pub field_26: u8,
    pub flag_27: u8,
    pub flag_28: u8,
    pub reserved_29: u8,
    #[deku(endian = "little")]
    pub freq_field: u16,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_32: Vec<u8>,
    pub flag_37: u8,
    #[deku(endian = "little")]
    pub measurement_b: u16,
    pub reserved_40: u8,
    pub body_type: u8,
    #[deku(endian = "little")]
    pub window_start: u64,
    #[deku(endian = "little")]
    pub window_end: u64,
    #[deku(ctx = "*body_type as i64")]
    pub tail: V11Tail,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V11Tail {
    #[deku(id = "4")]
    V11T4(V11T4),
    #[deku(id = "6")]
    V11T6(V11T6),
    #[deku(id = "7")]
    V11T7(V11T7),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownTail(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownTail(UnknownTail),
}

impl crate::rt::Dump for V11Tail {
    fn dump(&self, o: &mut String) {
        match self {
            V11Tail::V11T4(v) => crate::rt::Dump::dump(v, o),
            V11Tail::V11T6(v) => crate::rt::Dump::dump(v, o),
            V11Tail::V11T7(v) => crate::rt::Dump::dump(v, o),
            V11Tail::UnknownTail(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V11 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_filler\":");
        crate::rt::Dump::dump(&self.header_filler, o);
        o.push_str(",\"band_or_subtype\":");
        crate::rt::Dump::dump(&self.band_or_subtype, o);
        o.push_str(",\"entry_count\":");
        crate::rt::Dump::dump(&self.entry_count, o);
        o.push_str(",\"reserved_5\":");
        crate::rt::Dump::dump(&self.reserved_5, o);
        o.push_str(",\"rare_flag\":");
        crate::rt::Dump::dump(&self.rare_flag, o);
        o.push_str(",\"reserved_21\":");
        crate::rt::Dump::dump(&self.reserved_21, o);
        o.push_str(",\"flag_22\":");
        crate::rt::Dump::dump(&self.flag_22, o);
        o.push_str(",\"subtype_a\":");
        crate::rt::Dump::dump(&self.subtype_a, o);
        o.push_str(",\"reserved_24\":");
        crate::rt::Dump::dump(&self.reserved_24, o);
        o.push_str(",\"field_26\":");
        crate::rt::Dump::dump(&self.field_26, o);
        o.push_str(",\"flag_27\":");
        crate::rt::Dump::dump(&self.flag_27, o);
        o.push_str(",\"flag_28\":");
        crate::rt::Dump::dump(&self.flag_28, o);
        o.push_str(",\"reserved_29\":");
        crate::rt::Dump::dump(&self.reserved_29, o);
        o.push_str(",\"freq_field\":");
        crate::rt::Dump::dump(&self.freq_field, o);
        o.push_str(",\"reserved_32\":");
        crate::rt::Dump::dump(&self.reserved_32, o);
        o.push_str(",\"flag_37\":");
        crate::rt::Dump::dump(&self.flag_37, o);
        o.push_str(",\"measurement_b\":");
        crate::rt::Dump::dump(&self.measurement_b, o);
        o.push_str(",\"reserved_40\":");
        crate::rt::Dump::dump(&self.reserved_40, o);
        o.push_str(",\"body_type\":");
        crate::rt::Dump::dump(&self.body_type, o);
        o.push_str(",\"window_start\":");
        crate::rt::Dump::dump(&self.window_start, o);
        o.push_str(",\"window_end\":");
        crate::rt::Dump::dump(&self.window_end, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V11T4 {
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V11T4 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V11T6 {
    #[deku(endian = "little")]
    pub sub_version: u32,
    #[deku(endian = "little")]
    pub block_mask: u32,
    #[deku(endian = "little", count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub aux: Vec<u32>,
    pub entry_count: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_79: Vec<u8>,
    #[deku(read_all)]
    pub rest: Vec<u8>,
}

impl crate::rt::Dump for V11T6 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sub_version\":");
        crate::rt::Dump::dump(&self.sub_version, o);
        o.push_str(",\"block_mask\":");
        crate::rt::Dump::dump(&self.block_mask, o);
        o.push_str(",\"aux\":");
        crate::rt::Dump::dump(&self.aux, o);
        o.push_str(",\"entry_count\":");
        crate::rt::Dump::dump(&self.entry_count, o);
        o.push_str(",\"reserved_79\":");
        crate::rt::Dump::dump(&self.reserved_79, o);
        o.push_str(",\"rest\":");
        crate::rt::Dump::dump(&self.rest, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V11T7 {
    #[deku(count = "usize::try_from(73_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub block_pre: Vec<u8>,
    pub entry_count: u8,
    #[deku(count = "usize::try_from(139_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub block_post: Vec<u8>,
    #[deku(count = "usize::try_from(*entry_count as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<V11T7Entry>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V11T7 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"block_pre\":");
        crate::rt::Dump::dump(&self.block_pre, o);
        o.push_str(",\"entry_count\":");
        crate::rt::Dump::dump(&self.entry_count, o);
        o.push_str(",\"block_post\":");
        crate::rt::Dump::dump(&self.block_post, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V11T7Entry {
    #[deku(count = "usize::try_from(24_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for V11T7Entry {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V6b {
    #[deku(endian = "little")]
    pub counter_a_lo: u16,
    pub counter_a_hi: u8,
    #[deku(count = "usize::try_from(48_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved: Vec<u8>,
    #[deku(endian = "little")]
    pub field_b: u32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V6b {
    pub fn counter_a(&self) -> i64 {
        (self.counter_a_lo as i64) | ((self.counter_a_hi as i64) << 16_i64)
    }
}

impl crate::rt::Dump for V6b {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"counter_a_lo\":");
        crate::rt::Dump::dump(&self.counter_a_lo, o);
        o.push_str(",\"counter_a_hi\":");
        crate::rt::Dump::dump(&self.counter_a_hi, o);
        o.push_str(",\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"field_b\":");
        crate::rt::Dump::dump(&self.field_b, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"counter_a\":");
        crate::rt::Dump::dump(&self.counter_a(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct UnknownTail {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for UnknownTail {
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
