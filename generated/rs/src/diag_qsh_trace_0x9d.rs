// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_qsh_trace_0x9d.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagQshTrace0x9d {
    #[deku(assert_eq = "[0x9d]")]
    pub opcode: [u8; 1],
    pub subtype: u8,
    #[deku(endian = "little")]
    pub unknown_02: u16,
    #[deku(endian = "little")]
    pub unknown_04: u16,
    #[deku(endian = "little")]
    pub marker: u16,
    #[deku(endian = "little")]
    pub timestamp: u32,
    #[deku(endian = "little")]
    pub hash: u32,
    #[deku(read_all)]
    pub payload: Vec<u8>,
}

impl crate::rt::Dump for DiagQshTrace0x9d {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"subtype\":");
        crate::rt::Dump::dump(&self.subtype, o);
        o.push_str(",\"unknown_02\":");
        crate::rt::Dump::dump(&self.unknown_02, o);
        o.push_str(",\"unknown_04\":");
        crate::rt::Dump::dump(&self.unknown_04, o);
        o.push_str(",\"marker\":");
        crate::rt::Dump::dump(&self.marker, o);
        o.push_str(",\"timestamp\":");
        crate::rt::Dump::dump(&self.timestamp, o);
        o.push_str(",\"hash\":");
        crate::rt::Dump::dump(&self.hash, o);
        o.push_str(",\"payload\":");
        crate::rt::Dump::dump(&self.payload, o);
        o.push('}');
    }
}
