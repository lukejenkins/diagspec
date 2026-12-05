// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_qsr4_terse_0x99.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagQsr4Terse0x99 {
    #[deku(assert_eq = "[0x99]")]
    pub opcode: [u8; 1],
    pub ts_type: u8,
    pub num_size_args: u8,
    pub drop_count: u8,
    #[deku(endian = "little")]
    pub timestamp: u64,
    #[deku(endian = "little")]
    pub hash: u32,
    #[deku(endian = "little")]
    pub unknown_11: u16,
    #[deku(count = "usize::try_from(((*num_size_args as i64) & 15_i64) * (((*num_size_args as i64) >> 4_i64) & 15_i64)).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub arg_bytes: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl DiagQsr4Terse0x99 {
    pub fn arg_count(&self) -> i64 {
        (self.num_size_args as i64) & 15_i64
    }
    pub fn arg_size(&self) -> i64 {
        ((self.num_size_args as i64) >> 4_i64) & 15_i64
    }
}

impl crate::rt::Dump for DiagQsr4Terse0x99 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ts_type\":");
        crate::rt::Dump::dump(&self.ts_type, o);
        o.push_str(",\"num_size_args\":");
        crate::rt::Dump::dump(&self.num_size_args, o);
        o.push_str(",\"drop_count\":");
        crate::rt::Dump::dump(&self.drop_count, o);
        o.push_str(",\"timestamp\":");
        crate::rt::Dump::dump(&self.timestamp, o);
        o.push_str(",\"hash\":");
        crate::rt::Dump::dump(&self.hash, o);
        o.push_str(",\"unknown_11\":");
        crate::rt::Dump::dump(&self.unknown_11, o);
        o.push_str(",\"arg_bytes\":");
        crate::rt::Dump::dump(&self.arg_bytes, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"arg_count\":");
        crate::rt::Dump::dump(&self.arg_count(), o);
        o.push_str(",\"arg_size\":");
        crate::rt::Dump::dump(&self.arg_size(), o);
        o.push('}');
    }
}
