#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["textstat==0.7.13", "markdown-it-py>=3,<5"]
# ///
"""AES clarity benchmark: scores markdown written by agents for people and for other agents.

Run from anywhere (needs `uv` and `vale` on PATH; `proselint` runs through `uvx` when present):

    uv run docs/aes/bench/aes_bench.py                 # the before/after dataset, markdown report
    uv run docs/aes/bench/aes_bench.py reply.md --kind status --answer "80%"
    uv run docs/aes/bench/aes_bench.py --json out.json  # every metric, every penalty

The score is 100 minus six capped penalties (see PENALTIES and docs/aes/README.md).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

import textstat
from markdown_it import MarkdownIt

HERE = Path(__file__).resolve().parent
AES_DIR = HERE.parent
REPO_ROOT = AES_DIR.parent.parent
VALE_CONFIG = AES_DIR / ".vale.ini"
DEFAULT_DATASET = HERE / "dataset.toml"

# F3: default length budgets in prose words (code blocks not counted), by kind of message.
BUDGETS = {
    "status": 120,
    "error": 150,
    "pr": 200,
    "question": 150,
    "howto": 150,
    "answer": 150,
    "brief": 250,
    "report": 200,
}

# A3 and A4: fields a message between agents must carry, by kind.
FIELDS = {
    "brief": ["Task", "Goal", "Done when", "Context", "Constraints", "Return"],
    "report": ["Task", "Status", "Result", "Evidence", "Not done", "Next"],
}

# Targets the penalties measure against (spec rule in brackets).
TARGET_GRADE = 8.0  # S1, Flesch-Kincaid grade level (plain-language target)
TARGET_MEAN_SENTENCE = 15.0  # S1, mean words per sentence
MAX_SENTENCE = 25  # S1, ASD-STE100 descriptive limit
TARGET_MARKUP = 8.0  # F5-F7, markup elements per 100 prose words
SHORT_DOC_WORDS = 300  # F6, below this, headings are a penalty
ALERT_WEIGHT = {"error": 3.0, "warning": 1.5, "suggestion": 0.5}

# Caps: the six penalties add up to at most 100.
CAPS = {
    "lint": 25.0,
    "format": 20.0,
    "readability": 15.0,
    "sentences": 15.0,
    "answer": 15.0,
    "length": 10.0,
}
FIELDS_CAP = 15.0  # only for agent-to-agent kinds; the score is clamped at 0

FIELD_LINE = re.compile(r"\n(?=[A-Z][A-Za-z ]{0,24}:\s)")
EMOJI = re.compile(
    "[\U0001f300-\U0001faff☀-➿⭐⭕⌚-⏿\U0001f000-\U0001f2ff]"
)
WORD = re.compile(r"[A-Za-z0-9][A-Za-z0-9'’\-./]*")
# A sentence ends at . ! or ? before a capital, a digit, a code span, or an enumerator like "(b)".
SENTENCE_END = re.compile(r"(?<=[.!?])[\"')\]]?\s+(?=[\"'(\[]?[A-Z0-9`]|\([a-z0-9]\)\s)")


@dataclass
class Doc:
    """What the benchmark measures in one markdown file."""

    path: str
    raw: str
    prose_blocks: list[str] = field(default_factory=list)  # paragraphs and list items, plain text
    all_text: str = ""  # every text block in reading order, headings included, inline code kept
    headings: int = 0
    list_items: int = 0
    max_list_depth: int = 0
    bold: int = 0
    italic: int = 0
    tables: int = 0
    code_blocks: int = 0
    rules: int = 0
    emoji: int = 0


def words(text: str) -> list[str]:
    return WORD.findall(text)


def inline_plain(token, keep_code: bool = False) -> str:
    """Plain text of an inline token. Markup is dropped; inline code becomes the word 'code'
    (so file paths and ids do not skew readability), or stays as written with keep_code."""
    out = []
    for child in token.children or []:
        if child.type == "text":
            out.append(child.content)
        elif child.type == "code_inline":
            out.append(child.content if keep_code else "code")
        elif child.type in ("softbreak", "hardbreak"):
            out.append("\n")
    return "".join(out).strip()


def parse(path: str, raw: str) -> Doc:
    md = MarkdownIt("commonmark").enable("table").enable("strikethrough")
    tokens = md.parse(raw)
    doc = Doc(path=path, raw=raw)
    texts = []
    depth = 0
    in_heading = in_table = False
    in_item = 0
    for tok in tokens:
        t = tok.type
        if t == "heading_open":
            doc.headings += 1
            in_heading = True
        elif t == "heading_close":
            in_heading = False
        elif t in ("bullet_list_open", "ordered_list_open"):
            depth += 1
            doc.max_list_depth = max(doc.max_list_depth, depth)
        elif t in ("bullet_list_close", "ordered_list_close"):
            depth -= 1
        elif t == "list_item_open":
            doc.list_items += 1
            in_item += 1
        elif t == "list_item_close":
            in_item -= 1
        elif t == "table_open":
            doc.tables += 1
            in_table = True
        elif t == "table_close":
            in_table = False
        elif t in ("fence", "code_block"):
            doc.code_blocks += 1
        elif t == "hr":
            doc.rules += 1
        elif t == "inline":
            for child in tok.children or []:
                if child.type == "strong_open":
                    doc.bold += 1
                elif child.type == "em_open":
                    doc.italic += 1
            text = inline_plain(tok)
            if not text:
                continue
            doc.emoji += len(EMOJI.findall(text))
            texts.append(inline_plain(tok, keep_code=True).replace("\n", " "))
            if not in_heading and not in_table:
                doc.prose_blocks.append(text)
    doc.all_text = "\n".join(texts)
    return doc


def sentences(doc: Doc) -> list[str]:
    out = []
    for block in doc.prose_blocks:
        # A line that starts with "Label:" is its own sentence; other line breaks are wrapping.
        block = FIELD_LINE.sub("\n\n", block).replace("\n\n", "\0").replace("\n", " ")
        for s in (part for chunk in block.split("\0") for part in SENTENCE_END.split(chunk)):
            if words(s):
                out.append(s.strip())
    return out


def readability(sents: list[str]) -> dict:
    # Each sentence ends with a full stop so every formula counts the same sentences.
    text = " ".join(s if s[-1] in ".!?" else s + "." for s in sents)
    if not text:
        return {}
    return {
        "flesch_reading_ease": round(textstat.flesch_reading_ease(text), 1),
        "fk_grade": round(textstat.flesch_kincaid_grade(text), 1),
        "gunning_fog": round(textstat.gunning_fog(text), 1),
        "smog": round(textstat.smog_index(text), 1),
        "coleman_liau": round(textstat.coleman_liau_index(text), 1),
        "ari": round(textstat.automated_readability_index(text), 1),
        "dale_chall": round(textstat.dale_chall_readability_score(text), 1),
    }


def run_vale(paths: list[str]) -> dict[str, list[dict]]:
    if not shutil.which("vale"):
        sys.exit("vale is not on PATH. Install it: brew install vale (or see https://vale.sh/docs/install)")
    proc = subprocess.run(
        ["vale", "--config", str(VALE_CONFIG), "--output=JSON", *paths],
        capture_output=True,
        text=True,
    )
    try:
        data = json.loads(proc.stdout or "{}")
    except json.JSONDecodeError:
        sys.exit(f"vale failed:\n{proc.stdout}\n{proc.stderr}")
    return {os.path.abspath(k): v for k, v in data.items()}


def run_proselint(paths: list[str]) -> dict[str, int] | None:
    """Alert counts from proselint, an independent linter AES did not write. None when unavailable."""
    cmd = ["proselint"] if shutil.which("proselint") else ["uvx", "proselint"] if shutil.which("uvx") else None
    if not cmd:
        return None
    counts = {}
    for p in paths:
        proc = subprocess.run([*cmd, "check", "-o", "json", p], capture_output=True, text=True)
        try:
            data = json.loads(proc.stdout)
        except json.JSONDecodeError:
            return None
        counts[os.path.abspath(p)] = count_proselint(data)
    return counts


def count_proselint(data) -> int:
    # proselint's JSON nests results per file; count every reported check.
    if isinstance(data, dict):
        if "check" in data or "check_path" in data:
            return 1
        return sum(count_proselint(v) for v in data.values())
    if isinstance(data, list):
        return sum(count_proselint(v) for v in data)
    return 0


def measure(doc: Doc, alerts: list[dict], kind: str | None, answer: str | None, facts: list[str]) -> dict:
    sents = sentences(doc)
    lengths = [len(words(s)) for s in sents]
    prose_words = sum(lengths)
    markup = doc.headings + doc.list_items + doc.bold + doc.italic + doc.emoji + doc.rules + doc.tables
    by_level = {"error": 0, "warning": 0, "suggestion": 0}
    by_rule: dict[str, int] = {}
    for a in alerts:
        by_level[a["Severity"]] = by_level.get(a["Severity"], 0) + 1
        by_rule[a["Check"]] = by_rule.get(a["Check"], 0) + 1

    words_to_answer = None
    if answer:
        m = re.search(answer, doc.all_text, re.IGNORECASE)
        words_to_answer = len(words(doc.all_text[: m.start()])) if m else None

    fields_found = None
    if kind in FIELDS:
        fields_found = [
            f for f in FIELDS[kind]
            if re.search(rf"(?mi)^\s*(?:[-*]\s+)?(?:\*\*)?{re.escape(f)}(?:\*\*)?\s*:", doc.raw)
        ]

    return {
        "words": prose_words,
        "sentences": len(sents),
        "mean_sentence": round(statistics.mean(lengths), 1) if lengths else 0.0,
        "max_sentence": max(lengths, default=0),
        "long_sentences": sum(1 for n in lengths if n > MAX_SENTENCE),
        **readability(sents),
        "headings": doc.headings,
        "list_items": doc.list_items,
        "max_list_depth": doc.max_list_depth,
        "bold": doc.bold,
        "italic": doc.italic,
        "tables": doc.tables,
        "code_blocks": doc.code_blocks,
        "emoji": doc.emoji,
        "markup_per_100w": round(100 * markup / prose_words, 1) if prose_words else 0.0,
        "aes_alerts": by_level,
        "aes_rules": dict(sorted(by_rule.items())),
        "words_to_answer": words_to_answer,
        "answer_found": None if not answer else words_to_answer is not None,
        "facts_kept": [f for f in facts if re.search(f, doc.raw, re.IGNORECASE)],
        "facts_total": len(facts),
        "fields_found": fields_found,
    }


def penalties(m: dict, kind: str | None, answer: str | None) -> dict:
    p = {}
    lint = sum(ALERT_WEIGHT.get(k, 0) * n for k, n in m["aes_alerts"].items())
    p["lint"] = min(CAPS["lint"], lint)

    bold_allowed = max(1, m["words"] // 100)
    fmt = max(0.0, m["markup_per_100w"] - TARGET_MARKUP)
    if m["words"] < SHORT_DOC_WORDS:
        fmt += 3 * m["headings"]
    fmt += 1.5 * max(0, m["bold"] - bold_allowed)
    fmt += 2 * m["emoji"]
    fmt += 2 * max(0, m["max_list_depth"] - 1)
    p["format"] = min(CAPS["format"], fmt)

    grade = m.get("fk_grade", 0.0)
    p["readability"] = min(CAPS["readability"], 2.5 * max(0.0, grade - TARGET_GRADE))

    sent = 1.5 * max(0.0, m["mean_sentence"] - TARGET_MEAN_SENTENCE) + 2 * m["long_sentences"]
    p["sentences"] = min(CAPS["sentences"], sent)

    if answer:
        wta = m["words_to_answer"]
        p["answer"] = CAPS["answer"] if wta is None else min(CAPS["answer"], 0.25 * wta)
    else:
        p["answer"] = 0.0

    budget = BUDGETS.get(kind or "")
    if budget:
        over = max(0, m["words"] - budget) / budget
        p["length"] = min(CAPS["length"], CAPS["length"] * over)
    else:
        p["length"] = 0.0

    if m["fields_found"] is not None:
        missing = len(FIELDS[kind]) - len(m["fields_found"])
        p["fields"] = min(FIELDS_CAP, FIELDS_CAP * missing / len(FIELDS[kind]))
    return {k: round(v, 1) for k, v in p.items()}


def score_file(path: str, alerts, kind=None, answer=None, facts=(), proselint=None) -> dict:
    raw = Path(path).read_text()
    doc = parse(path, raw)
    m = measure(doc, alerts, kind, answer, list(facts))
    m["proselint"] = proselint
    p = penalties(m, kind, answer)
    return {
        "path": os.path.relpath(path, REPO_ROOT),
        "kind": kind,
        "score": round(max(0.0, 100 - sum(p.values())), 1),
        "penalties": p,
        "metrics": m,
    }


def fmt_alerts(a: dict) -> str:
    return f"{a['error']}/{a['warning']}/{a['suggestion']}"


def report_pairs(rows: list[dict]) -> str:
    out = []
    out.append("### Scores\n")
    out.append("| Example | Kind | Score before → after | Words | Words to answer | AES alerts E/W/S | proselint | Facts kept |")
    out.append("|---|---|---|---|---|---|---|---|")
    for r in rows:
        b, a = r["before"], r["after"]
        bm, am = b["metrics"], a["metrics"]
        wta = lambda m: "not found" if m["answer_found"] is False else ("–" if m["words_to_answer"] is None else str(m["words_to_answer"]))
        pl = lambda m: "–" if m["proselint"] is None else str(m["proselint"])
        kept = f"{len(bm['facts_kept'])}/{bm['facts_total']} → {len(am['facts_kept'])}/{am['facts_total']}"
        out.append(
            f"| {r['id']} | {r['kind']} | {b['score']} → **{a['score']}** | {bm['words']} → {am['words']} "
            f"| {wta(bm)} → {wta(am)} | {fmt_alerts(bm['aes_alerts'])} → {fmt_alerts(am['aes_alerts'])} "
            f"| {pl(bm)} → {pl(am)} | {kept} |"
        )
    bs = [r["before"]["score"] for r in rows]
    as_ = [r["after"]["score"] for r in rows]
    out.append(
        f"| **mean** | | {statistics.mean(bs):.1f} → **{statistics.mean(as_):.1f}** "
        f"| {statistics.mean(r['before']['metrics']['words'] for r in rows):.0f} → "
        f"{statistics.mean(r['after']['metrics']['words'] for r in rows):.0f} | | | | |"
    )

    out.append("\n### Text and format metrics\n")
    out.append(
        "| Example | Version | FK grade | Fog | Reading ease | Mean / max sentence | Sentences > 25 words "
        "| Markup per 100 words | Headings | Bold | Emoji | List depth |"
    )
    out.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        for ver in ("before", "after"):
            m = r[ver]["metrics"]
            out.append(
                f"| {r['id']} | {ver} | {m.get('fk_grade', '–')} | {m.get('gunning_fog', '–')} "
                f"| {m.get('flesch_reading_ease', '–')} | {m['mean_sentence']} / {m['max_sentence']} "
                f"| {m['long_sentences']} | {m['markup_per_100w']} | {m['headings']} | {m['bold']} "
                f"| {m['emoji']} | {m['max_list_depth']} |"
            )

    out.append("\n### Penalties (points off 100)\n")
    keys = ["lint", "format", "readability", "sentences", "answer", "length", "fields"]
    out.append("| Example | Version | " + " | ".join(keys) + " |")
    out.append("|---|---|" + "---|" * len(keys))
    for r in rows:
        for ver in ("before", "after"):
            p = r[ver]["penalties"]
            out.append(f"| {r['id']} | {ver} | " + " | ".join(str(p.get(k, "–")) for k in keys) + " |")

    out.append("\n### AES rules hit, all examples\n")
    totals: dict[str, list[int]] = {}
    for r in rows:
        for i, ver in enumerate(("before", "after")):
            for rule, n in r[ver]["metrics"]["aes_rules"].items():
                totals.setdefault(rule, [0, 0])[i] += n
    out.append("| Rule | Before | After |")
    out.append("|---|---|---|")
    for rule, (b, a) in sorted(totals.items(), key=lambda kv: -kv[1][0]):
        out.append(f"| {rule} | {b} | {a} |")
    return "\n".join(out) + "\n"


def report_files(rows: list[dict]) -> str:
    out = ["| File | Score | Words | FK grade | Mean sentence | Markup per 100 words | AES alerts E/W/S | proselint |"]
    out.append("|---|---|---|---|---|---|---|---|")
    for r in rows:
        m = r["metrics"]
        pl = "–" if m["proselint"] is None else m["proselint"]
        out.append(
            f"| {r['path']} | {r['score']} | {m['words']} | {m.get('fk_grade', '–')} | {m['mean_sentence']} "
            f"| {m['markup_per_100w']} | {fmt_alerts(m['aes_alerts'])} | {pl} |"
        )
    return "\n".join(out) + "\n"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("files", nargs="*", help="markdown files to score; none runs the dataset")
    ap.add_argument("--dataset", default=str(DEFAULT_DATASET), help="dataset manifest (TOML)")
    ap.add_argument("--kind", choices=sorted(BUDGETS), help="kind of message, for the length budget and fields")
    ap.add_argument("--answer", help="regex for the bottom line, for the words-to-answer metric")
    ap.add_argument("--json", help="also write every metric and penalty to this JSON file")
    ap.add_argument("--no-proselint", action="store_true", help="skip proselint")
    args = ap.parse_args()

    if args.files:
        paths = [os.path.abspath(f) for f in args.files]
        vale = run_vale(paths)
        prose = None if args.no_proselint else run_proselint(paths)
        rows = [
            score_file(p, vale.get(p, []), args.kind, args.answer, (), prose.get(p) if prose else None)
            for p in paths
        ]
        print(report_files(rows))
        result = rows
    else:
        manifest_path = Path(args.dataset).resolve()
        manifest = tomllib.loads(manifest_path.read_text())
        pairs = manifest["pair"]
        paths = []
        for pair in pairs:
            for ver in ("before", "after"):
                pair[ver] = str((manifest_path.parent / pair[ver]).resolve())
                paths.append(pair[ver])
        vale = run_vale(paths)
        prose = None if args.no_proselint else run_proselint(paths)
        rows = []
        for pair in pairs:
            row = {"id": pair["id"], "kind": pair["kind"]}
            for ver in ("before", "after"):
                p = pair[ver]
                row[ver] = score_file(
                    p, vale.get(p, []), pair["kind"], pair.get("answer"), pair.get("facts", []),
                    prose.get(p) if prose else None,
                )
            rows.append(row)
        print(report_pairs(rows))
        result = rows

    if args.json:
        Path(args.json).write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
