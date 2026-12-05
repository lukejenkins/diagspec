// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_ext_build_id_0x7c.ksy by diagspec rust_emit@1 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead)]
#[deku(endian = "little")]
pub struct DiagExtBuildId0x7c {
    #[deku(magic = b"\x7c")]
    pub opcode: (),
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved: Vec<u8>,
    pub msm_hw_version: u32,
    pub mobile_model_id: u32,
    #[deku(reader = "crate::rt::text(crate::rt::read_strz(deku::reader)?, true)")]
    pub build_id: Vec<u8>,
    #[deku(reader = "crate::rt::text(crate::rt::read_strz(deku::reader)?, true)")]
    pub model_string: Vec<u8>,
}

impl crate::rt::Dump for DiagExtBuildId0x7c {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reserved\":");
        crate::rt::Dump::dump(&self.reserved, o);
        o.push_str(",\"msm_hw_version\":");
        crate::rt::Dump::dump(&self.msm_hw_version, o);
        o.push_str(",\"mobile_model_id\":");
        crate::rt::Dump::dump(&self.mobile_model_id, o);
        o.push_str(",\"build_id\":");
        crate::rt::Dump::dump(&self.build_id, o);
        o.push_str(",\"model_string\":");
        crate::rt::Dump::dump(&self.model_string, o);
        o.push('}');
    }
}
