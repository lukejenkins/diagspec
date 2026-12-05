// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/framing/diag_verno_0x00.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DiagVerno0x00 {
    #[deku(assert_eq = "[0x00]")]
    pub opcode: [u8; 1],
    #[deku(reader = "crate::rt::text(crate::rt::read_bytes(deku::reader, usize::try_from(11_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?)?, true)", writer = "crate::rt::write_bytes(deku::writer, comp_date)")]
    pub comp_date: Vec<u8>,
    #[deku(reader = "crate::rt::text(crate::rt::read_bytes(deku::reader, usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?)?, true)", writer = "crate::rt::write_bytes(deku::writer, comp_time)")]
    pub comp_time: Vec<u8>,
    #[deku(reader = "crate::rt::text(crate::rt::read_bytes(deku::reader, usize::try_from(11_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?)?, true)", writer = "crate::rt::write_bytes(deku::writer, rel_date)")]
    pub rel_date: Vec<u8>,
    #[deku(reader = "crate::rt::text(crate::rt::read_bytes(deku::reader, usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?)?, true)", writer = "crate::rt::write_bytes(deku::writer, rel_time)")]
    pub rel_time: Vec<u8>,
    #[deku(reader = "crate::rt::text(crate::rt::read_bytes(deku::reader, usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?)?, true)", writer = "crate::rt::write_bytes(deku::writer, ver_dir)")]
    pub ver_dir: Vec<u8>,
    pub scm: u8,
    pub mob_cai_rev: u8,
    pub mob_model: u8,
    #[deku(endian = "little")]
    pub mob_firm_rev: u16,
    pub slot_cycle_index: u8,
    pub hw_maj: u8,
    pub hw_min: u8,
}

impl crate::rt::Dump for DiagVerno0x00 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"comp_date\":");
        crate::rt::Dump::dump(&self.comp_date, o);
        o.push_str(",\"comp_time\":");
        crate::rt::Dump::dump(&self.comp_time, o);
        o.push_str(",\"rel_date\":");
        crate::rt::Dump::dump(&self.rel_date, o);
        o.push_str(",\"rel_time\":");
        crate::rt::Dump::dump(&self.rel_time, o);
        o.push_str(",\"ver_dir\":");
        crate::rt::Dump::dump(&self.ver_dir, o);
        o.push_str(",\"scm\":");
        crate::rt::Dump::dump(&self.scm, o);
        o.push_str(",\"mob_cai_rev\":");
        crate::rt::Dump::dump(&self.mob_cai_rev, o);
        o.push_str(",\"mob_model\":");
        crate::rt::Dump::dump(&self.mob_model, o);
        o.push_str(",\"mob_firm_rev\":");
        crate::rt::Dump::dump(&self.mob_firm_rev, o);
        o.push_str(",\"slot_cycle_index\":");
        crate::rt::Dump::dump(&self.slot_cycle_index, o);
        o.push_str(",\"hw_maj\":");
        crate::rt::Dump::dump(&self.hw_maj, o);
        o.push_str(",\"hw_min\":");
        crate::rt::Dump::dump(&self.hw_min, o);
        o.push('}');
    }
}
