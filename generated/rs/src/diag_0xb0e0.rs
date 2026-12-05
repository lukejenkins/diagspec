// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb0e0.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb0e0, 0")]
pub struct Diag0xb0e0 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb0e0Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb0e0Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb0e0Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb0e0Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0e0Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb0e0 {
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
    pub rrc_rel: u8,
    pub rrc_ver_major: u8,
    pub rrc_ver_minor: u8,
    pub sec_b0: u8,
    #[deku(endian = "big")]
    pub nas_mac: u32,
    pub nas_seq: u8,
    #[deku(read_all)]
    pub inner_pdu: Vec<u8>,
}

impl V01 {
    pub fn sec_hdr_type(&self) -> i64 {
        ((self.sec_b0 as i64) >> 4_i64) & 15_i64
    }
    pub fn prot_disc(&self) -> i64 {
        (self.sec_b0 as i64) & 15_i64
    }
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_rel\":");
        crate::rt::Dump::dump(&self.rrc_rel, o);
        o.push_str(",\"rrc_ver_major\":");
        crate::rt::Dump::dump(&self.rrc_ver_major, o);
        o.push_str(",\"rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.rrc_ver_minor, o);
        o.push_str(",\"sec_b0\":");
        crate::rt::Dump::dump(&self.sec_b0, o);
        o.push_str(",\"nas_mac\":");
        crate::rt::Dump::dump(&self.nas_mac, o);
        o.push_str(",\"nas_seq\":");
        crate::rt::Dump::dump(&self.nas_seq, o);
        o.push_str(",\"inner_pdu\":");
        crate::rt::Dump::dump(&self.inner_pdu, o);
        o.push_str(",\"sec_hdr_type\":");
        crate::rt::Dump::dump(&self.sec_hdr_type(), o);
        o.push_str(",\"prot_disc\":");
        crate::rt::Dump::dump(&self.prot_disc(), o);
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
