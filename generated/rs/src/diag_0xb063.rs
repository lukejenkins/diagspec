// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb063.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb063, 0")]
pub struct Diag0xb063 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb063Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb063Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id = "49")]
    V31(V31),
    #[deku(id = "50")]
    V32(V32),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb063Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb063Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb063Body::V31(v) => crate::rt::Dump::dump(v, o),
            Diag0xb063Body::V32(v) => crate::rt::Dump::dump(v, o),
            Diag0xb063Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb063 {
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
    pub num_subpackets: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_raw: Vec<u8>,
    #[deku(count = "usize::try_from(*num_subpackets as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub subpackets: Vec<Subpacket>,
    #[deku(read_all)]
    pub unparsed_raw: Vec<u8>,
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_subpackets\":");
        crate::rt::Dump::dump(&self.num_subpackets, o);
        o.push_str(",\"hdr_raw\":");
        crate::rt::Dump::dump(&self.hdr_raw, o);
        o.push_str(",\"subpackets\":");
        crate::rt::Dump::dump(&self.subpackets, o);
        o.push_str(",\"unparsed_raw\":");
        crate::rt::Dump::dump(&self.unparsed_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Subpacket {
    pub subpacket_id: u8,
    pub subpacket_version: u8,
    #[deku(endian = "little")]
    pub subpacket_size: u16,
    #[deku(reader = "if (*subpacket_size as i64) >= 5_i64 { crate::rt::read_sized(deku::reader, usize::try_from((*subpacket_size as i64) - 4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, if (*subpacket_id as i64) == 7_i64 { *subpacket_version as i64 } else { 0_i64 }).map(Some) } else { Ok(None) }", writer = "match body { Some(v) => crate::rt::write_sized(deku::writer, usize::try_from((*subpacket_size as i64) - 4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, v, if (*subpacket_id as i64) == 7_i64 { *subpacket_version as i64 } else { 0_i64 }), None => Ok(()) }")]
    pub body: Option<SubpacketBody>,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum SubpacketBody {
    #[deku(id = "1")]
    DlTbV1(DlTbV1),
    #[deku(id = "2")]
    DlTbV2(DlTbV2),
    #[deku(id = "4")]
    DlTbV4(DlTbV4),
    #[deku(id_pat = "_", writer = "match self { Self::SubpacketRaw(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    SubpacketRaw(SubpacketRaw),
}

impl crate::rt::Dump for SubpacketBody {
    fn dump(&self, o: &mut String) {
        match self {
            SubpacketBody::DlTbV1(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::DlTbV2(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::DlTbV4(v) => crate::rt::Dump::dump(v, o),
            SubpacketBody::SubpacketRaw(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Subpacket {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"subpacket_id\":");
        crate::rt::Dump::dump(&self.subpacket_id, o);
        o.push_str(",\"subpacket_version\":");
        crate::rt::Dump::dump(&self.subpacket_version, o);
        o.push_str(",\"subpacket_size\":");
        crate::rt::Dump::dump(&self.subpacket_size, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DlTbV1 {
    pub num_samples: u8,
    #[deku(count = "usize::try_from(*num_samples as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub samples: Vec<SampleV1>,
    #[deku(read_all)]
    pub align_raw: Vec<u8>,
}

impl crate::rt::Dump for DlTbV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_samples\":");
        crate::rt::Dump::dump(&self.num_samples, o);
        o.push_str(",\"samples\":");
        crate::rt::Dump::dump(&self.samples, o);
        o.push_str(",\"align_raw\":");
        crate::rt::Dump::dump(&self.align_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DlTbV2 {
    pub num_samples: u8,
    #[deku(count = "usize::try_from(*num_samples as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub samples: Vec<SampleV2>,
    #[deku(read_all)]
    pub align_raw: Vec<u8>,
}

impl crate::rt::Dump for DlTbV2 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_samples\":");
        crate::rt::Dump::dump(&self.num_samples, o);
        o.push_str(",\"samples\":");
        crate::rt::Dump::dump(&self.samples, o);
        o.push_str(",\"align_raw\":");
        crate::rt::Dump::dump(&self.align_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct DlTbV4 {
    pub num_samples: u8,
    #[deku(count = "usize::try_from(*num_samples as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub samples: Vec<SampleV4>,
    #[deku(read_all)]
    pub align_raw: Vec<u8>,
}

impl crate::rt::Dump for DlTbV4 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_samples\":");
        crate::rt::Dump::dump(&self.num_samples, o);
        o.push_str(",\"samples\":");
        crate::rt::Dump::dump(&self.samples, o);
        o.push_str(",\"align_raw\":");
        crate::rt::Dump::dump(&self.align_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SubpacketRaw {
    pub num_samples: u8,
    #[deku(read_all)]
    pub align_raw: Vec<u8>,
}

impl crate::rt::Dump for SubpacketRaw {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_samples\":");
        crate::rt::Dump::dump(&self.num_samples, o);
        o.push_str(",\"align_raw\":");
        crate::rt::Dump::dump(&self.align_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SampleV1 {
    pub harq_id: u8,
    pub rnti_type: u8,
    #[deku(endian = "little")]
    pub timing: u16,
    #[deku(endian = "little")]
    pub tbs: u16,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub v1_reserved_raw: Vec<u8>,
    pub mac_hdr_len: u8,
    #[deku(count = "usize::try_from(*mac_hdr_len as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub mac_hdr: Vec<u8>,
}

impl SampleV1 {
    pub fn sfn(&self) -> i64 {
        (self.timing as i64) >> 4_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.timing as i64) & 15_i64
    }
}

impl crate::rt::Dump for SampleV1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"harq_id\":");
        crate::rt::Dump::dump(&self.harq_id, o);
        o.push_str(",\"rnti_type\":");
        crate::rt::Dump::dump(&self.rnti_type, o);
        o.push_str(",\"timing\":");
        crate::rt::Dump::dump(&self.timing, o);
        o.push_str(",\"tbs\":");
        crate::rt::Dump::dump(&self.tbs, o);
        o.push_str(",\"v1_reserved_raw\":");
        crate::rt::Dump::dump(&self.v1_reserved_raw, o);
        o.push_str(",\"mac_hdr_len\":");
        crate::rt::Dump::dump(&self.mac_hdr_len, o);
        o.push_str(",\"mac_hdr\":");
        crate::rt::Dump::dump(&self.mac_hdr, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SampleV2 {
    #[deku(endian = "little")]
    pub timing: u16,
    pub rnti_type: u8,
    pub harq_id: u8,
    #[deku(endian = "little")]
    pub pmch_id: u16,
    #[deku(endian = "little")]
    pub tbs: u16,
    pub rlc_pdus: u8,
    #[deku(endian = "little")]
    pub padding_bytes: u16,
    pub mac_hdr_len: u8,
    #[deku(count = "usize::try_from(*mac_hdr_len as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub mac_hdr: Vec<u8>,
}

impl SampleV2 {
    pub fn sfn(&self) -> i64 {
        (self.timing as i64) >> 4_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.timing as i64) & 15_i64
    }
}

impl crate::rt::Dump for SampleV2 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"timing\":");
        crate::rt::Dump::dump(&self.timing, o);
        o.push_str(",\"rnti_type\":");
        crate::rt::Dump::dump(&self.rnti_type, o);
        o.push_str(",\"harq_id\":");
        crate::rt::Dump::dump(&self.harq_id, o);
        o.push_str(",\"pmch_id\":");
        crate::rt::Dump::dump(&self.pmch_id, o);
        o.push_str(",\"tbs\":");
        crate::rt::Dump::dump(&self.tbs, o);
        o.push_str(",\"rlc_pdus\":");
        crate::rt::Dump::dump(&self.rlc_pdus, o);
        o.push_str(",\"padding_bytes\":");
        crate::rt::Dump::dump(&self.padding_bytes, o);
        o.push_str(",\"mac_hdr_len\":");
        crate::rt::Dump::dump(&self.mac_hdr_len, o);
        o.push_str(",\"mac_hdr\":");
        crate::rt::Dump::dump(&self.mac_hdr, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SampleV4 {
    pub sub_id_raw: u8,
    pub cell_id_raw: u8,
    #[deku(endian = "little")]
    pub timing: u16,
    pub rnti_type: u8,
    pub harq_id: u8,
    #[deku(endian = "little")]
    pub pmch_id: u16,
    #[deku(endian = "little")]
    pub tbs: u16,
    pub rlc_pdus: u8,
    #[deku(endian = "little")]
    pub padding_bytes: u16,
    pub mac_hdr_len: u8,
    #[deku(count = "usize::try_from(*mac_hdr_len as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub mac_hdr: Vec<u8>,
}

impl SampleV4 {
    pub fn sfn(&self) -> i64 {
        (self.timing as i64) >> 4_i64
    }
    pub fn subframe(&self) -> i64 {
        (self.timing as i64) & 15_i64
    }
}

impl crate::rt::Dump for SampleV4 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sub_id_raw\":");
        crate::rt::Dump::dump(&self.sub_id_raw, o);
        o.push_str(",\"cell_id_raw\":");
        crate::rt::Dump::dump(&self.cell_id_raw, o);
        o.push_str(",\"timing\":");
        crate::rt::Dump::dump(&self.timing, o);
        o.push_str(",\"rnti_type\":");
        crate::rt::Dump::dump(&self.rnti_type, o);
        o.push_str(",\"harq_id\":");
        crate::rt::Dump::dump(&self.harq_id, o);
        o.push_str(",\"pmch_id\":");
        crate::rt::Dump::dump(&self.pmch_id, o);
        o.push_str(",\"tbs\":");
        crate::rt::Dump::dump(&self.tbs, o);
        o.push_str(",\"rlc_pdus\":");
        crate::rt::Dump::dump(&self.rlc_pdus, o);
        o.push_str(",\"padding_bytes\":");
        crate::rt::Dump::dump(&self.padding_bytes, o);
        o.push_str(",\"mac_hdr_len\":");
        crate::rt::Dump::dump(&self.mac_hdr_len, o);
        o.push_str(",\"mac_hdr\":");
        crate::rt::Dump::dump(&self.mac_hdr, o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"subframe\":");
        crate::rt::Dump::dump(&self.subframe(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V31 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub num_entries: u16,
    #[deku(endian = "little")]
    pub hdr_word6_raw: u16,
    #[deku(count = "usize::try_from(532_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cell_stats_raw: Vec<u8>,
    #[deku(read_all)]
    pub entries_raw: Vec<u8>,
}

impl crate::rt::Dump for V31 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_raw\":");
        crate::rt::Dump::dump(&self.hdr_raw, o);
        o.push_str(",\"num_entries\":");
        crate::rt::Dump::dump(&self.num_entries, o);
        o.push_str(",\"hdr_word6_raw\":");
        crate::rt::Dump::dump(&self.hdr_word6_raw, o);
        o.push_str(",\"cell_stats_raw\":");
        crate::rt::Dump::dump(&self.cell_stats_raw, o);
        o.push_str(",\"entries_raw\":");
        crate::rt::Dump::dump(&self.entries_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V32 {
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub num_entries: u32,
    #[deku(read_all)]
    pub entries_raw: Vec<u8>,
}

impl crate::rt::Dump for V32 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_raw\":");
        crate::rt::Dump::dump(&self.hdr_raw, o);
        o.push_str(",\"num_entries\":");
        crate::rt::Dump::dump(&self.num_entries, o);
        o.push_str(",\"entries_raw\":");
        crate::rt::Dump::dump(&self.entries_raw, o);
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
