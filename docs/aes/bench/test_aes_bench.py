"""Unit tests for the AES benchmark's parsing and metrics. Run from the repo root:

    uv run --with pytest --with textstat==0.7.13 --with markdown-it-py pytest docs/aes/bench
"""

import importlib.util
import os
import shutil
import sys
from pathlib import Path

import pytest

spec = importlib.util.spec_from_file_location("aes_bench", Path(__file__).with_name("aes_bench.py"))
bench = importlib.util.module_from_spec(spec)
sys.modules["aes_bench"] = bench  # dataclasses look the module up by name
spec.loader.exec_module(bench)


def measure(md: str, kind=None, answer=None, facts=(), result=None):
    doc = bench.parse("x.md", md)
    return bench.measure(doc, [], kind, answer, list(facts), result)


def test_sentences_split_on_full_stops_and_enumerators():
    doc = bench.parse("x.md", "Pick one. (a) Merge it first. (b) Drop the change.")
    assert bench.sentences(doc) == ["Pick one.", "(a) Merge it first.", "(b) Drop the change."]


def test_field_lines_are_separate_sentences_but_wrapped_lines_are_not():
    doc = bench.parse("x.md", "Task: fix the test\nStatus: done\n\nThis line wraps\nin the middle of a sentence.")
    assert bench.sentences(doc) == ["Task: fix the test", "Status: done", "This line wraps in the middle of a sentence."]


def test_code_is_not_counted_as_prose():
    m = measure("Run this:\n\n```sh\nacme tokens create --env staging\n```\n")
    assert m["words"] == 2
    assert m["code_blocks"] == 1


def test_words_to_answer_counts_words_before_the_bottom_line():
    m = measure("Some context first. The migration is 4 of 5 tables done.", answer="4 of 5")
    assert m["words_to_answer"] == 6
    assert measure("Nothing here.", answer="4 of 5")["answer_found"] is False


def test_markup_counts():
    m = measure("# Title\n\n**Bold** and *em* text. ✅\n\n- one\n  - nested\n- two\n")
    assert (m["headings"], m["bold"], m["italic"], m["emoji"]) == (1, 1, 1, 1)
    assert (m["list_items"], m["max_list_depth"]) == (3, 2)


def test_fields_found_for_agent_messages():
    m = measure("- Task: x\n- Status: done\n- Result: y\n", kind="report")
    assert m["fields_found"] == ["Task", "Status", "Result"]


def test_facts_kept_reads_code_too():
    m = measure("Run `scripts/verify_counts.sh`.", facts=["verify_counts", "missing"])
    assert m["facts_kept"] == ["verify_counts"]


def test_penalties_are_capped_and_clean_text_scores_100():
    m = measure("The build takes 9 minutes because npm ci runs every time.", kind="answer", answer="npm ci")
    m["aes_alerts"] = {"error": 0, "warning": 0, "suggestion": 0}
    p = bench.penalties(m, "answer", "npm ci")
    assert sum(p.values()) <= 3
    m["aes_alerts"] = {"error": 100, "warning": 0, "suggestion": 0}
    assert bench.penalties(m, "answer", "npm ci")["lint"] == bench.CAPS["lint"]


@pytest.mark.skipif(not shutil.which("vale"), reason="needs vale on PATH")
def test_s8_and_w1_flag_empty_claims_and_hard_words(tmp_path):
    empty = tmp_path / "empty.md"
    empty.write_text("This change significantly improves reliability. I encountered a bug regarding the cache.\n")
    plain = tmp_path / "plain.md"
    plain.write_text("Retries cut lost webhooks from 40 a day to 0. I found a bug in the cache.\n")
    alerts = bench.run_vale([str(empty), str(plain)])
    checks = lambda p: [a["Check"] for a in alerts.get(os.path.abspath(p), [])]
    assert checks(empty).count("AES.EmptyClaims") == 1
    assert checks(empty).count("AES.PlainWords") == 2
    assert checks(plain) == []


RESULT_TOP = (
    "PR: [acme/shop#241 Upgrade the Stripe SDK](https://github.com/acme/shop/pull/241)\n\n"
    "The shop now uses Stripe SDK 14.2.0. It closes [issue #229](https://github.com/acme/shop/issues/229).\n"
)
RESULT_BURIED = (
    "The shop now uses Stripe SDK 14.2.0. It closes [issue #229](https://github.com/acme/shop/issues/229).\n\n"
    "The PR is [#241](https://github.com/acme/shop/pull/241).\n"
)


def test_links_are_read_with_their_text_and_block():
    doc = bench.parse("x.md", RESULT_BURIED)
    assert doc.links == [
        ("https://github.com/acme/shop/issues/229", "issue #229", 0),
        ("https://github.com/acme/shop/pull/241", "#241", 1),
    ]


def test_f16_result_line_is_not_counted_before_the_bottom_line():
    m = measure(RESULT_TOP, answer="Stripe SDK 14")
    assert m["words_to_answer"] == 4


def test_f16_result_place_and_penalty():
    top = measure(RESULT_TOP, kind="status", result="pull/241")
    buried = measure(RESULT_BURIED, kind="status", result="pull/241")
    missing = measure("The PR is #241.", kind="status", result="pull/241")
    assert (top["result_place"], buried["result_place"], missing["result_place"]) == ("top", "linked", "missing")
    for m in (top, buried, missing):
        m["aes_alerts"] = {"error": 0, "warning": 0, "suggestion": 0}
    penalty = lambda m: bench.penalties(m, "status", None)["result"]
    assert (penalty(top), penalty(buried), penalty(missing)) == (0, bench.RESULT_CAP / 2, bench.RESULT_CAP)
    assert "result" not in bench.penalties(measure("No result here."), "status", None)


def test_f16_result_field_counts_as_the_top_in_a_report():
    m = measure("- Task: fix the test\n- Status: done\n- Result: [PR #233](https://x/pull/233). It works.\n",
                kind="report", result="pull/233")
    assert m["result_place"] == "top"


@pytest.mark.skipif(not shutil.which("vale"), reason="needs vale on PATH")
def test_f15_and_f16_flag_bare_references_and_a_buried_result(tmp_path):
    bare = tmp_path / "bare.md"
    bare.write_text(
        "I read issue #229 and PR 236. Commit `a1b2c3d` broke it. The upgrade is in #241. Closes #198.\n\n"
        "Again #241. The dashboard shows the errors.\n"
    )
    linked = tmp_path / "linked.md"
    linked.write_text(RESULT_TOP + "\nAgain #241. [The dashboard](https://grafana/d/1) shows the errors.\n\n"
                      "```sh\ngit log --grep '#77'\n```\n")
    alerts = bench.run_vale([str(bare), str(linked)])
    found = lambda p: [(a["Check"], a["Match"]) for a in alerts.get(os.path.abspath(p), [])]
    assert found(bare) == [
        ("AES.ResultFirst", found(bare)[0][1]),
        ("AES.BareRefs", "#229"),
        ("AES.BareRefs", "PR 236"),
        ("AES.BareRefs", "`a1b2c3d`"),
        ("AES.BareRefs", "#241"),
        ("AES.UnlinkedNames", "dashboard"),
    ]
    assert found(linked) == []
