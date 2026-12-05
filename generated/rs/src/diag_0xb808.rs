// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb808.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb808, 0")]
pub struct Diag0xb808 {
    #[deku(endian = "little")]
    pub version: u32,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb808Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb808Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb808Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb808Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb808Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb808 {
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
    pub epd: u8,
    #[deku(ctx = "*epd as i64")]
    pub nas: V01Nas,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V01Nas {
    #[deku(id = "46")]
    Sm5g(Sm5g),
    #[deku(id_pat = "_", writer = "match self { Self::Mm5g(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    Mm5g(Mm5g),
}

impl crate::rt::Dump for V01Nas {
    fn dump(&self, o: &mut String) {
        match self {
            V01Nas::Sm5g(v) => crate::rt::Dump::dump(v, o),
            V01Nas::Mm5g(v) => crate::rt::Dump::dump(v, o),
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
        o.push_str(",\"epd\":");
        crate::rt::Dump::dump(&self.epd, o);
        o.push_str(",\"nas\":");
        crate::rt::Dump::dump(&self.nas, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Sm5g {
    pub pdu_session_id: u8,
    pub pti: u8,
    pub msg_type: u8,
    #[deku(read_all)]
    pub sm_body: Vec<u8>,
}

impl crate::rt::Dump for Sm5g {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pdu_session_id\":");
        crate::rt::Dump::dump(&self.pdu_session_id, o);
        o.push_str(",\"pti\":");
        crate::rt::Dump::dump(&self.pti, o);
        o.push_str(",\"msg_type\":");
        crate::rt::Dump::dump(&self.msg_type, o);
        o.push_str(",\"sm_body\":");
        crate::rt::Dump::dump(&self.sm_body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Mm5g {
    pub sec_hdr_type: u8,
    #[deku(ctx = "*sec_hdr_type as i64")]
    pub msg: Mm5gMsg,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Mm5gMsg {
    #[deku(id = "0")]
    Mm5gPlain(Mm5gPlain),
    #[deku(id_pat = "_", writer = "match self { Self::Mm5gProtected(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    Mm5gProtected(Mm5gProtected),
}

impl crate::rt::Dump for Mm5gMsg {
    fn dump(&self, o: &mut String) {
        match self {
            Mm5gMsg::Mm5gPlain(v) => crate::rt::Dump::dump(v, o),
            Mm5gMsg::Mm5gProtected(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Mm5g {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sec_hdr_type\":");
        crate::rt::Dump::dump(&self.sec_hdr_type, o);
        o.push_str(",\"msg\":");
        crate::rt::Dump::dump(&self.msg, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Mm5gPlain {
    pub msg_type: u8,
    #[deku(read_all)]
    pub mm_body: Vec<u8>,
}

impl crate::rt::Dump for Mm5gPlain {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"msg_type\":");
        crate::rt::Dump::dump(&self.msg_type, o);
        o.push_str(",\"mm_body\":");
        crate::rt::Dump::dump(&self.mm_body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Mm5gProtected {
    #[deku(endian = "big")]
    pub mac: u32,
    pub seq: u8,
    #[deku(read_all)]
    pub inner: Vec<u8>,
}

impl crate::rt::Dump for Mm5gProtected {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"mac\":");
        crate::rt::Dump::dump(&self.mac, o);
        o.push_str(",\"seq\":");
        crate::rt::Dump::dump(&self.seq, o);
        o.push_str(",\"inner\":");
        crate::rt::Dump::dump(&self.inner, o);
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
