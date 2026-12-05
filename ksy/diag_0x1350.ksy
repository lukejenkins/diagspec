# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
# DIAG log code 0x1350 - LOG_TCXOMGR_AFC_DATA_C / LTE Meas 1350.
# Layout only. Source of truth; do not hand-edit generated/.
#
# Per-version profile, see docs/ksy-profile.md: one type per wire version
# behind `switch-on: version`, no pos: instances. byte[0] `version` selects one
# of TWO completely different on-wire layouts sharing this log code:
#
#   * version=0x05 -> fixed 97 B format: const_0d@1, entry_count@29 (= 8), then
#     eight 3x s16 LE triplets from @35 on an 8 B stride whose LAST slot elides
#     its 2 B pad (35 + 7*8 + 6 = 97). Cross-generation HW-validated (MDM9607 /
#     MDM9x50 / SDX20 / SDX20V2 / SDX55); entries.val_c = LTE serving RSRP.
#   * version=0x06 -> variable-length VCTCXO/AFC "VERSION_6" arm: const_06@1,
#     flag14@14, an entry-shaped reference slot @[17:25], the format magic
#     5a 01 <cfg_b27> 00 @[25:29], n_entries@29, then n_entries x 8 B entries
#     (4x s16 LE) and a 10 B trailer (len == 35 + 8*n + 10). A RADIO-STATE
#     selector (CDMA-1x search/acq), not a firmware version.
#
# Both versions are registered Variants (the equivalence registry), each diffing its
# own field set against its own diaggrok dataclass (Diag0x1350 / Diag0x1350V6).
# Any other version lands in `unknown_version` with its bytes kept.
#
# EVERY BYTE IS A NAMED SEQ FIELD. The old flat spec read each version's fields
# as `pos:` instances and left the bytes diaggrok does not name unmodelled. Per
# version they are sequential: the regions diaggrok found INVARIANT-ZERO across
# every chipset generation (a re-audit: v05 [2:29] / [30:35] and
# the per-entry 2 B pad; v06 [2], [10:13], [15:17], [30:35]) are `reserved_*`
# fields, modelled for offset and pinned zero by tests/test_diag_0x1350_per_version.py
# (on v06 that pin is diaggrok's own `consts_ok`). The v06 magic is split as
# diaggrok reads it: `marker_a` [25:27] = 5a 01 and `marker_tail` [28] = 0x00 are
# the gate diaggrok rejects on; `cfg_b27` [27] is a per-session value it exposes
# (0x1e / 0x26 attested), now in the diff. `const_13` [13] = 0x03 is a consts_ok
# byte.
#
# v05 ENTRIES: `entries` holds the first entry_count - 1 FULL 8 B slots and
# `last_entry` the pad-less final triplet, so the 97 B record closes exactly. A
# single `repeat-expr: entry_count` over an 8 B type would overrun (35 + 64 = 99),
# and an `_index`-gated pad mis-compiles in ksc 0.10's C++ backend (and `_index`
# is refused by the profile). diaggrok's `entries` is the 8-element list; the
# per-version test pins `entries + [last_entry]` == diaggrok's, every fixture,
# multigen files included. The v05 lists stay out of the registry diff for that
# shape reason (7 + 1 vs 8); the v06 `entries[]` (n x 4 s16, 1:1 with diaggrok's)
# ARE in the diff, as is `hdr_slot`.
#
# `entry_count - 1` is guarded (`if: entry_count >= 1`): an unattested
# entry_count of 0 then yields no full entries where diaggrok declines the
# record outright (it accepts exactly 8). Record length: diaggrok returns None
# unless the record is EXACTLY 97 B (v05) / 35 + 8n + 10 B (v06, n in 1..8); a
# short record is a parse error here, surplus lands in `trailing` (empty on
# every committed fixture). A v06 record with a mismatched magic, or a v05 one
# with entry_count != 8, parses here and is declined by diaggrok (pinned).
#
# Grounded byte-for-byte against diaggrok's raw view (parsers/diag_0x1350.py::
# parse_0x1350) over the committed real-capture .bin fixtures (v05: 6 chipset
# generations; v06: MDM9x35 AirCard 791L n1..n8 stride sweep).
meta:
  id: diag_0x1350
  title: DIAG log 0x1350 - TCXO manager AFC data
  license: Apache-2.0
  endian: le
seq:
  - id: version          # [0] the format discriminant: 0x05 (fixed 97 B) or 0x06 (variable)
    type: u1
  - id: body
    type:
      switch-on: version
      cases:
        0x05: v05
        0x06: v06
        _: unknown_version
types:
  v05:
    doc: 97 B fixed format (version byte + 34 B header + 7 x 8 B + 6 B entries).
    seq:
      - id: const_0d        # [1] 0x0D family magic (cf. 0x137A / 0x1378)
        type: u1
      - id: reserved_pre    # [2:29] invariant-zero across every chipset generation
        size: 27
      - id: entry_count     # [29] 0x08 const; drives `entries`
        type: u1
      - id: reserved_mid    # [30:35] invariant-zero
        size: 5
      - id: entries         # [35:35+8*(n-1)] the first entry_count-1 full 8 B slots
        type: v05_entry
        repeat: expr
        repeat-expr: entry_count - 1
        if: entry_count >= 1
      - id: last_entry      # the final 6 B slot (pad elided), closing the 97 B record
        type: v05_entry_tail
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  v06:
    doc: Variable VCTCXO/AFC "VERSION_6" record (35 B header + n x 8 B + 10 B trailer).
    seq:
      - id: const_06        # [1] 0x06
        type: u1
      - id: reserved_2      # [2] 0x00 (a diaggrok consts_ok byte)
        type: u1
      - id: hdr_var7        # [3:10] per-record varying header region (counter / timestamp-like)
        size: 7
      - id: reserved_10     # [10:13] 00 00 00 (consts_ok)
        size: 3
      - id: const_13        # [13] 0x03 (consts_ok)
        type: u1
      - id: flag14          # [14] in {0x00, 0x01}
        type: u1
      - id: reserved_15     # [15:17] 00 00 (consts_ok)
        size: 2
      - id: hdr_slot        # [17:25] entry-shaped 4x s16 reference / serving slot
        type: v06_entry
      - id: marker_a        # [25:27] 5a 01 - the format magic diaggrok gates on
        size: 2
      - id: cfg_b27         # [27] per-session value (0x1e / 0x26 attested)
        type: u1
      - id: marker_tail     # [28] 0x00 - the magic's last byte, also gated on
        type: u1
      - id: n_entries       # [29] in 1..8; drives `entries` (len == 35 + 8n + 10)
        type: u1
      - id: reserved_30     # [30:35] 00 x5 (consts_ok)
        size: 5
      - id: entries         # [35:35+8n] n_entries x 8 B (4x s16 LE) slots
        type: v06_entry
        repeat: expr
        repeat-expr: n_entries
      - id: trailer         # [35+8n : 35+8n+10] often zero; the leading 8 B are entry-shaped
        size: 10
      - id: trailing        # empty on every committed fixture; surplus stays visible
        size-eos: true
  # v05 8 B slot: 3x s16 LE + a 2 B pad (corpus-verified invariant-zero on
  # entries 0-6 across all chipset generations).
  v05_entry:
    seq:
      - id: val_a           # tcxomgr AFC rotator ("Rot"), F3-grounded
        type: s2
      - id: val_b           # sub-measurement magnitude, F3-silent
        type: s2
      - id: val_c           # LTE serving RSRP, dBm (AT-grounded)
        type: s2
      - id: pad             # invariant-zero
        size: 2
  # v05 final slot: the triplet WITHOUT the trailing 2 B pad (35 + 7*8 + 6 = 97).
  v05_entry_tail:
    seq:
      - id: val_a
        type: s2
      - id: val_b
        type: s2
      - id: val_c
        type: s2
  # v06 8 B slot: 4x s16 LE (w0..w3), fixed stride, no pad elision.
  v06_entry:
    seq:
      - id: w0              # signed wide, AFC-frequency-error-shaped
        type: s2
      - id: w1              # small count / index (0..10)
        type: s2
      - id: w2              # small positive (0..380)
        type: s2
      - id: w3              # mostly zero; wide signed when populated
        type: s2
  unknown_version:
    seq:
      - id: raw
        size-eos: true
