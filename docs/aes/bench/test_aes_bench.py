"""Unit tests for the AES benchmark's parsing and metrics. Run from the repo root:

    uv run --with pytest --with textstat==0.7.13 --with markdown-it-py pytest docs/aes/bench
"""

import importlib.util
import sys
from pathlib import Path

spec = importlib.util.spec_from_file_location("aes_bench", Path(__file__).with_name("aes_bench.py"))
bench = importlib.util.module_from_spec(spec)
sys.modules["aes_bench"] = bench  # dataclasses look the module up by name
spec.loader.exec_module(bench)


def measure(md: str, kind=None, answer=None, facts=()):
    doc = bench.parse("x.md", md)
    return bench.measure(doc, [], kind, answer, list(facts))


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
