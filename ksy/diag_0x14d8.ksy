# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x14D8 - GNSS ME Position Fix (LOG_GNSS_ME_POSITION_FIX).
# Layout only. Source of truth; do not hand-edit generated/.
#
# THE FIXED-HEADER, SIZE-INVARIANT-HEADER CODE. diaggrok `parse_0x14d8` decodes
# exactly `unpack_from('<IIIII', data)` — a flat little-endian block of 5 u32 at
# offsets 0/4/8/12/16 — and NOTHING else from the payload. Two on-wire size
# classes are observed, and they share a BYTE-IDENTICAL 5×u32 header:
#   - 20 B short form  (SDX55 / SDX62 / SDX65 / SDX72: fn980m, em9190, rm520n,
#     em9291, sim8202gm2, t99w640) — header only.
#   - 104 B long form  (SDX20 / MDM9250: lm960, em7511, mc7411, eg25g,
#     ep06a, …) — the same 20 B header + an 84-byte tail that is INVARIANTLY
#     ZERO across the whole RE corpus (0/12,047 104B records had a nonzero byte
#     anywhere in [+20..+103]). So the tail is padding no firmware writes.
# A fixed 5×u4 `seq` models both; `reserved_tail` (size-eos) reads 0 bytes on the
# short form and the 84 zero bytes on the long form, closing the byte map exactly
# for both classes without a size dispatch.
#
# LAYER-1 VERSION GATE. diaggrok gates on `if data[0] != 1: return None`
# — byte0 is the layout-version byte, corpus-attested v=0x01 across 899,438
# records / every chipset bucket. It is the LOW byte of `fix_type` (u32 @ +0,
# which is constant 1), i.e. `fix_type & 0xff == 1`. diaggrok's own "version"
# (to_dict 'version'/'version_byte') is the FULL `fix_type` u32, so `fix_type`
# below is the diffable version field; no separate u1 field is needed.
#
# PER-VERSION PROFILE, see docs/ksy-profile.md. Earlier
# the gate was also mirrored as a `version_gate_byte` parse instance
# (`pos: 0`, u1 — the 0x1d36 overlapping-read idiom), documentation only and out
# of the diff. The profile refuses parse instances (deku reads each byte once),
# so it left the spec; the gate lives in this prose and in diaggrok. The spec
# does NOT take the `version` + `switch-on` shape: the gate byte is the low byte
# of a u32 diaggrok reads whole, and splitting `fix_type` would change the
# diffed raw view for a code with exactly one attested version.
#
# RAW_FIELDS (5) = the entire diaggrok-parsed surface: fix_type, engine_state,
# num_engines, field_3_u32, fix_flags. Legacy names (fix_type/engine_state/
# num_engines/sv_used/fix_flags) are unverified but the RAW bytes are what
# we diff, not the semantics.
#
# ENRICHMENT PUNT (everything else diaggrok exposes is COMPUTED from these 5
# words, not a distinct payload byte, so all of it is out of the layout diff):
#   - field_4_i32          = signed reinterpretation of fix_flags (thermal degC /
#                            -273 / -40/-45/-50 cold-start sentinels)
#   - engine_generation    = sdx20/sdx55/sdx62 classifier over (payload_size,
#                            engine_state, num_engines, field_3_u32)
#   - is_sdx55_invalid_sentinel / is_sdx20_stage2_sentinel  = tuple predicates
#   - field_3_high16 / field_3_low16  = bit-split of field_3_u32
#   - payload_size         = len(data) — a whole-payload aggregate (the 0x1d20
#                            data_density rule: an aggregate is not a layout field,
#                            so it does NOT make the verdict enrichment-seam).
#   - lat / lon / alt      = HARDCODED 0.0 — NOT parsed. Bytes [+20..+43] (part of
#                            the always-zero tail) are unbound carryover from an
#                            earlier RE pass; no firmware populates
#                            them. Position lives in 0x1476, not here.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x14d8.py::
# parse_0x14d8) over 36 committed .bin fixtures spanning 4 chipset generations
# (SDX20/SDX55/SDX62/SDX65) and both size classes (24×20B + 12×104B).
meta:
  id: diag_0x14d8
  title: DIAG log 0x14D8 - GNSS ME position fix
  license: Apache-2.0
  endian: le
seq:
  # 5×u32 LE header — the complete diaggrok decode surface (`<IIIII`).
  - id: fix_type          # [0:4]   u32 layout-version word; low byte is the
                          #         Layer-1 gate value (const 1). Legacy "fix_type".
    type: u4
  - id: engine_state      # [4:8]   u32. Legacy "engine_state", unverified.
    type: u4
  - id: num_engines       # [8:12]  u32. Legacy "num_engines"; carries the "hrde"
                          #         ASCII tag (0x65647268) on SDX55 hrde records.
    type: u4
  - id: field_3_u32       # [12:16] u32 burst-family(high16)+sub-stage(low16);
                          #         range [0, 0x00FFFFFF] (byte+15 always 0).
    type: u4
  - id: fix_flags         # [16:20] u32; signed reinterpretation (field_4_i32) is
                          #         thermal degC / sentinels — enrichment.
    type: u4
  # 104 B long form: 84 invariantly-zero tail bytes ([+20..+103]); 0 bytes on the
  # 20 B short form. Modelled for map closure only — diaggrok discards it.
  - id: reserved_tail
    size-eos: true
