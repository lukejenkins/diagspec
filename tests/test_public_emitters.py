# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""The emitters against the committed tree: fresh, deterministic, and strict.

These tests need only the specs, the emitters and PyYAML. They ship in the
public diagspec repo, where they are its whole Python test suite.
"""
from __future__ import annotations

import os
import subprocess
import sys
import textwrap

import pytest
import yaml

from diagspec import kaitai_emit as ke
from diagspec import regen
from diagspec import rust_emit as rs

SPECS = ke.all_ksys()


def _id(p):
    return p.stem.lstrip("_")


def test_there_are_specs_to_emit():
    assert len(SPECS) >= 60
    assert (ke.KSY_DIR / "_smoke.ksy") in SPECS


def test_generated_py_and_cpp_are_fresh():
    """`generated/{py,cpp}` is exactly what the emitter makes from `ksy/`.
    A spec edited without regenerating fails here."""
    stale = [str(p.relative_to(ke.LIB)) for p in ke.stale()]
    assert not stale, f"regenerate (regen.py --all); stale: {stale}"


def test_generated_rust_crate_is_fresh():
    files = rs.render_crate(rs.profile_clean_specs())
    assert not rs.stale_files(files), "regenerate (rust_emit.py --all)"


def test_generated_headers_carry_spdx_and_the_spec_tree_path():
    """Line 1 is the SPDX tag, line 2 the copyright, and the header names `ksy/<spec>.ksy`, relative to the
    diagspec root, so the same bytes are correct wherever the tree is checked out."""
    from diagspec import ksy_profile

    for ksy in SPECS:
        rel = ksy.relative_to(ke.LIB).as_posix()
        for path, text in ke.render(ksy).items():
            head = text.splitlines()[:5]
            assert head[0].endswith("SPDX-License-Identifier: Apache-2.0"), path.name
            assert head[1].endswith(ksy_profile.COPYRIGHT), path.name
            assert any(f"from {rel}." in line for line in head), path.name


@pytest.mark.parametrize("ksy", SPECS, ids=_id)
def test_emission_is_deterministic(ksy):
    assert ke.render(ksy) == ke.render(ksy)


def test_emission_ignores_hash_seed():
    spec = str(ke.KSY_DIR / "framing" / "diag_hdlc_frame.ksy")
    outs = set()
    for seed in ("1", "2"):
        env = dict(os.environ, PYTHONHASHSEED=seed)
        r = subprocess.run([sys.executable, str(ke.LIB / ke.__name__.split(".")[0] / "kaitai_emit.py"),
                            "--cpp", spec], capture_output=True, text=True, env=env, check=True)
        outs.add(r.stdout)
    assert len(outs) == 1


def test_regen_needs_no_ksc(monkeypatch):
    monkeypatch.setattr(regen, "ksc_path", lambda: None)
    r = regen.regen_one(ke.KSY_DIR / "_smoke.ksy")
    assert r.ok and not r.skipped, r.error


def _spec(text: str) -> dict:
    return yaml.safe_load(textwrap.dedent(text))


@pytest.mark.parametrize("bad", [
    # a key the emitter does not implement is refused, never ignored
    """
    meta: {id: t, endian: le}
    seq:
      - {id: a, type: u1, process: zlib}
    """,
    # parse instances (pos:) are outside the subset
    """
    meta: {id: t, endian: le}
    seq:
      - {id: a, type: u1}
    instances:
      b: {pos: 0, type: u1}
    """,
])
def test_unsupported_input_is_refused(bad):
    with pytest.raises(ke.EmitError):
        ke.build_ir(_spec(bad), "t.ksy")


def test_python_emission_runs_on_the_kaitai_runtime():
    ks = pytest.importorskip("kaitaistruct")
    spec = _spec("""
        meta: {id: synth, endian: le}
        seq:
          - {id: version, type: u1}
          - id: body
            type:
              switch-on: version
              cases: {1: v1, _: unknown_version}
        types:
          v1:
            seq:
              - {id: n, type: u2}
              - {id: items, type: u1, repeat: expr, repeat-expr: n}
            instances:
              total: {value: n + 1}
          unknown_version:
            seq:
              - {id: rest, size-eos: true}
    """)
    src = ke.emit_py(ke.build_ir(spec, "synth.ksy"))
    ns: dict = {}
    exec(compile(src, "synth.py", "exec"), ns)
    rec = ns["Synth"].from_bytes(bytes([1, 2, 0, 7, 9]))
    assert rec.version == 1
    assert rec.body.items == [7, 9]
    assert rec.body.total == 3
    other = ns["Synth"].from_bytes(bytes([5, 0xAA]))
    assert other.body.rest == b"\xaa"
    assert ks.KaitaiStream  # the runtime the module imported


def test_every_generated_file_carries_license_and_copyright():
    """The emitters stamp the SPDX tag and the copyright line on every source file they write."""
    from diagspec import ksy_profile

    gen = ke.LIB / "generated"
    files = [p for p in sorted(gen.rglob("*")) if p.suffix in {".py", ".h", ".cpp", ".rs"}
             and "target" not in p.parts and p.name != "enrichment_tables.py" and p.name != "enrichment_tables.h"]
    assert files
    bad = [str(p.relative_to(gen)) for p in files
           if "SPDX-License-Identifier: Apache-2.0" not in (t := p.read_text())
           or ksy_profile.COPYRIGHT not in t]
    assert not bad, bad[:10]
