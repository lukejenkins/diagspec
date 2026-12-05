// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1d20.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1d20, 0")]
pub struct Diag0x1d20 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1d20Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1d20Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1d20Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1d20Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0x1d20Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1d20 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version\":");
        crate::rt::Dump::dump(&self.version, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub header_pre_systime: Vec<u8>,
    #[deku(endian = "little")]
    pub sys_time: u32,
    #[deku(endian = "little")]
    pub slot_time: u32,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub header_filter_gains: Vec<u8>,
    #[deku(endian = "little")]
    pub arfcn_candidate: u16,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub header_mid_gap: Vec<u8>,
    pub reported_cell_count: u8,
    #[deku(count = "usize::try_from(20_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub header_post_gap: Vec<u8>,
    #[deku(read_all)]
    pub cells: Vec<Cell>,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"header_pre_systime\":");
        crate::rt::Dump::dump(&self.header_pre_systime, o);
        o.push_str(",\"sys_time\":");
        crate::rt::Dump::dump(&self.sys_time, o);
        o.push_str(",\"slot_time\":");
        crate::rt::Dump::dump(&self.slot_time, o);
        o.push_str(",\"header_filter_gains\":");
        crate::rt::Dump::dump(&self.header_filter_gains, o);
        o.push_str(",\"arfcn_candidate\":");
        crate::rt::Dump::dump(&self.arfcn_candidate, o);
        o.push_str(",\"header_mid_gap\":");
        crate::rt::Dump::dump(&self.header_mid_gap, o);
        o.push_str(",\"reported_cell_count\":");
        crate::rt::Dump::dump(&self.reported_cell_count, o);
        o.push_str(",\"header_post_gap\":");
        crate::rt::Dump::dump(&self.header_post_gap, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Cell {
    pub index: u8,
    #[deku(count = "usize::try_from(7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cell_flags: Vec<u8>,
    #[deku(endian = "little")]
    pub metric_a: f32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cell_packed: Vec<u8>,
    #[deku(endian = "little")]
    pub metric_b: f32,
}

impl crate::rt::Dump for Cell {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"index\":");
        crate::rt::Dump::dump(&self.index, o);
        o.push_str(",\"cell_flags\":");
        crate::rt::Dump::dump(&self.cell_flags, o);
        o.push_str(",\"metric_a\":");
        crate::rt::Dump::dump(&self.metric_a, o);
        o.push_str(",\"cell_packed\":");
        crate::rt::Dump::dump(&self.cell_packed, o);
        o.push_str(",\"metric_b\":");
        crate::rt::Dump::dump(&self.metric_b, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct UnknownVersion {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for UnknownVersion {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}
