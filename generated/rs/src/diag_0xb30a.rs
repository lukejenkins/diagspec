// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb30a.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb30a, 0")]
pub struct Diag0xb30a {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb30aBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb30aBody {
    #[deku(id = "142")]
    V8e(V8e),
    #[deku(id = "143")]
    V8f(V8f),
    #[deku(id = "144")]
    V90(V90),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb30aBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb30aBody::V8e(v) => crate::rt::Dump::dump(v, o),
            Diag0xb30aBody::V8f(v) => crate::rt::Dump::dump(v, o),
            Diag0xb30aBody::V90(v) => crate::rt::Dump::dump(v, o),
            Diag0xb30aBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb30a {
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
pub struct V8e {
    pub record_counter: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub mid_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub timer_lo: u16,
    pub timer_hi: u8,
    pub timer_flags: u8,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub aux_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V8e {
    pub fn timer_xo24(&self) -> i64 {
        (self.timer_lo as i64) | ((self.timer_hi as i64) << 16_i64)
    }
}

impl crate::rt::Dump for V8e {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"record_counter\":");
        crate::rt::Dump::dump(&self.record_counter, o);
        o.push_str(",\"hdr_raw\":");
        crate::rt::Dump::dump(&self.hdr_raw, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"mid_raw\":");
        crate::rt::Dump::dump(&self.mid_raw, o);
        o.push_str(",\"timer_lo\":");
        crate::rt::Dump::dump(&self.timer_lo, o);
        o.push_str(",\"timer_hi\":");
        crate::rt::Dump::dump(&self.timer_hi, o);
        o.push_str(",\"timer_flags\":");
        crate::rt::Dump::dump(&self.timer_flags, o);
        o.push_str(",\"aux_raw\":");
        crate::rt::Dump::dump(&self.aux_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"timer_xo24\":");
        crate::rt::Dump::dump(&self.timer_xo24(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SfHead {
    pub record_counter: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(endian = "little")]
    pub sf_word: u16,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub mid_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub timer_lo: u16,
    pub timer_hi: u8,
    pub timer_flags: u8,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub aux_raw: Vec<u8>,
}

impl SfHead {
    pub fn timer_xo24(&self) -> i64 {
        (self.timer_lo as i64) | ((self.timer_hi as i64) << 16_i64)
    }
}

impl crate::rt::Dump for SfHead {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"record_counter\":");
        crate::rt::Dump::dump(&self.record_counter, o);
        o.push_str(",\"hdr_raw\":");
        crate::rt::Dump::dump(&self.hdr_raw, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"sf_word\":");
        crate::rt::Dump::dump(&self.sf_word, o);
        o.push_str(",\"mid_raw\":");
        crate::rt::Dump::dump(&self.mid_raw, o);
        o.push_str(",\"timer_lo\":");
        crate::rt::Dump::dump(&self.timer_lo, o);
        o.push_str(",\"timer_hi\":");
        crate::rt::Dump::dump(&self.timer_hi, o);
        o.push_str(",\"timer_flags\":");
        crate::rt::Dump::dump(&self.timer_flags, o);
        o.push_str(",\"aux_raw\":");
        crate::rt::Dump::dump(&self.aux_raw, o);
        o.push_str(",\"timer_xo24\":");
        crate::rt::Dump::dump(&self.timer_xo24(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V8f {
    pub head: SfHead,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V8f {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head\":");
        crate::rt::Dump::dump(&self.head, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V90 {
    pub head: SfHead,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
    #[deku(count = "usize::try_from(24_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_32: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V90 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"head\":");
        crate::rt::Dump::dump(&self.head, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"reserved_32\":");
        crate::rt::Dump::dump(&self.reserved_32, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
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
