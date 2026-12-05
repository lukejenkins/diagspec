// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_ver_0x1c.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct DiagVer0x1c {
    #[deku(magic = b"\x1c")]
    pub opcode: (),
    pub version: u16,
}

impl crate::rt::Dump for DiagVer0x1c {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push('}');
    }
}
