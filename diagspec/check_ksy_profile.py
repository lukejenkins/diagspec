#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""Per-version `.ksy` profile linter.

Reports, per spec, whether it fits the restricted profile the emitters accept,
or the list of places it does not. The profile itself is
`docs/ksy-profile.md`; the checks live in `ksy_profile.py` next to this file,
which the emitters also import.

Every per-code spec fits, so the census is a gate: the test suite fails on any
spec outside the profile that isn't in CENSUS_EXEMPT. This script is how an
author checks a spec before the suite does. It is not a pre-commit hook; the
pytest census is the enforcement.

Usage:
  check_ksy_profile.py [PATH ...]      violations per spec (default: every spec);
                                       exit 1 if any named spec has one (a
                                       census-exempt spec still fails, labelled)
  check_ksy_profile.py --census        markdown census table + rule totals; exit 0
  check_ksy_profile.py --json          the same data as JSON; exit 0
  check_ksy_profile.py --version-pins  how each per-code spec handles its version
                                       byte; exit 1 on a spec that decodes a
                                       version nobody listed (see VERSION_PIN_DEBT)
"""
from __future__ import annotations

import argparse
import json
import sys
from collections import Counter
from pathlib import Path

DIAGSPEC = Path(__file__).resolve().parents[1]
KSY_DIR = DIAGSPEC / "ksy"
if str(DIAGSPEC) not in sys.path:
    sys.path.insert(0, str(DIAGSPEC))

import yaml  # noqa: E402

from diagspec import ksy_profile as prof  # noqa: E402


# Specs outside the profile by DECISION, not by backlog. Their request / response
# direction is not in the bytes: 0x73 and 0x7D take a root `params: is_response`,
# and 0x60 sniffs it as `_io.size == 2`. The profile refuses both by decision
# (root params: nothing supplies them to a standalone parse; `_io`: deku reads
# sequentially), and nothing carves or emits these three, so the census counts
# them apart from the migration backlog. `fits` stays a measurement: an exempt
# spec that comes to fit must leave this map (tests/test_ksy_profile.py).
# The HDLC stream and the HDLC frame are exempt for the framing layer's own
# reason: frame boundaries come from the 0x7E cut, not from a length field, so
# the stream is a terminator scan and the frame's body ends at the cut minus
# its CRC. See docs/ksy-profile.md § Census exemptions.
CENSUS_EXEMPT: dict[str, str] = {
    "framing/diag_log_config_0x73.ksy":
        "direction is a root param (`is_response`), not in the bytes",
    "framing/diag_ext_msg_config_0x7d.ksy":
        "direction is a root param (`is_response`), not in the bytes",
    "framing/diag_event_report_0x60.ksy":
        "direction is sniffed from the stream size (`_io.size == 2`), not in the bytes",
    "framing/diag_hdlc_stream.ksy":
        "frame boundaries are a 0x7E `terminator` scan below the HDLC unescape, "
        "which no layout language expresses; nothing parses escaped frames in Rust",
    "framing/diag_hdlc_frame.ksy":
        "an HDLC frame has no length field: the body ends at the cut minus the CRC "
        "(`_io.size - 3`), and seven inlined bodies take their direction from that "
        "length, not from the bytes",
}


# The version-pin rule: one file per log code holds
# every version, and a per-code spec decodes only the versions it lists. Never
# guess: an unlisted version is not decoded. Never drop it silently: its bytes
# are kept (`_: unknown_version`), so a new version can be found and worked.
# `ksy_profile.version_pin` measures it.
#
# These specs read `version` and decode every value as one layout. The list is
# debt and may only SHRINK: pin a spec (a `switch-on: version` with one case per
# checked version), then delete its line in the same commit. The versions named
# here are what the reference parser accepts today; confirm them when pinning.
# The debt had its own tracker. All nine are pinned, so the list is
# empty, and it stays empty: nothing may join it.
VERSION_PIN_DEBT: dict[str, str] = {}

# Per-code specs with no `version` field, by the record's own layout: byte 0 is
# something else. A new spec joins only with what byte 0 is, measured.
NO_VERSION_FIELD: dict[str, str] = {
    "diag_0x14d8.ksy": "five u32 words from byte 0; two size classes share them",
    "diag_0x412f.ksy": "byte 0 is the logical channel",
    "diag_0x506c.ksy": "byte 0 is the channel; every record is 93 B",
    "diag_0x512f.ksy": "byte 0 is the channel",
    "diag_0x5226.ksy": "byte 0 is the logical channel",
    "diag_0x713a.ksy": "byte 0 is the direction flag",
}


def all_specs() -> list[Path]:
    return sorted(KSY_DIR.rglob("*.ksy"))


def _rel(path: Path) -> str:
    try:
        return str(path.resolve().relative_to(KSY_DIR))
    except ValueError:
        return str(path)


def census(paths: list[Path]) -> list[dict]:
    rows = []
    for path in paths:
        spec = yaml.safe_load(path.read_text())
        found = prof.check_spec(spec)
        rel = _rel(path)
        rows.append({
            "spec": rel,
            "tier": "framing" if path.parent.name == "framing" else "per-code",
            "fits": not found,
            "exempt": CENSUS_EXEMPT.get(rel),
            "per_version_shape": prof.is_per_version_shape(spec),
            "version_pin": prof.version_pin(spec),
            "violations": len(found),
            "rules": dict(sorted(Counter(v.rule for v in found).items())),
            "details": [str(v) for v in found],
        })
    return rows


def render_census(rows: list[dict]) -> str:
    fit = sum(r["fits"] for r in rows)
    exempt = [r for r in rows if r["exempt"]]
    counted = len(rows) - len(exempt)
    lines = [
        f"**{fit} / {counted} specs fit the profile** "
        f"({len(exempt)} exempt by decision, listed last and below). "
        f"Sorted fewest violations first.",
        "",
        "| spec | tier | fits | per-version shape | violations | rules |",
        "|---|---|---|---|---|---|",
    ]
    # Exempt rows sort after every candidate: they are not next to migrate.
    for r in sorted(rows, key=lambda r: (r["exempt"] is not None, r["violations"], r["spec"])):
        rules = ", ".join(f"{k} {n}" for k, n in r["rules"].items()) or "—"
        mark = "✅" if r["fits"] else ("exempt" if r["exempt"] else "—")
        lines.append(f"| `{r['spec']}` | {r['tier']} | {mark} | "
                     f"{'yes' if r['per_version_shape'] else 'no'} | {r['violations']} | {rules} |")
    # Rule totals cover the backlog only; an exempt spec's violations are not work.
    totals: Counter = Counter()
    specs_per_rule: Counter = Counter()
    for r in rows:
        if r["exempt"]:
            continue
        totals.update(r["rules"])
        specs_per_rule.update(r["rules"].keys())
    lines += ["", f"| rule | violations ({counted} non-exempt specs) | specs | meaning |",
              "|---|---|---|---|"]
    for rule, n in totals.most_common():
        lines.append(f"| `{rule}` | {n} | {specs_per_rule[rule]} | {prof.RULES[rule]} |")
    if exempt:
        lines += ["", "**Exempt by decision** (`docs/ksy-profile.md` § Census exemptions):"]
        for r in sorted(exempt, key=lambda r: r["spec"]):
            lines.append(f"- `{r['spec']}` ({r['violations']} violation(s)): {r['exempt']}")
    return "\n".join(lines)


def version_pin_problems(rows: list[dict]) -> list[str]:
    """What breaks the version-pin rule among the per-code ``rows``. Empty = holds.

    Framing-tier rows are skipped: a container or an opcode has no log-code
    version. A debt or allow-list line whose spec is missing from ``rows`` is
    only judged when ``rows`` covers the whole per-code tier.
    """
    out = []
    per_code = {r["spec"]: r for r in rows if r["tier"] == "per-code" and r["spec"] != "_smoke.ksy"}
    for name, r in sorted(per_code.items()):
        status = r["version_pin"]["status"]
        if status == "pinned":
            if name in VERSION_PIN_DEBT:
                out.append(f"{name}: pinned now, so delete its VERSION_PIN_DEBT line")
            if name in NO_VERSION_FIELD:
                out.append(f"{name}: has a version switch, so delete its NO_VERSION_FIELD line")
        elif status == "unpinned":
            if name not in VERSION_PIN_DEBT:
                out.append(f"{name}: reads `version` and decodes every value. Add a "
                           f"`switch-on: version` with one case per checked version and "
                           f"`_: unknown_version` (docs/ksy-profile.md, version pins)")
        elif status == "drops-unknown":
            out.append(f"{name}: its version switch needs at least one integer case and a "
                       f"`_` case naming a type that is one untyped `size-eos` byte array, "
                       f"so an unlisted version keeps its bytes")
        elif name not in NO_VERSION_FIELD:
            out.append(f"{name}: no root `version` field. If byte 0 is not a version, add "
                       f"the spec to NO_VERSION_FIELD with what byte 0 is")
        if status != "no-version" and name in NO_VERSION_FIELD and status != "pinned":
            out.append(f"{name}: reads `version`, so delete its NO_VERSION_FIELD line")
    return out


def render_version_pins(rows: list[dict]) -> str:
    lines = ["| spec | version byte | versions decoded | note |", "|---|---|---|---|"]
    n = Counter()
    for r in sorted(rows, key=lambda r: r["spec"]):
        if r["tier"] != "per-code" or r["spec"] == "_smoke.ksy":
            continue
        pin = r["version_pin"]
        n[pin["status"]] += 1
        versions = ", ".join(f"0x{v:02x}" for v in pin["versions"]) or "—"
        note = VERSION_PIN_DEBT.get(r["spec"]) or NO_VERSION_FIELD.get(r["spec"]) or ""
        if pin["status"] == "unpinned":
            versions = "ANY (unchecked)"
        lines.append(f"| `{r['spec']}` | {pin['status']} | {versions} | {note} |")
    head = (f"**{n['pinned']} pinned, {n['unpinned']} decode any version (debt), "
            f"{n['no-version']} with no version byte, {n['drops-unknown']} dropping unknown versions.**")
    return "\n".join([head, ""] + lines)


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("paths", nargs="*", type=Path, help=".ksy files (default: every spec under ksy/)")
    mode = ap.add_mutually_exclusive_group()
    mode.add_argument("--census", action="store_true", help="markdown census table")
    mode.add_argument("--json", action="store_true", help="census as JSON")
    mode.add_argument("--version-pins", action="store_true",
                      help="version handling per per-code spec; exit 1 if the rule is broken")
    args = ap.parse_args(argv)

    paths = args.paths or prof.require_specs(all_specs(), KSY_DIR, "diagspec-check-profile")
    rows = census(paths)
    if args.census:
        print(render_census(rows))
        return 0
    if args.json:
        print(json.dumps(rows, indent=2))
        return 0
    if args.version_pins:
        print(render_version_pins(rows))
        problems = version_pin_problems(rows)
        for line in problems:
            print(f"FAIL  {line}", file=sys.stderr)
        return 1 if problems else 0
    bad = 0
    n_exempt = 0
    for r in rows:
        if r["fits"]:
            print(f"OK    {r['spec']}")
            continue
        bad += 1
        note = ""
        if r["exempt"]:
            n_exempt += 1
            note = f"; census-exempt: {r['exempt']}"
        print(f"FAIL  {r['spec']}  ({r['violations']} violation(s){note})")
        for d in r["details"]:
            print(f"        {d}")
    tail = f" ({n_exempt} census-exempt)" if n_exempt else ""
    print(f"{len(rows) - bad} / {len(rows)} fit the profile{tail}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
