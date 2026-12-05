// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb0e3.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb0e3, 0")]
pub struct Diag0xb0e3 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb0e3Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb0e3Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb0e3Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb0e3Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb0e3Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb0e3 {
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
    pub rrc_rel: u8,
    pub rrc_ver_major: u8,
    pub rrc_ver_minor: u8,
    #[deku(bits = 4)]
    pub hdr_hi: u8,
    #[deku(bits = 4)]
    pub prot_disc: u8,
    #[deku(ctx = "*prot_disc as i64, *hdr_hi as i64 as u8")]
    pub nas: V01Nas,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64, arg0: u8", id = "id")]
pub enum V01Nas {
    #[deku(id = "2")]
    Esm(#[deku(ctx = "arg0")] Esm),
    #[deku(id_pat = "_", writer = "match self { Self::Emm(v) => deku::DekuWriter::to_writer(v, deku::writer, arg0), _ => Ok(()) }")]
    Emm(#[deku(ctx = "arg0")] Emm),
}

impl crate::rt::Dump for V01Nas {
    fn dump(&self, o: &mut String) {
        match self {
            V01Nas::Esm(v) => crate::rt::Dump::dump(v, o),
            V01Nas::Emm(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rrc_rel\":");
        crate::rt::Dump::dump(&self.rrc_rel, o);
        o.push_str(",\"rrc_ver_major\":");
        crate::rt::Dump::dump(&self.rrc_ver_major, o);
        o.push_str(",\"rrc_ver_minor\":");
        crate::rt::Dump::dump(&self.rrc_ver_minor, o);
        o.push_str(",\"hdr_hi\":");
        crate::rt::Dump::dump(&self.hdr_hi, o);
        o.push_str(",\"prot_disc\":");
        crate::rt::Dump::dump(&self.prot_disc, o);
        o.push_str(",\"nas\":");
        crate::rt::Dump::dump(&self.nas, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "eps_bearer_id: u8")]
pub struct Esm {
    #[deku(skip, default = "eps_bearer_id")]
    pub eps_bearer_id: u8,
    pub pti: u8,
    pub msg_type: u8,
    #[deku(read_all)]
    pub esm_body: Vec<u8>,
}

impl crate::rt::Dump for Esm {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pti\":");
        crate::rt::Dump::dump(&self.pti, o);
        o.push_str(",\"msg_type\":");
        crate::rt::Dump::dump(&self.msg_type, o);
        o.push_str(",\"esm_body\":");
        crate::rt::Dump::dump(&self.esm_body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "sec_hdr_type: u8")]
pub struct Emm {
    #[deku(skip, default = "sec_hdr_type")]
    pub sec_hdr_type: u8,
    #[deku(ctx = "*sec_hdr_type as i64")]
    pub msg: EmmMsgSwitch,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum EmmMsgSwitch {
    #[deku(id = "12")]
    EmmServiceRequest(EmmServiceRequest),
    #[deku(id_pat = "_", writer = "match self { Self::EmmMsg(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    EmmMsg(EmmMsg),
}

impl crate::rt::Dump for EmmMsgSwitch {
    fn dump(&self, o: &mut String) {
        match self {
            EmmMsgSwitch::EmmServiceRequest(v) => crate::rt::Dump::dump(v, o),
            EmmMsgSwitch::EmmMsg(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Emm {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"msg\":");
        crate::rt::Dump::dump(&self.msg, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct EmmServiceRequest {
    #[deku(bits = 3)]
    pub ksi: u8,
    #[deku(bits = 5)]
    pub seq_num: u8,
    #[deku(endian = "big")]
    pub short_mac_value: u16,
    #[deku(read_all)]
    pub trailer: Vec<u8>,
}

impl crate::rt::Dump for EmmServiceRequest {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"ksi\":");
        crate::rt::Dump::dump(&self.ksi, o);
        o.push_str(",\"seq_num\":");
        crate::rt::Dump::dump(&self.seq_num, o);
        o.push_str(",\"short_mac_value\":");
        crate::rt::Dump::dump(&self.short_mac_value, o);
        o.push_str(",\"trailer\":");
        crate::rt::Dump::dump(&self.trailer, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct EmmMsg {
    pub msg_type: u8,
    #[deku(read_all)]
    pub emm_body: Vec<u8>,
}

impl crate::rt::Dump for EmmMsg {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"msg_type\":");
        crate::rt::Dump::dump(&self.msg_type, o);
        o.push_str(",\"emm_body\":");
        crate::rt::Dump::dump(&self.emm_body, o);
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
