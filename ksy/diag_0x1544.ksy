# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1544 - LOG_QMI_MCS_QCSI_PKT. Layout only.
# Source of truth; do NOT hand-edit generated/.
#
# ⛔ v11 RE-FRAMING - READ THIS BEFORE THE FIELD NAMES BELOW.
#
# This code is a QMI Common Service Interface packet log, which is what its
# canonical name has said all along. The 28-byte header is QMI FRAMING and the
# body is a QMI MESSAGE PAYLOAD - a chain of (type u8, length u16 LE,
# value[length]) TLVs. Two measurements settle it:
#
#   1. Walking that TLV grammar consumes the body EXACTLY on 100.0% of bodies,
#      on every body kind, on both chipsets measured - 7,556/7,556 (EG18-NA
#      SDX20 V2) and 4,318/4,318 (RM500Q-AE SDX55), zero trailing, zero
#      overrun. The only records where it does not close are the two with
#      body_len == 0, which have no TLVs to walk.
#   2. Cross-tabulating the header against that chain identifies four fields:
#
#        header field            true QMI role   observed on RM500Q-AE
#        ---------------------   -------------   -------------------------
#        num_constellations @4   SERVICE ID      0x10 LOC (3786), 0x08 AT
#                                                (474), 0x03 (46), 0x01 (6),
#                                                0x05 (2), 0x2a (6)
#        sub_type @1             MESSAGE TYPE    LOC all 2 (indication); AT
#                                                {0:204, 1:204, 2:66} - 204
#                                                requests balanced against
#                                                204 responses
#        counter2 @20            MESSAGE ID      scoped PER SERVICE - msg
#                                                0x0026 recurs under svc
#                                                0x08, 0x10 and 0x2a with
#                                                unrelated payloads
#        constellation_mask @12  CLIENT ID       one constant per service
#                                                (LOC 131, AT 6, NAS 378)
#
# ⚠️ THE FIELD IDS BELOW ARE DELIBERATELY UNCHANGED. They are the names
# diaggrok's dataclass exposes and the names KSY_FIELD_MAP/RAW_FIELDS pin, so
# renaming them here would break the 3-way diff for no layout gain. diaggrok
# carries the corrected names as the `qmi_service_id` / `qmi_message_type` /
# `qmi_message_id` / `qmi_client_id` aliases; treat the ids here as legacy
# spellings and this comment as the authority on meaning.
#
# The GNSS reputation is downstream of the framing: LOC is simply the chattiest
# service in these captures. It is NOT a GNSS-only code.
#
# Previously the WiGLE `gnss-quality` sibling of the GPS-L1
# 0x1477 and the GLONASS 0x1480; as of v11 it also carries `position`
# (QMI_LOC f64 lat/lon, verified against AT+QGPSLOC=2 on the same modem in the
# same capture). byte[0] `version` is a Layer-1 gate: it is 0x02 on every
# QMI message record (0x01 is the client open / close marker below), over
# 1,770,370 records / 747 captures spanning
# MDM9x07, MDM9x30, MDM9650, SDX20, SDX20 V2, SDX55 and SDX62 (a `.scan.json`
# offset_dist walk). Per the "size invariance is not
# format invariance" rule that gate is REQUIRED, not decorative - a future
# v=0x03 in the same byte count would otherwise mis-parse silently.
#
# The layout is a fixed 28-byte header followed by a `body_len`-sized body. The
# body is NOT one shape: diaggrok discriminates four interpretations (NMEA-ASCII
# sentence, binary per-SV tracking table, idle/keepalive, FN980m periodic
# bundle) plus an `unknown` fallthrough, all sharing the same leading
# tag + u16 word. Only that shared 3-byte prelude is modelled as fields here;
# everything past it is `body_rest` (see ENRICHMENT SEAM).
#
# RAW_FIELDS (12) = the header scalars diaggrok's `Diag0x1544` exposes raw
# (version, sub_type, sequence_counter, flags, num_constellations, format_type,
# constellation_mask, ref_value, counter2, body_len) PLUS the two body words the
# kaitai re-audit brought into the diff: `body_tag_raw` and `body_word1`
# (the 0x1480 `sv_count` precedent - a byte the parser read but dropped before
# the dataclass). No float field is in the diff at this level, so this code
# cannot hit the 0x1480/0x1476 C++->json.loads NaN/inf hazard; the body's f32
# sky-geometry values live in the out-of-diff slot array (all finite - 0
# non-finite over 13,332 slots measured on EG18-NA SDX20 V2).
#
# RESERVED REGIONS ARE RAW, NOT NAMED. The 28-byte header carries ten bytes
# diaggrok unpacks into throwaways (`_r0`.._r8`): [5:8], [9:12], [14:16], [26],
# [27]. They are modelled below as `reserved_a`..`reserved_e` - deliberately
# un-named. Two independent reasons, both measured, not assumed:
#   1. They are invariantly ZERO across all 1,770,370 corpus records (every
#      offset distinct=1, nonzero=0/1770370). This is the 0x158C `reserved2`
#      question asked and answered NEGATIVE: unlike 0x158C - zero on modern
#      silicon but four live u32 on MC7455/MDM9x30 - these bytes are dead on
#      every chipset generation in the corpus, so there is no live data to
#      recover and no field to add to diaggrok.
#   2. F3 is SILENT on them. The GNSS stack is richly instrumented on this
#      hardware (cd_xtra.c 920 sites, cd_svcalc.c 360, tm_cm_iface.c 324,
#      sm_api.c 321, loc_task.c 202 in the RXM-G1 f3_radio_gnss corpus), so the
#      subsystem is CONFIRMED - but no F3 message labels any of these bytes.
#      Per the 0x1807 `marker_a`/`marker_b` rule F3 silence on a
#      confirmed subsystem means expose RAW, never invent a semantic name.
#
# ENRICHMENT SEAM (the 0x1d20 cells[] / 0x1480 svs[] rule): `body_rest` is a
# flat byte run, not a modelled structure, and is OUT of the raw-field diff.
# Everything diaggrok derives from it is semantic, not layout: the body_kind
# discriminator itself, the NMEA sentence + talker-code extraction, the 28-byte
# per-SV slot table (constellation/sv_id/elevation/azimuth/CN0), the binary-SV
# body-header bytes [3]..[7], the FN980m periodic-bundle sub-kind lookup, and
# (v11) the QMI TLV chain plus the QMI_LOC position and embedded-AT-text
# decodes built on it.
#
# ⚠️ The re-framing asked whether the TLV chain should be modelled here now that the
# grammar is known and universal - `repeat: eos` over (type u1, len u2,
# value size:len) would express it in three lines. Verdict: NO, it stays in the
# seam. Kaitai's repeat-until-eos has no graceful stop for a TLV whose declared
# length overruns the body: it raises, where diaggrok's walker stops and reports
# the remainder in `tlv_trailing_bytes`. Modelling it would therefore turn the
# ONE case the walker exists to detect - a body that is not a well-formed QMI
# message - into a hard .ksy parse failure, and would break the 3-way diff on
# exactly the records worth diffing. Error tolerance is the reason, not
# expressiveness.
#
# What DID change here for v11: `body_tag_raw` and `body_word1` are no longer
# an un-named "tag + word" prelude. They are the FIRST TLV's type byte and its
# u16 LE length. The old comment's reason for leaving `body_word1` un-named -
# "the two roles disagree", NMEA text length on one kind vs a constant 1 on
# another - was the clue rather than the obstacle: a length field takes
# different values because the TLV values differ. Consistent with this, the v10
# test noted the idle body's `word1 == len(body) - 3` and did not draw the
# conclusion. Verdict: enrichment-seam, with the prelude now identified.
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x1544.py::
# parse_0x1544) over the 3 committed gnss_1544_*.bin fixtures, which between
# them exercise all three body-length branches AND three distinct body kinds:
# binary_sv (484 B body, 17 slots), nmea (44 B body, $GPVTG TLV) and idle
# (7 B body - the shortest branch, body_len < 8).
#
# VERSION PIN. `switch-on: version` lists the two versions diaggrok
# decodes. 0x02 is 6,299,631 of the 6,299,643 sidecar records. The other 12 are
# 22-byte v0x01 records on one SDX72 firmware: QMI client open / close markers,
# not messages. Their service id, format_type, client id and ref_value are the
# v0x02 header's, two bytes earlier, and equal those of the v0x02 records on the
# same handle 12/12. The event and the count equal the firmware's own
# loc_client.c "locClnt_Init" / "locClnt_Release .. l_MaxNumClients" prints
# 12/12, and ref_value is printed as "QmiHandle". Any other byte 0 is
# `unknown_version` with every byte kept.
meta:
  id: diag_0x1544
  title: DIAG log 0x1544 - QMI QCSI packet
  license: Apache-2.0
  endian: le
seq:
  - id: version                 # [0]  u8 Layer-1 gate: 0x02 message, 0x01 marker
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x02: v02
        0x01: v01
        _: unknown_version
types:
  v02:
    doc: 28 B header (incl. the version byte), then a body_len-byte QMI body.
    seq:
      # --- fixed 28-byte header (diaggrok `_HDR_FMT` = '<BBBBBBBBBBBBHHIIHBB') ---
      - id: sub_type                # [1]  u8 QMI MESSAGE TYPE: 0=request,
        type: u1                    #      1=response, 2=indication. Legacy id.
      - id: sequence_counter        # [2]  u8 wrapping per-record counter
        type: u1
      - id: flags                   # [3]  u8 status/flag bits (full 0..255 range)
        type: u1
      - id: num_constellations      # [4]  u8 QMI SERVICE ID. 0x10=LOC,
        type: u1                    #      0x08=AT; four more observed, unnamed.
      - id: reserved_a              # [5:8] 3 B RAW - diaggrok `_r0`.._r2`.
        size: 3                     #      Invariant zero corpus-wide; F3 silent.
      - id: format_type             # [8]  u8 body format selector; observed {1, 2}
        type: u1
      - id: reserved_b              # [9:12] 3 B RAW - diaggrok `_r3`.._r5`.
        size: 3                     #      Invariant zero corpus-wide; F3 silent.
      - id: constellation_mask      # [12:14] u16 QMI CLIENT ID - one
        type: u2                    #      constant per service, not a bitmask.
      - id: reserved_c              # [14:16] 2 B RAW - diaggrok `_r6` (read u16).
        size: 2                     #      Invariant zero corpus-wide; F3 silent.
      - id: ref_value               # [16:20] u32 reference value; per-chipset-family
        type: u4                    #      meaning (see _REF_VALUE_INTERPRETATIONS)
      - id: counter2                # [20:24] u32 QMI MESSAGE ID, scoped
        type: u4                    #      PER SERVICE. v8 called this
                                    #      body_format_subcode; it predicts body
                                    #      shape because a message id determines a
                                    #      message's payload. Upper 2 B always 0.
      - id: body_len                # [24:26] u16 length of the body that follows
        type: u2
      - id: reserved_d              # [26] 1 B RAW - diaggrok `_r7`. Invariant zero.
        size: 1
      - id: reserved_e              # [27] 1 B RAW - diaggrok `_r8`. Invariant zero.
        size: 1
      # --- body: body_len bytes. Only the shared 3-byte prelude is fielded. ---
      # The gates are diaggrok's own length guards: the tag byte whenever the
      # body has one (`len(body_raw) >= 1`), the length word when it has three
      # (`>= 3`). Both sides are null together and the byte map closes at
      # 28 + body_len on every body length, 0 to 2 included.
      - id: body_tag_raw            # body[0] u8 = the FIRST QMI TLV's TYPE.
        type: u1                    #      0x01 dominates; 0x14 is attested. NOT
        if: body_len >= 1           #      filtered on == 0x01 (diaggrok's older
                                    #      `body_tag` was, losing non-0x01 tags).
      - id: body_word1              # body[1:3] u16 = that TLV's LENGTH.
        type: u2                    #      Hence the NMEA text length on nmea
        if: body_len >= 3           #      bodies and 1 on binary_sv - one field,
                                    #      two TLV values, not two roles.
      - id: body_rest               # body[3:] ENRICHMENT - flat run, out of diff.
        size: body_len - 3
        if: body_len >= 3
      # A 2-byte body: the tag, then one byte too few for the length word. Kept
      # raw so the map closes. No corpus record has a 1- or 2-byte body.
      - id: body_short_tail
        size: body_len - 1
        if: body_len == 2
  v01:
    doc: 22 B client open / close marker (version byte + 21 B). No message body.
    seq:
      - id: client_event_raw        # [1]  u8 0=open, 2=close; 1 not seen
        type: u1
      - id: num_constellations      # [2:6] u32 QMI SERVICE ID; 0x10 on all 12
        type: u4
      - id: format_type             # [6:10] u32 as v02 [8]; 2 on all 12
        type: u4
      - id: constellation_mask      # [10:14] u32 QMI CLIENT ID, as v02 [12]
        type: u4
      - id: ref_value               # [14:18] u32 QMI client handle, as v02 [16]
        type: u4
      - id: open_client_count       # [18:22] u32 open clients after the event
        type: u4
  unknown_version:
    seq:
      - id: raw
        size-eos: true

# --- generated: how well each version is grounded (docs/ksy-profile.md, Version status). Do not edit by hand. ---
-version-status:
  0x01: {f3: untracked, fixtures: 2}
  0x02: {f3: bound, fixtures: 3}
