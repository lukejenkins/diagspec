# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""Regenerate `generated/py` and `generated/cpp` from the `.ksy` sources.

The generator is ours (`kaitai_emit.py`, Apache-2.0): regenerating
needs no JVM and no ksc. ksc (GPLv3) is at most an optional, independent check,
run as a subprocess when it happens to be installed; its source is never
imported or read.
"""
from __future__ import annotations
import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

_META_ID = re.compile(r"^\s*id:\s*(\S+)", re.MULTILINE)

LIB = Path(__file__).resolve().parents[1]                 # the diagspec root
REPO = LIB.parents[1]                                      # repo root
if str(LIB) not in sys.path:
    sys.path.insert(0, str(LIB))

from diagspec import kaitai_emit  # noqa: E402

NATIVE = REPO / ".blackbox-tools" / "kaitai"
# The ksc release the OPTIONAL outside checker runs. Pinned with both runtimes
# and kaitai_emit.RUNTIME_VERSION (test_bootstrap_and_runtime).
KSC_VERSION = "0.11"
GEN_PY = kaitai_emit.GEN_PY
GEN_CPP = kaitai_emit.GEN_CPP


@dataclass
class RegenResult:
    ok: bool
    skipped: bool          # kept for callers; our emitter never skips
    py_out: Path
    cpp_out: Path
    error: str | None = None


def ksc_path() -> Path | None:
    """The optional checker's compiler, or None. Nothing in the build needs it."""
    launcher = NATIVE / f"kaitai-struct-compiler-{KSC_VERSION}" / "bin" / "kaitai-struct-compiler"
    return launcher if launcher.exists() else None


def _meta_id(ksy: Path) -> str:
    """Output is named after the .ksy's meta.id (not the filename)."""
    m = _META_ID.search(ksy.read_text())
    if not m:
        raise ValueError(f"no meta.id found in {ksy}")
    return m.group(1)


def output_paths(ksy: Path) -> tuple[Path, Path]:
    stem = _meta_id(ksy)                                    # diag_0x1476 / diag_smoke
    return GEN_PY / f"{stem}.py", GEN_CPP / f"{stem}.cpp"


def regen_one(ksy: Path) -> RegenResult:
    py_out, cpp_out = output_paths(ksy)
    try:
        kaitai_emit.write_all([ksy])
    except kaitai_emit.EmitError as e:
        return RegenResult(False, False, py_out, cpp_out, f"emit refused: {e}")
    ok = py_out.exists() and cpp_out.exists() and cpp_out.with_suffix(".h").exists()
    return RegenResult(ok, False, py_out, cpp_out, None if ok else "expected outputs missing")


def _ksy_for_code(code: str) -> Path:
    # Spec files are lowercase hex; the registry and issues write 0xB0E1.
    code = code.lower()
    name = "_smoke" if code == "smoke" else f"diag_{code}"
    return LIB / "ksy" / f"{name}.ksy"


def framing_ksys() -> list[Path]:
    """The FRAMING tier: container/opcode layouts under ksy/framing/.

    Deliberately a subdirectory, not a sibling of the per-code files. These model
    DIAG *containers and opcodes* (HDLC stream, one frame, DLF file, QMDL2 file,
    the 0x98/0x80/0x9E wrappers) rather than a single log code, so the
    one-code-per-.ksy rule does not — and should not — apply to them. Because
    the one-code check globs ``ksy/*.ksy`` NON-recursively, the
    subdirectory is structurally exempt: no special-case is threaded through the
    guard, and the rule stays exactly as strict for the per-code tier it was
    written to protect.
    """
    return sorted((LIB / "ksy" / "framing").glob("*.ksy"))


def main() -> int:
    ap = argparse.ArgumentParser(description="Regenerate generated/{py,cpp} from the diagspec .ksy sources.")
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--code", help="e.g. 0x1476")
    g.add_argument("--smoke", action="store_true")
    g.add_argument("--framing", action="store_true",
                   help="regenerate the ksy/framing/ container+opcode tier")
    g.add_argument("--all", action="store_true")
    args = ap.parse_args()
    if args.all:
        ksys = kaitai_emit.prof.require_specs(
            sorted((LIB / "ksy").glob("*.ksy")) + framing_ksys(), LIB / "ksy", "diagspec-regen")
    elif args.framing:
        ksys = kaitai_emit.prof.require_specs(framing_ksys(), LIB / "ksy" / "framing", "diagspec-regen")
    elif args.smoke:
        ksys = [_ksy_for_code("smoke")]
    else:
        ksys = [_ksy_for_code(args.code)]
    rc = 0
    for ksy in ksys:
        r = regen_one(ksy)
        if r.ok:
            print(f"OK   {ksy.name} -> {r.py_out.name}, {r.cpp_out.name}")
        else:
            print(f"FAIL {ksy.name}: {r.error}")
            rc = 1
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
