// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb826.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct Diag0xb826 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb826Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, id: i64", id = "id", endian = "endian")]
pub enum Diag0xb826Body {
    #[deku(id = "7")]
    V07(V07),
    #[deku(id = "9")]
    V09V0aId9(V09V0a),
    #[deku(id = "10")]
    V09V0aIda(V09V0a),
    #[deku(id = "13")]
    V0d(V0d),
    #[deku(id = "14")]
    V0e(V0e),
    #[deku(id = "17")]
    V11(V11),
    #[deku(id_pat = "_")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb826Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb826Body::V07(v) => crate::rt::Dump::dump(v, o),
            Diag0xb826Body::V09V0aId9(v) => crate::rt::Dump::dump(v, o),
            Diag0xb826Body::V09V0aIda(v) => crate::rt::Dump::dump(v, o),
            Diag0xb826Body::V0d(v) => crate::rt::Dump::dump(v, o),
            Diag0xb826Body::V0e(v) => crate::rt::Dump::dump(v, o),
            Diag0xb826Body::V11(v) => crate::rt::Dump::dump(v, o),
            Diag0xb826Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb826 {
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
pub struct V07 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_1: Vec<u8>,
    pub total_combos: u16,
    pub start_index: u16,
    pub num_combos: u16,
    pub table_kind: u8,
    #[deku(count = "usize::try_from(*num_combos as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub combos: Vec<ComboH4E10>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V07 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_1\":");
        crate::rt::Dump::dump(&self.reserved_1, o);
        o.push_str(",\"total_combos\":");
        crate::rt::Dump::dump(&self.total_combos, o);
        o.push_str(",\"start_index\":");
        crate::rt::Dump::dump(&self.start_index, o);
        o.push_str(",\"num_combos\":");
        crate::rt::Dump::dump(&self.num_combos, o);
        o.push_str(",\"table_kind\":");
        crate::rt::Dump::dump(&self.table_kind, o);
        o.push_str(",\"combos\":");
        crate::rt::Dump::dump(&self.combos, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct V09V0a {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_1: Vec<u8>,
    pub total_combos: u16,
    pub start_index: u16,
    pub num_combos: u16,
    pub table_kind: u8,
    #[deku(count = "usize::try_from(*num_combos as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub combos: Vec<ComboH13E8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V09V0a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_1\":");
        crate::rt::Dump::dump(&self.reserved_1, o);
        o.push_str(",\"total_combos\":");
        crate::rt::Dump::dump(&self.total_combos, o);
        o.push_str(",\"start_index\":");
        crate::rt::Dump::dump(&self.start_index, o);
        o.push_str(",\"num_combos\":");
        crate::rt::Dump::dump(&self.num_combos, o);
        o.push_str(",\"table_kind\":");
        crate::rt::Dump::dump(&self.table_kind, o);
        o.push_str(",\"combos\":");
        crate::rt::Dump::dump(&self.combos, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct V0d {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_1: Vec<u8>,
    pub total_combos: u16,
    pub start_index: u16,
    pub num_combos: u16,
    pub table_kind: u8,
    #[deku(count = "usize::try_from(*num_combos as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub combos: Vec<ComboH13E8>,
    #[deku(count = "usize::try_from(*num_combos as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub trailer: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V0d {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_1\":");
        crate::rt::Dump::dump(&self.reserved_1, o);
        o.push_str(",\"total_combos\":");
        crate::rt::Dump::dump(&self.total_combos, o);
        o.push_str(",\"start_index\":");
        crate::rt::Dump::dump(&self.start_index, o);
        o.push_str(",\"num_combos\":");
        crate::rt::Dump::dump(&self.num_combos, o);
        o.push_str(",\"table_kind\":");
        crate::rt::Dump::dump(&self.table_kind, o);
        o.push_str(",\"combos\":");
        crate::rt::Dump::dump(&self.combos, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct V0e {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_1: Vec<u8>,
    pub total_combos: u16,
    pub start_index: u16,
    pub num_combos: u16,
    pub table_kind: u8,
    #[deku(count = "usize::try_from(*num_combos as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub combos: Vec<ComboH29E8>,
    #[deku(count = "usize::try_from(*num_combos as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub trailer: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V0e {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_1\":");
        crate::rt::Dump::dump(&self.reserved_1, o);
        o.push_str(",\"total_combos\":");
        crate::rt::Dump::dump(&self.total_combos, o);
        o.push_str(",\"start_index\":");
        crate::rt::Dump::dump(&self.start_index, o);
        o.push_str(",\"num_combos\":");
        crate::rt::Dump::dump(&self.num_combos, o);
        o.push_str(",\"table_kind\":");
        crate::rt::Dump::dump(&self.table_kind, o);
        o.push_str(",\"combos\":");
        crate::rt::Dump::dump(&self.combos, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct V11 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_1: Vec<u8>,
    pub total_combos: u16,
    pub start_index: u16,
    pub num_combos: u16,
    pub table_kind: u8,
    #[deku(count = "usize::try_from(*num_combos as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub combos: Vec<ComboH29E9>,
    #[deku(count = "usize::try_from(*num_combos as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub trailer: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V11 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_1\":");
        crate::rt::Dump::dump(&self.reserved_1, o);
        o.push_str(",\"total_combos\":");
        crate::rt::Dump::dump(&self.total_combos, o);
        o.push_str(",\"start_index\":");
        crate::rt::Dump::dump(&self.start_index, o);
        o.push_str(",\"num_combos\":");
        crate::rt::Dump::dump(&self.num_combos, o);
        o.push_str(",\"table_kind\":");
        crate::rt::Dump::dump(&self.table_kind, o);
        o.push_str(",\"combos\":");
        crate::rt::Dump::dump(&self.combos, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct ComboH4E10 {
    #[deku(bits = 3)]
    pub head0_hi3_raw: u8,
    #[deku(bits = 4)]
    pub num_bands: u8,
    #[deku(bits = 1)]
    pub head0_lo1_raw: bool,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub head_1_3_raw: Vec<u8>,
    #[deku(count = "usize::try_from(*num_bands as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub bands: Vec<BandE10>,
}

impl crate::rt::Dump for ComboH4E10 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head0_hi3_raw\":");
        crate::rt::Dump::dump(&self.head0_hi3_raw, o);
        o.push_str(",\"num_bands\":");
        crate::rt::Dump::dump(&self.num_bands, o);
        o.push_str(",\"head0_lo1_raw\":");
        crate::rt::Dump::dump(&self.head0_lo1_raw, o);
        o.push_str(",\"head_1_3_raw\":");
        crate::rt::Dump::dump(&self.head_1_3_raw, o);
        o.push_str(",\"bands\":");
        crate::rt::Dump::dump(&self.bands, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct ComboH13E8 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub head_0_2_raw: Vec<u8>,
    #[deku(bits = 1)]
    pub head3_hi1_raw: bool,
    #[deku(bits = 4)]
    pub num_bands: u8,
    #[deku(bits = 3)]
    pub head3_lo3_raw: u8,
    #[deku(count = "usize::try_from(9_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub head_4_12_raw: Vec<u8>,
    #[deku(count = "usize::try_from(*num_bands as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub bands: Vec<BandE8>,
}

impl crate::rt::Dump for ComboH13E8 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head_0_2_raw\":");
        crate::rt::Dump::dump(&self.head_0_2_raw, o);
        o.push_str(",\"head3_hi1_raw\":");
        crate::rt::Dump::dump(&self.head3_hi1_raw, o);
        o.push_str(",\"num_bands\":");
        crate::rt::Dump::dump(&self.num_bands, o);
        o.push_str(",\"head3_lo3_raw\":");
        crate::rt::Dump::dump(&self.head3_lo3_raw, o);
        o.push_str(",\"head_4_12_raw\":");
        crate::rt::Dump::dump(&self.head_4_12_raw, o);
        o.push_str(",\"bands\":");
        crate::rt::Dump::dump(&self.bands, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct ComboH29E8 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub head_0_2_raw: Vec<u8>,
    #[deku(bits = 1)]
    pub head3_hi1_raw: bool,
    #[deku(bits = 4)]
    pub num_bands: u8,
    #[deku(bits = 3)]
    pub head3_lo3_raw: u8,
    #[deku(count = "usize::try_from(25_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub head_4_28_raw: Vec<u8>,
    #[deku(count = "usize::try_from(*num_bands as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub bands: Vec<BandE8>,
}

impl crate::rt::Dump for ComboH29E8 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head_0_2_raw\":");
        crate::rt::Dump::dump(&self.head_0_2_raw, o);
        o.push_str(",\"head3_hi1_raw\":");
        crate::rt::Dump::dump(&self.head3_hi1_raw, o);
        o.push_str(",\"num_bands\":");
        crate::rt::Dump::dump(&self.num_bands, o);
        o.push_str(",\"head3_lo3_raw\":");
        crate::rt::Dump::dump(&self.head3_lo3_raw, o);
        o.push_str(",\"head_4_28_raw\":");
        crate::rt::Dump::dump(&self.head_4_28_raw, o);
        o.push_str(",\"bands\":");
        crate::rt::Dump::dump(&self.bands, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct ComboH29E9 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub head_0_2_raw: Vec<u8>,
    #[deku(bits = 1)]
    pub head3_hi1_raw: bool,
    #[deku(bits = 4)]
    pub num_bands: u8,
    #[deku(bits = 3)]
    pub head3_lo3_raw: u8,
    #[deku(count = "usize::try_from(25_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub head_4_28_raw: Vec<u8>,
    #[deku(count = "usize::try_from(*num_bands as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub bands: Vec<BandE9>,
}

impl crate::rt::Dump for ComboH29E9 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head_0_2_raw\":");
        crate::rt::Dump::dump(&self.head_0_2_raw, o);
        o.push_str(",\"head3_hi1_raw\":");
        crate::rt::Dump::dump(&self.head3_hi1_raw, o);
        o.push_str(",\"num_bands\":");
        crate::rt::Dump::dump(&self.num_bands, o);
        o.push_str(",\"head3_lo3_raw\":");
        crate::rt::Dump::dump(&self.head3_lo3_raw, o);
        o.push_str(",\"head_4_28_raw\":");
        crate::rt::Dump::dump(&self.head_4_28_raw, o);
        o.push_str(",\"bands\":");
        crate::rt::Dump::dump(&self.bands, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct BandE10 {
    pub band: u16,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entry_2_9_raw: Vec<u8>,
}

impl crate::rt::Dump for BandE10 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"band\":");
        crate::rt::Dump::dump(&self.band, o);
        o.push_str(",\"entry_2_9_raw\":");
        crate::rt::Dump::dump(&self.entry_2_9_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct BandE8 {
    pub band_lo: u8,
    #[deku(bits = 1)]
    pub entry1_b7_raw: bool,
    #[deku(bits = 5)]
    pub dl_bw_class: u8,
    #[deku(bits = 1)]
    pub is_nr: bool,
    #[deku(bits = 1)]
    pub band_hi: bool,
    #[deku(bits = 1)]
    pub entry2_b7_raw: bool,
    #[deku(bits = 1)]
    pub ul: bool,
    #[deku(bits = 6)]
    pub entry2_lo6_raw: u8,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entry_3_7_raw: Vec<u8>,
}

impl crate::rt::Dump for BandE8 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"band_lo\":");
        crate::rt::Dump::dump(&self.band_lo, o);
        o.push_str(",\"entry1_b7_raw\":");
        crate::rt::Dump::dump(&self.entry1_b7_raw, o);
        o.push_str(",\"dl_bw_class\":");
        crate::rt::Dump::dump(&self.dl_bw_class, o);
        o.push_str(",\"is_nr\":");
        crate::rt::Dump::dump(&self.is_nr, o);
        o.push_str(",\"band_hi\":");
        crate::rt::Dump::dump(&self.band_hi, o);
        o.push_str(",\"entry2_b7_raw\":");
        crate::rt::Dump::dump(&self.entry2_b7_raw, o);
        o.push_str(",\"ul\":");
        crate::rt::Dump::dump(&self.ul, o);
        o.push_str(",\"entry2_lo6_raw\":");
        crate::rt::Dump::dump(&self.entry2_lo6_raw, o);
        o.push_str(",\"entry_3_7_raw\":");
        crate::rt::Dump::dump(&self.entry_3_7_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct BandE9 {
    pub band_lo: u8,
    #[deku(bits = 1)]
    pub entry1_b7_raw: bool,
    #[deku(bits = 5)]
    pub dl_bw_class: u8,
    #[deku(bits = 1)]
    pub is_nr: bool,
    #[deku(bits = 1)]
    pub band_hi: bool,
    #[deku(bits = 1)]
    pub entry2_b7_raw: bool,
    #[deku(bits = 1)]
    pub ul: bool,
    #[deku(bits = 6)]
    pub entry2_lo6_raw: u8,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entry_3_8_raw: Vec<u8>,
}

impl crate::rt::Dump for BandE9 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"band_lo\":");
        crate::rt::Dump::dump(&self.band_lo, o);
        o.push_str(",\"entry1_b7_raw\":");
        crate::rt::Dump::dump(&self.entry1_b7_raw, o);
        o.push_str(",\"dl_bw_class\":");
        crate::rt::Dump::dump(&self.dl_bw_class, o);
        o.push_str(",\"is_nr\":");
        crate::rt::Dump::dump(&self.is_nr, o);
        o.push_str(",\"band_hi\":");
        crate::rt::Dump::dump(&self.band_hi, o);
        o.push_str(",\"entry2_b7_raw\":");
        crate::rt::Dump::dump(&self.entry2_b7_raw, o);
        o.push_str(",\"ul\":");
        crate::rt::Dump::dump(&self.ul, o);
        o.push_str(",\"entry2_lo6_raw\":");
        crate::rt::Dump::dump(&self.entry2_lo6_raw, o);
        o.push_str(",\"entry_3_8_raw\":");
        crate::rt::Dump::dump(&self.entry_3_8_raw, o);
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
