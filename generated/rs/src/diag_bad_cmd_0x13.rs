// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_bad_cmd_0x13.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagBadCmd0x13 {
    #[deku(assert_eq = "[0x13]")]
    pub opcode: [u8; 1],
    pub rejected_opcode: u8,
    #[deku(read_all)]
    pub rejected_body: Vec<u8>,
}

impl crate::rt::Dump for DiagBadCmd0x13 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rejected_opcode\":");
        crate::rt::Dump::dump(&self.rejected_opcode, o);
        o.push_str(",\"rejected_body\":");
        crate::rt::Dump::dump(&self.rejected_body, o);
        o.push('}');
    }
}
