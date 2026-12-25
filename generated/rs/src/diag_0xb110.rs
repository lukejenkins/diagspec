// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb110.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb110, 0")]
pub struct Diag0xb110 {
    #[deku(endian = "little")]
    pub log_qtimer: u32,
    #[deku(endian = "little")]
    pub pad_4: u32,
    #[deku(endian = "little")]
    pub word8: u32,
    #[deku(ctx = "(*word8 as i64) >> 28_i64, *word8 as i64 as u32")]
    pub body: Diag0xb110Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64, arg0: u32", id = "id")]
pub enum Diag0xb110Body {
    #[deku(id = "0")]
    MsgrMessageId0(#[deku(ctx = "arg0")] MsgrMessage),
    #[deku(id = "1")]
    MsgrMessageId1(#[deku(ctx = "arg0")] MsgrMessage),
    #[deku(id = "12")]
    PointerForm(PointerForm),
    #[deku(id_pat = "_", writer = "match self { Self::Undecoded(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    Undecoded(Undecoded),
}

impl crate::rt::Dump for Diag0xb110Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb110Body::MsgrMessageId0(v) => crate::rt::Dump::dump(v, o),
            Diag0xb110Body::MsgrMessageId1(v) => crate::rt::Dump::dump(v, o),
            Diag0xb110Body::PointerForm(v) => crate::rt::Dump::dump(v, o),
            Diag0xb110Body::Undecoded(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb110 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"log_qtimer\":");
        crate::rt::Dump::dump(&self.log_qtimer, o);
        o.push_str(",\"pad_4\":");
        crate::rt::Dump::dump(&self.pad_4, o);
        o.push_str(",\"word8\":");
        crate::rt::Dump::dump(&self.word8, o);
        o.push_str(",\"body\":");
        crate::rt::Dump::dump(&self.body, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "umid: u32")]
pub struct MsgrMessage {
    #[deku(skip, default = "umid")]
    pub umid: u32,
    #[deku(endian = "little")]
    pub sender: u16,
    pub proc: u8,
    pub zero_15: u8,
    pub priority: u8,
    pub zero_17: u8,
    pub init_arg: u8,
    pub zero_19: u8,
    #[deku(endian = "little")]
    pub send_qtimer: u32,
    #[deku(read_all)]
    pub payload: Vec<u8>,
}

impl MsgrMessage {
    pub fn umid_id(&self) -> i64 {
        (self.umid as i64) & 255_i64
    }
    pub fn umid_type(&self) -> i64 {
        ((self.umid as i64) >> 8_i64) & 255_i64
    }
    pub fn umid_module(&self) -> i64 {
        ((self.umid as i64) >> 16_i64) & 255_i64
    }
    pub fn umid_tech(&self) -> i64 {
        ((self.umid as i64) >> 24_i64) & 255_i64
    }
}

impl crate::rt::Dump for MsgrMessage {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sender\":");
        crate::rt::Dump::dump(&self.sender, o);
        o.push_str(",\"proc\":");
        crate::rt::Dump::dump(&self.proc, o);
        o.push_str(",\"zero_15\":");
        crate::rt::Dump::dump(&self.zero_15, o);
        o.push_str(",\"priority\":");
        crate::rt::Dump::dump(&self.priority, o);
        o.push_str(",\"zero_17\":");
        crate::rt::Dump::dump(&self.zero_17, o);
        o.push_str(",\"init_arg\":");
        crate::rt::Dump::dump(&self.init_arg, o);
        o.push_str(",\"zero_19\":");
        crate::rt::Dump::dump(&self.zero_19, o);
        o.push_str(",\"send_qtimer\":");
        crate::rt::Dump::dump(&self.send_qtimer, o);
        o.push_str(",\"payload\":");
        crate::rt::Dump::dump(&self.payload, o);
        o.push_str(",\"umid_id\":");
        crate::rt::Dump::dump(&self.umid_id(), o);
        o.push_str(",\"umid_type\":");
        crate::rt::Dump::dump(&self.umid_type(), o);
        o.push_str(",\"umid_module\":");
        crate::rt::Dump::dump(&self.umid_module(), o);
        o.push_str(",\"umid_tech\":");
        crate::rt::Dump::dump(&self.umid_tech(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct PointerForm {
    #[deku(read_all)]
    pub stack: Vec<u8>,
}

impl crate::rt::Dump for PointerForm {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"stack\":");
        crate::rt::Dump::dump(&self.stack, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Undecoded {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for Undecoded {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}
