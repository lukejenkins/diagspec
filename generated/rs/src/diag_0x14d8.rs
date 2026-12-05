// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x14d8.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x14d8, 0")]
pub struct Diag0x14d8 {
    #[deku(endian = "little")]
    pub fix_type: u32,
    #[deku(endian = "little")]
    pub engine_state: u32,
    #[deku(endian = "little")]
    pub num_engines: u32,
    #[deku(endian = "little")]
    pub field_3_u32: u32,
    #[deku(endian = "little")]
    pub fix_flags: u32,
    #[deku(read_all)]
    pub reserved_tail: Vec<u8>,
}

impl crate::rt::Dump for Diag0x14d8 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"fix_type\":");
        crate::rt::Dump::dump(&self.fix_type, o);
        o.push_str(",\"engine_state\":");
        crate::rt::Dump::dump(&self.engine_state, o);
        o.push_str(",\"num_engines\":");
        crate::rt::Dump::dump(&self.num_engines, o);
        o.push_str(",\"field_3_u32\":");
        crate::rt::Dump::dump(&self.field_3_u32, o);
        o.push_str(",\"fix_flags\":");
        crate::rt::Dump::dump(&self.fix_flags, o);
        o.push_str(",\"reserved_tail\":");
        crate::rt::Dump::dump(&self.reserved_tail, o);
        o.push('}');
    }
}
