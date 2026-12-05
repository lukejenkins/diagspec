// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x1480.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x1480, 0")]
pub struct Diag0x1480 {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x1480Body,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x1480Body {
    #[deku(id = "0")]
    V00V02Id0(V00V02),
    #[deku(id = "2")]
    V00V02Id2(V00V02),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x1480Body {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x1480Body::V00V02Id0(v) => crate::rt::Dump::dump(v, o),
            Diag0x1480Body::V00V02Id2(v) => crate::rt::Dump::dump(v, o),
            Diag0x1480Body::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x1480 {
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
pub struct V00V02 {
    #[deku(endian = "little")]
    pub f_count: u32,
    pub glonass_cycle_number: u8,
    #[deku(endian = "little")]
    pub glonass_days: u16,
    #[deku(endian = "little")]
    pub milliseconds: u32,
    #[deku(endian = "little")]
    pub time_bias: f32,
    #[deku(endian = "little")]
    pub clock_time_unc: f32,
    #[deku(endian = "little")]
    pub clock_freq_bias: f32,
    #[deku(endian = "little")]
    pub clock_freq_unc: f32,
    pub sv_count: u8,
    #[deku(count = "usize::try_from(*sv_count as i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub svs: Vec<GloSv>,
}

impl crate::rt::Dump for V00V02 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"glonass_cycle_number\":");
        crate::rt::Dump::dump(&self.glonass_cycle_number, o);
        o.push_str(",\"glonass_days\":");
        crate::rt::Dump::dump(&self.glonass_days, o);
        o.push_str(",\"milliseconds\":");
        crate::rt::Dump::dump(&self.milliseconds, o);
        o.push_str(",\"time_bias\":");
        crate::rt::Dump::dump(&self.time_bias, o);
        o.push_str(",\"clock_time_unc\":");
        crate::rt::Dump::dump(&self.clock_time_unc, o);
        o.push_str(",\"clock_freq_bias\":");
        crate::rt::Dump::dump(&self.clock_freq_bias, o);
        o.push_str(",\"clock_freq_unc\":");
        crate::rt::Dump::dump(&self.clock_freq_unc, o);
        o.push_str(",\"sv_count\":");
        crate::rt::Dump::dump(&self.sv_count, o);
        o.push_str(",\"svs\":");
        crate::rt::Dump::dump(&self.svs, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct GloSv {
    pub sv_id: u8,
    pub frequency_index: i8,
    pub observation_state: u8,
    pub observations: u8,
    pub good_observations: u8,
    pub hamming_error_count: u8,
    pub filter_stages: u8,
    #[deku(endian = "little")]
    pub carrier_noise: u16,
    #[deku(endian = "little")]
    pub latency: i16,
    pub predetect_interval: u8,
    #[deku(endian = "little")]
    pub postdetections: u16,
    #[deku(endian = "little")]
    pub unfiltered_meas_integral: u32,
    #[deku(endian = "little")]
    pub unfiltered_meas_fraction: f32,
    #[deku(endian = "little")]
    pub unfiltered_time_unc: f32,
    #[deku(endian = "little")]
    pub unfiltered_speed: f32,
    #[deku(endian = "little")]
    pub unfiltered_speed_unc: f32,
    #[deku(endian = "little")]
    pub measurement_status: u32,
    pub misc_status: u8,
    #[deku(endian = "little")]
    pub multipath_estimate: u32,
    #[deku(endian = "little")]
    pub azimuth: f32,
    #[deku(endian = "little")]
    pub elevation: f32,
    #[deku(endian = "little")]
    pub carrier_phase_integral: i32,
    #[deku(endian = "little")]
    pub carrier_phase_fraction: u16,
    #[deku(endian = "little")]
    pub fine_speed: f32,
    #[deku(endian = "little")]
    pub fine_speed_unc: f32,
    pub cycle_slip_count: u8,
    #[deku(endian = "little")]
    pub pad: u32,
}

impl crate::rt::Dump for GloSv {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sv_id\":");
        crate::rt::Dump::dump(&self.sv_id, o);
        o.push_str(",\"frequency_index\":");
        crate::rt::Dump::dump(&self.frequency_index, o);
        o.push_str(",\"observation_state\":");
        crate::rt::Dump::dump(&self.observation_state, o);
        o.push_str(",\"observations\":");
        crate::rt::Dump::dump(&self.observations, o);
        o.push_str(",\"good_observations\":");
        crate::rt::Dump::dump(&self.good_observations, o);
        o.push_str(",\"hamming_error_count\":");
        crate::rt::Dump::dump(&self.hamming_error_count, o);
        o.push_str(",\"filter_stages\":");
        crate::rt::Dump::dump(&self.filter_stages, o);
        o.push_str(",\"carrier_noise\":");
        crate::rt::Dump::dump(&self.carrier_noise, o);
        o.push_str(",\"latency\":");
        crate::rt::Dump::dump(&self.latency, o);
        o.push_str(",\"predetect_interval\":");
        crate::rt::Dump::dump(&self.predetect_interval, o);
        o.push_str(",\"postdetections\":");
        crate::rt::Dump::dump(&self.postdetections, o);
        o.push_str(",\"unfiltered_meas_integral\":");
        crate::rt::Dump::dump(&self.unfiltered_meas_integral, o);
        o.push_str(",\"unfiltered_meas_fraction\":");
        crate::rt::Dump::dump(&self.unfiltered_meas_fraction, o);
        o.push_str(",\"unfiltered_time_unc\":");
        crate::rt::Dump::dump(&self.unfiltered_time_unc, o);
        o.push_str(",\"unfiltered_speed\":");
        crate::rt::Dump::dump(&self.unfiltered_speed, o);
        o.push_str(",\"unfiltered_speed_unc\":");
        crate::rt::Dump::dump(&self.unfiltered_speed_unc, o);
        o.push_str(",\"measurement_status\":");
        crate::rt::Dump::dump(&self.measurement_status, o);
        o.push_str(",\"misc_status\":");
        crate::rt::Dump::dump(&self.misc_status, o);
        o.push_str(",\"multipath_estimate\":");
        crate::rt::Dump::dump(&self.multipath_estimate, o);
        o.push_str(",\"azimuth\":");
        crate::rt::Dump::dump(&self.azimuth, o);
        o.push_str(",\"elevation\":");
        crate::rt::Dump::dump(&self.elevation, o);
        o.push_str(",\"carrier_phase_integral\":");
        crate::rt::Dump::dump(&self.carrier_phase_integral, o);
        o.push_str(",\"carrier_phase_fraction\":");
        crate::rt::Dump::dump(&self.carrier_phase_fraction, o);
        o.push_str(",\"fine_speed\":");
        crate::rt::Dump::dump(&self.fine_speed, o);
        o.push_str(",\"fine_speed_unc\":");
        crate::rt::Dump::dump(&self.fine_speed_unc, o);
        o.push_str(",\"cycle_slip_count\":");
        crate::rt::Dump::dump(&self.cycle_slip_count, o);
        o.push_str(",\"pad\":");
        crate::rt::Dump::dump(&self.pad, o);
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
