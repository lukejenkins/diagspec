// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/_smoke.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagSmoke {
    pub version: u8,
    #[deku(endian = "little")]
    pub count: u16,
    #[deku(count = "usize::try_from(*count as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub values: Vec<u8>,
}

impl crate::rt::Dump for DiagSmoke {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"count\":");
        crate::rt::Dump::dump(&self.count, o);
        o.push_str(",\"values\":");
        crate::rt::Dump::dump(&self.values, o);
        o.push('}');
    }
}
