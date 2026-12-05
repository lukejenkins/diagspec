// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb133.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb133, 0")]
pub struct Diag0xb133 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb133Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb133Body {
    #[deku(id = "121")]
    V79Va1Id79(V79Va1),
    #[deku(id = "161")]
    V79Va1Ida1(V79Va1),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb133Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb133Body::V79Va1Id79(v) => crate::rt::Dump::dump(v, o),
            Diag0xb133Body::V79Va1Ida1(v) => crate::rt::Dump::dump(v, o),
            Diag0xb133Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb133 {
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
pub struct V79Va1 {
    pub hdr_b1: u8,
    pub hdr_b2: u8,
    pub hdr_b3: u8,
    pub status: u8,
    pub accum_count: u8,
    #[deku(endian = "little")]
    pub word6: u16,
    #[deku(endian = "little")]
    pub acc_a_lo: u32,
    #[deku(endian = "little")]
    pub acc_a_hi: u16,
    #[deku(endian = "little")]
    pub s16_14: i16,
    #[deku(endian = "little")]
    pub acc_b_lo: u32,
    #[deku(endian = "little")]
    pub acc_b_hi: u16,
    #[deku(endian = "little")]
    pub word22: u16,
    #[deku(endian = "little")]
    pub acc_xcorr_lo: u32,
    #[deku(endian = "little")]
    pub acc_xcorr_hi: u16,
    #[deku(endian = "little")]
    pub tail: u16,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V79Va1 {
    pub fn subframe(&self) -> i64 {
        (self.hdr_b1 as i64) & 15_i64
    }
    pub fn sfn(&self) -> i64 {
        (((self.hdr_b2 as i64) & 63_i64) << 4_i64) | ((self.hdr_b1 as i64) >> 4_i64)
    }
    pub fn hdr_bits22_29(&self) -> i64 {
        (((self.hdr_b3 as i64) & 63_i64) << 2_i64) | ((self.hdr_b2 as i64) >> 6_i64)
    }
    pub fn carrier_idx(&self) -> i64 {
        (self.hdr_b3 as i64) >> 6_i64
    }
}

impl crate::rt::Dump for V79Va1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_b2\":");
        crate::rt::Dump::dump(&self.hdr_b2, o);
        o.push_str(",\"hdr_b3\":");
        crate::rt::Dump::dump(&self.hdr_b3, o);
        o.push_str(",\"status\":");
        crate::rt::Dump::dump(&self.status, o);
        o.push_str(",\"accum_count\":");
        crate::rt::Dump::dump(&self.accum_count, o);
        o.push_str(",\"word6\":");
        crate::rt::Dump::dump(&self.word6, o);
        o.push_str(",\"acc_a_lo\":");
        crate::rt::Dump::dump(&self.acc_a_lo, o);
        o.push_str(",\"acc_a_hi\":");
        crate::rt::Dump::dump(&self.acc_a_hi, o);
        o.push_str(",\"s16_14\":");
        crate::rt::Dump::dump(&self.s16_14, o);
        o.push_str(",\"acc_b_lo\":");
        crate::rt::Dump::dump(&self.acc_b_lo, o);
        o.push_str(",\"acc_b_hi\":");
        crate::rt::Dump::dump(&self.acc_b_hi, o);
        o.push_str(",\"word22\":");
        crate::rt::Dump::dump(&self.word22, o);
        o.push_str(",\"acc_xcorr_lo\":");
        crate::rt::Dump::dump(&self.acc_xcorr_lo, o);
        o.push_str(",\"acc_xcorr_hi\":");
        crate::rt::Dump::dump(&self.acc_xcorr_hi, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"hdr_bits22_29\":");
        crate::rt::Dump::dump(&self.hdr_bits22_29(), o);
        o.push_str(",\"carrier_idx\":");
        crate::rt::Dump::dump(&self.carrier_idx(), o);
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
