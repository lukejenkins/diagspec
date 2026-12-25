// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb179.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb179, 0")]
pub struct Diag0xb179 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb179Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb179Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id = "2")]
    V02(V02),
    #[deku(id = "3")]
    V03(V03),
    #[deku(id = "4")]
    V04V38Id4(V04V38),
    #[deku(id = "56")]
    V04V38Id38(V04V38),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb179Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb179Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb179Body::V02(v) => crate::rt::Dump::dump(v, o),
            Diag0xb179Body::V03(v) => crate::rt::Dump::dump(v, o),
            Diag0xb179Body::V04V38Id4(v) => crate::rt::Dump::dump(v, o),
            Diag0xb179Body::V04V38Id38(v) => crate::rt::Dump::dump(v, o),
            Diag0xb179Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb179 {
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
    pub hdr_pad_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub sys_sf: u16,
    #[deku(endian = "little")]
    pub rsrp_raw: u16,
    #[deku(endian = "little")]
    pub rsrq_raw: u16,
    pub n_neighbors: u8,
    pub n_detected: u8,
    #[deku(count = "usize::try_from(*n_neighbors as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub neighbors: Vec<NeighborV01>,
    #[deku(count = "usize::try_from(*n_detected as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub detected: Vec<DetectedCellV01>,
    #[deku(read_all)]
    pub tail_raw: Vec<u8>,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_pad_raw\":");
        crate::rt::Dump::dump(&self.hdr_pad_raw, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"sys_sf\":");
        crate::rt::Dump::dump(&self.sys_sf, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw, o);
        o.push_str(",\"n_neighbors\":");
        crate::rt::Dump::dump(&self.n_neighbors, o);
        o.push_str(",\"n_detected\":");
        crate::rt::Dump::dump(&self.n_detected, o);
        o.push_str(",\"neighbors\":");
        crate::rt::Dump::dump(&self.neighbors, o);
        o.push_str(",\"detected\":");
        crate::rt::Dump::dump(&self.detected, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V02 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_pad_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub sys_sf: u16,
    #[deku(endian = "little")]
    pub rsrp_raw: u16,
    #[deku(endian = "little")]
    pub rsrp_raw2: u16,
    #[deku(endian = "little")]
    pub rsrq_raw: u16,
    #[deku(endian = "little")]
    pub rsrq_raw2: u16,
    pub n_neighbors: u8,
    pub n_detected: u8,
    #[deku(count = "usize::try_from(*n_neighbors as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub neighbors: Vec<Neighbor>,
    #[deku(count = "usize::try_from(*n_detected as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub detected: Vec<DetectedCell>,
    #[deku(read_all)]
    pub tail_raw: Vec<u8>,
}

impl crate::rt::Dump for V02 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_pad_raw\":");
        crate::rt::Dump::dump(&self.hdr_pad_raw, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"sys_sf\":");
        crate::rt::Dump::dump(&self.sys_sf, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"rsrp_raw2\":");
        crate::rt::Dump::dump(&self.rsrp_raw2, o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw, o);
        o.push_str(",\"rsrq_raw2\":");
        crate::rt::Dump::dump(&self.rsrq_raw2, o);
        o.push_str(",\"n_neighbors\":");
        crate::rt::Dump::dump(&self.n_neighbors, o);
        o.push_str(",\"n_detected\":");
        crate::rt::Dump::dump(&self.n_detected, o);
        o.push_str(",\"neighbors\":");
        crate::rt::Dump::dump(&self.neighbors, o);
        o.push_str(",\"detected\":");
        crate::rt::Dump::dump(&self.detected, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V03 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_pad_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub cc_word: u32,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub sys_sf: u16,
    #[deku(endian = "little")]
    pub rsrp_raw: u16,
    #[deku(endian = "little")]
    pub rsrp_raw2: u16,
    #[deku(endian = "little")]
    pub rsrq_raw: u16,
    #[deku(endian = "little")]
    pub rsrq_raw2: u16,
    pub n_neighbors: u8,
    pub n_detected: u8,
    #[deku(count = "usize::try_from(*n_neighbors as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub neighbors: Vec<Neighbor>,
    #[deku(count = "usize::try_from(*n_detected as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub detected: Vec<DetectedCell>,
    #[deku(read_all)]
    pub tail_raw: Vec<u8>,
}

impl V03 {
    pub fn cc_idx(&self) -> i64 {
        (self.cc_word as i64) & 7_i64
    }
}

impl crate::rt::Dump for V03 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_pad_raw\":");
        crate::rt::Dump::dump(&self.hdr_pad_raw, o);
        o.push_str(",\"cc_word\":");
        crate::rt::Dump::dump(&self.cc_word, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"sys_sf\":");
        crate::rt::Dump::dump(&self.sys_sf, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"rsrp_raw2\":");
        crate::rt::Dump::dump(&self.rsrp_raw2, o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw, o);
        o.push_str(",\"rsrq_raw2\":");
        crate::rt::Dump::dump(&self.rsrq_raw2, o);
        o.push_str(",\"n_neighbors\":");
        crate::rt::Dump::dump(&self.n_neighbors, o);
        o.push_str(",\"n_detected\":");
        crate::rt::Dump::dump(&self.n_detected, o);
        o.push_str(",\"neighbors\":");
        crate::rt::Dump::dump(&self.neighbors, o);
        o.push_str(",\"detected\":");
        crate::rt::Dump::dump(&self.detected, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"cc_idx\":");
        crate::rt::Dump::dump(&self.cc_idx(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V04V38 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_pad_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub cc_word: u32,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub sys_sf: u16,
    #[deku(endian = "little")]
    pub rsrp_raw: u16,
    #[deku(endian = "little")]
    pub rsrp_raw2: u16,
    #[deku(endian = "little")]
    pub rsrq_raw: u16,
    #[deku(endian = "little")]
    pub rsrq_raw2: u16,
    pub n_neighbors: u8,
    pub n_detected: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub count_pad_raw: Vec<u8>,
    #[deku(count = "usize::try_from(*n_neighbors as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub neighbors: Vec<Neighbor>,
    #[deku(count = "usize::try_from(*n_detected as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub detected: Vec<DetectedCell>,
    #[deku(read_all)]
    pub tail_raw: Vec<u8>,
}

impl V04V38 {
    pub fn cc_idx(&self) -> i64 {
        (self.cc_word as i64) & 7_i64
    }
}

impl crate::rt::Dump for V04V38 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_pad_raw\":");
        crate::rt::Dump::dump(&self.hdr_pad_raw, o);
        o.push_str(",\"cc_word\":");
        crate::rt::Dump::dump(&self.cc_word, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"sys_sf\":");
        crate::rt::Dump::dump(&self.sys_sf, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"rsrp_raw2\":");
        crate::rt::Dump::dump(&self.rsrp_raw2, o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw, o);
        o.push_str(",\"rsrq_raw2\":");
        crate::rt::Dump::dump(&self.rsrq_raw2, o);
        o.push_str(",\"n_neighbors\":");
        crate::rt::Dump::dump(&self.n_neighbors, o);
        o.push_str(",\"n_detected\":");
        crate::rt::Dump::dump(&self.n_detected, o);
        o.push_str(",\"count_pad_raw\":");
        crate::rt::Dump::dump(&self.count_pad_raw, o);
        o.push_str(",\"neighbors\":");
        crate::rt::Dump::dump(&self.neighbors, o);
        o.push_str(",\"detected\":");
        crate::rt::Dump::dump(&self.detected, o);
        o.push_str(",\"tail_raw\":");
        crate::rt::Dump::dump(&self.tail_raw, o);
        o.push_str(",\"cc_idx\":");
        crate::rt::Dump::dump(&self.cc_idx(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct NeighborV01 {
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub rsrp_raw: u16,
    #[deku(endian = "little")]
    pub rsrq_raw: u16,
}

impl crate::rt::Dump for NeighborV01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DetectedCellV01 {
    #[deku(endian = "little")]
    pub pci: u16,
}

impl crate::rt::Dump for DetectedCellV01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Neighbor {
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub rsrp_raw: u16,
    #[deku(endian = "little")]
    pub rsrp_raw2: u16,
    #[deku(endian = "little")]
    pub rsrq_raw: u16,
    #[deku(endian = "little")]
    pub rsrq_raw2: u16,
    #[deku(endian = "little")]
    pub pad: u16,
}

impl crate::rt::Dump for Neighbor {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"rsrp_raw2\":");
        crate::rt::Dump::dump(&self.rsrp_raw2, o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw, o);
        o.push_str(",\"rsrq_raw2\":");
        crate::rt::Dump::dump(&self.rsrq_raw2, o);
        o.push_str(",\"pad\":");
        crate::rt::Dump::dump(&self.pad, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DetectedCell {
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub pad: u16,
    #[deku(endian = "little")]
    pub metric: u32,
    #[deku(endian = "little")]
    pub word_b: u32,
    #[deku(endian = "little")]
    pub word_c: u32,
}

impl crate::rt::Dump for DetectedCell {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"pad\":");
        crate::rt::Dump::dump(&self.pad, o);
        o.push_str(",\"metric\":");
        crate::rt::Dump::dump(&self.metric, o);
        o.push_str(",\"word_b\":");
        crate::rt::Dump::dump(&self.word_b, o);
        o.push_str(",\"word_c\":");
        crate::rt::Dump::dump(&self.word_c, o);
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
