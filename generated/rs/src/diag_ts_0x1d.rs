// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_ts_0x1d.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagTs0x1d {
    #[deku(assert_eq = "[0x1d]")]
    pub opcode: [u8; 1],
    #[deku(endian = "little")]
    pub timestamp: u64,
}

impl crate::rt::Dump for DiagTs0x1d {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"timestamp\":");
        crate::rt::Dump::dump(&self.timestamp, o);
        o.push('}');
    }
}
