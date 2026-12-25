# SPDX-License-Identifier: Apache-2.0
# Copyright 2026 Luke Jenkins
"""The per-version profile: the expression subset, the spec rules, and the
census over every committed spec."""
from __future__ import annotations

import textwrap

import pytest
import yaml

from diagspec import check_ksy_profile as ckp
from diagspec import ksy_profile as prof
from diagspec.ksy_profile import ProfileError, parse_expr

PROFILE_DOC = ckp.DIAGSPEC / "docs" / "ksy-profile.md"


def _spec(text: str) -> dict:
    return yaml.safe_load(textwrap.dedent(text))


def _rules(spec: dict) -> set[str]:
    return {v.rule for v in prof.check_spec(spec)}


@pytest.mark.parametrize("text", ["a + 1", "(a & 0xff) >> 4", "a == 1 ? b : c", "not a and b"])
def test_expressions_in_the_subset_parse(text):
    parse_expr(text)


@pytest.mark.parametrize("text", ["a.as<u4>", "_io.pos", "a[0].b"])
def test_expressions_outside_the_subset_are_refused(text):
    with pytest.raises(ProfileError):
        parse_expr(text)


def test_smallest_conforming_spec_fits():
    assert not prof.check_spec(_spec("""
        meta: {id: t, endian: le}
        seq:
          - {id: a, type: u1}
    """))


def test_a_version_switch_needs_a_default_case():
    base = """
        meta: {id: t, endian: le}
        seq:
          - {id: version, type: u1}
          - id: body
            type:
              switch-on: version
              cases: {1: v1%s}
        types:
          v1: {seq: [{id: x, type: u1}]}
          unknown_version: {seq: [{id: rest, size-eos: true}]}
    """
    assert not prof.check_spec(_spec(base % ", _: unknown_version"))
    assert prof.check_spec(_spec(base % ""))


def test_every_rule_id_is_documented():
    doc = PROFILE_DOC.read_text()
    missing = [r for r in prof.RULES if f"`{r}`" not in doc]
    assert not missing


@pytest.fixture(scope="module")
def census():
    return {r["spec"]: r for r in ckp.census(ckp.all_specs())}


def test_census_covers_every_spec(census):
    assert len(census) == len(ckp.all_specs()) >= 60


def test_every_non_exempt_spec_fits(census):
    misfits = {s: r["details"][:3] for s, r in census.items() if not r["fits"] and not r["exempt"]}
    assert not misfits


def test_exempt_specs_are_documented_and_still_measure_as_not_fitting(census):
    doc = PROFILE_DOC.read_text()
    assert "## Census exemptions" in doc
    for s in ckp.CENSUS_EXEMPT:
        assert f"`{s}`" in doc, s
        assert not census[s]["fits"], f"{s} fits now: drop it from CENSUS_EXEMPT"


def test_cli_exit_codes(tmp_path):
    assert ckp.main([str(ckp.KSY_DIR / "_smoke.ksy")]) == 0
    bad = tmp_path / "bad.ksy"
    bad.write_text("meta: {id: bad, endian: le}\nseq:\n  - {id: a, type: u1, process: zlib}\n")
    assert ckp.main([str(bad)]) == 1
    assert ckp.main(["--census"]) == 0


SPDX_LINE = "# SPDX-License-Identifier: Apache-2.0"
COPYRIGHT_LINE = "# Copyright 2026 Luke Jenkins"
ALL_SPECS = sorted(ckp.DIAGSPEC.joinpath("ksy").rglob("*.ksy"))


@pytest.mark.parametrize("path", ALL_SPECS, ids=lambda p: p.stem)
def test_every_spec_carries_title_license_and_copyright(path):
    """Each spec names itself and its license, in the header comment and in `meta`."""
    text = path.read_text()
    assert text.splitlines()[:2] == [SPDX_LINE, COPYRIGHT_LINE], path.name
    meta = yaml.safe_load(text)["meta"]
    assert isinstance(meta.get("title"), str) and meta["title"].strip(), path.name
    assert meta.get("license") == "Apache-2.0", path.name


#: The `-version-status` fields whose values are words a reader looks up.
STATUS_WORD_FIELDS = ("f3", "f3_scope", "verdict")


def _version_status_section() -> str:
    doc = PROFILE_DOC.read_text()
    start = doc.index("### Version status")
    end = doc.find("\n## ", start)
    return doc[start:end if end != -1 else len(doc)]


def status_words(specs) -> set[str]:
    """Every key, and every value of a word field, used in the specs' status blocks."""
    words: set[str] = set()
    for path in specs:
        block = yaml.safe_load(path.read_text()).get(prof.VERSION_STATUS_KEY) or {}
        for entry in block.values():
            words.update(entry)
            words.update(str(entry[k]) for k in STATUS_WORD_FIELDS if k in entry)
    return words


def test_every_version_status_word_is_documented():
    """A status block may only use keys and values docs/ksy-profile.md defines:
    the block points readers there, and the census can grow a new verdict word."""
    section = _version_status_section()
    words = status_words(ALL_SPECS)
    assert {"f3", "verdict", "fixtures"} <= words  # the scan found the blocks
    missing = sorted(w for w in words if f"`{w}`" not in section)
    assert not missing, f"status words with no definition in Version status: {missing}"
