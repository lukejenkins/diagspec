// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb062.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb062, 0")]
pub struct Diag0xb062 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb062Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb062Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb062Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb062Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb062Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb062 {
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
    pub subpacket_length: u16,
    #[deku(reader = "if (*subpacket_length as i64) >= 4_i64 { crate::rt::read_sized(deku::reader, usize::try_from((*subpacket_length as i64) - 4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, if (*subpacket_id as i64) == 6_i64 { *subpacket_version as i64 } else { 0_i64 }).map(Some) } else { Ok(None) }", writer = "match body { Some(v) => crate::rt::write_sized(deku::writer, usize::try_from((*subpacket_length as i64) - 4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, v, if (*subpacket_id as i64) == 6_i64 { *subpacket_version as i64 } else { 0_i64 }), None => Ok(()) }")]
    pub body: Option<V01Body>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V01Body {
    #[deku(id = "2")]
    RachBodyV2(RachBodyV2),
    #[deku(id = "3")]
    RachBodyV3(RachBodyV3),
    #[deku(id = "49")]
    RachBodyV31(RachBodyV31),
    #[deku(id = "50")]
    RachBodyV32(RachBodyV32),
    #[deku(id_pat = "_", writer = "match self { Self::RachBodyRaw(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    RachBodyRaw(RachBodyRaw),
}

impl crate::rt::Dump for V01Body {
    fn dump(&self, o: &mut String) {
        match self {
            V01Body::RachBodyV2(v) => crate::rt::Dump::dump(v, o),
            V01Body::RachBodyV3(v) => crate::rt::Dump::dump(v, o),
            V01Body::RachBodyV31(v) => crate::rt::Dump::dump(v, o),
            V01Body::RachBodyV32(v) => crate::rt::Dump::dump(v, o),
            V01Body::RachBodyRaw(v) => crate::rt::Dump::dump(v, o),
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
        o.push_str(",\"subpacket_length\":");
        crate::rt::Dump::dump(&self.subpacket_length, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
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

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RachBodyV2 {
    pub attempt_seq: u8,
    pub attempt_result: u8,
    pub unknown_02: u8,
    pub enum_03: u8,
    pub preamble_index: u8,
    pub unknown_05: u8,
    #[deku(endian = "little")]
    pub preamble_target_power_dbm: i16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_08: Vec<u8>,
    pub rar_valid: u8,
    #[deku(endian = "little")]
    pub tc_rnti: u16,
    #[deku(endian = "little")]
    pub timing_advance: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0f: Vec<u8>,
    pub msg3_grant_bytes: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_14: Vec<u8>,
    #[deku(count = "usize::try_from(*msg3_grant_bytes as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", cond = "(*msg3_grant_bytes as i64) > 0_i64")]
    pub msg3_mac_pdu: Option<Vec<u8>>,
    #[deku(read_all)]
    pub trailer: Vec<u8>,
}

impl crate::rt::Dump for RachBodyV2 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"attempt_seq\":");
        crate::rt::Dump::dump(&self.attempt_seq, o);
        o.push_str(",\"attempt_result\":");
        crate::rt::Dump::dump(&self.attempt_result, o);
        o.push_str(",\"unknown_02\":");
        crate::rt::Dump::dump(&self.unknown_02, o);
        o.push_str(",\"enum_03\":");
        crate::rt::Dump::dump(&self.enum_03, o);
        o.push_str(",\"preamble_index\":");
        crate::rt::Dump::dump(&self.preamble_index, o);
        o.push_str(",\"unknown_05\":");
        crate::rt::Dump::dump(&self.unknown_05, o);
        o.push_str(",\"preamble_target_power_dbm\":");
        crate::rt::Dump::dump(&self.preamble_target_power_dbm, o);
        o.push_str(",\"reserved_08\":");
        crate::rt::Dump::dump(&self.reserved_08, o);
        o.push_str(",\"rar_valid\":");
        crate::rt::Dump::dump(&self.rar_valid, o);
        o.push_str(",\"tc_rnti\":");
        crate::rt::Dump::dump(&self.tc_rnti, o);
        o.push_str(",\"timing_advance\":");
        crate::rt::Dump::dump(&self.timing_advance, o);
        o.push_str(",\"reserved_0f\":");
        crate::rt::Dump::dump(&self.reserved_0f, o);
        o.push_str(",\"msg3_grant_bytes\":");
        crate::rt::Dump::dump(&self.msg3_grant_bytes, o);
        o.push_str(",\"reserved_14\":");
        crate::rt::Dump::dump(&self.reserved_14, o);
        o.push_str(",\"msg3_mac_pdu\":");
        crate::rt::Dump::dump(&self.msg3_mac_pdu, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RachBodyV3 {
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub prefix: Vec<u8>,
    pub attempt_seq: u8,
    pub attempt_result: u8,
    pub unknown_04: u8,
    pub enum_05: u8,
    pub preamble_index: u8,
    pub unknown_07: u8,
    #[deku(endian = "little")]
    pub preamble_target_power_dbm: i16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0a: Vec<u8>,
    pub rar_valid: u8,
    #[deku(endian = "little")]
    pub tc_rnti: u16,
    #[deku(endian = "little")]
    pub timing_advance: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_11: Vec<u8>,
    pub msg3_grant_bytes: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_16: Vec<u8>,
    #[deku(count = "usize::try_from(*msg3_grant_bytes as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", cond = "(*msg3_grant_bytes as i64) > 0_i64")]
    pub msg3_mac_pdu: Option<Vec<u8>>,
    #[deku(read_all)]
    pub trailer: Vec<u8>,
}

impl crate::rt::Dump for RachBodyV3 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"prefix\":");
        crate::rt::Dump::dump(&self.prefix, o);
        o.push_str(",\"attempt_seq\":");
        crate::rt::Dump::dump(&self.attempt_seq, o);
        o.push_str(",\"attempt_result\":");
        crate::rt::Dump::dump(&self.attempt_result, o);
        o.push_str(",\"unknown_04\":");
        crate::rt::Dump::dump(&self.unknown_04, o);
        o.push_str(",\"enum_05\":");
        crate::rt::Dump::dump(&self.enum_05, o);
        o.push_str(",\"preamble_index\":");
        crate::rt::Dump::dump(&self.preamble_index, o);
        o.push_str(",\"unknown_07\":");
        crate::rt::Dump::dump(&self.unknown_07, o);
        o.push_str(",\"preamble_target_power_dbm\":");
        crate::rt::Dump::dump(&self.preamble_target_power_dbm, o);
        o.push_str(",\"reserved_0a\":");
        crate::rt::Dump::dump(&self.reserved_0a, o);
        o.push_str(",\"rar_valid\":");
        crate::rt::Dump::dump(&self.rar_valid, o);
        o.push_str(",\"tc_rnti\":");
        crate::rt::Dump::dump(&self.tc_rnti, o);
        o.push_str(",\"timing_advance\":");
        crate::rt::Dump::dump(&self.timing_advance, o);
        o.push_str(",\"reserved_11\":");
        crate::rt::Dump::dump(&self.reserved_11, o);
        o.push_str(",\"msg3_grant_bytes\":");
        crate::rt::Dump::dump(&self.msg3_grant_bytes, o);
        o.push_str(",\"reserved_16\":");
        crate::rt::Dump::dump(&self.reserved_16, o);
        o.push_str(",\"msg3_mac_pdu\":");
        crate::rt::Dump::dump(&self.msg3_mac_pdu, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RachBodyV31 {
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub prefix: Vec<u8>,
    pub attempt_seq: u8,
    pub attempt_result: u8,
    pub unknown_04: u8,
    pub enum_05: u8,
    pub preamble_index: u8,
    pub unknown_07: u8,
    #[deku(endian = "little")]
    pub preamble_target_power_dbm: i16,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0a: Vec<u8>,
    pub rar_valid: u8,
    #[deku(endian = "little")]
    pub tc_rnti: u16,
    #[deku(endian = "little")]
    pub timing_advance: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_11: Vec<u8>,
    pub msg3_grant_bytes: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_16: Vec<u8>,
    #[deku(count = "usize::try_from(*msg3_grant_bytes as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", cond = "(*msg3_grant_bytes as i64) > 0_i64")]
    pub msg3_mac_pdu: Option<Vec<u8>>,
    #[deku(read_all)]
    pub trailer: Vec<u8>,
}

impl crate::rt::Dump for RachBodyV31 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"prefix\":");
        crate::rt::Dump::dump(&self.prefix, o);
        o.push_str(",\"attempt_seq\":");
        crate::rt::Dump::dump(&self.attempt_seq, o);
        o.push_str(",\"attempt_result\":");
        crate::rt::Dump::dump(&self.attempt_result, o);
        o.push_str(",\"unknown_04\":");
        crate::rt::Dump::dump(&self.unknown_04, o);
        o.push_str(",\"enum_05\":");
        crate::rt::Dump::dump(&self.enum_05, o);
        o.push_str(",\"preamble_index\":");
        crate::rt::Dump::dump(&self.preamble_index, o);
        o.push_str(",\"unknown_07\":");
        crate::rt::Dump::dump(&self.unknown_07, o);
        o.push_str(",\"preamble_target_power_dbm\":");
        crate::rt::Dump::dump(&self.preamble_target_power_dbm, o);
        o.push_str(",\"reserved_0a\":");
        crate::rt::Dump::dump(&self.reserved_0a, o);
        o.push_str(",\"rar_valid\":");
        crate::rt::Dump::dump(&self.rar_valid, o);
        o.push_str(",\"tc_rnti\":");
        crate::rt::Dump::dump(&self.tc_rnti, o);
        o.push_str(",\"timing_advance\":");
        crate::rt::Dump::dump(&self.timing_advance, o);
        o.push_str(",\"reserved_11\":");
        crate::rt::Dump::dump(&self.reserved_11, o);
        o.push_str(",\"msg3_grant_bytes\":");
        crate::rt::Dump::dump(&self.msg3_grant_bytes, o);
        o.push_str(",\"reserved_16\":");
        crate::rt::Dump::dump(&self.reserved_16, o);
        o.push_str(",\"msg3_mac_pdu\":");
        crate::rt::Dump::dump(&self.msg3_mac_pdu, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RachBodyV32 {
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub prefix: Vec<u8>,
    pub attempt_seq: u8,
    pub attempt_result: u8,
    pub unknown_04: u8,
    pub enum_05: u8,
    pub preamble_index: u8,
    pub unknown_07: u8,
    #[deku(endian = "little")]
    pub preamble_target_power_dbm: i16,
    #[deku(count = "usize::try_from(5_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_0a: Vec<u8>,
    pub rar_valid: u8,
    #[deku(endian = "little")]
    pub tc_rnti: u16,
    #[deku(endian = "little")]
    pub timing_advance: u16,
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_14: Vec<u8>,
    pub msg3_grant_bytes: u8,
    #[deku(count = "usize::try_from(2_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_19: Vec<u8>,
    #[deku(count = "usize::try_from(*msg3_grant_bytes as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?", cond = "(*msg3_grant_bytes as i64) > 0_i64")]
    pub msg3_mac_pdu: Option<Vec<u8>>,
    #[deku(read_all)]
    pub trailer: Vec<u8>,
}

impl crate::rt::Dump for RachBodyV32 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"prefix\":");
        crate::rt::Dump::dump(&self.prefix, o);
        o.push_str(",\"attempt_seq\":");
        crate::rt::Dump::dump(&self.attempt_seq, o);
        o.push_str(",\"attempt_result\":");
        crate::rt::Dump::dump(&self.attempt_result, o);
        o.push_str(",\"unknown_04\":");
        crate::rt::Dump::dump(&self.unknown_04, o);
        o.push_str(",\"enum_05\":");
        crate::rt::Dump::dump(&self.enum_05, o);
        o.push_str(",\"preamble_index\":");
        crate::rt::Dump::dump(&self.preamble_index, o);
        o.push_str(",\"unknown_07\":");
        crate::rt::Dump::dump(&self.unknown_07, o);
        o.push_str(",\"preamble_target_power_dbm\":");
        crate::rt::Dump::dump(&self.preamble_target_power_dbm, o);
        o.push_str(",\"reserved_0a\":");
        crate::rt::Dump::dump(&self.reserved_0a, o);
        o.push_str(",\"rar_valid\":");
        crate::rt::Dump::dump(&self.rar_valid, o);
        o.push_str(",\"tc_rnti\":");
        crate::rt::Dump::dump(&self.tc_rnti, o);
        o.push_str(",\"timing_advance\":");
        crate::rt::Dump::dump(&self.timing_advance, o);
        o.push_str(",\"reserved_14\":");
        crate::rt::Dump::dump(&self.reserved_14, o);
        o.push_str(",\"msg3_grant_bytes\":");
        crate::rt::Dump::dump(&self.msg3_grant_bytes, o);
        o.push_str(",\"reserved_19\":");
        crate::rt::Dump::dump(&self.reserved_19, o);
        o.push_str(",\"msg3_mac_pdu\":");
        crate::rt::Dump::dump(&self.msg3_mac_pdu, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RachBodyRaw {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for RachBodyRaw {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}
