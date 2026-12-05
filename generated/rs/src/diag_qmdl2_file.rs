// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_qmdl2_file.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagQmdl2File {
    #[deku(endian = "little")]
    pub header_length: u32,
    #[deku(reader = "if ((*header_length as i64) >= 8_i64) && ((*header_length as i64) <= 4096_i64) { crate::rt::read_sized(deku::reader, usize::try_from((*header_length as i64) - 4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ()).map(Some) } else { Ok(None) }", writer = "match binding_header { Some(v) => crate::rt::write_sized(deku::writer, usize::try_from((*header_length as i64) - 4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, v, ()), None => Ok(()) }")]
    pub binding_header: Option<Qshrink4BindingHeader>,
    #[deku(read_all)]
    pub hdlc_stream: Vec<u8>,
}

impl crate::rt::Dump for DiagQmdl2File {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_length\":");
        crate::rt::Dump::dump(&self.header_length, o);
        o.push_str(",\"binding_header\":");
        crate::rt::Dump::dump(&self.binding_header, o);
        o.push_str(",\"hdlc_stream\":");
        crate::rt::Dump::dump(&self.hdlc_stream, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Qshrink4BindingHeader {
    pub version: u8,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub unknown_01: Vec<u8>,
    #[deku(count = "usize::try_from(16_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub guid: Vec<u8>,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub unknown_16: Vec<u8>,
    pub diag_id: u8,
    #[deku(reader = "crate::rt::text(crate::rt::read_strz(deku::reader)?, true)", writer = "crate::rt::write_strz(deku::writer, pd_name)")]
    pub pd_name: Vec<u8>,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pd_name_padding: Vec<u8>,
    #[deku(count = "usize::try_from(16_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub guid_repeat: Vec<u8>,
}

impl crate::rt::Dump for Qshrink4BindingHeader {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"unknown_01\":");
        crate::rt::Dump::dump(&self.unknown_01, o);
        o.push_str(",\"guid\":");
        crate::rt::Dump::dump(&self.guid, o);
        o.push_str(",\"unknown_16\":");
        crate::rt::Dump::dump(&self.unknown_16, o);
        o.push_str(",\"diag_id\":");
        crate::rt::Dump::dump(&self.diag_id, o);
        o.push_str(",\"pd_name\":");
        crate::rt::Dump::dump(&self.pd_name, o);
        o.push_str(",\"pd_name_padding\":");
        crate::rt::Dump::dump(&self.pd_name_padding, o);
        o.push_str(",\"guid_repeat\":");
        crate::rt::Dump::dump(&self.guid_repeat, o);
        o.push('}');
    }
}
