// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_secure_log_0x9e.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagSecureLog0x9e {
    #[deku(assert_eq = "[0x9e]")]
    pub opcode: [u8; 1],
    pub version: u8,
    pub type_flags: u8,
    #[deku(count = "usize::try_from(9_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub unknown_03: Vec<u8>,
    #[deku(endian = "little")]
    pub sequence: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub unknown_10: Vec<u8>,
    pub secure_body: SecureLogInner,
}

impl crate::rt::Dump for DiagSecureLog0x9e {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"type_flags\":");
        crate::rt::Dump::dump(&self.type_flags, o);
        o.push_str(",\"unknown_03\":");
        crate::rt::Dump::dump(&self.unknown_03, o);
        o.push_str(",\"sequence\":");
        crate::rt::Dump::dump(&self.sequence, o);
        o.push_str(",\"unknown_10\":");
        crate::rt::Dump::dump(&self.unknown_10, o);
        o.push_str(",\"secure_body\":");
        crate::rt::Dump::dump(&self.secure_body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SecureLogInner {
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub iv_or_nonce: Vec<u8>,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub build_tag: Vec<u8>,
    #[deku(endian = "little")]
    pub inner_tag: u16,
    #[deku(read_all)]
    pub ciphertext: Vec<u8>,
}

impl crate::rt::Dump for SecureLogInner {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"iv_or_nonce\":");
        crate::rt::Dump::dump(&self.iv_or_nonce, o);
        o.push_str(",\"build_tag\":");
        crate::rt::Dump::dump(&self.build_tag, o);
        o.push_str(",\"inner_tag\":");
        crate::rt::Dump::dump(&self.inner_tag, o);
        o.push_str(",\"ciphertext\":");
        crate::rt::Dump::dump(&self.ciphertext, o);
        o.push('}');
    }
}
