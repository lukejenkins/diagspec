// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb193.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb193, 0")]
pub struct Diag0xb193 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb193Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb193Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb193Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb193Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb193Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb193 {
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
    #[deku(endian = "little")]
    pub counter: u16,
    pub subpacket_id: u8,
    pub subpacket_version: u8,
    #[deku(endian = "little")]
    pub subpacket_size: u16,
    #[deku(reader = "crate::rt::read_sized(deku::reader, usize::try_from(if ((*num_subpackets as i64) >= 1_i64) && ((*subpacket_size as i64) >= 4_i64) { (*subpacket_size as i64) - 4_i64 } else { 0_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, *subpacket_version as i64)", writer = "crate::rt::write_sized(deku::writer, usize::try_from(if ((*num_subpackets as i64) >= 1_i64) && ((*subpacket_size as i64) >= 4_i64) { (*subpacket_size as i64) - 4_i64 } else { 0_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, body, *subpacket_version as i64)")]
    pub body: V01Body,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V01 {
    pub fn body_size(&self) -> i64 {
        if ((self.num_subpackets as i64) >= 1_i64) && ((self.subpacket_size as i64) >= 4_i64) { (self.subpacket_size as i64) - 4_i64 } else { 0_i64 }
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V01Body {
    #[deku(id = "2")]
    ServingV2(ServingV2),
    #[deku(id = "3")]
    ServingV3Id3(ServingV3),
    #[deku(id = "6")]
    ServingV3Id6(ServingV3),
    #[deku(id = "18")]
    ServingV18(ServingV18),
    #[deku(id = "22")]
    V22(V22),
    #[deku(id = "35")]
    V35(V35),
    #[deku(id = "36")]
    V36(V36),
    #[deku(id = "40")]
    V40(V40),
    #[deku(id = "41")]
    V41(V41),
    #[deku(id = "48")]
    V48(V48),
    #[deku(id = "50")]
    V50Id32(V50),
    #[deku(id = "56")]
    V50Id38(V50),
    #[deku(id = "57")]
    V50Id39(V50),
    #[deku(id = "59")]
    V59(V59),
    #[deku(id = "60")]
    V60(V60),
    #[deku(id = "66")]
    V66(V66),
    #[deku(id_pat = "_", writer = "match self { Self::CarrierOnly(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    CarrierOnly(CarrierOnly),
}

impl crate::rt::Dump for V01Body {
    fn dump(&self, o: &mut String) {
        match self {
            V01Body::ServingV2(v) => crate::rt::Dump::dump(v, o),
            V01Body::ServingV3Id3(v) => crate::rt::Dump::dump(v, o),
            V01Body::ServingV3Id6(v) => crate::rt::Dump::dump(v, o),
            V01Body::ServingV18(v) => crate::rt::Dump::dump(v, o),
            V01Body::V22(v) => crate::rt::Dump::dump(v, o),
            V01Body::V35(v) => crate::rt::Dump::dump(v, o),
            V01Body::V36(v) => crate::rt::Dump::dump(v, o),
            V01Body::V40(v) => crate::rt::Dump::dump(v, o),
            V01Body::V41(v) => crate::rt::Dump::dump(v, o),
            V01Body::V48(v) => crate::rt::Dump::dump(v, o),
            V01Body::V50Id32(v) => crate::rt::Dump::dump(v, o),
            V01Body::V50Id38(v) => crate::rt::Dump::dump(v, o),
            V01Body::V50Id39(v) => crate::rt::Dump::dump(v, o),
            V01Body::V59(v) => crate::rt::Dump::dump(v, o),
            V01Body::V60(v) => crate::rt::Dump::dump(v, o),
            V01Body::V66(v) => crate::rt::Dump::dump(v, o),
            V01Body::CarrierOnly(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"num_subpackets\":");
        crate::rt::Dump::dump(&self.num_subpackets, o);
        o.push_str(",\"counter\":");
        crate::rt::Dump::dump(&self.counter, o);
        o.push_str(",\"subpacket_id\":");
        crate::rt::Dump::dump(&self.subpacket_id, o);
        o.push_str(",\"subpacket_version\":");
        crate::rt::Dump::dump(&self.subpacket_version, o);
        o.push_str(",\"subpacket_size\":");
        crate::rt::Dump::dump(&self.subpacket_size, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"body_size\":");
        crate::rt::Dump::dump(&self.body_size(), o);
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

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct ServingV2 {
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub word_4: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrp_word: u32,
    #[deku(endian = "little")]
    pub rsrq_word: u32,
    #[deku(endian = "little")]
    pub rssi_word: u32,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl crate::rt::Dump for ServingV2 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"word_4\":");
        crate::rt::Dump::dump(&self.word_4, o);
        o.push_str(",\"rsrp_word\":");
        crate::rt::Dump::dump(&self.rsrp_word, o);
        o.push_str(",\"rsrq_word\":");
        crate::rt::Dump::dump(&self.rsrq_word, o);
        o.push_str(",\"rssi_word\":");
        crate::rt::Dump::dump(&self.rssi_word, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct ServingV3 {
    #[deku(endian = "little")]
    pub earfcn: u16,
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub word_4: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrp_rx0_word: u32,
    #[deku(endian = "little")]
    pub rsrp_rx1_word: u32,
    #[deku(endian = "little")]
    pub rsrp_word: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub word_28: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrq_word: u32,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl crate::rt::Dump for ServingV3 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"word_4\":");
        crate::rt::Dump::dump(&self.word_4, o);
        o.push_str(",\"rsrp_rx0_word\":");
        crate::rt::Dump::dump(&self.rsrp_rx0_word, o);
        o.push_str(",\"rsrp_rx1_word\":");
        crate::rt::Dump::dump(&self.rsrp_rx1_word, o);
        o.push_str(",\"rsrp_word\":");
        crate::rt::Dump::dump(&self.rsrp_word, o);
        o.push_str(",\"word_28\":");
        crate::rt::Dump::dump(&self.word_28, o);
        o.push_str(",\"rsrq_word\":");
        crate::rt::Dump::dump(&self.rsrq_word, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct ServingV18 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub pci_raw: u32,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl ServingV18 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
    pub fn pci(&self) -> i64 {
        (self.pci_raw as i64) & 511_i64
    }
}

impl crate::rt::Dump for ServingV18 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"pci_raw\":");
        crate::rt::Dump::dump(&self.pci_raw, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V22 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub num_rx_antennas: u16,
    #[deku(reader = "{ let n = usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(120_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in slots.iter() { crate::rt::write_sized(deku::writer, usize::try_from(120_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, ())?; } Ok::<_, DekuError>(()) }")]
    pub slots: Vec<SlotV22>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V22 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
}

impl crate::rt::Dump for V22 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_rx_antennas\":");
        crate::rt::Dump::dump(&self.num_rx_antennas, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V35 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub num_rx_antennas: u16,
    #[deku(reader = "{ let n = usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(124_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in slots.iter() { crate::rt::write_sized(deku::writer, usize::try_from(124_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, ())?; } Ok::<_, DekuError>(()) }")]
    pub slots: Vec<SlotV35>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V35 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
}

impl crate::rt::Dump for V35 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_rx_antennas\":");
        crate::rt::Dump::dump(&self.num_rx_antennas, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V36 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub num_rx_antennas: u16,
    #[deku(reader = "{ let n = usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(128_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in slots.iter() { crate::rt::write_sized(deku::writer, usize::try_from(128_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, ())?; } Ok::<_, DekuError>(()) }")]
    pub slots: Vec<SlotV36>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V36 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
}

impl crate::rt::Dump for V36 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_rx_antennas\":");
        crate::rt::Dump::dump(&self.num_rx_antennas, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V40 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub num_rx_antennas: u16,
    #[deku(reader = "{ let n = usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(132_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in slots.iter() { crate::rt::write_sized(deku::writer, usize::try_from(132_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, ())?; } Ok::<_, DekuError>(()) }")]
    pub slots: Vec<SlotV40>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V40 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
}

impl crate::rt::Dump for V40 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_rx_antennas\":");
        crate::rt::Dump::dump(&self.num_rx_antennas, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V41 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub num_rx_antennas: u16,
    #[deku(reader = "{ let n = usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(140_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in slots.iter() { crate::rt::write_sized(deku::writer, usize::try_from(140_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, ())?; } Ok::<_, DekuError>(()) }")]
    pub slots: Vec<SlotV40>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V41 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
}

impl crate::rt::Dump for V41 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_rx_antennas\":");
        crate::rt::Dump::dump(&self.num_rx_antennas, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V48 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub valid_rx: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub antenna_idx: Vec<u8>,
    #[deku(reader = "{ let n = usize::try_from(*num_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(140_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in cells.iter() { crate::rt::write_sized(deku::writer, usize::try_from(140_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, ())?; } Ok::<_, DekuError>(()) }")]
    pub cells: Vec<CellV48>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V48 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
}

impl crate::rt::Dump for V48 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"valid_rx\":");
        crate::rt::Dump::dump(&self.valid_rx, o);
        o.push_str(",\"antenna_idx\":");
        crate::rt::Dump::dump(&self.antenna_idx, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V50 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub num_rx_antennas: u16,
    #[deku(reader = "{ let n = usize::try_from(*num_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(164_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in cells.iter() { crate::rt::write_sized(deku::writer, usize::try_from(164_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, ())?; } Ok::<_, DekuError>(()) }")]
    pub cells: Vec<CellV59>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V50 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
}

impl crate::rt::Dump for V50 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_rx_antennas\":");
        crate::rt::Dump::dump(&self.num_rx_antennas, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V59 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub num_rx_antennas: u16,
    #[deku(reader = "{ let n = usize::try_from(*num_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(148_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in cells.iter() { crate::rt::write_sized(deku::writer, usize::try_from(148_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, ())?; } Ok::<_, DekuError>(()) }")]
    pub cells: Vec<CellV59>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V59 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
}

impl crate::rt::Dump for V59 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_rx_antennas\":");
        crate::rt::Dump::dump(&self.num_rx_antennas, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V60 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub num_rx_antennas: u16,
    #[deku(reader = "{ let n = usize::try_from((*num_cells as i64) & 7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(148_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in cells.iter() { crate::rt::write_sized(deku::writer, usize::try_from(148_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, ())?; } Ok::<_, DekuError>(()) }")]
    pub cells: Vec<CellV59>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V60 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
    pub fn cell_count(&self) -> i64 {
        (self.num_cells as i64) & 7_i64
    }
}

impl crate::rt::Dump for V60 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_rx_antennas\":");
        crate::rt::Dump::dump(&self.num_rx_antennas, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push_str(",\"cell_count\":");
        crate::rt::Dump::dump(&self.cell_count(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V66 {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub num_rx_antennas: u16,
    #[deku(reader = "{ let n = usize::try_from((*num_cells as i64) & 7_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(crate::rt::read_sized(deku::reader, usize::try_from(144_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())?); } Ok::<_, DekuError>(v) }", writer = "{ for x in cells.iter() { crate::rt::write_sized(deku::writer, usize::try_from(144_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, x, ())?; } Ok::<_, DekuError>(()) }")]
    pub cells: Vec<CellV59>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V66 {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
    pub fn cell_count(&self) -> i64 {
        (self.num_cells as i64) & 7_i64
    }
}

impl crate::rt::Dump for V66 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_rx_antennas\":");
        crate::rt::Dump::dump(&self.num_rx_antennas, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push_str(",\"cell_count\":");
        crate::rt::Dump::dump(&self.cell_count(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CarrierOnly {
    #[deku(endian = "little")]
    pub earfcn_raw: u32,
    #[deku(endian = "little")]
    pub num_cells: u16,
    #[deku(endian = "little")]
    pub num_rx_antennas: u16,
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl CarrierOnly {
    pub fn earfcn(&self) -> i64 {
        (self.earfcn_raw as i64) & 262143_i64
    }
}

impl crate::rt::Dump for CarrierOnly {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"earfcn_raw\":");
        crate::rt::Dump::dump(&self.earfcn_raw, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_rx_antennas\":");
        crate::rt::Dump::dump(&self.num_rx_antennas, o);
        o.push_str(",\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push_str(",\"earfcn\":");
        crate::rt::Dump::dump(&self.earfcn(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SlotV22 {
    #[deku(endian = "little")]
    pub pci_word: u32,
    #[deku(count = "usize::try_from(28_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_4: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrp_word: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_36: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrq_word: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_48: Vec<u8>,
    #[deku(endian = "little")]
    pub rssi_raw: u16,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl SlotV22 {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
}

impl crate::rt::Dump for SlotV22 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"gap_4\":");
        crate::rt::Dump::dump(&self.gap_4, o);
        o.push_str(",\"rsrp_word\":");
        crate::rt::Dump::dump(&self.rsrp_word, o);
        o.push_str(",\"gap_36\":");
        crate::rt::Dump::dump(&self.gap_36, o);
        o.push_str(",\"rsrq_word\":");
        crate::rt::Dump::dump(&self.rsrq_word, o);
        o.push_str(",\"gap_48\":");
        crate::rt::Dump::dump(&self.gap_48, o);
        o.push_str(",\"rssi_raw\":");
        crate::rt::Dump::dump(&self.rssi_raw, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SlotV35 {
    #[deku(endian = "little")]
    pub pci_word: u32,
    #[deku(count = "usize::try_from(28_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_4: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrp_word: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_36: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrq_word: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_48: Vec<u8>,
    #[deku(endian = "little")]
    pub rssi_raw: u16,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl SlotV35 {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
}

impl crate::rt::Dump for SlotV35 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"gap_4\":");
        crate::rt::Dump::dump(&self.gap_4, o);
        o.push_str(",\"rsrp_word\":");
        crate::rt::Dump::dump(&self.rsrp_word, o);
        o.push_str(",\"gap_36\":");
        crate::rt::Dump::dump(&self.gap_36, o);
        o.push_str(",\"rsrq_word\":");
        crate::rt::Dump::dump(&self.rsrq_word, o);
        o.push_str(",\"gap_48\":");
        crate::rt::Dump::dump(&self.gap_48, o);
        o.push_str(",\"rssi_raw\":");
        crate::rt::Dump::dump(&self.rssi_raw, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SlotV36 {
    #[deku(endian = "little")]
    pub pci_word: u32,
    #[deku(count = "usize::try_from(16_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_4: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrp_raw: u16,
    #[deku(count = "usize::try_from(14_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_22: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrq_raw: u16,
    #[deku(count = "usize::try_from(18_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_38: Vec<u8>,
    #[deku(endian = "little")]
    pub rssi_raw: u16,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl SlotV36 {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
}

impl crate::rt::Dump for SlotV36 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"gap_4\":");
        crate::rt::Dump::dump(&self.gap_4, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"gap_22\":");
        crate::rt::Dump::dump(&self.gap_22, o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw, o);
        o.push_str(",\"gap_38\":");
        crate::rt::Dump::dump(&self.gap_38, o);
        o.push_str(",\"rssi_raw\":");
        crate::rt::Dump::dump(&self.rssi_raw, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SlotV40 {
    #[deku(endian = "little")]
    pub pci_word: u32,
    #[deku(count = "usize::try_from(32_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_4: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrp_word: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_40: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrq_word: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_52: Vec<u8>,
    #[deku(endian = "little")]
    pub rssi_word: u32,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl SlotV40 {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
}

impl crate::rt::Dump for SlotV40 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"gap_4\":");
        crate::rt::Dump::dump(&self.gap_4, o);
        o.push_str(",\"rsrp_word\":");
        crate::rt::Dump::dump(&self.rsrp_word, o);
        o.push_str(",\"gap_40\":");
        crate::rt::Dump::dump(&self.gap_40, o);
        o.push_str(",\"rsrq_word\":");
        crate::rt::Dump::dump(&self.rsrq_word, o);
        o.push_str(",\"gap_52\":");
        crate::rt::Dump::dump(&self.gap_52, o);
        o.push_str(",\"rssi_word\":");
        crate::rt::Dump::dump(&self.rssi_word, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CellV48 {
    #[deku(endian = "little")]
    pub pci_word: u32,
    #[deku(endian = "little")]
    pub sfn_word: u16,
    #[deku(count = "usize::try_from(18_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_6: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrp_raw: u16,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl CellV48 {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
}

impl crate::rt::Dump for CellV48 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"sfn_word\":");
        crate::rt::Dump::dump(&self.sfn_word, o);
        o.push_str(",\"gap_6\":");
        crate::rt::Dump::dump(&self.gap_6, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CellV59 {
    #[deku(endian = "little")]
    pub rx_mask: u32,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub antenna_idx: Vec<u8>,
    #[deku(endian = "little")]
    pub pci_word: u32,
    #[deku(count = "usize::try_from(32_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_12: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrp_word: u32,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub gap_48: Vec<u8>,
    #[deku(endian = "little")]
    pub rsrq_word: u32,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl CellV59 {
    pub fn pci(&self) -> i64 {
        (self.pci_word as i64) & 511_i64
    }
}

impl crate::rt::Dump for CellV59 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rx_mask\":");
        crate::rt::Dump::dump(&self.rx_mask, o);
        o.push_str(",\"antenna_idx\":");
        crate::rt::Dump::dump(&self.antenna_idx, o);
        o.push_str(",\"pci_word\":");
        crate::rt::Dump::dump(&self.pci_word, o);
        o.push_str(",\"gap_12\":");
        crate::rt::Dump::dump(&self.gap_12, o);
        o.push_str(",\"rsrp_word\":");
        crate::rt::Dump::dump(&self.rsrp_word, o);
        o.push_str(",\"gap_48\":");
        crate::rt::Dump::dump(&self.gap_48, o);
        o.push_str(",\"rsrq_word\":");
        crate::rt::Dump::dump(&self.rsrq_word, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push_str(",\"pci\":");
        crate::rt::Dump::dump(&self.pci(), o);
        o.push('}');
    }
}
