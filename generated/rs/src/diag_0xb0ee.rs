// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb0ee.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb0ee, 0")]
pub struct Diag0xb0ee {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb0eeBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb0eeBody {
    #[deku(id = "2")]
    V02(V02),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb0eeBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb0eeBody::V02(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0eeBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb0ee {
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
pub struct V02 {
    pub emm_state: u8,
    #[deku(endian = "little")]
    pub emm_substate: u16,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub plmn: Vec<u8>,
    pub guti_valid: u8,
    pub guti_ue_id_type: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub guti_plmn: Vec<u8>,
    #[deku(endian = "little")]
    pub mme_group_id: u16,
    pub mme_code: u8,
    #[deku(endian = "little")]
    pub m_tmsi: u32,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for V02 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"emm_state\":");
        crate::rt::Dump::dump(&self.emm_state, o);
        o.push_str(",\"emm_substate\":");
        crate::rt::Dump::dump(&self.emm_substate, o);
        o.push_str(",\"plmn\":");
        crate::rt::Dump::dump(&self.plmn, o);
        o.push_str(",\"guti_valid\":");
        crate::rt::Dump::dump(&self.guti_valid, o);
        o.push_str(",\"guti_ue_id_type\":");
        crate::rt::Dump::dump(&self.guti_ue_id_type, o);
        o.push_str(",\"guti_plmn\":");
        crate::rt::Dump::dump(&self.guti_plmn, o);
        o.push_str(",\"mme_group_id\":");
        crate::rt::Dump::dump(&self.mme_group_id, o);
        o.push_str(",\"mme_code\":");
        crate::rt::Dump::dump(&self.mme_code, o);
        o.push_str(",\"m_tmsi\":");
        crate::rt::Dump::dump(&self.m_tmsi, o);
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
