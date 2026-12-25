// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_multi_radio_0x98.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagMultiRadio0x98 {
    #[deku(assert_eq = "[0x98]")]
    pub opcode: [u8; 1],
    pub version: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pad: Vec<u8>,
    #[deku(endian = "little")]
    pub wrapper_id: u32,
    pub inner: InnerFrame,
}

impl crate::rt::Dump for DiagMultiRadio0x98 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"pad\":");
        crate::rt::Dump::dump(&self.pad, o);
        o.push_str(",\"wrapper_id\":");
        crate::rt::Dump::dump(&self.wrapper_id, o);
        o.push_str(",\"inner\":");
        crate::rt::Dump::dump(&self.inner, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct InnerFrame {
    pub opcode: u8,
    #[deku(read_all)]
    pub body: Vec<u8>,
}

impl crate::rt::Dump for InnerFrame {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"opcode\":");
        crate::rt::Dump::dump(&self.opcode, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

/// Kaitai enum `diag_opcode`: the field keeps its raw integer (profile: enum-ref).
pub mod diag_opcode {
    pub const LOG_F: i64 = 0x10;
    pub const EXT_MSG_F: i64 = 0x79;
    pub const QSR4_EXT_MSG_TERSE_F: i64 = 0x99;
    pub const QSH_TRACE_PAYLOAD_F: i64 = 0x9d;
    pub const SECURE_LOG_F: i64 = 0x9e;
}
