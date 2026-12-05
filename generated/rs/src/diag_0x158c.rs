// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x158c.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x158c, 0")]
pub struct Diag0x158c {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x158cBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x158cBody {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x158cBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x158cBody::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0x158cBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x158c {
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
    pub sub_version: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved0: Vec<u8>,
    pub seq_num: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved1: Vec<u8>,
    #[deku(endian = "little")]
    pub metric_a: i32,
    #[deku(endian = "little")]
    pub metric_b: i32,
    #[deku(endian = "little")]
    pub metric_c: u32,
    #[deku(endian = "little")]
    pub metric_d: u32,
    #[deku(count = "usize::try_from(16_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved2: Vec<u8>,
    pub flags: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved3a: Vec<u8>,
    pub aux_b45_raw: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved3b: Vec<u8>,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sub_version\":");
        crate::rt::Dump::dump(&self.sub_version, o);
        o.push_str(",\"reserved0\":");
        crate::rt::Dump::dump(&self.reserved0, o);
        o.push_str(",\"seq_num\":");
        crate::rt::Dump::dump(&self.seq_num, o);
        o.push_str(",\"reserved1\":");
        crate::rt::Dump::dump(&self.reserved1, o);
        o.push_str(",\"metric_a\":");
        crate::rt::Dump::dump(&self.metric_a, o);
        o.push_str(",\"metric_b\":");
        crate::rt::Dump::dump(&self.metric_b, o);
        o.push_str(",\"metric_c\":");
        crate::rt::Dump::dump(&self.metric_c, o);
        o.push_str(",\"metric_d\":");
        crate::rt::Dump::dump(&self.metric_d, o);
        o.push_str(",\"reserved2\":");
        crate::rt::Dump::dump(&self.reserved2, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"reserved3a\":");
        crate::rt::Dump::dump(&self.reserved3a, o);
        o.push_str(",\"aux_b45_raw\":");
        crate::rt::Dump::dump(&self.aux_b45_raw, o);
        o.push_str(",\"reserved3b\":");
        crate::rt::Dump::dump(&self.reserved3b, o);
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
