// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_dlf_file.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagDlfFile {
    #[deku(read_all)]
    pub records: Vec<Record>,
}

impl crate::rt::Dump for DiagDlfFile {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"records\":");
        crate::rt::Dump::dump(&self.records, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Record {
    #[deku(endian = "little")]
    pub rec_len: u16,
    #[deku(endian = "little")]
    pub log_code: u16,
    #[deku(endian = "little")]
    pub ts64: u64,
    #[deku(count = "usize::try_from((*rec_len as i64) - 12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", cond = "(*rec_len as i64) >= 12_i64")]
    pub payload: Option<Vec<u8>>,
}

impl Record {
    pub fn payload_len(&self) -> i64 {
        (self.rec_len as i64) - 12_i64
    }
    pub fn is_header_only(&self) -> bool {
        (self.rec_len as i64) == 12_i64
    }
}

impl crate::rt::Dump for Record {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rec_len\":");
        crate::rt::Dump::dump(&self.rec_len, o);
        o.push_str(",\"log_code\":");
        crate::rt::Dump::dump(&self.log_code, o);
        o.push_str(",\"ts64\":");
        crate::rt::Dump::dump(&self.ts64, o);
        o.push_str(",\"payload\":");
        crate::rt::Dump::dump(&self.payload, o);
        o.push_str(",\"payload_len\":");
        crate::rt::Dump::dump(&self.payload_len(), o);
        o.push_str(",\"is_header_only\":");
        crate::rt::Dump::dump(&self.is_header_only(), o);
        o.push('}');
    }
}
