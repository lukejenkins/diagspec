// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1d36.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1d36, 0")]
pub struct Diag0x1d36 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1d36Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1d36Body {
    #[deku(id = "0")]
    V00(V00),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1d36Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1d36Body::V00(v) => crate::rt::Dump::dump(v, o),
            Diag0x1d36Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1d36 {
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
pub struct V00 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_1: Vec<u8>,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(endian = "little")]
    pub status_word: u32,
    #[deku(endian = "little")]
    pub word_12: u32,
    pub stream_id: u8,
    pub bearer_uid: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_18: Vec<u8>,
    #[deku(endian = "little")]
    pub pkts_0: u64,
    #[deku(endian = "little")]
    pub pkts_1: u64,
    #[deku(endian = "little")]
    pub bytes_0: u64,
    #[deku(endian = "little")]
    pub bytes_1: u64,
    #[deku(count = "usize::try_from(92_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V00 {
    pub fn valid_mask(&self) -> i64 {
        (self.status_word as i64) & 255_i64
    }
}

impl crate::rt::Dump for V00 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_1\":");
        crate::rt::Dump::dump(&self.reserved_1, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"status_word\":");
        crate::rt::Dump::dump(&self.status_word, o);
        o.push_str(",\"word_12\":");
        crate::rt::Dump::dump(&self.word_12, o);
        o.push_str(",\"stream_id\":");
        crate::rt::Dump::dump(&self.stream_id, o);
        o.push_str(",\"bearer_uid\":");
        crate::rt::Dump::dump(&self.bearer_uid, o);
        o.push_str(",\"reserved_18\":");
        crate::rt::Dump::dump(&self.reserved_18, o);
        o.push_str(",\"pkts_0\":");
        crate::rt::Dump::dump(&self.pkts_0, o);
        o.push_str(",\"pkts_1\":");
        crate::rt::Dump::dump(&self.pkts_1, o);
        o.push_str(",\"bytes_0\":");
        crate::rt::Dump::dump(&self.bytes_0, o);
        o.push_str(",\"bytes_1\":");
        crate::rt::Dump::dump(&self.bytes_1, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"valid_mask\":");
        crate::rt::Dump::dump(&self.valid_mask(), o);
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
