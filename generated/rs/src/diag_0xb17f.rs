// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb17f.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb17f, 0")]
pub struct Diag0xb17f {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb17fBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb17fBody {
    #[deku(id = "5")]
    V05(V05),
    #[deku(id = "4")]
    V04(V04),
    #[deku(id = "3")]
    V03(V03),
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb17fBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb17fBody::V05(v) => crate::rt::Dump::dump(v, o),
            Diag0xb17fBody::V04(v) => crate::rt::Dump::dump(v, o),
            Diag0xb17fBody::V03(v) => crate::rt::Dump::dump(v, o),
            Diag0xb17fBody::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb17fBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb17f {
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
pub struct V05 {
    pub aux_b1_raw: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(endian = "little")]
    pub earfcn: u32,
    #[deku(endian = "little")]
    pub pci_word: u32,
    #[deku(endian = "little")]
    pub rsrp_word: u32,
    #[deku(endian = "little")]
    pub rsrp_avg_word: u32,
    #[deku(endian = "little")]
    pub rsrq_word: u32,
    #[deku(endian = "little")]
    pub rssi_word: u32,
    #[deku(endian = "little")]
    pub srxlev_word: u32,
    #[deku(endian = "little")]
    pub aux_word_raw: u32,
    #[deku(endian = "little")]
    pub squal_word: u32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V05 {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
    pub fn serving_priority(&self) -> i64 {
        (self.pci_word as i64) >> 9_i64
    }
    pub fn srxlev_raw(&self) -> i64 {
        ((self.srxlev_word as i64) >> 19_i64) & 127_i64
    }
    pub fn squal_raw(&self) -> i64 {
        ((self.squal_word as i64) >> 7_i64) & 127_i64
    }
}

impl crate::rt::Dump for V05 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"aux_b1_raw\":");
        crate::rt::Dump::dump(&self.aux_b1_raw, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"rsrp_word\":");
        crate::rt::Dump::dump(&self.rsrp_word, o);
        o.push_str(",\"rsrp_avg_word\":");
        crate::rt::Dump::dump(&self.rsrp_avg_word, o);
        o.push_str(",\"rsrq_word\":");
        crate::rt::Dump::dump(&self.rsrq_word, o);
        o.push_str(",\"rssi_word\":");
        crate::rt::Dump::dump(&self.rssi_word, o);
        o.push_str(",\"srxlev_word\":");
        crate::rt::Dump::dump(&self.srxlev_word, o);
        o.push_str(",\"aux_word_raw\":");
        crate::rt::Dump::dump(&self.aux_word_raw, o);
        o.push_str(",\"squal_word\":");
        crate::rt::Dump::dump(&self.squal_word, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"serving_priority\":");
        crate::rt::Dump::dump(&self.serving_priority(), o);
        o.push_str(",\"srxlev_raw\":");
        crate::rt::Dump::dump(&self.srxlev_raw(), o);
        o.push_str(",\"squal_raw\":");
        crate::rt::Dump::dump(&self.squal_raw(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V04 {
    pub aux_b1_raw: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub pci_word: u16,
    #[deku(endian = "little")]
    pub rsrp_word: u32,
    #[deku(endian = "little")]
    pub rsrp_avg_word: u32,
    #[deku(endian = "little")]
    pub rsrq_word: u32,
    #[deku(endian = "little")]
    pub rssi_word: u32,
    #[deku(endian = "little")]
    pub srxlev_word: u32,
    #[deku(endian = "little")]
    pub aux_word_raw: u32,
    #[deku(endian = "little")]
    pub squal_word: u32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V04 {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
    pub fn serving_priority(&self) -> i64 {
        (self.pci_word as i64) >> 9_i64
    }
    pub fn srxlev_raw(&self) -> i64 {
        ((self.srxlev_word as i64) >> 19_i64) & 127_i64
    }
    pub fn squal_raw(&self) -> i64 {
        ((self.squal_word as i64) >> 7_i64) & 127_i64
    }
}

impl crate::rt::Dump for V04 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"aux_b1_raw\":");
        crate::rt::Dump::dump(&self.aux_b1_raw, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"rsrp_word\":");
        crate::rt::Dump::dump(&self.rsrp_word, o);
        o.push_str(",\"rsrp_avg_word\":");
        crate::rt::Dump::dump(&self.rsrp_avg_word, o);
        o.push_str(",\"rsrq_word\":");
        crate::rt::Dump::dump(&self.rsrq_word, o);
        o.push_str(",\"rssi_word\":");
        crate::rt::Dump::dump(&self.rssi_word, o);
        o.push_str(",\"srxlev_word\":");
        crate::rt::Dump::dump(&self.srxlev_word, o);
        o.push_str(",\"aux_word_raw\":");
        crate::rt::Dump::dump(&self.aux_word_raw, o);
        o.push_str(",\"squal_word\":");
        crate::rt::Dump::dump(&self.squal_word, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"serving_priority\":");
        crate::rt::Dump::dump(&self.serving_priority(), o);
        o.push_str(",\"srxlev_raw\":");
        crate::rt::Dump::dump(&self.srxlev_raw(), o);
        o.push_str(",\"squal_raw\":");
        crate::rt::Dump::dump(&self.squal_raw(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V03 {
    pub aux_b1_raw: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub pci_word: u16,
    #[deku(endian = "little")]
    pub rsrp_word: u32,
    #[deku(endian = "little")]
    pub rsrp_avg_word: u32,
    #[deku(endian = "little")]
    pub rsrq_word: u32,
    #[deku(endian = "little")]
    pub rssi_word: u32,
    #[deku(endian = "little")]
    pub srxlev_word: u32,
    #[deku(endian = "little")]
    pub aux_word_raw: u32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V03 {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
    pub fn serving_priority(&self) -> i64 {
        (self.pci_word as i64) >> 9_i64
    }
    pub fn srxlev_raw(&self) -> i64 {
        ((self.srxlev_word as i64) >> 19_i64) & 127_i64
    }
}

impl crate::rt::Dump for V03 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"aux_b1_raw\":");
        crate::rt::Dump::dump(&self.aux_b1_raw, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"rsrp_word\":");
        crate::rt::Dump::dump(&self.rsrp_word, o);
        o.push_str(",\"rsrp_avg_word\":");
        crate::rt::Dump::dump(&self.rsrp_avg_word, o);
        o.push_str(",\"rsrq_word\":");
        crate::rt::Dump::dump(&self.rsrq_word, o);
        o.push_str(",\"rssi_word\":");
        crate::rt::Dump::dump(&self.rssi_word, o);
        o.push_str(",\"srxlev_word\":");
        crate::rt::Dump::dump(&self.srxlev_word, o);
        o.push_str(",\"aux_word_raw\":");
        crate::rt::Dump::dump(&self.aux_word_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"serving_priority\":");
        crate::rt::Dump::dump(&self.serving_priority(), o);
        o.push_str(",\"srxlev_raw\":");
        crate::rt::Dump::dump(&self.srxlev_raw(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V01 {
    pub aux_b1_raw: u8,
    #[deku(endian = "little")]
    pub reserved_2: u16,
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub pci_word: u16,
    #[deku(endian = "little")]
    pub rsrp_word: u32,
    #[deku(endian = "little")]
    pub rssi_word: u32,
    #[deku(endian = "little")]
    pub aux_word_raw: u32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V01 {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
    pub fn serving_priority(&self) -> i64 {
        (self.pci_word as i64) >> 9_i64
    }
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"aux_b1_raw\":");
        crate::rt::Dump::dump(&self.aux_b1_raw, o);
        o.push_str(",\"reserved_2\":");
        crate::rt::Dump::dump(&self.reserved_2, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"rsrp_word\":");
        crate::rt::Dump::dump(&self.rsrp_word, o);
        o.push_str(",\"rssi_word\":");
        crate::rt::Dump::dump(&self.rssi_word, o);
        o.push_str(",\"aux_word_raw\":");
        crate::rt::Dump::dump(&self.aux_word_raw, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push_str(",\"serving_priority\":");
        crate::rt::Dump::dump(&self.serving_priority(), o);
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
