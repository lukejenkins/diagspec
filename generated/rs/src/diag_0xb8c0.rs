// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb8c0.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb8c0, 0")]
pub struct Diag0xb8c0 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb8c0Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb8c0Body {
    #[deku(id = "0")]
    V00V07V08Id0(V00V07V08),
    #[deku(id = "7")]
    V00V07V08Id7(V00V07V08),
    #[deku(id = "8")]
    V00V07V08Id8(V00V07V08),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb8c0Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb8c0Body::V00V07V08Id0(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8c0Body::V00V07V08Id7(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8c0Body::V00V07V08Id8(v) => crate::rt::Dump::dump(v, o),
            Diag0xb8c0Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb8c0 {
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
pub struct V00V07V08 {
    pub hdr_b1: u8,
    pub companion: u8,
    pub hdr_b3: u8,
    #[deku(read_all)]
    pub containers: Vec<Container>,
}

impl crate::rt::Dump for V00V07V08 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"companion\":");
        crate::rt::Dump::dump(&self.companion, o);
        o.push_str(",\"hdr_b3\":");
        crate::rt::Dump::dump(&self.hdr_b3, o);
        o.push_str(",\"containers\":");
        crate::rt::Dump::dump(&self.containers, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Container {
    pub tlv_type: u8,
    pub len_lo: u8,
    #[deku(bits = 4)]
    pub tag_lo: u8,
    #[deku(bits = 4)]
    pub len_hi: u8,
    pub tag_hi: u8,
    #[deku(reader = "crate::rt::read_sized(deku::reader, usize::try_from(if (((*len_hi as i64) << 8_i64) | (*len_lo as i64)) >= 4_i64 { (((*len_hi as i64) << 8_i64) | (*len_lo as i64)) - 4_i64 } else { 0_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, *tlv_type as i64)", writer = "crate::rt::write_sized(deku::writer, usize::try_from(if (((*len_hi as i64) << 8_i64) | (*len_lo as i64)) >= 4_i64 { (((*len_hi as i64) << 8_i64) | (*len_lo as i64)) - 4_i64 } else { 0_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, body, *tlv_type as i64)")]
    pub body: ContainerBodySwitch,
}

impl Container {
    pub fn length(&self) -> i64 {
        ((self.len_hi as i64) << 8_i64) | (self.len_lo as i64)
    }
    pub fn tag(&self) -> i64 {
        ((self.tag_hi as i64) << 4_i64) | (self.tag_lo as i64)
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum ContainerBodySwitch {
    #[deku(id = "252")]
    ContainerBody(ContainerBody),
    #[deku(id_pat = "_", writer = "match self { Self::RawBody(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    RawBody(RawBody),
}

impl crate::rt::Dump for ContainerBodySwitch {
    fn dump(&self, o: &mut String) {
        match self {
            ContainerBodySwitch::ContainerBody(v) => crate::rt::Dump::dump(v, o),
            ContainerBodySwitch::RawBody(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Container {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"tlv_type\":");
        crate::rt::Dump::dump(&self.tlv_type, o);
        o.push_str(",\"len_lo\":");
        crate::rt::Dump::dump(&self.len_lo, o);
        o.push_str(",\"tag_lo\":");
        crate::rt::Dump::dump(&self.tag_lo, o);
        o.push_str(",\"len_hi\":");
        crate::rt::Dump::dump(&self.len_hi, o);
        o.push_str(",\"tag_hi\":");
        crate::rt::Dump::dump(&self.tag_hi, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push_str(",\"length\":");
        crate::rt::Dump::dump(&self.length(), o);
        o.push_str(",\"tag\":");
        crate::rt::Dump::dump(&self.tag(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct ContainerBody {
    #[deku(read_all)]
    pub tlvs: Vec<Tlv>,
}

impl crate::rt::Dump for ContainerBody {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"tlvs\":");
        crate::rt::Dump::dump(&self.tlvs, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Tlv {
    pub tlv_type: u8,
    pub len_lo: u8,
    #[deku(bits = 4)]
    pub tag_lo: u8,
    #[deku(bits = 4)]
    pub len_hi: u8,
    pub tag_hi: u8,
    #[deku(reader = "crate::rt::read_sized(deku::reader, usize::try_from(if (((*len_hi as i64) << 8_i64) | (*len_lo as i64)) >= 4_i64 { (((*len_hi as i64) << 8_i64) | (*len_lo as i64)) - 4_i64 } else { 0_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, if (((*tlv_type as i64) != 254_i64) && ((((*len_hi as i64) << 8_i64) | (*len_lo as i64)) >= 8_i64)) && (((((*len_hi as i64) << 8_i64) | (*len_lo as i64)) % 4_i64) == 0_i64) { 1_i64 } else { 0_i64 })", writer = "crate::rt::write_sized(deku::writer, usize::try_from(if (((*len_hi as i64) << 8_i64) | (*len_lo as i64)) >= 4_i64 { (((*len_hi as i64) << 8_i64) | (*len_lo as i64)) - 4_i64 } else { 0_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, body, if (((*tlv_type as i64) != 254_i64) && ((((*len_hi as i64) << 8_i64) | (*len_lo as i64)) >= 8_i64)) && (((((*len_hi as i64) << 8_i64) | (*len_lo as i64)) % 4_i64) == 0_i64) { 1_i64 } else { 0_i64 })")]
    pub body: TlvBody,
}

impl Tlv {
    pub fn length(&self) -> i64 {
        ((self.len_hi as i64) << 8_i64) | (self.len_lo as i64)
    }
    pub fn tag(&self) -> i64 {
        ((self.tag_hi as i64) << 4_i64) | (self.tag_lo as i64)
    }
    pub fn is_element(&self) -> bool {
        (((self.tlv_type as i64) != 254_i64) && (self.length() >= 8_i64)) && ((self.length() % 4_i64) == 0_i64)
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum TlvBody {
    #[deku(id = "1")]
    ElementBody(ElementBody),
    #[deku(id_pat = "_", writer = "match self { Self::RawBody(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    RawBody(RawBody),
}

impl crate::rt::Dump for TlvBody {
    fn dump(&self, o: &mut String) {
        match self {
            TlvBody::ElementBody(v) => crate::rt::Dump::dump(v, o),
            TlvBody::RawBody(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Tlv {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"tlv_type\":");
        crate::rt::Dump::dump(&self.tlv_type, o);
        o.push_str(",\"len_lo\":");
        crate::rt::Dump::dump(&self.len_lo, o);
        o.push_str(",\"tag_lo\":");
        crate::rt::Dump::dump(&self.tag_lo, o);
        o.push_str(",\"len_hi\":");
        crate::rt::Dump::dump(&self.len_hi, o);
        o.push_str(",\"tag_hi\":");
        crate::rt::Dump::dump(&self.tag_hi, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push_str(",\"length\":");
        crate::rt::Dump::dump(&self.length(), o);
        o.push_str(",\"tag\":");
        crate::rt::Dump::dump(&self.tag(), o);
        o.push_str(",\"is_element\":");
        crate::rt::Dump::dump(&self.is_element(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct ElementBody {
    #[deku(endian = "little")]
    pub timing_word: u32,
    #[deku(endian = "little", read_all)]
    pub words: Vec<u32>,
}

impl ElementBody {
    pub fn slot(&self) -> i64 {
        ((self.timing_word as i64) >> 2_i64) & 31_i64
    }
    pub fn sfn(&self) -> i64 {
        ((self.timing_word as i64) >> 7_i64) & 1023_i64
    }
    pub fn timing_hi(&self) -> i64 {
        ((self.timing_word as i64) >> 17_i64) & 7_i64
    }
    pub fn elem_rev(&self) -> i64 {
        ((self.timing_word as i64) >> 20_i64) & 15_i64
    }
    pub fn seq_num(&self) -> i64 {
        (self.timing_word as i64) >> 24_i64
    }
}

impl crate::rt::Dump for ElementBody {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"timing_word\":");
        crate::rt::Dump::dump(&self.timing_word, o);
        o.push_str(",\"words\":");
        crate::rt::Dump::dump(&self.words, o);
        o.push_str(",\"slot\":");
        crate::rt::Dump::dump(&self.slot(), o);
        o.push_str(",\"sfn\":");
        crate::rt::Dump::dump(&self.sfn(), o);
        o.push_str(",\"timing_hi\":");
        crate::rt::Dump::dump(&self.timing_hi(), o);
        o.push_str(",\"elem_rev\":");
        crate::rt::Dump::dump(&self.elem_rev(), o);
        o.push_str(",\"seq_num\":");
        crate::rt::Dump::dump(&self.seq_num(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RawBody {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for RawBody {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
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
