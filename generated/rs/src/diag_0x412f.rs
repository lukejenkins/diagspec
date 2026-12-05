// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x412f.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct Diag0x412f {
    pub channel_type: u8,
    pub radio_bearer: u8,
    pub length: u16,
    #[deku(count = "usize::try_from(*length as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub msg: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Diag0x412f {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"channel_type\":");
        crate::rt::Dump::dump(&self.channel_type, o);
        o.push_str(",\"radio_bearer\":");
        crate::rt::Dump::dump(&self.radio_bearer, o);
        o.push_str(",\"length\":");
        crate::rt::Dump::dump(&self.length, o);
        o.push_str(",\"msg\":");
        crate::rt::Dump::dump(&self.msg, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}
