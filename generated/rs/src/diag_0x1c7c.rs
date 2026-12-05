// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1c7c.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct Diag0x1c7c {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1c7cBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, id: i64", id = "id", endian = "endian")]
pub enum Diag0x1c7cBody {
    #[deku(id = "1")]
    V1(V1),
    #[deku(id = "2")]
    V2(V2),
    #[deku(id_pat = "_")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1c7cBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1c7cBody::V1(v) => crate::rt::Dump::dump(v, o),
            Diag0x1c7cBody::V2(v) => crate::rt::Dump::dump(v, o),
            Diag0x1c7cBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1c7c {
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
pub struct V1 {
    pub flag_high: u8,
    #[deku(count = "usize::try_from(99_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub ascii_window: Vec<u8>,
    #[deku(count = "usize::try_from(25_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_u32: Vec<u32>,
    pub tail_byte_201: u8,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"flag_high\":");
        crate::rt::Dump::dump(&self.flag_high, o);
        o.push_str(",\"ascii_window\":");
        crate::rt::Dump::dump(&self.ascii_window, o);
        o.push_str(",\"tail_u32\":");
        crate::rt::Dump::dump(&self.tail_u32, o);
        o.push_str(",\"tail_byte_201\":");
        crate::rt::Dump::dump(&self.tail_byte_201, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct V2 {
    pub n_entries: u8,
    #[deku(count = "usize::try_from(*n_entries as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub entries: Vec<V2Entry>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V2 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"n_entries\":");
        crate::rt::Dump::dump(&self.n_entries, o);
        o.push_str(",\"entries\":");
        crate::rt::Dump::dump(&self.entries, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct V2Entry {
    pub tag: u8,
    pub tag_version: u8,
    pub length: u8,
    #[deku(reader = "crate::rt::read_sized(deku::reader, usize::try_from(*length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, (deku::ctx::Endian::Little, (((*tag as i64) << 16_i64) | ((*tag_version as i64) << 8_i64)) | (*length as i64)))")]
    pub body: V2EntryBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian, id: i64", id = "id", endian = "endian")]
pub enum V2EntryBody {
    #[deku(id = "1310993")]
    Tag14V1(Tag14V1),
    #[deku(id = "2884407")]
    Tag2cV3(Tag2cV3),
    #[deku(id = "2228532")]
    Tag22V1(Tag22V1),
    #[deku(id = "373")]
    Tag00V1(Tag00V1),
    #[deku(id = "2949427")]
    Tag2dV1(Tag2dV1),
    #[deku(id = "2818360")]
    Tag2bV1(Tag2bV1),
    #[deku(id = "2556206")]
    Tag27V1(Tag27V1),
    #[deku(id = "1835345")]
    Tag1cV1(Tag1cV1),
    #[deku(id = "1900861")]
    Tag1dV1(Tag1dV1),
    #[deku(id = "3277103")]
    Tag32V1(Tag32V1),
    #[deku(id = "327985")]
    Tag05V1(Tag05V1),
    #[deku(id = "721195")]
    Tag0bV1(Tag0bV1),
    #[deku(id = "786728")]
    Tag0cV1(Tag0cV1),
    #[deku(id = "3146311")]
    Tag30V2(Tag30V2),
    #[deku(id = "1507622")]
    Tag17V1(Tag17V1),
    #[deku(id = "917832")]
    Tag0eV1(Tag0eV1),
    #[deku(id = "1048875")]
    Tag10V1(Tag10V1),
    #[deku(id_pat = "_")]
    RawBody(RawBody),
}

impl crate::rt::Dump for V2EntryBody {
    fn dump(&self, o: &mut String) {
        match self {
            V2EntryBody::Tag14V1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag2cV3(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag22V1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag00V1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag2dV1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag2bV1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag27V1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag1cV1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag1dV1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag32V1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag05V1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag0bV1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag0cV1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag30V2(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag17V1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag0eV1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::Tag10V1(v) => crate::rt::Dump::dump(v, o),
            V2EntryBody::RawBody(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V2Entry {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"tag\":");
        crate::rt::Dump::dump(&self.tag, o);
        o.push_str(",\"tag_version\":");
        crate::rt::Dump::dump(&self.tag_version, o);
        o.push_str(",\"length\":");
        crate::rt::Dump::dump(&self.length, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct RawBody {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for RawBody {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag14V1 {
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_0: Vec<u8>,
    pub vendor_tag_lo: u8,
    pub vendor_tag_hi: u8,
    pub vendor_flag: u8,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_9: Vec<u8>,
    pub vendor_flag2: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_14: Vec<u8>,
}

impl crate::rt::Dump for Tag14V1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_0\":");
        crate::rt::Dump::dump(&self.raw_0, o);
        o.push_str(",\"vendor_tag_lo\":");
        crate::rt::Dump::dump(&self.vendor_tag_lo, o);
        o.push_str(",\"vendor_tag_hi\":");
        crate::rt::Dump::dump(&self.vendor_tag_hi, o);
        o.push_str(",\"vendor_flag\":");
        crate::rt::Dump::dump(&self.vendor_flag, o);
        o.push_str(",\"raw_9\":");
        crate::rt::Dump::dump(&self.raw_9, o);
        o.push_str(",\"vendor_flag2\":");
        crate::rt::Dump::dump(&self.vendor_flag2, o);
        o.push_str(",\"raw_14\":");
        crate::rt::Dump::dump(&self.raw_14, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag2cV3 {
    pub state_flag_a: u8,
    #[deku(count = "usize::try_from(54_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_1: Vec<u8>,
}

impl crate::rt::Dump for Tag2cV3 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"state_flag_a\":");
        crate::rt::Dump::dump(&self.state_flag_a, o);
        o.push_str(",\"raw_1\":");
        crate::rt::Dump::dump(&self.raw_1, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag22V1 {
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_0: Vec<u8>,
    pub state_flag_b: u8,
    #[deku(count = "usize::try_from(45_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_7: Vec<u8>,
}

impl crate::rt::Dump for Tag22V1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_0\":");
        crate::rt::Dump::dump(&self.raw_0, o);
        o.push_str(",\"state_flag_b\":");
        crate::rt::Dump::dump(&self.state_flag_b, o);
        o.push_str(",\"raw_7\":");
        crate::rt::Dump::dump(&self.raw_7, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag00V1 {
    #[deku(count = "usize::try_from(24_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_0: Vec<u8>,
    pub clock_vendor: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_28: Vec<u8>,
    pub vendor_byte: u8,
    #[deku(count = "usize::try_from(84_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_33: Vec<u8>,
}

impl crate::rt::Dump for Tag00V1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_0\":");
        crate::rt::Dump::dump(&self.raw_0, o);
        o.push_str(",\"clock_vendor\":");
        crate::rt::Dump::dump(&self.clock_vendor, o);
        o.push_str(",\"raw_28\":");
        crate::rt::Dump::dump(&self.raw_28, o);
        o.push_str(",\"vendor_byte\":");
        crate::rt::Dump::dump(&self.vendor_byte, o);
        o.push_str(",\"raw_33\":");
        crate::rt::Dump::dump(&self.raw_33, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag2dV1 {
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_0: Vec<u8>,
    pub clock_eng_a: u32,
    #[deku(count = "usize::try_from(45_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_6: Vec<u8>,
}

impl crate::rt::Dump for Tag2dV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_0\":");
        crate::rt::Dump::dump(&self.raw_0, o);
        o.push_str(",\"clock_eng_a\":");
        crate::rt::Dump::dump(&self.clock_eng_a, o);
        o.push_str(",\"raw_6\":");
        crate::rt::Dump::dump(&self.raw_6, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag2bV1 {
    pub clock_eng_b: u32,
    #[deku(count = "usize::try_from(52_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_4: Vec<u8>,
}

impl crate::rt::Dump for Tag2bV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"clock_eng_b\":");
        crate::rt::Dump::dump(&self.clock_eng_b, o);
        o.push_str(",\"raw_4\":");
        crate::rt::Dump::dump(&self.raw_4, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag27V1 {
    pub clock_eng: u32,
    #[deku(count = "usize::try_from(13_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_4: Vec<u8>,
    pub vendor_byte: u8,
    #[deku(count = "usize::try_from(28_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_18: Vec<u8>,
}

impl crate::rt::Dump for Tag27V1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"clock_eng\":");
        crate::rt::Dump::dump(&self.clock_eng, o);
        o.push_str(",\"raw_4\":");
        crate::rt::Dump::dump(&self.raw_4, o);
        o.push_str(",\"vendor_byte\":");
        crate::rt::Dump::dump(&self.vendor_byte, o);
        o.push_str(",\"raw_18\":");
        crate::rt::Dump::dump(&self.raw_18, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag1cV1 {
    #[deku(count = "usize::try_from(76_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_0: Vec<u8>,
    pub clock_lead: u8,
    pub engine_clock: u32,
}

impl crate::rt::Dump for Tag1cV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_0\":");
        crate::rt::Dump::dump(&self.raw_0, o);
        o.push_str(",\"clock_lead\":");
        crate::rt::Dump::dump(&self.clock_lead, o);
        o.push_str(",\"engine_clock\":");
        crate::rt::Dump::dump(&self.engine_clock, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag1dV1 {
    #[deku(count = "usize::try_from(56_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_0: Vec<u8>,
    pub clock_lead: u8,
    pub engine_clock: u32,
}

impl crate::rt::Dump for Tag1dV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_0\":");
        crate::rt::Dump::dump(&self.raw_0, o);
        o.push_str(",\"clock_lead\":");
        crate::rt::Dump::dump(&self.clock_lead, o);
        o.push_str(",\"engine_clock\":");
        crate::rt::Dump::dump(&self.engine_clock, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag32V1 {
    #[deku(count = "usize::try_from(40_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_0: Vec<u8>,
    pub clock_lead: u8,
    pub engine_clock: u32,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_45: Vec<u8>,
}

impl crate::rt::Dump for Tag32V1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_0\":");
        crate::rt::Dump::dump(&self.raw_0, o);
        o.push_str(",\"clock_lead\":");
        crate::rt::Dump::dump(&self.clock_lead, o);
        o.push_str(",\"engine_clock\":");
        crate::rt::Dump::dump(&self.engine_clock, o);
        o.push_str(",\"raw_45\":");
        crate::rt::Dump::dump(&self.raw_45, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag05V1 {
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_0: Vec<u8>,
    pub engine_clock: u32,
    #[deku(count = "usize::try_from(43_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_6: Vec<u8>,
}

impl crate::rt::Dump for Tag05V1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_0\":");
        crate::rt::Dump::dump(&self.raw_0, o);
        o.push_str(",\"engine_clock\":");
        crate::rt::Dump::dump(&self.engine_clock, o);
        o.push_str(",\"raw_6\":");
        crate::rt::Dump::dump(&self.raw_6, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag0bV1 {
    pub record_seq: u32,
    #[deku(count = "usize::try_from(39_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_4: Vec<u8>,
}

impl crate::rt::Dump for Tag0bV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"record_seq\":");
        crate::rt::Dump::dump(&self.record_seq, o);
        o.push_str(",\"raw_4\":");
        crate::rt::Dump::dump(&self.raw_4, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag0cV1 {
    pub record_seq: u32,
    #[deku(count = "usize::try_from(36_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_4: Vec<u8>,
}

impl crate::rt::Dump for Tag0cV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"record_seq\":");
        crate::rt::Dump::dump(&self.record_seq, o);
        o.push_str(",\"raw_4\":");
        crate::rt::Dump::dump(&self.raw_4, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag30V2 {
    pub record_seq: u32,
    #[deku(count = "usize::try_from(67_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_4: Vec<u8>,
}

impl crate::rt::Dump for Tag30V2 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"record_seq\":");
        crate::rt::Dump::dump(&self.record_seq, o);
        o.push_str(",\"raw_4\":");
        crate::rt::Dump::dump(&self.raw_4, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag17V1 {
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_0: Vec<u8>,
    pub record_seq: u32,
    #[deku(count = "usize::try_from(32_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_6: Vec<u8>,
}

impl crate::rt::Dump for Tag17V1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_0\":");
        crate::rt::Dump::dump(&self.raw_0, o);
        o.push_str(",\"record_seq\":");
        crate::rt::Dump::dump(&self.record_seq, o);
        o.push_str(",\"raw_6\":");
        crate::rt::Dump::dump(&self.raw_6, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag0eV1 {
    pub seq_counter: u32,
    pub seq_counter_paired: u32,
    #[deku(count = "usize::try_from(9_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_8: Vec<u8>,
    pub counter_c: u32,
    #[deku(count = "usize::try_from(51_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_21: Vec<u8>,
}

impl crate::rt::Dump for Tag0eV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"seq_counter\":");
        crate::rt::Dump::dump(&self.seq_counter, o);
        o.push_str(",\"seq_counter_paired\":");
        crate::rt::Dump::dump(&self.seq_counter_paired, o);
        o.push_str(",\"raw_8\":");
        crate::rt::Dump::dump(&self.raw_8, o);
        o.push_str(",\"counter_c\":");
        crate::rt::Dump::dump(&self.counter_c, o);
        o.push_str(",\"raw_21\":");
        crate::rt::Dump::dump(&self.raw_21, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(ctx = "endian: deku::ctx::Endian", endian = "endian")]
pub struct Tag10V1 {
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub vendor_signature: Vec<u8>,
    pub fine_clock: u32,
    #[deku(count = "usize::try_from(37_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_6: Vec<u8>,
}

impl crate::rt::Dump for Tag10V1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"vendor_signature\":");
        crate::rt::Dump::dump(&self.vendor_signature, o);
        o.push_str(",\"fine_clock\":");
        crate::rt::Dump::dump(&self.fine_clock, o);
        o.push_str(",\"raw_6\":");
        crate::rt::Dump::dump(&self.raw_6, o);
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
