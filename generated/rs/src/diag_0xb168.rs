// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb168.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb168, 0")]
pub struct Diag0xb168 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb168Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb168Body {
    #[deku(id = "24")]
    V18(V18),
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb168Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb168Body::V18(v) => crate::rt::Dump::dump(v, o),
            Diag0xb168Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb168Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb168 {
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
pub struct V18 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub rar_word_raw: u32,
    #[deku(endian = "little")]
    pub rar_timing_raw: u16,
    #[deku(endian = "little")]
    pub timing_advance: u16,
}

impl V18 {
    pub fn rar_sfn(&self) -> i64 {
        (self.rar_timing_raw as i64) & 1023_i64
    }
    pub fn rar_subframe(&self) -> i64 {
        ((self.rar_timing_raw as i64) >> 12_i64) & 15_i64
    }
}

impl crate::rt::Dump for V18 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_raw\":");
        crate::rt::Dump::dump(&self.hdr_raw, o);
        o.push_str(",\"rar_word_raw\":");
        crate::rt::Dump::dump(&self.rar_word_raw, o);
        o.push_str(",\"rar_timing_raw\":");
        crate::rt::Dump::dump(&self.rar_timing_raw, o);
        o.push_str(",\"timing_advance\":");
        crate::rt::Dump::dump(&self.timing_advance, o);
        o.push_str(",\"rar_sfn\":");
        crate::rt::Dump::dump(&self.rar_sfn(), o);
        o.push_str(",\"rar_subframe\":");
        crate::rt::Dump::dump(&self.rar_subframe(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub rar_timing_raw: u16,
    #[deku(endian = "little")]
    pub timing_advance: u16,
    pub byte8_raw: u8,
    #[deku(endian = "little")]
    pub tc_rnti: u16,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
}

impl V01 {
    pub fn rar_sfn(&self) -> i64 {
        (self.rar_timing_raw as i64) & 1023_i64
    }
    pub fn rar_subframe(&self) -> i64 {
        ((self.rar_timing_raw as i64) >> 12_i64) & 15_i64
    }
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_raw\":");
        crate::rt::Dump::dump(&self.hdr_raw, o);
        o.push_str(",\"rar_timing_raw\":");
        crate::rt::Dump::dump(&self.rar_timing_raw, o);
        o.push_str(",\"timing_advance\":");
        crate::rt::Dump::dump(&self.timing_advance, o);
        o.push_str(",\"byte8_raw\":");
        crate::rt::Dump::dump(&self.byte8_raw, o);
        o.push_str(",\"tc_rnti\":");
        crate::rt::Dump::dump(&self.tc_rnti, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"rar_sfn\":");
        crate::rt::Dump::dump(&self.rar_sfn(), o);
        o.push_str(",\"rar_subframe\":");
        crate::rt::Dump::dump(&self.rar_subframe(), o);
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
