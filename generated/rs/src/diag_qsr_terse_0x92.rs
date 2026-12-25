// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_qsr_terse_0x92.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagQsrTerse0x92 {
    #[deku(assert_eq = "[0x92]")]
    pub opcode: [u8; 1],
    pub reserved_01: u8,
    pub num_args: u8,
    pub drop_count: u8,
    pub format_marker: u8,
    #[deku(endian = "little")]
    pub timestamp: u32,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub descriptor_tail: Vec<u8>,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg_descriptor: Vec<u8>,
    #[deku(endian = "little")]
    pub hash: u32,
    #[deku(endian = "little", count = "usize::try_from(*num_args as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub args: Vec<u32>,
}

impl DiagQsrTerse0x92 {
    pub fn expected_body_len(&self) -> i64 {
        24_i64 + (4_i64 * (self.num_args as i64))
    }
}

impl crate::rt::Dump for DiagQsrTerse0x92 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved_01\":");
        crate::rt::Dump::dump(&self.reserved_01, o);
        o.push_str(",\"num_args\":");
        crate::rt::Dump::dump(&self.num_args, o);
        o.push_str(",\"drop_count\":");
        crate::rt::Dump::dump(&self.drop_count, o);
        o.push_str(",\"format_marker\":");
        crate::rt::Dump::dump(&self.format_marker, o);
        o.push_str(",\"timestamp\":");
        crate::rt::Dump::dump(&self.timestamp, o);
        o.push_str(",\"descriptor_tail\":");
        crate::rt::Dump::dump(&self.descriptor_tail, o);
        o.push_str(",\"msg_descriptor\":");
        crate::rt::Dump::dump(&self.msg_descriptor, o);
        o.push_str(",\"hash\":");
        crate::rt::Dump::dump(&self.hash, o);
        o.push_str(",\"args\":");
        crate::rt::Dump::dump(&self.args, o);
        o.push_str(",\"expected_body_len\":");
        crate::rt::Dump::dump(&self.expected_body_len(), o);
        o.push('}');
    }
}
