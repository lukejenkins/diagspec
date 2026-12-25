// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb12e.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb12e, 0")]
pub struct Diag0xb12e {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb12eBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb12eBody {
    #[deku(id = "2")]
    V02V65Id2(V02V65),
    #[deku(id = "3")]
    V03(V03),
    #[deku(id = "101")]
    V02V65Id65(V02V65),
    #[deku(id = "121")]
    V79V8eId79(V79V8e),
    #[deku(id = "142")]
    V79V8eId8e(V79V8e),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb12eBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb12eBody::V02V65Id2(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12eBody::V03(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12eBody::V02V65Id65(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12eBody::V79V8eId79(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12eBody::V79V8eId8e(v) => crate::rt::Dump::dump(v, o),
            Diag0xb12eBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb12e {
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
pub struct V02V65 {
    #[deku(endian = "little")]
    pub pci_word: u16,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_gap_a_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub freq_offset: i16,
    pub hdr_unk_a: u8,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_gap_b_raw: Vec<u8>,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hypotheses: Vec<Hypothesis>,
    pub trailer_unk: u8,
    #[deku(count = "usize::try_from(127_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V02V65 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"hdr_gap_a_raw\":");
        crate::rt::Dump::dump(&self.hdr_gap_a_raw, o);
        o.push_str(",\"freq_offset\":");
        crate::rt::Dump::dump(&self.freq_offset, o);
        o.push_str(",\"hdr_unk_a\":");
        crate::rt::Dump::dump(&self.hdr_unk_a, o);
        o.push_str(",\"hdr_gap_b_raw\":");
        crate::rt::Dump::dump(&self.hdr_gap_b_raw, o);
        o.push_str(",\"hypotheses\":");
        crate::rt::Dump::dump(&self.hypotheses, o);
        o.push_str(",\"trailer_unk\":");
        crate::rt::Dump::dump(&self.trailer_unk, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V03 {
    #[deku(endian = "little")]
    pub pci_word: u16,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_gap_a_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub freq_offset: i16,
    pub hdr_unk_a: u8,
    #[deku(count = "usize::try_from(1_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_gap_b_raw: Vec<u8>,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hypotheses: Vec<HypothesisV03>,
    pub trailer_unk: u8,
    #[deku(count = "usize::try_from(127_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V03 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"hdr_gap_a_raw\":");
        crate::rt::Dump::dump(&self.hdr_gap_a_raw, o);
        o.push_str(",\"freq_offset\":");
        crate::rt::Dump::dump(&self.freq_offset, o);
        o.push_str(",\"hdr_unk_a\":");
        crate::rt::Dump::dump(&self.hdr_unk_a, o);
        o.push_str(",\"hdr_gap_b_raw\":");
        crate::rt::Dump::dump(&self.hdr_gap_b_raw, o);
        o.push_str(",\"hypotheses\":");
        crate::rt::Dump::dump(&self.hypotheses, o);
        o.push_str(",\"trailer_unk\":");
        crate::rt::Dump::dump(&self.trailer_unk, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V79V8e {
    #[deku(endian = "little")]
    pub pci_word: u16,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_gap_a_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub freq_offset: i16,
    pub hdr_unk_a: u8,
    pub hdr_unk_b: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_gap_b_raw: Vec<u8>,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hypotheses: Vec<Hypothesis>,
    pub trailer_unk: u8,
    #[deku(count = "usize::try_from(127_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_raw: Vec<u8>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V79V8e {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"hdr_gap_a_raw\":");
        crate::rt::Dump::dump(&self.hdr_gap_a_raw, o);
        o.push_str(",\"freq_offset\":");
        crate::rt::Dump::dump(&self.freq_offset, o);
        o.push_str(",\"hdr_unk_a\":");
        crate::rt::Dump::dump(&self.hdr_unk_a, o);
        o.push_str(",\"hdr_unk_b\":");
        crate::rt::Dump::dump(&self.hdr_unk_b, o);
        o.push_str(",\"hdr_gap_b_raw\":");
        crate::rt::Dump::dump(&self.hdr_gap_b_raw, o);
        o.push_str(",\"hypotheses\":");
        crate::rt::Dump::dump(&self.hypotheses, o);
        o.push_str(",\"trailer_unk\":");
        crate::rt::Dump::dump(&self.trailer_unk, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Hypothesis {
    pub idx_raw: u8,
    #[deku(endian = "little")]
    pub metric: u16,
    pub pad: u8,
}

impl crate::rt::Dump for Hypothesis {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"idx_raw\":");
        crate::rt::Dump::dump(&self.idx_raw, o);
        o.push_str(",\"metric\":");
        crate::rt::Dump::dump(&self.metric, o);
        o.push_str(",\"pad\":");
        crate::rt::Dump::dump(&self.pad, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct HypothesisV03 {
    pub idx_raw: u8,
    #[deku(endian = "little")]
    pub metric: u16,
    pub pad: u8,
    #[deku(endian = "little")]
    pub metric_b: u16,
    pub aux_a: u8,
    pub pad_b: u8,
    pub aux_b: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub pad_c: Vec<u8>,
}

impl crate::rt::Dump for HypothesisV03 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"idx_raw\":");
        crate::rt::Dump::dump(&self.idx_raw, o);
        o.push_str(",\"metric\":");
        crate::rt::Dump::dump(&self.metric, o);
        o.push_str(",\"pad\":");
        crate::rt::Dump::dump(&self.pad, o);
        o.push_str(",\"metric_b\":");
        crate::rt::Dump::dump(&self.metric_b, o);
        o.push_str(",\"aux_a\":");
        crate::rt::Dump::dump(&self.aux_a, o);
        o.push_str(",\"pad_b\":");
        crate::rt::Dump::dump(&self.pad_b, o);
        o.push_str(",\"aux_b\":");
        crate::rt::Dump::dump(&self.aux_b, o);
        o.push_str(",\"pad_c\":");
        crate::rt::Dump::dump(&self.pad_c, o);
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
