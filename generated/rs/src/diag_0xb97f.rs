// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0xb97f.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0xb97f, 0")]
pub struct Diag0xb97f {
    #[deku(endian = "little")]
    pub version: u16,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0xb97fBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0xb97fBody {
    #[deku(id = "7")]
    V07(V07),
    #[deku(id = "9")]
    V09(V09),
    #[deku(id = "10")]
    V0a(V0a),
    #[deku(id = "0")]
    V00(V00),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0xb97fBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0xb97fBody::V07(v) => crate::rt::Dump::dump(v, o),
            Diag0xb97fBody::V09(v) => crate::rt::Dump::dump(v, o),
            Diag0xb97fBody::V0a(v) => crate::rt::Dump::dump(v, o),
            Diag0xb97fBody::V00(v) => crate::rt::Dump::dump(v, o),
            Diag0xb97fBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0xb97f {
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
pub struct V07 {
    #[deku(endian = "little")]
    pub sub_version: u16,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(endian = "little")]
    pub frame_number: u32,
    #[deku(endian = "little")]
    pub timing_offset: i32,
    #[deku(count = "usize::try_from((*config_word as i64) & 255_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carriers: Vec<CcV07>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V07 {
    pub fn num_cc(&self) -> i64 {
        (self.config_word as i64) & 255_i64
    }
}

impl crate::rt::Dump for V07 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sub_version\":");
        crate::rt::Dump::dump(&self.sub_version, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"frame_number\":");
        crate::rt::Dump::dump(&self.frame_number, o);
        o.push_str(",\"timing_offset\":");
        crate::rt::Dump::dump(&self.timing_offset, o);
        o.push_str(",\"carriers\":");
        crate::rt::Dump::dump(&self.carriers, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"num_cc\":");
        crate::rt::Dump::dump(&self.num_cc(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V09 {
    #[deku(endian = "little")]
    pub sub_version: u16,
    #[deku(endian = "little")]
    pub counter: u32,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(endian = "little")]
    pub frame_number: u32,
    #[deku(endian = "little")]
    pub timing_offset: i32,
    #[deku(count = "usize::try_from((*config_word as i64) & 255_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carriers: Vec<CcV09>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V09 {
    pub fn num_cc(&self) -> i64 {
        (self.config_word as i64) & 255_i64
    }
}

impl crate::rt::Dump for V09 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sub_version\":");
        crate::rt::Dump::dump(&self.sub_version, o);
        o.push_str(",\"counter\":");
        crate::rt::Dump::dump(&self.counter, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"frame_number\":");
        crate::rt::Dump::dump(&self.frame_number, o);
        o.push_str(",\"timing_offset\":");
        crate::rt::Dump::dump(&self.timing_offset, o);
        o.push_str(",\"carriers\":");
        crate::rt::Dump::dump(&self.carriers, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"num_cc\":");
        crate::rt::Dump::dump(&self.num_cc(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V0a {
    #[deku(endian = "little")]
    pub sub_version: u16,
    #[deku(endian = "little")]
    pub counter: u32,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(endian = "little")]
    pub frame_number: u32,
    #[deku(endian = "little")]
    pub timing_offset: i32,
    #[deku(count = "usize::try_from((*config_word as i64) & 255_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carriers: Vec<CcV0a>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl V0a {
    pub fn num_cc(&self) -> i64 {
        (self.config_word as i64) & 255_i64
    }
}

impl crate::rt::Dump for V0a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sub_version\":");
        crate::rt::Dump::dump(&self.sub_version, o);
        o.push_str(",\"counter\":");
        crate::rt::Dump::dump(&self.counter, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"frame_number\":");
        crate::rt::Dump::dump(&self.frame_number, o);
        o.push_str(",\"timing_offset\":");
        crate::rt::Dump::dump(&self.timing_offset, o);
        o.push_str(",\"carriers\":");
        crate::rt::Dump::dump(&self.carriers, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push_str(",\"num_cc\":");
        crate::rt::Dump::dump(&self.num_cc(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct V00 {
    #[deku(endian = "little")]
    pub sub_version: u16,
    #[deku(endian = "little")]
    pub counter: u32,
    #[deku(endian = "little")]
    pub config_word: u32,
    #[deku(endian = "little")]
    pub frame_number: u32,
    #[deku(endian = "little")]
    pub timing_offset: i32,
    #[deku(count = "usize::try_from((*config_word as i64) & 255_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub carriers: Vec<CcV00>,
    #[deku(read_all)]
    pub slack: Vec<BeamSlot>,
}

impl V00 {
    pub fn num_cc(&self) -> i64 {
        (self.config_word as i64) & 255_i64
    }
}

impl crate::rt::Dump for V00 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sub_version\":");
        crate::rt::Dump::dump(&self.sub_version, o);
        o.push_str(",\"counter\":");
        crate::rt::Dump::dump(&self.counter, o);
        o.push_str(",\"config_word\":");
        crate::rt::Dump::dump(&self.config_word, o);
        o.push_str(",\"frame_number\":");
        crate::rt::Dump::dump(&self.frame_number, o);
        o.push_str(",\"timing_offset\":");
        crate::rt::Dump::dump(&self.timing_offset, o);
        o.push_str(",\"carriers\":");
        crate::rt::Dump::dump(&self.carriers, o);
        o.push_str(",\"slack\":");
        crate::rt::Dump::dump(&self.slack, o);
        o.push_str(",\"num_cc\":");
        crate::rt::Dump::dump(&self.num_cc(), o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct BeamSlot {
    #[deku(count = "usize::try_from(84_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for BeamSlot {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CcV07 {
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    pub num_cells: u8,
    pub num_cells_companion: u8,
    #[deku(endian = "little")]
    pub serving_pci: u16,
    #[deku(endian = "little")]
    pub flags: u32,
    #[deku(endian = "little")]
    pub serving_rsrp_raw: i32,
    #[deku(endian = "little")]
    pub serving_rsrp_b_raw: i32,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub meas_tail: Vec<u8>,
    #[deku(count = "usize::try_from(*num_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<Cell60>,
}

impl crate::rt::Dump for CcV07 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"num_cells_companion\":");
        crate::rt::Dump::dump(&self.num_cells_companion, o);
        o.push_str(",\"serving_pci\":");
        crate::rt::Dump::dump(&self.serving_pci, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"serving_rsrp_raw\":");
        crate::rt::Dump::dump(&self.serving_rsrp_raw, o);
        o.push_str(",\"serving_rsrp_b_raw\":");
        crate::rt::Dump::dump(&self.serving_rsrp_b_raw, o);
        o.push_str(",\"meas_tail\":");
        crate::rt::Dump::dump(&self.meas_tail, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CcV09 {
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    pub num_cells_companion: u8,
    pub num_cells: u8,
    #[deku(endian = "little")]
    pub serving_pci: u16,
    #[deku(endian = "little")]
    pub flags: u32,
    #[deku(endian = "little")]
    pub serving_rsrp_raw: i32,
    #[deku(endian = "little")]
    pub serving_rsrp_b_raw: i32,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub meas_tail: Vec<u8>,
    #[deku(count = "usize::try_from(*num_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<Cell60>,
}

impl crate::rt::Dump for CcV09 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"num_cells_companion\":");
        crate::rt::Dump::dump(&self.num_cells_companion, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"serving_pci\":");
        crate::rt::Dump::dump(&self.serving_pci, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"serving_rsrp_raw\":");
        crate::rt::Dump::dump(&self.serving_rsrp_raw, o);
        o.push_str(",\"serving_rsrp_b_raw\":");
        crate::rt::Dump::dump(&self.serving_rsrp_b_raw, o);
        o.push_str(",\"meas_tail\":");
        crate::rt::Dump::dump(&self.meas_tail, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CcV0a {
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    pub num_cells_companion: u8,
    pub num_cells: u8,
    #[deku(endian = "little")]
    pub serving_pci: u16,
    #[deku(endian = "little")]
    pub flags: u32,
    #[deku(endian = "little")]
    pub serving_rsrp_raw: i32,
    #[deku(endian = "little")]
    pub serving_rsrp_b_raw: i32,
    #[deku(count = "usize::try_from(12_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub meas_tail: Vec<u8>,
    #[deku(count = "usize::try_from(*num_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<Cell100>,
}

impl crate::rt::Dump for CcV0a {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"num_cells_companion\":");
        crate::rt::Dump::dump(&self.num_cells_companion, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"serving_pci\":");
        crate::rt::Dump::dump(&self.serving_pci, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"serving_rsrp_raw\":");
        crate::rt::Dump::dump(&self.serving_rsrp_raw, o);
        o.push_str(",\"serving_rsrp_b_raw\":");
        crate::rt::Dump::dump(&self.serving_rsrp_b_raw, o);
        o.push_str(",\"meas_tail\":");
        crate::rt::Dump::dump(&self.meas_tail, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CcV00 {
    #[deku(endian = "little")]
    pub nr_arfcn: u32,
    pub num_cells_companion: u8,
    pub num_cells: u8,
    #[deku(endian = "little")]
    pub serving_pci: u16,
    #[deku(endian = "little")]
    pub flags: u32,
    #[deku(endian = "little")]
    pub serving_rsrp_raw: i32,
    #[deku(endian = "little")]
    pub serving_rsrp_b_raw: i32,
    #[deku(count = "usize::try_from(20_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub meas_tail: Vec<u8>,
    #[deku(count = "usize::try_from(*num_cells as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub cells: Vec<CellV00>,
}

impl crate::rt::Dump for CcV00 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"nr_arfcn\":");
        crate::rt::Dump::dump(&self.nr_arfcn, o);
        o.push_str(",\"num_cells_companion\":");
        crate::rt::Dump::dump(&self.num_cells_companion, o);
        o.push_str(",\"num_cells\":");
        crate::rt::Dump::dump(&self.num_cells, o);
        o.push_str(",\"serving_pci\":");
        crate::rt::Dump::dump(&self.serving_pci, o);
        o.push_str(",\"flags\":");
        crate::rt::Dump::dump(&self.flags, o);
        o.push_str(",\"serving_rsrp_raw\":");
        crate::rt::Dump::dump(&self.serving_rsrp_raw, o);
        o.push_str(",\"serving_rsrp_b_raw\":");
        crate::rt::Dump::dump(&self.serving_rsrp_b_raw, o);
        o.push_str(",\"meas_tail\":");
        crate::rt::Dump::dump(&self.meas_tail, o);
        o.push_str(",\"cells\":");
        crate::rt::Dump::dump(&self.cells, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Cell60 {
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub pbch_sfn: u16,
    #[deku(endian = "little")]
    pub num_beams: u32,
    #[deku(endian = "little")]
    pub rsrp_raw: i32,
    #[deku(endian = "little")]
    pub rsrq_raw: i32,
    #[deku(endian = "little", count = "usize::try_from(if (*num_beams as i64) == 0_i64 { 0_i64 } else { 11_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub beam_words: Vec<i32>,
}

impl crate::rt::Dump for Cell60 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"pbch_sfn\":");
        crate::rt::Dump::dump(&self.pbch_sfn, o);
        o.push_str(",\"num_beams\":");
        crate::rt::Dump::dump(&self.num_beams, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw, o);
        o.push_str(",\"beam_words\":");
        crate::rt::Dump::dump(&self.beam_words, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Cell100 {
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub pbch_sfn: u16,
    #[deku(endian = "little")]
    pub num_beams: u32,
    #[deku(endian = "little")]
    pub rsrp_raw: i32,
    #[deku(endian = "little")]
    pub rsrq_raw: i32,
    #[deku(endian = "little", count = "usize::try_from(if (*num_beams as i64) == 0_i64 { 0_i64 } else { 21_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub beam_words: Vec<i32>,
}

impl crate::rt::Dump for Cell100 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"pbch_sfn\":");
        crate::rt::Dump::dump(&self.pbch_sfn, o);
        o.push_str(",\"num_beams\":");
        crate::rt::Dump::dump(&self.num_beams, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw, o);
        o.push_str(",\"beam_words\":");
        crate::rt::Dump::dump(&self.beam_words, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct CellV00 {
    #[deku(endian = "little")]
    pub pci: u16,
    #[deku(endian = "little")]
    pub pbch_sfn: u16,
    #[deku(endian = "little")]
    pub num_beams: u32,
    #[deku(endian = "little")]
    pub rsrp_raw: i32,
    #[deku(endian = "little")]
    pub rsrq_raw: i32,
    #[deku(reader = "{ let n = usize::try_from(if (*num_beams as i64) <= 1024_i64 { (*num_beams as i64) * 21_i64 } else { 21525_i64 }).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?; let mut v = Vec::with_capacity(n.min(crate::rt::PREALLOC_MAX)); for _ in 0..n { v.push(<i32>::from_reader_with_ctx(deku::reader, deku::ctx::Endian::Little)?); } Ok::<_, DekuError>(v) }", writer = "{ for x in beam_words.iter() { deku::DekuWriter::to_writer(x, deku::writer, deku::ctx::Endian::Little)?; } Ok::<_, DekuError>(()) }")]
    pub beam_words: Vec<i32>,
}

impl crate::rt::Dump for CellV00 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"pci\":");
        crate::rt::Dump::dump(&self.pci, o);
        o.push_str(",\"pbch_sfn\":");
        crate::rt::Dump::dump(&self.pbch_sfn, o);
        o.push_str(",\"num_beams\":");
        crate::rt::Dump::dump(&self.num_beams, o);
        o.push_str(",\"rsrp_raw\":");
        crate::rt::Dump::dump(&self.rsrp_raw, o);
        o.push_str(",\"rsrq_raw\":");
        crate::rt::Dump::dump(&self.rsrq_raw, o);
        o.push_str(",\"beam_words\":");
        crate::rt::Dump::dump(&self.beam_words, o);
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
