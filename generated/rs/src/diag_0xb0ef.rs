// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb0ef.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb0ef, 0")]
pub struct Diag0xb0ef {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb0efBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb0efBody {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb0efBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb0efBody::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0efBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb0ef {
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
    pub card_mode: u8,
    pub flag_2: u8,
    #[deku(count = "usize::try_from(8_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub imsi_raw: Vec<u8>,
    pub guti_ie_len: u8,
    pub guti_id_octet: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub guti_plmn_raw: Vec<u8>,
    #[deku(endian = "big")]
    pub mme_group_id_raw: u16,
    pub mme_code_raw: u8,
    #[deku(endian = "big")]
    pub m_tmsi_raw: u32,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub tai_plmn_raw: Vec<u8>,
    #[deku(endian = "big")]
    pub tac_raw: u16,
    pub eps_update_status: u8,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V01 {
    pub fn guti_id_type(&self) -> i64 {
        (self.guti_id_octet as i64) & 7_i64
    }
    pub fn guti_odd_even(&self) -> i64 {
        ((self.guti_id_octet as i64) >> 3_i64) & 1_i64
    }
    pub fn guti_filler(&self) -> i64 {
        ((self.guti_id_octet as i64) >> 4_i64) & 15_i64
    }
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"card_mode\":");
        crate::rt::Dump::dump(&self.card_mode, o);
        o.push_str(",\"flag_2\":");
        crate::rt::Dump::dump(&self.flag_2, o);
        o.push_str(",\"imsi_raw\":");
        crate::rt::Dump::dump(&self.imsi_raw, o);
        o.push_str(",\"guti_ie_len\":");
        crate::rt::Dump::dump(&self.guti_ie_len, o);
        o.push_str(",\"guti_id_octet\":");
        crate::rt::Dump::dump(&self.guti_id_octet, o);
        o.push_str(",\"guti_plmn_raw\":");
        crate::rt::Dump::dump(&self.guti_plmn_raw, o);
        o.push_str(",\"mme_group_id_raw\":");
        crate::rt::Dump::dump(&self.mme_group_id_raw, o);
        o.push_str(",\"mme_code_raw\":");
        crate::rt::Dump::dump(&self.mme_code_raw, o);
        o.push_str(",\"m_tmsi_raw\":");
        crate::rt::Dump::dump(&self.m_tmsi_raw, o);
        o.push_str(",\"tai_plmn_raw\":");
        crate::rt::Dump::dump(&self.tai_plmn_raw, o);
        o.push_str(",\"tac_raw\":");
        crate::rt::Dump::dump(&self.tac_raw, o);
        o.push_str(",\"eps_update_status\":");
        crate::rt::Dump::dump(&self.eps_update_status, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"guti_id_type\":");
        crate::rt::Dump::dump(&self.guti_id_type(), o);
        o.push_str(",\"guti_odd_even\":");
        crate::rt::Dump::dump(&self.guti_odd_even(), o);
        o.push_str(",\"guti_filler\":");
        crate::rt::Dump::dump(&self.guti_filler(), o);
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
