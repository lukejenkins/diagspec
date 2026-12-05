// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_ext_msg_0x79.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagExtMsg0x79 {
    #[deku(assert_eq = "[0x79]")]
    pub opcode: [u8; 1],
    pub ts_type: u8,
    pub num_args: u8,
    pub drop_count: u8,
    #[deku(endian = "little")]
    pub timestamp: u64,
    #[deku(endian = "little")]
    pub line: u16,
    #[deku(endian = "little")]
    pub ss_id: u16,
    #[deku(endian = "little")]
    pub ss_mask: u32,
    #[deku(endian = "little", count = "usize::try_from(*num_args as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub args: Vec<u32>,
    #[deku(reader = "crate::rt::text(crate::rt::read_strz(deku::reader)?, true)", writer = "crate::rt::write_strz(deku::writer, format_string)")]
    pub format_string: Vec<u8>,
    #[deku(reader = "crate::rt::text(crate::rt::read_strz(deku::reader)?, true)", writer = "crate::rt::write_strz(deku::writer, source_file)")]
    pub source_file: Vec<u8>,
}

impl crate::rt::Dump for DiagExtMsg0x79 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ts_type\":");
        crate::rt::Dump::dump(&self.ts_type, o);
        o.push_str(",\"num_args\":");
        crate::rt::Dump::dump(&self.num_args, o);
        o.push_str(",\"drop_count\":");
        crate::rt::Dump::dump(&self.drop_count, o);
        o.push_str(",\"timestamp\":");
        crate::rt::Dump::dump(&self.timestamp, o);
        o.push_str(",\"line\":");
        crate::rt::Dump::dump(&self.line, o);
        o.push_str(",\"ss_id\":");
        crate::rt::Dump::dump(&self.ss_id, o);
        o.push_str(",\"ss_mask\":");
        crate::rt::Dump::dump(&self.ss_mask, o);
        o.push_str(",\"args\":");
        crate::rt::Dump::dump(&self.args, o);
        o.push_str(",\"format_string\":");
        crate::rt::Dump::dump(&self.format_string, o);
        o.push_str(",\"source_file\":");
        crate::rt::Dump::dump(&self.source_file, o);
        o.push('}');
    }
}
