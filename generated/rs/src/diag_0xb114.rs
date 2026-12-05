// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb114.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb114, 0")]
pub struct Diag0xb114 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb114Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb114Body {
    #[deku(id = "1")]
    V01(V01),
    #[deku(id = "43")]
    V2b(V2b),
    #[deku(id = "101")]
    V65(V65),
    #[deku(id = "122")]
    V7a(V7a),
    #[deku(id = "141")]
    V8d(V8d),
    #[deku(id = "161")]
    Va1(Va1),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb114Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb114Body::V01(v) => crate::rt::Dump::dump(v, o),
            Diag0xb114Body::V2b(v) => crate::rt::Dump::dump(v, o),
            Diag0xb114Body::V65(v) => crate::rt::Dump::dump(v, o),
            Diag0xb114Body::V7a(v) => crate::rt::Dump::dump(v, o),
            Diag0xb114Body::V8d(v) => crate::rt::Dump::dump(v, o),
            Diag0xb114Body::Va1(v) => crate::rt::Dump::dump(v, o),
            Diag0xb114Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb114 {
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
    pub hdr_b1: u8,
    #[deku(endian = "little")]
    pub hdr_w2: u16,
    #[deku(endian = "little")]
    pub timing0_word: u32,
    #[deku(endian = "little")]
    pub timing1_word: u32,
    #[deku(count = "usize::try_from((*hdr_b1 as i64) & 31_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub records: Vec<RecordV01>,
}

impl V01 {
    pub fn num_records(&self) -> i64 {
        (self.hdr_b1 as i64) & 31_i64
    }
    pub fn sub_fn(&self) -> i64 {
        ((self.hdr_b1 as i64) >> 5_i64) | (((self.hdr_w2 as i64) & 1_i64) << 3_i64)
    }
    pub fn sys_fn(&self) -> i64 {
        ((self.hdr_w2 as i64) >> 1_i64) & 1023_i64
    }
    pub fn hdr_hi5(&self) -> i64 {
        (self.hdr_w2 as i64) >> 11_i64
    }
    pub fn config_word(&self) -> i64 {
        self.timing0_word as i64
    }
    pub fn frame_timing0(&self) -> i64 {
        (self.timing0_word as i64) & 524287_i64
    }
    pub fn frame_timing0_hi13(&self) -> i64 {
        (self.timing0_word as i64) >> 19_i64
    }
    pub fn frame_timing1(&self) -> i64 {
        (self.timing1_word as i64) & 524287_i64
    }
    pub fn frame_timing1_hi13(&self) -> i64 {
        (self.timing1_word as i64) >> 19_i64
    }
}

impl crate::rt::Dump for V01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_w2\":");
        crate::rt::Dump::dump(&self.hdr_w2, o);
        o.push_str(",\"timing0_word\":");
        crate::rt::Dump::dump(&self.timing0_word, o);
        o.push_str(",\"timing1_word\":");
        crate::rt::Dump::dump(&self.timing1_word, o);
        o.push_str(",\"records\":");
        crate::rt::Dump::dump(&self.records, o);
        o.push_str(",\"num_records\":");
        crate::rt::Dump::dump(&self.num_records(), o);
        o.push_str(",\"sub_fn\":");
        crate::rt::Dump::dump(&self.sub_fn(), o);
        o.push_str(",\"sys_fn\":");
        crate::rt::Dump::dump(&self.sys_fn(), o);
        o.push_str(",\"hdr_hi5\":");
        crate::rt::Dump::dump(&self.hdr_hi5(), o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word(), o);
        o.push_str(",\"frame_timing0\":");
        crate::rt::Dump::dump(&self.frame_timing0(), o);
        o.push_str(",\"frame_timing0_hi13\":");
        crate::rt::Dump::dump(&self.frame_timing0_hi13(), o);
        o.push_str(",\"frame_timing1\":");
        crate::rt::Dump::dump(&self.frame_timing1(), o);
        o.push_str(",\"frame_timing1_hi13\":");
        crate::rt::Dump::dump(&self.frame_timing1_hi13(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RecordV01 {
    #[deku(endian = "little")]
    pub adj_lo: u16,
    pub adj2: i8,
}

impl RecordV01 {
    pub fn adj0(&self) -> i64 {
        if ((self.adj_lo as i64) & 2047_i64) >= 1024_i64 { ((self.adj_lo as i64) & 2047_i64) - 2048_i64 } else { (self.adj_lo as i64) & 2047_i64 }
    }
    pub fn adj1(&self) -> i64 {
        if ((self.adj_lo as i64) >> 11_i64) >= 16_i64 { ((self.adj_lo as i64) >> 11_i64) - 32_i64 } else { (self.adj_lo as i64) >> 11_i64 }
    }
}

impl crate::rt::Dump for RecordV01 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"adj_lo\":");
        crate::rt::Dump::dump(&self.adj_lo, o);
        o.push_str(",\"adj2\":");
        crate::rt::Dump::dump(&self.adj2, o);
        o.push_str(",\"adj0\":");
        crate::rt::Dump::dump(&self.adj0(), o);
        o.push_str(",\"adj1\":");
        crate::rt::Dump::dump(&self.adj1(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V2b {
    pub hdr_b1: u8,
    #[deku(endian = "little")]
    pub hdr_w2: u16,
    #[deku(endian = "little")]
    pub timing0_word: u32,
    #[deku(endian = "little")]
    pub timing1_word: u32,
    #[deku(count = "usize::try_from((*hdr_b1 as i64) & 31_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub records: Vec<RecordV2b>,
}

impl V2b {
    pub fn num_records(&self) -> i64 {
        (self.hdr_b1 as i64) & 31_i64
    }
    pub fn sub_fn(&self) -> i64 {
        ((self.hdr_b1 as i64) >> 5_i64) | (((self.hdr_w2 as i64) & 1_i64) << 3_i64)
    }
    pub fn sys_fn(&self) -> i64 {
        ((self.hdr_w2 as i64) >> 1_i64) & 1023_i64
    }
    pub fn hdr_hi5(&self) -> i64 {
        (self.hdr_w2 as i64) >> 11_i64
    }
    pub fn config_word(&self) -> i64 {
        self.timing0_word as i64
    }
    pub fn frame_timing0(&self) -> i64 {
        (self.timing0_word as i64) & 524287_i64
    }
    pub fn frame_timing0_hi13(&self) -> i64 {
        (self.timing0_word as i64) >> 19_i64
    }
    pub fn frame_timing1(&self) -> i64 {
        (self.timing1_word as i64) & 524287_i64
    }
    pub fn frame_timing1_hi13(&self) -> i64 {
        (self.timing1_word as i64) >> 19_i64
    }
}

impl crate::rt::Dump for V2b {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_w2\":");
        crate::rt::Dump::dump(&self.hdr_w2, o);
        o.push_str(",\"timing0_word\":");
        crate::rt::Dump::dump(&self.timing0_word, o);
        o.push_str(",\"timing1_word\":");
        crate::rt::Dump::dump(&self.timing1_word, o);
        o.push_str(",\"records\":");
        crate::rt::Dump::dump(&self.records, o);
        o.push_str(",\"num_records\":");
        crate::rt::Dump::dump(&self.num_records(), o);
        o.push_str(",\"sub_fn\":");
        crate::rt::Dump::dump(&self.sub_fn(), o);
        o.push_str(",\"sys_fn\":");
        crate::rt::Dump::dump(&self.sys_fn(), o);
        o.push_str(",\"hdr_hi5\":");
        crate::rt::Dump::dump(&self.hdr_hi5(), o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word(), o);
        o.push_str(",\"frame_timing0\":");
        crate::rt::Dump::dump(&self.frame_timing0(), o);
        o.push_str(",\"frame_timing0_hi13\":");
        crate::rt::Dump::dump(&self.frame_timing0_hi13(), o);
        o.push_str(",\"frame_timing1\":");
        crate::rt::Dump::dump(&self.frame_timing1(), o);
        o.push_str(",\"frame_timing1_hi13\":");
        crate::rt::Dump::dump(&self.frame_timing1_hi13(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RecordV2b {
    #[deku(endian = "little")]
    pub adj_lo: u16,
    pub adj2: i8,
    pub rec_flags: u8,
    #[deku(endian = "little")]
    pub timer0: u32,
    #[deku(endian = "little")]
    pub timer1: u32,
    #[deku(endian = "little")]
    pub pair_a0: u16,
    #[deku(endian = "little")]
    pub pair_a1: u16,
    #[deku(endian = "little")]
    pub pair_b0: u16,
    #[deku(endian = "little")]
    pub pair_b1: u16,
    #[deku(endian = "little")]
    pub ts_ticks: u32,
    #[deku(endian = "little")]
    pub s32_tail: i32,
}

impl RecordV2b {
    pub fn adj0(&self) -> i64 {
        if ((self.adj_lo as i64) & 2047_i64) >= 1024_i64 { ((self.adj_lo as i64) & 2047_i64) - 2048_i64 } else { (self.adj_lo as i64) & 2047_i64 }
    }
    pub fn adj1(&self) -> i64 {
        if ((self.adj_lo as i64) >> 11_i64) >= 16_i64 { ((self.adj_lo as i64) >> 11_i64) - 32_i64 } else { (self.adj_lo as i64) >> 11_i64 }
    }
}

impl crate::rt::Dump for RecordV2b {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"adj_lo\":");
        crate::rt::Dump::dump(&self.adj_lo, o);
        o.push_str(",\"adj2\":");
        crate::rt::Dump::dump(&self.adj2, o);
        o.push_str(",\"rec_flags\":");
        crate::rt::Dump::dump(&self.rec_flags, o);
        o.push_str(",\"timer0\":");
        crate::rt::Dump::dump(&self.timer0, o);
        o.push_str(",\"timer1\":");
        crate::rt::Dump::dump(&self.timer1, o);
        o.push_str(",\"pair_a0\":");
        crate::rt::Dump::dump(&self.pair_a0, o);
        o.push_str(",\"pair_a1\":");
        crate::rt::Dump::dump(&self.pair_a1, o);
        o.push_str(",\"pair_b0\":");
        crate::rt::Dump::dump(&self.pair_b0, o);
        o.push_str(",\"pair_b1\":");
        crate::rt::Dump::dump(&self.pair_b1, o);
        o.push_str(",\"ts_ticks\":");
        crate::rt::Dump::dump(&self.ts_ticks, o);
        o.push_str(",\"s32_tail\":");
        crate::rt::Dump::dump(&self.s32_tail, o);
        o.push_str(",\"adj0\":");
        crate::rt::Dump::dump(&self.adj0(), o);
        o.push_str(",\"adj1\":");
        crate::rt::Dump::dump(&self.adj1(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V65 {
    pub hdr_b1: u8,
    #[deku(endian = "little")]
    pub hdr_w2: u16,
    #[deku(endian = "little")]
    pub timing0_word: u32,
    #[deku(endian = "little")]
    pub timing1_word: u32,
    #[deku(count = "usize::try_from((*hdr_b1 as i64) & 31_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub records: Vec<RecordV65>,
}

impl V65 {
    pub fn num_records(&self) -> i64 {
        (self.hdr_b1 as i64) & 31_i64
    }
    pub fn sub_fn(&self) -> i64 {
        ((self.hdr_b1 as i64) >> 5_i64) | (((self.hdr_w2 as i64) & 1_i64) << 3_i64)
    }
    pub fn sys_fn(&self) -> i64 {
        ((self.hdr_w2 as i64) >> 1_i64) & 1023_i64
    }
    pub fn hdr_hi5(&self) -> i64 {
        (self.hdr_w2 as i64) >> 11_i64
    }
    pub fn config_word(&self) -> i64 {
        self.timing0_word as i64
    }
    pub fn frame_timing0(&self) -> i64 {
        (self.timing0_word as i64) & 524287_i64
    }
    pub fn frame_timing0_hi13(&self) -> i64 {
        (self.timing0_word as i64) >> 19_i64
    }
    pub fn frame_timing1(&self) -> i64 {
        (self.timing1_word as i64) & 524287_i64
    }
    pub fn frame_timing1_hi13(&self) -> i64 {
        (self.timing1_word as i64) >> 19_i64
    }
}

impl crate::rt::Dump for V65 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_w2\":");
        crate::rt::Dump::dump(&self.hdr_w2, o);
        o.push_str(",\"timing0_word\":");
        crate::rt::Dump::dump(&self.timing0_word, o);
        o.push_str(",\"timing1_word\":");
        crate::rt::Dump::dump(&self.timing1_word, o);
        o.push_str(",\"records\":");
        crate::rt::Dump::dump(&self.records, o);
        o.push_str(",\"num_records\":");
        crate::rt::Dump::dump(&self.num_records(), o);
        o.push_str(",\"sub_fn\":");
        crate::rt::Dump::dump(&self.sub_fn(), o);
        o.push_str(",\"sys_fn\":");
        crate::rt::Dump::dump(&self.sys_fn(), o);
        o.push_str(",\"hdr_hi5\":");
        crate::rt::Dump::dump(&self.hdr_hi5(), o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word(), o);
        o.push_str(",\"frame_timing0\":");
        crate::rt::Dump::dump(&self.frame_timing0(), o);
        o.push_str(",\"frame_timing0_hi13\":");
        crate::rt::Dump::dump(&self.frame_timing0_hi13(), o);
        o.push_str(",\"frame_timing1\":");
        crate::rt::Dump::dump(&self.frame_timing1(), o);
        o.push_str(",\"frame_timing1_hi13\":");
        crate::rt::Dump::dump(&self.frame_timing1_hi13(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RecordV65 {
    #[deku(endian = "little")]
    pub adj_lo: u16,
    pub adj2: i8,
    pub rec_flags: u8,
    #[deku(endian = "little")]
    pub timer0: u32,
    #[deku(endian = "little")]
    pub timer1: u32,
    #[deku(endian = "little")]
    pub zero12: u32,
    #[deku(endian = "little")]
    pub zero16: u32,
    #[deku(endian = "little")]
    pub pair_a0: u16,
    #[deku(endian = "little")]
    pub pair_a1: u16,
    #[deku(endian = "little")]
    pub zero24: u32,
    #[deku(endian = "little")]
    pub pair_b0: u16,
    #[deku(endian = "little")]
    pub pair_b1: u16,
    #[deku(endian = "little")]
    pub zero32: u32,
    #[deku(endian = "little")]
    pub ts_ticks: u32,
    #[deku(endian = "little")]
    pub s32_tail: i32,
}

impl RecordV65 {
    pub fn adj0(&self) -> i64 {
        if ((self.adj_lo as i64) & 2047_i64) >= 1024_i64 { ((self.adj_lo as i64) & 2047_i64) - 2048_i64 } else { (self.adj_lo as i64) & 2047_i64 }
    }
    pub fn adj1(&self) -> i64 {
        if ((self.adj_lo as i64) >> 11_i64) >= 16_i64 { ((self.adj_lo as i64) >> 11_i64) - 32_i64 } else { (self.adj_lo as i64) >> 11_i64 }
    }
}

impl crate::rt::Dump for RecordV65 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"adj_lo\":");
        crate::rt::Dump::dump(&self.adj_lo, o);
        o.push_str(",\"adj2\":");
        crate::rt::Dump::dump(&self.adj2, o);
        o.push_str(",\"rec_flags\":");
        crate::rt::Dump::dump(&self.rec_flags, o);
        o.push_str(",\"timer0\":");
        crate::rt::Dump::dump(&self.timer0, o);
        o.push_str(",\"timer1\":");
        crate::rt::Dump::dump(&self.timer1, o);
        o.push_str(",\"zero12\":");
        crate::rt::Dump::dump(&self.zero12, o);
        o.push_str(",\"zero16\":");
        crate::rt::Dump::dump(&self.zero16, o);
        o.push_str(",\"pair_a0\":");
        crate::rt::Dump::dump(&self.pair_a0, o);
        o.push_str(",\"pair_a1\":");
        crate::rt::Dump::dump(&self.pair_a1, o);
        o.push_str(",\"zero24\":");
        crate::rt::Dump::dump(&self.zero24, o);
        o.push_str(",\"pair_b0\":");
        crate::rt::Dump::dump(&self.pair_b0, o);
        o.push_str(",\"pair_b1\":");
        crate::rt::Dump::dump(&self.pair_b1, o);
        o.push_str(",\"zero32\":");
        crate::rt::Dump::dump(&self.zero32, o);
        o.push_str(",\"ts_ticks\":");
        crate::rt::Dump::dump(&self.ts_ticks, o);
        o.push_str(",\"s32_tail\":");
        crate::rt::Dump::dump(&self.s32_tail, o);
        o.push_str(",\"adj0\":");
        crate::rt::Dump::dump(&self.adj0(), o);
        o.push_str(",\"adj1\":");
        crate::rt::Dump::dump(&self.adj1(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V7a {
    pub hdr_b1: u8,
    #[deku(endian = "little")]
    pub hdr_w2: u16,
    #[deku(endian = "little")]
    pub timing0_word: u32,
    #[deku(endian = "little")]
    pub timing1_word: u32,
    #[deku(endian = "little")]
    pub ts_counter: u32,
    #[deku(count = "usize::try_from((*hdr_b1 as i64) & 31_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub records: Vec<RecordV7a>,
}

impl V7a {
    pub fn num_records(&self) -> i64 {
        (self.hdr_b1 as i64) & 31_i64
    }
    pub fn sub_fn(&self) -> i64 {
        ((self.hdr_b1 as i64) >> 5_i64) | (((self.hdr_w2 as i64) & 1_i64) << 3_i64)
    }
    pub fn sys_fn(&self) -> i64 {
        ((self.hdr_w2 as i64) >> 1_i64) & 1023_i64
    }
    pub fn hdr_hi5(&self) -> i64 {
        (self.hdr_w2 as i64) >> 11_i64
    }
    pub fn config_word(&self) -> i64 {
        self.timing0_word as i64
    }
    pub fn frame_timing0(&self) -> i64 {
        (self.timing0_word as i64) & 524287_i64
    }
    pub fn frame_timing0_hi13(&self) -> i64 {
        (self.timing0_word as i64) >> 19_i64
    }
    pub fn frame_timing1(&self) -> i64 {
        (self.timing1_word as i64) & 524287_i64
    }
    pub fn frame_timing1_hi13(&self) -> i64 {
        (self.timing1_word as i64) >> 19_i64
    }
}

impl crate::rt::Dump for V7a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_w2\":");
        crate::rt::Dump::dump(&self.hdr_w2, o);
        o.push_str(",\"timing0_word\":");
        crate::rt::Dump::dump(&self.timing0_word, o);
        o.push_str(",\"timing1_word\":");
        crate::rt::Dump::dump(&self.timing1_word, o);
        o.push_str(",\"ts_counter\":");
        crate::rt::Dump::dump(&self.ts_counter, o);
        o.push_str(",\"records\":");
        crate::rt::Dump::dump(&self.records, o);
        o.push_str(",\"num_records\":");
        crate::rt::Dump::dump(&self.num_records(), o);
        o.push_str(",\"sub_fn\":");
        crate::rt::Dump::dump(&self.sub_fn(), o);
        o.push_str(",\"sys_fn\":");
        crate::rt::Dump::dump(&self.sys_fn(), o);
        o.push_str(",\"hdr_hi5\":");
        crate::rt::Dump::dump(&self.hdr_hi5(), o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word(), o);
        o.push_str(",\"frame_timing0\":");
        crate::rt::Dump::dump(&self.frame_timing0(), o);
        o.push_str(",\"frame_timing0_hi13\":");
        crate::rt::Dump::dump(&self.frame_timing0_hi13(), o);
        o.push_str(",\"frame_timing1\":");
        crate::rt::Dump::dump(&self.frame_timing1(), o);
        o.push_str(",\"frame_timing1_hi13\":");
        crate::rt::Dump::dump(&self.frame_timing1_hi13(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RecordV7a {
    #[deku(endian = "little")]
    pub adj_lo: u16,
    pub adj2: i8,
    pub rec_flags: u8,
    #[deku(endian = "little")]
    pub pair_b0: u16,
    #[deku(endian = "little")]
    pub zero6: u16,
}

impl RecordV7a {
    pub fn adj0(&self) -> i64 {
        if ((self.adj_lo as i64) & 2047_i64) >= 1024_i64 { ((self.adj_lo as i64) & 2047_i64) - 2048_i64 } else { (self.adj_lo as i64) & 2047_i64 }
    }
    pub fn adj1(&self) -> i64 {
        if ((self.adj_lo as i64) >> 11_i64) >= 16_i64 { ((self.adj_lo as i64) >> 11_i64) - 32_i64 } else { (self.adj_lo as i64) >> 11_i64 }
    }
}

impl crate::rt::Dump for RecordV7a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"adj_lo\":");
        crate::rt::Dump::dump(&self.adj_lo, o);
        o.push_str(",\"adj2\":");
        crate::rt::Dump::dump(&self.adj2, o);
        o.push_str(",\"rec_flags\":");
        crate::rt::Dump::dump(&self.rec_flags, o);
        o.push_str(",\"pair_b0\":");
        crate::rt::Dump::dump(&self.pair_b0, o);
        o.push_str(",\"zero6\":");
        crate::rt::Dump::dump(&self.zero6, o);
        o.push_str(",\"adj0\":");
        crate::rt::Dump::dump(&self.adj0(), o);
        o.push_str(",\"adj1\":");
        crate::rt::Dump::dump(&self.adj1(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V8d {
    pub hdr_b1: u8,
    #[deku(endian = "little")]
    pub hdr_w2: u16,
    #[deku(endian = "little")]
    pub timing0_word: u32,
    #[deku(endian = "little")]
    pub timing1_word: u32,
    #[deku(endian = "little")]
    pub ts_counter: u32,
    #[deku(count = "usize::try_from((*hdr_b1 as i64) & 31_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub records: Vec<RecordV8d>,
}

impl V8d {
    pub fn num_records(&self) -> i64 {
        (self.hdr_b1 as i64) & 31_i64
    }
    pub fn sub_fn(&self) -> i64 {
        ((self.hdr_b1 as i64) >> 5_i64) | (((self.hdr_w2 as i64) & 1_i64) << 3_i64)
    }
    pub fn sys_fn(&self) -> i64 {
        ((self.hdr_w2 as i64) >> 1_i64) & 1023_i64
    }
    pub fn hdr_hi5(&self) -> i64 {
        (self.hdr_w2 as i64) >> 11_i64
    }
    pub fn config_word(&self) -> i64 {
        self.timing0_word as i64
    }
    pub fn frame_timing0(&self) -> i64 {
        (self.timing0_word as i64) & 524287_i64
    }
    pub fn frame_timing0_hi13(&self) -> i64 {
        (self.timing0_word as i64) >> 19_i64
    }
    pub fn frame_timing1(&self) -> i64 {
        (self.timing1_word as i64) & 524287_i64
    }
    pub fn frame_timing1_hi13(&self) -> i64 {
        (self.timing1_word as i64) >> 19_i64
    }
}

impl crate::rt::Dump for V8d {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_w2\":");
        crate::rt::Dump::dump(&self.hdr_w2, o);
        o.push_str(",\"timing0_word\":");
        crate::rt::Dump::dump(&self.timing0_word, o);
        o.push_str(",\"timing1_word\":");
        crate::rt::Dump::dump(&self.timing1_word, o);
        o.push_str(",\"ts_counter\":");
        crate::rt::Dump::dump(&self.ts_counter, o);
        o.push_str(",\"records\":");
        crate::rt::Dump::dump(&self.records, o);
        o.push_str(",\"num_records\":");
        crate::rt::Dump::dump(&self.num_records(), o);
        o.push_str(",\"sub_fn\":");
        crate::rt::Dump::dump(&self.sub_fn(), o);
        o.push_str(",\"sys_fn\":");
        crate::rt::Dump::dump(&self.sys_fn(), o);
        o.push_str(",\"hdr_hi5\":");
        crate::rt::Dump::dump(&self.hdr_hi5(), o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word(), o);
        o.push_str(",\"frame_timing0\":");
        crate::rt::Dump::dump(&self.frame_timing0(), o);
        o.push_str(",\"frame_timing0_hi13\":");
        crate::rt::Dump::dump(&self.frame_timing0_hi13(), o);
        o.push_str(",\"frame_timing1\":");
        crate::rt::Dump::dump(&self.frame_timing1(), o);
        o.push_str(",\"frame_timing1_hi13\":");
        crate::rt::Dump::dump(&self.frame_timing1_hi13(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RecordV8d {
    #[deku(endian = "little")]
    pub adj_lo: u16,
    pub adj2: i8,
    pub rec_flags: u8,
    #[deku(endian = "little")]
    pub xo_ticks: u32,
    #[deku(endian = "little")]
    pub w8: u32,
    #[deku(endian = "little")]
    pub zero12: u32,
    #[deku(endian = "little")]
    pub s32_16: i32,
    #[deku(endian = "little")]
    pub s32_20: i32,
    #[deku(endian = "little")]
    pub w24: u32,
    #[deku(endian = "little")]
    pub w28: u32,
    #[deku(endian = "little")]
    pub w32: u32,
    #[deku(endian = "little")]
    pub zero36: u32,
    #[deku(endian = "little")]
    pub zero40: u32,
    #[deku(endian = "little")]
    pub zero44: u32,
}

impl RecordV8d {
    pub fn adj0(&self) -> i64 {
        if ((self.adj_lo as i64) & 2047_i64) >= 1024_i64 { ((self.adj_lo as i64) & 2047_i64) - 2048_i64 } else { (self.adj_lo as i64) & 2047_i64 }
    }
    pub fn adj1(&self) -> i64 {
        if ((self.adj_lo as i64) >> 11_i64) >= 16_i64 { ((self.adj_lo as i64) >> 11_i64) - 32_i64 } else { (self.adj_lo as i64) >> 11_i64 }
    }
}

impl crate::rt::Dump for RecordV8d {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"adj_lo\":");
        crate::rt::Dump::dump(&self.adj_lo, o);
        o.push_str(",\"adj2\":");
        crate::rt::Dump::dump(&self.adj2, o);
        o.push_str(",\"rec_flags\":");
        crate::rt::Dump::dump(&self.rec_flags, o);
        o.push_str(",\"xo_ticks\":");
        crate::rt::Dump::dump(&self.xo_ticks, o);
        o.push_str(",\"w8\":");
        crate::rt::Dump::dump(&self.w8, o);
        o.push_str(",\"zero12\":");
        crate::rt::Dump::dump(&self.zero12, o);
        o.push_str(",\"s32_16\":");
        crate::rt::Dump::dump(&self.s32_16, o);
        o.push_str(",\"s32_20\":");
        crate::rt::Dump::dump(&self.s32_20, o);
        o.push_str(",\"w24\":");
        crate::rt::Dump::dump(&self.w24, o);
        o.push_str(",\"w28\":");
        crate::rt::Dump::dump(&self.w28, o);
        o.push_str(",\"w32\":");
        crate::rt::Dump::dump(&self.w32, o);
        o.push_str(",\"zero36\":");
        crate::rt::Dump::dump(&self.zero36, o);
        o.push_str(",\"zero40\":");
        crate::rt::Dump::dump(&self.zero40, o);
        o.push_str(",\"zero44\":");
        crate::rt::Dump::dump(&self.zero44, o);
        o.push_str(",\"adj0\":");
        crate::rt::Dump::dump(&self.adj0(), o);
        o.push_str(",\"adj1\":");
        crate::rt::Dump::dump(&self.adj1(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Va1 {
    pub hdr_b1: u8,
    #[deku(endian = "little")]
    pub hdr_s16: i16,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(endian = "little")]
    pub ts_counter: u32,
    #[deku(endian = "little")]
    pub ts_counter_b: u32,
    #[deku(count = "usize::try_from((*hdr_b1 as i64) & 31_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub records: Vec<RecordVa1>,
}

impl Va1 {
    pub fn num_records(&self) -> i64 {
        (self.hdr_b1 as i64) & 31_i64
    }
    pub fn hdr_b1_hi3(&self) -> i64 {
        (self.hdr_b1 as i64) >> 5_i64
    }
    pub fn frame_timing0(&self) -> i64 {
        (self.config_word as i64) & 65535_i64
    }
    pub fn frame_timing1(&self) -> i64 {
        (self.config_word as i64) >> 16_i64
    }
}

impl crate::rt::Dump for Va1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"hdr_b1\":");
        crate::rt::Dump::dump(&self.hdr_b1, o);
        o.push_str(",\"hdr_s16\":");
        crate::rt::Dump::dump(&self.hdr_s16, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"ts_counter\":");
        crate::rt::Dump::dump(&self.ts_counter, o);
        o.push_str(",\"ts_counter_b\":");
        crate::rt::Dump::dump(&self.ts_counter_b, o);
        o.push_str(",\"records\":");
        crate::rt::Dump::dump(&self.records, o);
        o.push_str(",\"num_records\":");
        crate::rt::Dump::dump(&self.num_records(), o);
        o.push_str(",\"hdr_b1_hi3\":");
        crate::rt::Dump::dump(&self.hdr_b1_hi3(), o);
        o.push_str(",\"frame_timing0\":");
        crate::rt::Dump::dump(&self.frame_timing0(), o);
        o.push_str(",\"frame_timing1\":");
        crate::rt::Dump::dump(&self.frame_timing1(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct RecordVa1 {
    #[deku(endian = "little")]
    pub fn_word: u16,
    #[deku(endian = "little")]
    pub adj0: i16,
    #[deku(endian = "little")]
    pub adj1: i16,
    #[deku(endian = "little")]
    pub adj2: i16,
    #[deku(endian = "little")]
    pub rec_flags: u32,
    #[deku(endian = "little")]
    pub xo_ticks: u32,
    #[deku(endian = "little")]
    pub w8: u32,
    #[deku(endian = "little")]
    pub s32_16: i32,
    #[deku(endian = "little")]
    pub s32_20: i32,
    #[deku(endian = "little")]
    pub w24: u32,
    #[deku(endian = "little")]
    pub w28: u32,
    #[deku(endian = "little")]
    pub w32: u32,
    #[deku(endian = "little")]
    pub zero40: u32,
    #[deku(endian = "little")]
    pub zero44: u32,
}

impl RecordVa1 {
    pub fn sys_fn(&self) -> i64 {
        (self.fn_word as i64) & 1023_i64
    }
    pub fn sub_fn(&self) -> i64 {
        ((self.fn_word as i64) >> 10_i64) & 15_i64
    }
}

impl crate::rt::Dump for RecordVa1 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"fn_word\":");
        crate::rt::Dump::dump(&self.fn_word, o);
        o.push_str(",\"adj0\":");
        crate::rt::Dump::dump(&self.adj0, o);
        o.push_str(",\"adj1\":");
        crate::rt::Dump::dump(&self.adj1, o);
        o.push_str(",\"adj2\":");
        crate::rt::Dump::dump(&self.adj2, o);
        o.push_str(",\"rec_flags\":");
        crate::rt::Dump::dump(&self.rec_flags, o);
        o.push_str(",\"xo_ticks\":");
        crate::rt::Dump::dump(&self.xo_ticks, o);
        o.push_str(",\"w8\":");
        crate::rt::Dump::dump(&self.w8, o);
        o.push_str(",\"s32_16\":");
        crate::rt::Dump::dump(&self.s32_16, o);
        o.push_str(",\"s32_20\":");
        crate::rt::Dump::dump(&self.s32_20, o);
        o.push_str(",\"w24\":");
        crate::rt::Dump::dump(&self.w24, o);
        o.push_str(",\"w28\":");
        crate::rt::Dump::dump(&self.w28, o);
        o.push_str(",\"w32\":");
        crate::rt::Dump::dump(&self.w32, o);
        o.push_str(",\"zero40\":");
        crate::rt::Dump::dump(&self.zero40, o);
        o.push_str(",\"zero44\":");
        crate::rt::Dump::dump(&self.zero44, o);
        o.push_str(",\"sys_fn\":");
        crate::rt::Dump::dump(&self.sys_fn(), o);
        o.push_str(",\"sub_fn\":");
        crate::rt::Dump::dump(&self.sub_fn(), o);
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
