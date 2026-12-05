// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Luke Jenkins
// Generated from ksy/diag_0x14de.ksy by diagspec rust_emit@2 (deku 0.20.2). Do not edit.
// Profile: docs/ksy-profile.md. Style: docs/deku-target-spec.md.
#![allow(clippy::manual_range_contains, clippy::nonminimal_bool, clippy::identity_op, clippy::precedence)]

use deku::prelude::*;

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "_log_type: u16, _hdr_len: u16", ctx_default = "0x14de, 0")]
pub struct Diag0x14de {
    pub version: u8,
    #[deku(ctx = "*version as i64")]
    pub body: Diag0x14deBody,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum Diag0x14deBody {
    #[deku(id = "2")]
    V02(V02),
    #[deku(id_pat = "_", writer = "match self { Self::UnknownVersion(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    UnknownVersion(UnknownVersion),
}

impl crate::rt::Dump for Diag0x14deBody {
    fn dump(&self, o: &mut String) {
        match self {
            Diag0x14deBody::V02(v) => crate::rt::Dump::dump(v, o),
            Diag0x14deBody::UnknownVersion(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for Diag0x14de {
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
    pub reason: u8,
    pub sv_count: u8,
    pub seq_num: u8,
    pub seq_max: u8,
    #[deku(endian = "little")]
    pub rf_loss: u16,
    pub system_rtc_valid: u8,
    #[deku(endian = "little")]
    pub f_count: u32,
    #[deku(endian = "little")]
    pub clock_resets: u32,
    #[deku(endian = "little")]
    pub system_rtc_time: u64,
    pub gps_leap_seconds: u8,
    pub gps_leap_seconds_unc: u8,
    #[deku(endian = "little")]
    pub gps_to_glo_bias_ms: f32,
    #[deku(endian = "little")]
    pub gps_to_glo_bias_ms_unc: f32,
    #[deku(endian = "little")]
    pub gps_week: u16,
    #[deku(endian = "little")]
    pub gps_milliseconds: u32,
    #[deku(endian = "little")]
    pub gps_time_bias: f32,
    #[deku(endian = "little")]
    pub gps_clock_time_unc: f32,
    pub gps_clock_source: u8,
    pub glo_clock_source: u8,
    pub glo_year: u8,
    #[deku(endian = "little")]
    pub glo_day: u16,
    #[deku(endian = "little")]
    pub glo_milliseconds: u32,
    #[deku(endian = "little")]
    pub glo_time_bias: f32,
    #[deku(endian = "little")]
    pub glo_clock_time_unc: f32,
    #[deku(endian = "little")]
    pub clock_freq_bias: f32,
    #[deku(endian = "little")]
    pub clock_freq_unc: f32,
    pub frequency_source: u8,
    #[deku(endian = "little")]
    pub cdma_clock_info_0: u32,
    #[deku(endian = "little")]
    pub cdma_clock_info_1: u32,
    #[deku(endian = "little")]
    pub cdma_clock_info_2: u32,
    #[deku(endian = "little")]
    pub cdma_clock_info_3: u32,
    #[deku(endian = "little")]
    pub cdma_clock_info_4: u32,
    pub source: u8,
    #[deku(ctx = "*reason as i64")]
    pub slots: V02Slots,
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
#[deku(ctx = "id: i64", id = "id")]
pub enum V02Slots {
    #[deku(id = "0")]
    Slots109(Slots109),
    #[deku(id = "1")]
    Slots112(Slots112),
    #[deku(id_pat = "_", writer = "match self { Self::SlotsUnknown(v) => deku::DekuWriter::to_writer(v, deku::writer, ()), _ => Ok(()) }")]
    SlotsUnknown(SlotsUnknown),
}

impl crate::rt::Dump for V02Slots {
    fn dump(&self, o: &mut String) {
        match self {
            V02Slots::Slots109(v) => crate::rt::Dump::dump(v, o),
            V02Slots::Slots112(v) => crate::rt::Dump::dump(v, o),
            V02Slots::SlotsUnknown(v) => crate::rt::Dump::dump(v, o),
        }
    }
}

impl crate::rt::Dump for V02 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"reason\":");
        crate::rt::Dump::dump(&self.reason, o);
        o.push_str(",\"sv_count\":");
        crate::rt::Dump::dump(&self.sv_count, o);
        o.push_str(",\"seq_num\":");
        crate::rt::Dump::dump(&self.seq_num, o);
        o.push_str(",\"seq_max\":");
        crate::rt::Dump::dump(&self.seq_max, o);
        o.push_str(",\"rf_loss\":");
        crate::rt::Dump::dump(&self.rf_loss, o);
        o.push_str(",\"system_rtc_valid\":");
        crate::rt::Dump::dump(&self.system_rtc_valid, o);
        o.push_str(",\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"clock_resets\":");
        crate::rt::Dump::dump(&self.clock_resets, o);
        o.push_str(",\"system_rtc_time\":");
        crate::rt::Dump::dump(&self.system_rtc_time, o);
        o.push_str(",\"gps_leap_seconds\":");
        crate::rt::Dump::dump(&self.gps_leap_seconds, o);
        o.push_str(",\"gps_leap_seconds_unc\":");
        crate::rt::Dump::dump(&self.gps_leap_seconds_unc, o);
        o.push_str(",\"gps_to_glo_bias_ms\":");
        crate::rt::Dump::dump(&self.gps_to_glo_bias_ms, o);
        o.push_str(",\"gps_to_glo_bias_ms_unc\":");
        crate::rt::Dump::dump(&self.gps_to_glo_bias_ms_unc, o);
        o.push_str(",\"gps_week\":");
        crate::rt::Dump::dump(&self.gps_week, o);
        o.push_str(",\"gps_milliseconds\":");
        crate::rt::Dump::dump(&self.gps_milliseconds, o);
        o.push_str(",\"gps_time_bias\":");
        crate::rt::Dump::dump(&self.gps_time_bias, o);
        o.push_str(",\"gps_clock_time_unc\":");
        crate::rt::Dump::dump(&self.gps_clock_time_unc, o);
        o.push_str(",\"gps_clock_source\":");
        crate::rt::Dump::dump(&self.gps_clock_source, o);
        o.push_str(",\"glo_clock_source\":");
        crate::rt::Dump::dump(&self.glo_clock_source, o);
        o.push_str(",\"glo_year\":");
        crate::rt::Dump::dump(&self.glo_year, o);
        o.push_str(",\"glo_day\":");
        crate::rt::Dump::dump(&self.glo_day, o);
        o.push_str(",\"glo_milliseconds\":");
        crate::rt::Dump::dump(&self.glo_milliseconds, o);
        o.push_str(",\"glo_time_bias\":");
        crate::rt::Dump::dump(&self.glo_time_bias, o);
        o.push_str(",\"glo_clock_time_unc\":");
        crate::rt::Dump::dump(&self.glo_clock_time_unc, o);
        o.push_str(",\"clock_freq_bias\":");
        crate::rt::Dump::dump(&self.clock_freq_bias, o);
        o.push_str(",\"clock_freq_unc\":");
        crate::rt::Dump::dump(&self.clock_freq_unc, o);
        o.push_str(",\"frequency_source\":");
        crate::rt::Dump::dump(&self.frequency_source, o);
        o.push_str(",\"cdma_clock_info_0\":");
        crate::rt::Dump::dump(&self.cdma_clock_info_0, o);
        o.push_str(",\"cdma_clock_info_1\":");
        crate::rt::Dump::dump(&self.cdma_clock_info_1, o);
        o.push_str(",\"cdma_clock_info_2\":");
        crate::rt::Dump::dump(&self.cdma_clock_info_2, o);
        o.push_str(",\"cdma_clock_info_3\":");
        crate::rt::Dump::dump(&self.cdma_clock_info_3, o);
        o.push_str(",\"cdma_clock_info_4\":");
        crate::rt::Dump::dump(&self.cdma_clock_info_4, o);
        o.push_str(",\"source\":");
        crate::rt::Dump::dump(&self.source, o);
        o.push_str(",\"slots\":");
        crate::rt::Dump::dump(&self.slots, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Slots109 {
    #[deku(read_all)]
    pub svs: Vec<Sv109>,
}

impl crate::rt::Dump for Slots109 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"svs\":");
        crate::rt::Dump::dump(&self.svs, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Slots112 {
    #[deku(count = "usize::try_from(24_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub svs: Vec<Sv112>,
    #[deku(read_all)]
    pub trailing: Vec<u8>,
}

impl crate::rt::Dump for Slots112 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"svs\":");
        crate::rt::Dump::dump(&self.svs, o);
        o.push_str(",\"trailing\":");
        crate::rt::Dump::dump(&self.trailing, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct SlotsUnknown {
    #[deku(read_all)]
    pub raw: Vec<u8>,
}

impl crate::rt::Dump for SlotsUnknown {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"raw\":");
        crate::rt::Dump::dump(&self.raw, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Sv109 {
    #[deku(endian = "little")]
    pub sv_id: u16,
    pub glo_frequency_index: i8,
    #[deku(endian = "little")]
    pub observation_state: u32,
    pub observations: u8,
    pub good_observations: u8,
    pub filter_stages: u8,
    pub predetect_interval: u8,
    pub cycle_slip_count: u8,
    #[deku(endian = "little")]
    pub postdetections: u16,
    #[deku(endian = "little")]
    pub measurement_status: u32,
    #[deku(endian = "little")]
    pub measurement_status2: u32,
    #[deku(endian = "little")]
    pub carrier_noise: u16,
    #[deku(endian = "little")]
    pub rf_loss: u16,
    #[deku(endian = "little")]
    pub latency: i16,
    #[deku(endian = "little")]
    pub filtered_meas_fraction: f32,
    #[deku(endian = "little")]
    pub filtered_meas_integral: u32,
    #[deku(endian = "little")]
    pub filtered_time_unc: f32,
    #[deku(endian = "little")]
    pub filtered_speed: f32,
    #[deku(endian = "little")]
    pub filtered_speed_unc: f32,
    #[deku(endian = "little")]
    pub unfiltered_meas_fraction: f32,
    #[deku(endian = "little")]
    pub unfiltered_meas_integral: u32,
    #[deku(endian = "little")]
    pub unfiltered_time_unc: f32,
    #[deku(endian = "little")]
    pub unfiltered_speed: f32,
    #[deku(endian = "little")]
    pub unfiltered_speed_unc: f32,
    pub multipath_estimate_valid: u8,
    #[deku(endian = "little")]
    pub multipath_estimate: u32,
    pub direction_valid: u8,
    #[deku(endian = "little")]
    pub azimuth: f32,
    #[deku(endian = "little")]
    pub elevation: f32,
    #[deku(endian = "little")]
    pub doppler_acceleration: f32,
    #[deku(endian = "little")]
    pub fine_speed: f32,
    #[deku(endian = "little")]
    pub fine_speed_unc: f32,
    #[deku(endian = "little")]
    pub carrier_phase: u64,
    #[deku(endian = "little")]
    pub f_count: u32,
    #[deku(endian = "little")]
    pub parity_error_count: u16,
    pub good_parity: u8,
}

impl crate::rt::Dump for Sv109 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sv_id\":");
        crate::rt::Dump::dump(&self.sv_id, o);
        o.push_str(",\"glo_frequency_index\":");
        crate::rt::Dump::dump(&self.glo_frequency_index, o);
        o.push_str(",\"observation_state\":");
        crate::rt::Dump::dump(&self.observation_state, o);
        o.push_str(",\"observations\":");
        crate::rt::Dump::dump(&self.observations, o);
        o.push_str(",\"good_observations\":");
        crate::rt::Dump::dump(&self.good_observations, o);
        o.push_str(",\"filter_stages\":");
        crate::rt::Dump::dump(&self.filter_stages, o);
        o.push_str(",\"predetect_interval\":");
        crate::rt::Dump::dump(&self.predetect_interval, o);
        o.push_str(",\"cycle_slip_count\":");
        crate::rt::Dump::dump(&self.cycle_slip_count, o);
        o.push_str(",\"postdetections\":");
        crate::rt::Dump::dump(&self.postdetections, o);
        o.push_str(",\"measurement_status\":");
        crate::rt::Dump::dump(&self.measurement_status, o);
        o.push_str(",\"measurement_status2\":");
        crate::rt::Dump::dump(&self.measurement_status2, o);
        o.push_str(",\"carrier_noise\":");
        crate::rt::Dump::dump(&self.carrier_noise, o);
        o.push_str(",\"rf_loss\":");
        crate::rt::Dump::dump(&self.rf_loss, o);
        o.push_str(",\"latency\":");
        crate::rt::Dump::dump(&self.latency, o);
        o.push_str(",\"filtered_meas_fraction\":");
        crate::rt::Dump::dump(&self.filtered_meas_fraction, o);
        o.push_str(",\"filtered_meas_integral\":");
        crate::rt::Dump::dump(&self.filtered_meas_integral, o);
        o.push_str(",\"filtered_time_unc\":");
        crate::rt::Dump::dump(&self.filtered_time_unc, o);
        o.push_str(",\"filtered_speed\":");
        crate::rt::Dump::dump(&self.filtered_speed, o);
        o.push_str(",\"filtered_speed_unc\":");
        crate::rt::Dump::dump(&self.filtered_speed_unc, o);
        o.push_str(",\"unfiltered_meas_fraction\":");
        crate::rt::Dump::dump(&self.unfiltered_meas_fraction, o);
        o.push_str(",\"unfiltered_meas_integral\":");
        crate::rt::Dump::dump(&self.unfiltered_meas_integral, o);
        o.push_str(",\"unfiltered_time_unc\":");
        crate::rt::Dump::dump(&self.unfiltered_time_unc, o);
        o.push_str(",\"unfiltered_speed\":");
        crate::rt::Dump::dump(&self.unfiltered_speed, o);
        o.push_str(",\"unfiltered_speed_unc\":");
        crate::rt::Dump::dump(&self.unfiltered_speed_unc, o);
        o.push_str(",\"multipath_estimate_valid\":");
        crate::rt::Dump::dump(&self.multipath_estimate_valid, o);
        o.push_str(",\"multipath_estimate\":");
        crate::rt::Dump::dump(&self.multipath_estimate, o);
        o.push_str(",\"direction_valid\":");
        crate::rt::Dump::dump(&self.direction_valid, o);
        o.push_str(",\"azimuth\":");
        crate::rt::Dump::dump(&self.azimuth, o);
        o.push_str(",\"elevation\":");
        crate::rt::Dump::dump(&self.elevation, o);
        o.push_str(",\"doppler_acceleration\":");
        crate::rt::Dump::dump(&self.doppler_acceleration, o);
        o.push_str(",\"fine_speed\":");
        crate::rt::Dump::dump(&self.fine_speed, o);
        o.push_str(",\"fine_speed_unc\":");
        crate::rt::Dump::dump(&self.fine_speed_unc, o);
        o.push_str(",\"carrier_phase\":");
        crate::rt::Dump::dump(&self.carrier_phase, o);
        o.push_str(",\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"parity_error_count\":");
        crate::rt::Dump::dump(&self.parity_error_count, o);
        o.push_str(",\"good_parity\":");
        crate::rt::Dump::dump(&self.good_parity, o);
        o.push('}');
    }
}

#[derive(Debug, Clone, PartialEq, DekuRead, DekuWrite)]
pub struct Sv112 {
    #[deku(endian = "little")]
    pub sv_id: u16,
    pub glo_frequency_index: i8,
    #[deku(endian = "little")]
    pub observation_state: u32,
    pub observations: u8,
    pub good_observations: u8,
    pub filter_stages: u8,
    pub predetect_interval: u8,
    pub cycle_slip_count: u8,
    #[deku(endian = "little")]
    pub postdetections: u16,
    #[deku(endian = "little")]
    pub measurement_status: u32,
    #[deku(endian = "little")]
    pub measurement_status2: u32,
    #[deku(endian = "little")]
    pub carrier_noise: u16,
    #[deku(endian = "little")]
    pub rf_loss: u16,
    #[deku(endian = "little")]
    pub latency: i16,
    #[deku(endian = "little")]
    pub filtered_meas_fraction: f32,
    #[deku(endian = "little")]
    pub filtered_meas_integral: u32,
    #[deku(endian = "little")]
    pub filtered_time_unc: f32,
    #[deku(endian = "little")]
    pub filtered_speed: f32,
    #[deku(endian = "little")]
    pub filtered_speed_unc: f32,
    #[deku(endian = "little")]
    pub unfiltered_meas_fraction: f32,
    #[deku(endian = "little")]
    pub unfiltered_meas_integral: u32,
    #[deku(endian = "little")]
    pub unfiltered_time_unc: f32,
    #[deku(endian = "little")]
    pub unfiltered_speed: f32,
    #[deku(endian = "little")]
    pub unfiltered_speed_unc: f32,
    pub multipath_estimate_valid: u8,
    #[deku(endian = "little")]
    pub multipath_estimate: u32,
    #[deku(count = "usize::try_from(3_i64).map_err(|_| DekuError::Assertion(\"negative count or size\".into()))?")]
    pub reserved_v2: Vec<u8>,
    pub direction_valid: u8,
    #[deku(endian = "little")]
    pub azimuth: f32,
    #[deku(endian = "little")]
    pub elevation: f32,
    #[deku(endian = "little")]
    pub doppler_acceleration: f32,
    #[deku(endian = "little")]
    pub fine_speed: f32,
    #[deku(endian = "little")]
    pub fine_speed_unc: f32,
    #[deku(endian = "little")]
    pub carrier_phase: u64,
    #[deku(endian = "little")]
    pub f_count: u32,
    #[deku(endian = "little")]
    pub parity_error_count: u16,
    pub good_parity: u8,
}

impl crate::rt::Dump for Sv112 {
    fn dump(&self, o: &mut String) {
        o.push('{');
        o.push_str("\"sv_id\":");
        crate::rt::Dump::dump(&self.sv_id, o);
        o.push_str(",\"glo_frequency_index\":");
        crate::rt::Dump::dump(&self.glo_frequency_index, o);
        o.push_str(",\"observation_state\":");
        crate::rt::Dump::dump(&self.observation_state, o);
        o.push_str(",\"observations\":");
        crate::rt::Dump::dump(&self.observations, o);
        o.push_str(",\"good_observations\":");
        crate::rt::Dump::dump(&self.good_observations, o);
        o.push_str(",\"filter_stages\":");
        crate::rt::Dump::dump(&self.filter_stages, o);
        o.push_str(",\"predetect_interval\":");
        crate::rt::Dump::dump(&self.predetect_interval, o);
        o.push_str(",\"cycle_slip_count\":");
        crate::rt::Dump::dump(&self.cycle_slip_count, o);
        o.push_str(",\"postdetections\":");
        crate::rt::Dump::dump(&self.postdetections, o);
        o.push_str(",\"measurement_status\":");
        crate::rt::Dump::dump(&self.measurement_status, o);
        o.push_str(",\"measurement_status2\":");
        crate::rt::Dump::dump(&self.measurement_status2, o);
        o.push_str(",\"carrier_noise\":");
        crate::rt::Dump::dump(&self.carrier_noise, o);
        o.push_str(",\"rf_loss\":");
        crate::rt::Dump::dump(&self.rf_loss, o);
        o.push_str(",\"latency\":");
        crate::rt::Dump::dump(&self.latency, o);
        o.push_str(",\"filtered_meas_fraction\":");
        crate::rt::Dump::dump(&self.filtered_meas_fraction, o);
        o.push_str(",\"filtered_meas_integral\":");
        crate::rt::Dump::dump(&self.filtered_meas_integral, o);
        o.push_str(",\"filtered_time_unc\":");
        crate::rt::Dump::dump(&self.filtered_time_unc, o);
        o.push_str(",\"filtered_speed\":");
        crate::rt::Dump::dump(&self.filtered_speed, o);
        o.push_str(",\"filtered_speed_unc\":");
        crate::rt::Dump::dump(&self.filtered_speed_unc, o);
        o.push_str(",\"unfiltered_meas_fraction\":");
        crate::rt::Dump::dump(&self.unfiltered_meas_fraction, o);
        o.push_str(",\"unfiltered_meas_integral\":");
        crate::rt::Dump::dump(&self.unfiltered_meas_integral, o);
        o.push_str(",\"unfiltered_time_unc\":");
        crate::rt::Dump::dump(&self.unfiltered_time_unc, o);
        o.push_str(",\"unfiltered_speed\":");
        crate::rt::Dump::dump(&self.unfiltered_speed, o);
        o.push_str(",\"unfiltered_speed_unc\":");
        crate::rt::Dump::dump(&self.unfiltered_speed_unc, o);
        o.push_str(",\"multipath_estimate_valid\":");
        crate::rt::Dump::dump(&self.multipath_estimate_valid, o);
        o.push_str(",\"multipath_estimate\":");
        crate::rt::Dump::dump(&self.multipath_estimate, o);
        o.push_str(",\"reserved_v2\":");
        crate::rt::Dump::dump(&self.reserved_v2, o);
        o.push_str(",\"direction_valid\":");
        crate::rt::Dump::dump(&self.direction_valid, o);
        o.push_str(",\"azimuth\":");
        crate::rt::Dump::dump(&self.azimuth, o);
        o.push_str(",\"elevation\":");
        crate::rt::Dump::dump(&self.elevation, o);
        o.push_str(",\"doppler_acceleration\":");
        crate::rt::Dump::dump(&self.doppler_acceleration, o);
        o.push_str(",\"fine_speed\":");
        crate::rt::Dump::dump(&self.fine_speed, o);
        o.push_str(",\"fine_speed_unc\":");
        crate::rt::Dump::dump(&self.fine_speed_unc, o);
        o.push_str(",\"carrier_phase\":");
        crate::rt::Dump::dump(&self.carrier_phase, o);
        o.push_str(",\"f_count\":");
        crate::rt::Dump::dump(&self.f_count, o);
        o.push_str(",\"parity_error_count\":");
        crate::rt::Dump::dump(&self.parity_error_count, o);
        o.push_str(",\"good_parity\":");
        crate::rt::Dump::dump(&self.good_parity, o);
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
