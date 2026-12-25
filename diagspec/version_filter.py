# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""Cut one log code's spec down to chosen wire versions, and emit its parsers.

A spec decodes every version its root `switch-on: version` lists. A consumer
that only meets some of them (one device, one firmware) can take a spec that
decodes just those:

    diagspec-filter ksy/diag_0xb114.ksy --versions 0xa1            # print the reduced .ksy
    diagspec-filter ksy/diag_0xb114.ksy --versions 0xa1,0x01 --out DIR

`--out` writes the reduced `.ksy` and its Python, C++ and Rust parsers under
DIR (`<id>.ksy`, `py/`, `cpp/`, `rs/`, with the Rust support module `rt.rs`).

What the reduction keeps and drops:

- The listed cases of the root version switch, and its `_` case. A version that
  is filtered out reads as the `_` case, so its bytes are kept and not decoded,
  the same as a version the spec never listed.
- Every type the kept cases still reach. Types only the dropped cases used go.
- The original case table, under the `-version-filter` key of the switch field.
  The Rust emitter names enum variants from it, so a parser for some versions
  uses the same variant names as the full parser.
- The `-version-status` entries of the kept versions only.

Naming a version the spec has no case for is an error, as is a spec with no
root version switch. Only the root `version` is filtered: a nested
discriminator (a subpacket version) is left whole.
"""
from __future__ import annotations

import argparse
import copy
import re
import sys
from pathlib import Path

import yaml

LIB = Path(__file__).resolve().parents[1]
if str(LIB) not in sys.path:
    sys.path.insert(0, str(LIB))

from diagspec import kaitai_emit as ke  # noqa: E402
from diagspec import ksy_profile as prof  # noqa: E402
from diagspec import rust_emit as rs  # noqa: E402

FILTER_KEY = "-version-filter"
_NAME = re.compile(r"^([a-z_][a-z0-9_]*)")


class FilterError(ValueError):
    """The spec or the version list cannot be filtered."""


def parse_versions(text: str) -> list[int]:
    """`"0xa1, 1,0x02"` -> `[0xa1, 1, 2]` (decimal or 0x-hex, comma separated)."""
    out = []
    for part in text.split(","):
        part = part.strip()
        if not part:
            continue
        try:
            out.append(int(part, 0))
        except ValueError:
            raise FilterError(f"not a version number: {part!r}") from None
    if not out:
        raise FilterError("no versions given")
    return out


def _root_switch(spec: dict) -> dict:
    for attr in spec.get("seq") or []:
        t = attr.get("type") if isinstance(attr, dict) else None
        if isinstance(t, dict) and str(t.get("switch-on", "")).strip() == "version":
            return attr
    raise FilterError("the spec has no root `switch-on: version` to filter")


def _refs(node, names: set[str]) -> set[str]:
    """Names of the spec's own types that `node` refers to (`type:` strings and switch cases)."""
    found: set[str] = set()

    def ref(value) -> None:
        if isinstance(value, str):
            m = _NAME.match(value)
            if m and m.group(1) in names:
                found.add(m.group(1))

    def walk(n) -> None:
        if isinstance(n, dict):
            for k, v in n.items():
                if k == "type":
                    if isinstance(v, dict):
                        for target in (v.get("cases") or {}).values():
                            ref(target)
                    else:
                        ref(v)
                elif k != "types" and not str(k).startswith("-"):
                    walk(v)
        elif isinstance(n, list):
            for v in n:
                walk(v)

    walk(node)
    return found


def filter_spec(spec: dict, versions: list[int]) -> dict:
    """A copy of `spec` that decodes only `versions` (see the module docstring)."""
    pin = prof.version_pin(spec)
    if pin["status"] != "pinned":
        raise FilterError(f"the spec's root version is {pin['status']}, not pinned: "
                          "there is no per-version switch to filter")
    unknown = sorted(set(versions) - set(pin["versions"]))
    if unknown:
        have = ", ".join(f"0x{v:02x}" for v in pin["versions"])
        raise FilterError(f"no case for version(s) {', '.join(f'0x{v:02x}' for v in unknown)}; "
                          f"the spec decodes {have}")
    out = copy.deepcopy(spec)
    attr = _root_switch(out)
    full = dict(attr["type"]["cases"])
    keep = set(versions)
    attr["type"]["cases"] = {k: v for k, v in full.items() if k == "_" or k in keep}
    attr[FILTER_KEY] = {"versions": sorted(keep), "cases": full}
    status = out.get(prof.VERSION_STATUS_KEY)
    if isinstance(status, dict):          # a dropped version's status goes with it
        out[prof.VERSION_STATUS_KEY] = {k: v for k, v in status.items() if k in keep}

    types = out.get("types") or {}
    names = set(types)
    root = {k: v for k, v in out.items() if k != "types"}
    reached: set[str] = set()
    todo = _refs(root, names)
    while todo:
        name = todo.pop()
        if name not in reached:
            reached.add(name)
            todo |= _refs(types[name], names) - reached
    out["types"] = {k: v for k, v in types.items() if k in reached}
    return out


def dump_ksy(spec: dict, source: str, versions: list[int]) -> str:
    listed = ", ".join(f"0x{v:02x}" for v in sorted(versions))
    head = (f"# SPDX-License-Identifier: Apache-2.0\n# {prof.COPYRIGHT}\n"
            f"# Generated by diagspec version_filter from {source}, versions {listed}.\n"
            f"# Do not edit: change the source spec and filter again.\n")
    return head + yaml.safe_dump(spec, sort_keys=False, allow_unicode=True, width=100)


def emit(spec_path: Path, versions: list[int], out_dir: Path) -> list[Path]:
    """Write the reduced `.ksy` and its Python, C++ and Rust parsers under `out_dir`."""
    spec = yaml.safe_load(spec_path.read_text())
    try:
        source = spec_path.resolve().relative_to(LIB).as_posix()
    except ValueError:
        source = spec_path.name
    reduced = filter_spec(spec, versions)
    sid = reduced["meta"]["id"]
    listed = ",".join(f"0x{v:02x}" for v in sorted(versions))
    label = f"{source} (versions {listed})"
    kir = ke.build_ir(reduced, label)
    h, cpp = ke.emit_cpp(kir)
    subs = {"emitter": rs.EMITTER, "version": rs.EMITTER_VERSION, "deku": rs.DEKU_VERSION}
    files = {
        out_dir / f"{sid}.ksy": dump_ksy(reduced, source, versions),
        out_dir / "py" / f"{sid}.py": ke.emit_py(kir),
        out_dir / "cpp" / f"{sid}.h": h,
        out_dir / "cpp" / f"{sid}.cpp": cpp,
        out_dir / "rs" / f"{sid}.rs": rs.emit_module(rs.build_ir(reduced, label)),
        out_dir / "rs" / "rt.rs": rs.RT_RS % subs,
    }
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return list(files)


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("spec", type=Path, help="a per-code .ksy, e.g. ksy/diag_0xb114.ksy")
    ap.add_argument("--versions", required=True, help="comma-separated, e.g. 0xa1,0x01")
    ap.add_argument("--out", type=Path, help="write the reduced .ksy and its parsers here")
    args = ap.parse_args(argv)
    try:
        versions = parse_versions(args.versions)
        if args.out:
            for path in emit(args.spec, versions, args.out):
                print(f"wrote {path}")
        else:
            reduced = filter_spec(yaml.safe_load(args.spec.read_text()), versions)
            sys.stdout.write(dump_ksy(reduced, args.spec.name, versions))
    except FilterError as e:
        print(f"diagspec-filter: {e}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
