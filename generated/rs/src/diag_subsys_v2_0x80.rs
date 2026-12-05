// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_subsys_v2_0x80.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagSubsysV20x80 {
    #[deku(assert_eq = "[0x80]")]
    pub opcode: [u8; 1],
    pub subsystem: u8,
    pub command: u8,
    pub version: u8,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub unknown_04: Vec<u8>,
    #[deku(endian = "little")]
    pub counter: u16,
    #[deku(endian = "little")]
    pub format_id: u16,
    #[deku(endian = "little")]
    pub record_type: u16,
    #[deku(endian = "little")]
    pub handle: u16,
    #[deku(endian = "little")]
    pub file_offset: u32,
    #[deku(endian = "little")]
    pub read_len: u16,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub unknown_18: Vec<u8>,
    #[deku(count = "usize::try_from(*read_len as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub payload: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl DiagSubsysV20x80 {
    pub fn sequence(&self) -> i64 {
        (self.counter as i64) & 32767_i64
    }
    pub fn more_data(&self) -> bool {
        ((self.counter as i64) & 32768_i64) != 0_i64
    }
}

impl crate::rt::Dump for DiagSubsysV20x80 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"subsystem\":");
        crate::rt::Dump::dump(&self.subsystem, o);
        o.push_str(",\"command\":");
        crate::rt::Dump::dump(&self.command, o);
        o.push_str(",\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"unknown_04\":");
        crate::rt::Dump::dump(&self.unknown_04, o);
        o.push_str(",\"counter\":");
        crate::rt::Dump::dump(&self.counter, o);
        o.push_str(",\"format_id\":");
        crate::rt::Dump::dump(&self.format_id, o);
        o.push_str(",\"record_type\":");
        crate::rt::Dump::dump(&self.record_type, o);
        o.push_str(",\"handle\":");
        crate::rt::Dump::dump(&self.handle, o);
        o.push_str(",\"file_offset\":");
        crate::rt::Dump::dump(&self.file_offset, o);
        o.push_str(",\"read_len\":");
        crate::rt::Dump::dump(&self.read_len, o);
        o.push_str(",\"unknown_18\":");
        crate::rt::Dump::dump(&self.unknown_18, o);
        o.push_str(",\"payload\":");
        crate::rt::Dump::dump(&self.payload, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"sequence\":");
        crate::rt::Dump::dump(&self.sequence(), o);
        o.push_str(",\"more_data\":");
        crate::rt::Dump::dump(&self.more_data(), o);
        o.push('}');
    }
}
