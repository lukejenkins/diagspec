# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""diagspec-filter: a spec cut down to chosen wire versions, and its parsers."""
from __future__ import annotations

import importlib.util
import shutil
import subprocess

import pytest
import yaml

from diagspec import kaitai_emit as ke
from diagspec import ksy_profile as prof
from diagspec import rust_emit as rs
from diagspec import version_filter as vf

B0C0 = ke.KSY_DIR / "diag_0xb0c0.ksy"
CXX = shutil.which("c++") or shutil.which("g++") or shutil.which("clang++")
PINNED = [p for p in sorted(ke.KSY_DIR.glob("diag_0x*.ksy"))
          if prof.version_pin(yaml.safe_load(p.read_text()))["status"] == "pinned"]


def _spec(path=B0C0) -> dict:
    return yaml.safe_load(path.read_text())


@pytest.mark.parametrize("path", PINNED, ids=lambda p: p.stem)
def test_every_single_version_filters_to_a_spec_every_emitter_accepts(path):
    spec = _spec(path)
    clean = not prof.check_spec(spec)
    for v in prof.version_pin(spec)["versions"]:
        reduced = vf.filter_spec(spec, [v])
        assert prof.version_pin(reduced)["versions"] == [v], (path.name, v)
        if clean:
            assert not prof.check_spec(reduced), (path.name, v)
        kir = ke.build_ir(reduced, path.name)
        ke.emit_py(kir)
        ke.emit_cpp(kir)
        rs.emit_module(rs.build_ir(reduced, path.name))


def test_dropped_cases_and_the_types_only_they_used_go_and_the_default_stays():
    reduced = vf.filter_spec(_spec(), [0x14])
    cases = reduced["seq"][1]["type"]["cases"]
    assert list(cases) == [0x14, "_"]
    assert {"v20", "unknown_version"} <= set(reduced["types"])
    assert not {"narrow", "wide", "bearer"} & set(reduced["types"])
    assert reduced["seq"][1][vf.FILTER_KEY]["versions"] == [0x14]


def test_the_status_of_a_dropped_version_goes_with_it():
    spec = _spec()
    status = spec.get(prof.VERSION_STATUS_KEY)
    assert isinstance(status, dict) and len(status) > 1, "the spec carries no status block"
    keep = sorted(status)[:1]
    reduced = vf.filter_spec(spec, keep)
    assert sorted(reduced[prof.VERSION_STATUS_KEY]) == keep
    assert reduced[prof.VERSION_STATUS_KEY][keep[0]] == status[keep[0]]


def test_the_source_spec_is_not_changed():
    spec = _spec()
    before = yaml.safe_dump(spec)
    vf.filter_spec(spec, [0x14])
    assert yaml.safe_dump(spec) == before


def test_a_filtered_rust_parser_keeps_the_full_variant_names():
    full = rs.emit_module(rs.build_ir(_spec(), "full"))
    part = rs.emit_module(rs.build_ir(vf.filter_spec(_spec(), [0x0c]), "part"))
    assert "    WideIdc(Wide)," in full
    assert "    WideIdc(Wide)," in part   # not renamed to `Wide` now that it is the only wide case
    assert "WideId9" not in part


@pytest.mark.parametrize("bad", [[0x99], [0x14, 0x99]])
def test_a_version_the_spec_has_no_case_for_is_refused(bad):
    with pytest.raises(vf.FilterError, match="no case for version"):
        vf.filter_spec(_spec(), bad)


def test_a_spec_without_a_version_switch_is_refused():
    with pytest.raises(vf.FilterError, match="not pinned"):
        vf.filter_spec(_spec(ke.KSY_DIR / "diag_0x512f.ksy"), [0])


@pytest.mark.parametrize("text,want", [("0xa1", [0xa1]), ("0x01, 2,0x1e", [1, 2, 0x1e])])
def test_version_lists_parse(text, want):
    assert vf.parse_versions(text) == want


@pytest.mark.parametrize("text", ["", " , ", "v1"])
def test_bad_version_lists_are_refused(text):
    with pytest.raises(vf.FilterError):
        vf.parse_versions(text)


def test_out_writes_every_target_and_a_filtered_out_version_keeps_its_bytes(tmp_path):
    pytest.importorskip("kaitaistruct")
    assert vf.main([str(B0C0), "--versions", "0x14", "--out", str(tmp_path)]) == 0
    for rel in ("diag_0xb0c0.ksy", "py/diag_0xb0c0.py", "cpp/diag_0xb0c0.h",
                "cpp/diag_0xb0c0.cpp", "rs/diag_0xb0c0.rs", "rs/rt.rs"):
        assert (tmp_path / rel).is_file(), rel
    head = (tmp_path / "diag_0xb0c0.ksy").read_text().splitlines()[:2]
    assert head == ["# SPDX-License-Identifier: Apache-2.0", f"# {prof.COPYRIGHT}"]
    assert vf.filter_spec(yaml.safe_load((tmp_path / "diag_0xb0c0.ksy").read_text()), [0x14])

    spec = importlib.util.spec_from_file_location("diag_0xb0c0_part", tmp_path / "py" / "diag_0xb0c0.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    rec = mod.Diag0xb0c0.from_bytes(bytes([0x0c]) + b"\xde\xad\xbe\xef")   # 0x0c was filtered out
    assert type(rec.body).__name__ == "UnknownVersion"
    assert rec.body.raw == b"\xde\xad\xbe\xef"


@pytest.mark.skipif(CXX is None, reason="no C++ compiler")
def test_the_filtered_cpp_compiles(tmp_path):
    vf.emit(B0C0, [0x14, 0x1e], tmp_path)
    subprocess.run([CXX, "-std=c++11", "-DKS_STR_ENCODING_NONE", "-c",
                    f"-I{ke.LIB / 'runtime' / 'cpp'}", f"-I{tmp_path / 'cpp'}",
                    str(tmp_path / "cpp" / "diag_0xb0c0.cpp"), "-o", str(tmp_path / "x.o")],
                   check=True, capture_output=True, text=True)


def test_cli_refusal_exits_2(capsys):
    assert vf.main([str(B0C0), "--versions", "0x99"]) == 2
    assert "no case for version" in capsys.readouterr().err
