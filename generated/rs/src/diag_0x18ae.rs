// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x18ae.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x18ae, 0")]
pub struct Diag0x18ae {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x18aeBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x18aeBody {
    #[deku(id = "4")]
    V04V05Id4(V04V05),
    #[deku(id = "5")]
    V04V05Id5(V04V05),
    #[deku(id = "6")]
    V06(V06),
    #[deku(id = "7")]
    V07(V07),
    #[deku(id = "8")]
    V08(V08),
    #[deku(id = "9")]
    V09(V09),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x18aeBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x18aeBody::V04V05Id4(v) => crate::rt::Dump::dump(v, o),
            Diag0x18aeBody::V04V05Id5(v) => crate::rt::Dump::dump(v, o),
            Diag0x18aeBody::V06(v) => crate::rt::Dump::dump(v, o),
            Diag0x18aeBody::V07(v) => crate::rt::Dump::dump(v, o),
            Diag0x18aeBody::V08(v) => crate::rt::Dump::dump(v, o),
            Diag0x18aeBody::V09(v) => crate::rt::Dump::dump(v, o),
            Diag0x18aeBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x18ae {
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
pub struct V04V05 {
    pub event: u8,
    #[deku(ctx = "*event as i64")]
    pub ev: V04V05Ev,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V04V05Ev {
    #[deku(id = "4")]
    TimerCompact(TimerCompact),
    #[deku(id = "1")]
    SlotArray(SlotArray),
    #[deku(id = "8")]
    Gettic(Gettic),
    #[deku(id_pat = "_", writer = "match self { Self::OpaqueEvent(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    OpaqueEvent(OpaqueEvent),
}

impl crate::rt::Dump for V04V05Ev {
    fn dump(&self, o: &mut String) {
        match self {
            V04V05Ev::TimerCompact(v) => crate::rt::Dump::dump(v, o),
            V04V05Ev::SlotArray(v) => crate::rt::Dump::dump(v, o),
            V04V05Ev::Gettic(v) => crate::rt::Dump::dump(v, o),
            V04V05Ev::OpaqueEvent(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V04V05 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"event\":");
        crate::rt::Dump::dump(&self.event, o);
        o.push_str(",\"ev\":");
        crate::rt::Dump::dump(&self.ev, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V06 {
    pub event: u8,
    #[deku(ctx = "*event as i64")]
    pub ev: V06Ev,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V06Ev {
    #[deku(id = "4")]
    Timer16(Timer16),
    #[deku(id = "9")]
    GtsTime(GtsTime),
    #[deku(id_pat = "_", writer = "match self { Self::OpaqueEvent(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    OpaqueEvent(OpaqueEvent),
}

impl crate::rt::Dump for V06Ev {
    fn dump(&self, o: &mut String) {
        match self {
            V06Ev::Timer16(v) => crate::rt::Dump::dump(v, o),
            V06Ev::GtsTime(v) => crate::rt::Dump::dump(v, o),
            V06Ev::OpaqueEvent(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V06 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"event\":");
        crate::rt::Dump::dump(&self.event, o);
        o.push_str(",\"ev\":");
        crate::rt::Dump::dump(&self.ev, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V07 {
    pub event: u8,
    #[deku(ctx = "*event as i64")]
    pub ev: V07Ev,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V07Ev {
    #[deku(id = "8")]
    Gettic(Gettic),
    #[deku(id_pat = "_", writer = "match self { Self::OpaqueEvent(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    OpaqueEvent(OpaqueEvent),
}

impl crate::rt::Dump for V07Ev {
    fn dump(&self, o: &mut String) {
        match self {
            V07Ev::Gettic(v) => crate::rt::Dump::dump(v, o),
            V07Ev::OpaqueEvent(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V07 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"event\":");
        crate::rt::Dump::dump(&self.event, o);
        o.push_str(",\"ev\":");
        crate::rt::Dump::dump(&self.ev, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V08 {
    pub event: u8,
    #[deku(ctx = "*event as i64")]
    pub ev: V08Ev,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V08Ev {
    #[deku(id = "9")]
    GtsTime(GtsTime),
    #[deku(id_pat = "_", writer = "match self { Self::OpaqueEvent(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    OpaqueEvent(OpaqueEvent),
}

impl crate::rt::Dump for V08Ev {
    fn dump(&self, o: &mut String) {
        match self {
            V08Ev::GtsTime(v) => crate::rt::Dump::dump(v, o),
            V08Ev::OpaqueEvent(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V08 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"event\":");
        crate::rt::Dump::dump(&self.event, o);
        o.push_str(",\"ev\":");
        crate::rt::Dump::dump(&self.ev, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V09 {
    pub event: u8,
    #[deku(ctx = "*event as i64")]
    pub ev: V09Ev,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V09Ev {
    #[deku(id = "9")]
    GtsTimeV09(GtsTimeV09),
    #[deku(id_pat = "_", writer = "match self { Self::OpaqueEvent(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    OpaqueEvent(OpaqueEvent),
}

impl crate::rt::Dump for V09Ev {
    fn dump(&self, o: &mut String) {
        match self {
            V09Ev::GtsTimeV09(v) => crate::rt::Dump::dump(v, o),
            V09Ev::OpaqueEvent(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V09 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"event\":");
        crate::rt::Dump::dump(&self.event, o);
        o.push_str(",\"ev\":");
        crate::rt::Dump::dump(&self.ev, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct GtsTimeV09 {
    #[deku(reader = "crate::rt::read_sized(deku::reader, usize::try_from(73_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, ())", writer = "crate::rt::write_sized(deku::writer, usize::try_from(73_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?, rec, ())")]
    pub rec: GtsTime,
    #[deku(read_all)]
    pub raw_75_85: Vec<u8>,
}

impl crate::rt::Dump for GtsTimeV09 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rec\":");
        crate::rt::Dump::dump(&self.rec, o);
        o.push_str(",\"raw_75_85\":");
        crate::rt::Dump::dump(&self.raw_75_85, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct TimerCompact {
    pub b2: u8,
    #[deku(endian = "little")]
    pub timer_19m2: u64,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl crate::rt::Dump for TimerCompact {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"b2\":");
        crate::rt::Dump::dump(&self.b2, o);
        o.push_str(",\"timer_19m2\":");
        crate::rt::Dump::dump(&self.timer_19m2, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Gettic {
    pub b2: u8,
    #[deku(endian = "little")]
    pub gettic_tic: u32,
    #[deku(endian = "little")]
    pub gettic_ms: u32,
    #[deku(endian = "little")]
    pub gettic_u32_11: u32,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl crate::rt::Dump for Gettic {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"b2\":");
        crate::rt::Dump::dump(&self.b2, o);
        o.push_str(",\"gettic_tic\":");
        crate::rt::Dump::dump(&self.gettic_tic, o);
        o.push_str(",\"gettic_ms\":");
        crate::rt::Dump::dump(&self.gettic_ms, o);
        o.push_str(",\"gettic_u32_11\":");
        crate::rt::Dump::dump(&self.gettic_u32_11, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SlotArray {
    pub b2: u8,
    #[deku(endian = "little")]
    pub timer_19m2: u64,
    #[deku(count = "usize::try_from(15_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub hdr_rest_raw: Vec<u8>,
    #[deku(count = "usize::try_from(20_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub slots: Vec<Slot>,
    #[deku(read_all)]
    pub trailer_raw: Vec<u8>,
}

impl crate::rt::Dump for SlotArray {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"b2\":");
        crate::rt::Dump::dump(&self.b2, o);
        o.push_str(",\"timer_19m2\":");
        crate::rt::Dump::dump(&self.timer_19m2, o);
        o.push_str(",\"hdr_rest_raw\":");
        crate::rt::Dump::dump(&self.hdr_rest_raw, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push_str(",\"trailer_raw\":");
        crate::rt::Dump::dump(&self.trailer_raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Slot {
    pub field0_u8: u8,
    #[deku(endian = "little")]
    pub counter_a: u16,
    #[deku(count = "usize::try_from(9_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub rsv_3_12: Vec<u8>,
    #[deku(endian = "little")]
    pub index_u16: u16,
    #[deku(endian = "little")]
    pub counter_b: u16,
    pub marker: u8,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub rsv_17_20: Vec<u8>,
}

impl crate::rt::Dump for Slot {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"field0_u8\":");
        crate::rt::Dump::dump(&self.field0_u8, o);
        o.push_str(",\"counter_a\":");
        crate::rt::Dump::dump(&self.counter_a, o);
        o.push_str(",\"rsv_3_12\":");
        crate::rt::Dump::dump(&self.rsv_3_12, o);
        o.push_str(",\"index_u16\":");
        crate::rt::Dump::dump(&self.index_u16, o);
        o.push_str(",\"counter_b\":");
        crate::rt::Dump::dump(&self.counter_b, o);
        o.push_str(",\"marker\":");
        crate::rt::Dump::dump(&self.marker, o);
        o.push_str(",\"rsv_17_20\":");
        crate::rt::Dump::dump(&self.rsv_17_20, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Timer16 {
    pub b2: u8,
    pub b3: u8,
    #[deku(endian = "little")]
    pub timer_19m2: u64,
    #[deku(read_all)]
    pub tail: Vec<u8>,
}

impl crate::rt::Dump for Timer16 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"b2\":");
        crate::rt::Dump::dump(&self.b2, o);
        o.push_str(",\"b3\":");
        crate::rt::Dump::dump(&self.b3, o);
        o.push_str(",\"timer_19m2\":");
        crate::rt::Dump::dump(&self.timer_19m2, o);
        o.push_str(",\"tail\":");
        crate::rt::Dump::dump(&self.tail, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct GtsTime {
    #[deku(count = "usize::try_from(4_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw_2_6: Vec<u8>,
    pub gts_time_src: u8,
    #[deku(endian = "little")]
    pub gps_week: u16,
    #[deku(endian = "little")]
    pub gps_msec: u32,
    #[deku(endian = "little")]
    pub clock_bias_s: f32,
    #[deku(endian = "little")]
    pub time_unc_s: f64,
    pub raw_25: u8,
    #[deku(endian = "little")]
    pub ustmr: u64,
    pub raw_34: u8,
    #[deku(endian = "little")]
    pub raw_u32_35: u32,
    #[deku(endian = "little")]
    pub fcount: u32,
    pub raw_43: u8,
    #[deku(endian = "little")]
    pub raw_i32_44: i32,
    #[deku(endian = "little")]
    pub raw_u32_48: u32,
    #[deku(read_all)]
    pub raw_52_75: Vec<u8>,
}

impl crate::rt::Dump for GtsTime {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw_2_6\":");
        crate::rt::Dump::dump(&self.raw_2_6, o);
        o.push_str(",\"gts_time_src\":");
        crate::rt::Dump::dump(&self.gts_time_src, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"gps_msec\":");
        crate::rt::Dump::dump(&self.gps_msec, o);
        o.push_str(",\"clock_bias_s\":");
        crate::rt::Dump::dump(&self.clock_bias_s, o);
        o.push_str(",\"time_unc_s\":");
        crate::rt::Dump::dump(&self.time_unc_s, o);
        o.push_str(",\"raw_25\":");
        crate::rt::Dump::dump(&self.raw_25, o);
        o.push_str(",\"ustmr\":");
        crate::rt::Dump::dump(&self.ustmr, o);
        o.push_str(",\"raw_34\":");
        crate::rt::Dump::dump(&self.raw_34, o);
        o.push_str(",\"raw_u32_35\":");
        crate::rt::Dump::dump(&self.raw_u32_35, o);
        o.push_str(",\"fcount\":");
        crate::rt::Dump::dump(&self.fcount, o);
        o.push_str(",\"raw_43\":");
        crate::rt::Dump::dump(&self.raw_43, o);
        o.push_str(",\"raw_i32_44\":");
        crate::rt::Dump::dump(&self.raw_i32_44, o);
        o.push_str(",\"raw_u32_48\":");
        crate::rt::Dump::dump(&self.raw_u32_48, o);
        o.push_str(",\"raw_52_75\":");
        crate::rt::Dump::dump(&self.raw_52_75, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct OpaqueEvent {
    #[deku(read_all)]
    pub rest: Vec<u8>,
}

impl crate::rt::Dump for OpaqueEvent {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"rest\":");
        crate::rt::Dump::dump(&self.rest, o);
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
