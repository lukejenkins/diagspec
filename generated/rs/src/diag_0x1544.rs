// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1544.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1544, 0")]
pub struct Diag0x1544 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1544Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1544Body {
    #[deku(id = "2")]
    V02(V02),
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1544Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1544Body::V02(v) => crate::rt::Dump::dump(v, o),
            Diag0x1544Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0x1544Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1544 {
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
pub struct V02 {
    pub sub_type: u8,
    pub sequence_counter: u8,
    pub flags: u8,
    pub num_constellations: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_a: Vec<u8>,
    pub format_type: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_b: Vec<u8>,
    #[deku(endian = "little")]
    pub constellation_mask: u16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_c: Vec<u8>,
    #[deku(endian = "little")]
    pub ref_value: u32,
    #[deku(endian = "little")]
    pub counter2: u32,
    #[deku(endian = "little")]
    pub body_len: u16,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_d: Vec<u8>,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_e: Vec<u8>,
    #[deku(cond = "(*body_len as i64) >= 1_i64")]
    pub body_tag_raw: Option<u8>,
    #[deku(endian = "little", cond = "(*body_len as i64) >= 3_i64")]
    pub body_word1: Option<u16>,
    #[deku(count = "usize::try_from((*body_len as i64) - 3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", cond = "(*body_len as i64) >= 3_i64")]
    pub body_rest: Option<Vec<u8>>,
    #[deku(count = "usize::try_from((*body_len as i64) - 1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", cond = "(*body_len as i64) == 2_i64")]
    pub body_short_tail: Option<Vec<u8>>,
}

impl crate::rt::Dump for V02 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sub_type\":");
        crate::rt::Dump::dump(&self.sub_type, o);
        o.push_str(",\"sequence_counter\":");
        crate::rt::Dump::dump(&self.sequence_counter, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"num_constellations\":");
        crate::rt::Dump::dump(&self.num_constellations, o);
        o.push_str(",\"reserved_a\":");
        crate::rt::Dump::dump(&self.reserved_a, o);
        o.push_str(",\"format_type\":");
        crate::rt::Dump::dump(&self.format_type, o);
        o.push_str(",\"reserved_b\":");
        crate::rt::Dump::dump(&self.reserved_b, o);
        o.push_str(",\"constellation_mask\":");
        crate::rt::Dump::dump(&self.constellation_mask, o);
        o.push_str(",\"reserved_c\":");
        crate::rt::Dump::dump(&self.reserved_c, o);
        o.push_str(",\"ref_value\":");
        crate::rt::Dump::dump(&self.ref_value, o);
        o.push_str(",\"counter2\":");
        crate::rt::Dump::dump(&self.counter2, o);
        o.push_str(",\"body_len\":");
        crate::rt::Dump::dump(&self.body_len, o);
        o.push_str(",\"reserved_d\":");
        crate::rt::Dump::dump(&self.reserved_d, o);
        o.push_str(",\"reserved_e\":");
        crate::rt::Dump::dump(&self.reserved_e, o);
        o.push_str(",\"body_tag_raw\":");
        crate::rt::Dump::dump(&self.body_tag_raw, o);
        o.push_str(",\"body_word1\":");
        crate::rt::Dump::dump(&self.body_word1, o);
        o.push_str(",\"body_rest\":");
        crate::rt::Dump::dump(&self.body_rest, o);
        o.push_str(",\"body_short_tail\":");
        crate::rt::Dump::dump(&self.body_short_tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01 {
    pub client_event_raw: u8,
    #[deku(endian = "little")]
    pub num_constellations: u32,
    #[deku(endian = "little")]
    pub format_type: u32,
    #[deku(endian = "little")]
    pub constellation_mask: u32,
    #[deku(endian = "little")]
    pub ref_value: u32,
    #[deku(endian = "little")]
    pub open_client_count: u32,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"client_event_raw\":");
        crate::rt::Dump::dump(&self.client_event_raw, o);
        o.push_str(",\"num_constellations\":");
        crate::rt::Dump::dump(&self.num_constellations, o);
        o.push_str(",\"format_type\":");
        crate::rt::Dump::dump(&self.format_type, o);
        o.push_str(",\"constellation_mask\":");
        crate::rt::Dump::dump(&self.constellation_mask, o);
        o.push_str(",\"ref_value\":");
        crate::rt::Dump::dump(&self.ref_value, o);
        o.push_str(",\"open_client_count\":");
        crate::rt::Dump::dump(&self.open_client_count, o);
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
