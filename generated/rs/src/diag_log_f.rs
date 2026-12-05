// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_log_f.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct DiagLogF {
    #[deku(magic = b"\x10")]
    pub opcode: (),
    pub pending_msgs: u8,
    pub outer_len: u16,
    pub inner_len: u16,
    pub log_code: u16,
    pub ts64: u64,
    #[deku(read_all)]
    pub payload: Vec<u8>,
}

impl DiagLogF {
    pub fn declared_frame_len(&self) -> i64 {
        (self.outer_len as i64) + 4_i64
    }
    pub fn lengths_agree(&self) -> bool {
        (self.outer_len as i64) == (self.inner_len as i64)
    }
}

impl crate::rt::Dump for DiagLogF {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pending_msgs\":");
        crate::rt::Dump::dump(&self.pending_msgs, o);
        o.push_str(",\"outer_len\":");
        crate::rt::Dump::dump(&self.outer_len, o);
        o.push_str(",\"inner_len\":");
        crate::rt::Dump::dump(&self.inner_len, o);
        o.push_str(",\"log_code\":");
        crate::rt::Dump::dump(&self.log_code, o);
        o.push_str(",\"ts64\":");
        crate::rt::Dump::dump(&self.ts64, o);
        o.push_str(",\"payload\":");
        crate::rt::Dump::dump(&self.payload, o);
        o.push_str(",\"declared_frame_len\":");
        crate::rt::Dump::dump(&self.declared_frame_len(), o);
        o.push_str(",\"lengths_agree\":");
        crate::rt::Dump::dump(&self.lengths_agree(), o);
        o.push('}');
    }
}
