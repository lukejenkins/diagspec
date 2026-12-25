// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb823.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb823, 0")]
pub struct Diag0xb823 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb823Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb823Body {
    #[deku(id = "0")]
    V00(V00),
    #[deku(id = "4")]
    V04(V04),
    #[deku(id = "2")]
    V02V03Id2(V02V03),
    #[deku(id = "3")]
    V02V03Id3(V02V03),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb823Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb823Body::V00(v) => crate::rt::Dump::dump(v, o),
            Diag0xb823Body::V04(v) => crate::rt::Dump::dump(v, o),
            Diag0xb823Body::V02V03Id2(v) => crate::rt::Dump::dump(v, o),
            Diag0xb823Body::V02V03Id3(v) => crate::rt::Dump::dump(v, o),
            Diag0xb823Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb823 {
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
pub struct V00 {
    pub version_hi: u8,
    #[deku(endian = "little")]
    pub version_major: u16,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub cell_id_merged: u64,
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    #[deku(endian = "little")]
    pub nr_arfcn_2: u32,
    #[deku(endian = "little")]
    pub dl_bandwidth: u16,
    #[deku(endian = "little")]
    pub ul_bandwidth: u16,
    #[deku(endian = "little")]
    pub nci: u32,
    #[deku(endian = "little")]
    pub word_22: u32,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_0_5_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub tac: u32,
    #[deku(endian = "little")]
    pub nr_band: u16,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V00 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_hi\":");
        crate::rt::Dump::dump(&self.version_hi, o);
        o.push_str(",\"version_major\":");
        crate::rt::Dump::dump(&self.version_major, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"cell_id_merged\":");
        crate::rt::Dump::dump(&self.cell_id_merged, o);
        o.push_str(",\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"nr_arfcn_2\":");
        crate::rt::Dump::dump(&self.nr_arfcn_2, o);
        o.push_str(",\"dl_bandwidth\":");
        crate::rt::Dump::dump(&self.dl_bandwidth, o);
        o.push_str(",\"ul_bandwidth\":");
        crate::rt::Dump::dump(&self.ul_bandwidth, o);
        o.push_str(",\"nci\":");
        crate::rt::Dump::dump(&self.nci, o);
        o.push_str(",\"word_22\":");
        crate::rt::Dump::dump(&self.word_22, o);
        o.push_str(",\"tail_0_5_raw\":");
        crate::rt::Dump::dump(&self.tail_0_5_raw, o);
        o.push_str(",\"tac\":");
        crate::rt::Dump::dump(&self.tac, o);
        o.push_str(",\"nr_band\":");
        crate::rt::Dump::dump(&self.nr_band, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V04 {
    pub version_hi: u8,
    #[deku(endian = "little")]
    pub version_major: u16,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    #[deku(endian = "little")]
    pub nr_arfcn_2: u32,
    #[deku(endian = "little")]
    pub dl_bandwidth: u16,
    #[deku(endian = "little")]
    pub ul_bandwidth: u16,
    #[deku(endian = "little")]
    pub nci: u32,
    #[deku(endian = "little")]
    pub word_22: u32,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_0_5_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub tac: u32,
    #[deku(endian = "little")]
    pub nr_band: u16,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V04 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_hi\":");
        crate::rt::Dump::dump(&self.version_hi, o);
        o.push_str(",\"version_major\":");
        crate::rt::Dump::dump(&self.version_major, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"nr_arfcn_2\":");
        crate::rt::Dump::dump(&self.nr_arfcn_2, o);
        o.push_str(",\"dl_bandwidth\":");
        crate::rt::Dump::dump(&self.dl_bandwidth, o);
        o.push_str(",\"ul_bandwidth\":");
        crate::rt::Dump::dump(&self.ul_bandwidth, o);
        o.push_str(",\"nci\":");
        crate::rt::Dump::dump(&self.nci, o);
        o.push_str(",\"word_22\":");
        crate::rt::Dump::dump(&self.word_22, o);
        o.push_str(",\"tail_0_5_raw\":");
        crate::rt::Dump::dump(&self.tail_0_5_raw, o);
        o.push_str(",\"tac\":");
        crate::rt::Dump::dump(&self.tac, o);
        o.push_str(",\"nr_band\":");
        crate::rt::Dump::dump(&self.nr_band, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V02V03 {
    pub version_hi: u8,
    #[deku(endian = "little")]
    pub version_major: u16,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub subhdr_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub cell_global_id: u64,
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    #[deku(endian = "little")]
    pub nr_arfcn_2: u32,
    #[deku(endian = "little")]
    pub dl_bandwidth: u16,
    #[deku(endian = "little")]
    pub ul_bandwidth: u16,
    #[deku(endian = "little")]
    pub nci: u32,
    #[deku(endian = "little")]
    pub word_22: u32,
    #[deku(count = "usize::try_from(6_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tail_0_5_raw: Vec<u8>,
    #[deku(endian = "little")]
    pub tac: u32,
    #[deku(endian = "little")]
    pub nr_band: u16,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V02V03 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"version_hi\":");
        crate::rt::Dump::dump(&self.version_hi, o);
        o.push_str(",\"version_major\":");
        crate::rt::Dump::dump(&self.version_major, o);
        o.push_str(",\"subhdr_raw\":");
        crate::rt::Dump::dump(&self.subhdr_raw, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"cell_global_id\":");
        crate::rt::Dump::dump(&self.cell_global_id, o);
        o.push_str(",\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"nr_arfcn_2\":");
        crate::rt::Dump::dump(&self.nr_arfcn_2, o);
        o.push_str(",\"dl_bandwidth\":");
        crate::rt::Dump::dump(&self.dl_bandwidth, o);
        o.push_str(",\"ul_bandwidth\":");
        crate::rt::Dump::dump(&self.ul_bandwidth, o);
        o.push_str(",\"nci\":");
        crate::rt::Dump::dump(&self.nci, o);
        o.push_str(",\"word_22\":");
        crate::rt::Dump::dump(&self.word_22, o);
        o.push_str(",\"tail_0_5_raw\":");
        crate::rt::Dump::dump(&self.tail_0_5_raw, o);
        o.push_str(",\"tac\":");
        crate::rt::Dump::dump(&self.tac, o);
        o.push_str(",\"nr_band\":");
        crate::rt::Dump::dump(&self.nr_band, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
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
