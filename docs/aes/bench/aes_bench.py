#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["textstat==0.7.13", "markdown-it-py>=3,<5"]
# ///
"""AES clarity benchmark: scores markdown written by agents for people and for other agents.

Run from anywhere (needs `uv` and `vale` on PATH; `proselint` runs through `uvx` when present):

    uv run docs/aes/bench/aes_bench.py                 # the before/after dataset, markdown report
    uv run docs/aes/bench/aes_bench.py reply.md --kind status --answer "80%"
    uv run docs/aes/bench/aes_bench.py report.md --kind status --result "pull/241"
    uv run docs/aes/bench/aes_bench.py --json out.json  # every metric, every penalty
    uv run docs/aes/bench/aes_bench.py --matrix docs/aes/bench/live/matrix.toml  # models x styles

The score is 100 minus six capped penalties (see penalties() and docs/aes/README.md), plus two
that apply only to some messages: missing fields (briefs and reports) and a buried result (F16).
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
from concurrent.futures import ThreadPoolExecutor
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
RESULT_CAP = 10.0  # F16, only when the message has a marked result; half when linked but not first

# F16: a result line at the top, "PR: <link>". In a report between agents, the Result field.
RESULT_LABELS = r"(?:PR|Pull request|MR|Merge request|Issue|Ticket|Commit|Release|Branch|Doc|Draft|Report|Page|Run|CI run|Deploy)"
RESULT_LINE = re.compile(rf"^\s*{RESULT_LABELS}\s*:\s", re.IGNORECASE)
RESULT_FIELD = re.compile(r"^\s*Result\s*:\s", re.IGNORECASE)

# E-Prime check: forms of "to be", contractions included.
BE_FORMS = re.compile(
    r"\b(?:am|is|are|was|were|be|been|being|isn't|aren't|wasn't|weren't|ain't"
    r"|(?:I|you|we|they|he|she|it|that|there|here|what|who)['’](?:m|re|s))\b",
    re.IGNORECASE,
)
# Penalties that only AES asks for: its own Vale style, and its brief and report fields.
AES_ONLY = ("lint", "fields")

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
    blocks: list[str] = field(default_factory=list)  # the blocks of all_text, one per line
    links: list[tuple[str, str, int]] = field(default_factory=list)  # (href, link text, block index)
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
            link = None  # [href, text] of the link being read
            for child in tok.children or []:
                if child.type == "strong_open":
                    doc.bold += 1
                elif child.type == "em_open":
                    doc.italic += 1
                elif child.type == "link_open":
                    link = [child.attrGet("href") or "", ""]
                elif child.type == "link_close" and link:
                    doc.links.append((link[0], link[1], len(texts)))
                    link = None
                elif link and child.type in ("text", "code_inline"):
                    link[1] += child.content
            text = inline_plain(tok)
            if not text:
                continue
            doc.emoji += len(EMOJI.findall(text))
            texts.append(inline_plain(tok, keep_code=True).replace("\n", " "))
            if not in_heading and not in_table:
                doc.prose_blocks.append(text)
    doc.blocks = texts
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
    def one(p: str) -> int | None:
        proc = subprocess.run([*cmd, "check", "-o", "json", p], capture_output=True, text=True)
        try:
            return count_proselint(json.loads(proc.stdout))
        except json.JSONDecodeError:
            return None

    with ThreadPoolExecutor(8) as pool:
        found = list(pool.map(one, paths))
    if any(n is None for n in found):
        return None
    return {os.path.abspath(p): n for p, n in zip(paths, found)}


def count_proselint(data) -> int:
    # proselint's JSON nests results per file; count every reported check.
    if isinstance(data, dict):
        if "check" in data or "check_path" in data:
            return 1
        return sum(count_proselint(v) for v in data.values())
    if isinstance(data, list):
        return sum(count_proselint(v) for v in data)
    return 0


def result_lines_end(doc: Doc) -> int:
    """Offset in all_text after the result lines at the top (F16), which F1 does not count."""
    end = 0
    for block in doc.blocks:
        if not RESULT_LINE.match(block):
            break
        end += len(block) + 1
    return end


def find_result(doc: Doc, result: str | None) -> dict:
    """Where the marked result is linked (F16): its rank among the links, and whether it is at the top."""
    if not result:
        return {"result_rank": None, "result_at_top": None, "result_place": None}
    for rank, (href, text, block) in enumerate(doc.links, start=1):
        if re.search(result, href, re.IGNORECASE) or re.search(result, text, re.IGNORECASE):
            at_top = block == 0 or bool(RESULT_FIELD.match(doc.blocks[block]))
            place = "top" if rank == 1 and at_top else "linked"
            return {"result_rank": rank, "result_at_top": at_top, "result_place": place}
    return {"result_rank": None, "result_at_top": False, "result_place": "missing"}


def measure(doc: Doc, alerts: list[dict], kind: str | None, answer: str | None, facts: list[str],
            result: str | None = None) -> dict:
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
        start = result_lines_end(doc)
        m = re.search(answer, doc.all_text[start:], re.IGNORECASE)
        words_to_answer = len(words(doc.all_text[start : start + m.start()])) if m else None

    fields_found = None
    if kind in FIELDS:
        fields_found = [
            f for f in FIELDS[kind]
            if re.search(rf"(?mi)^\s*(?:[-*]\s+)?(?:\*\*)?{re.escape(f)}(?:\*\*)?\s*:", doc.raw)
        ]

    prose = " ".join(sents)
    hard = textstat.difficult_words(prose) if prose else 0
    return {
        "words": prose_words,
        "sentences": len(sents),
        "hard_words_per_100w": round(100 * hard / prose_words, 1) if prose_words else 0.0,
        "be_forms": len(BE_FORMS.findall(prose)),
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
        "links": len(doc.links),
        "markup_per_100w": round(100 * markup / prose_words, 1) if prose_words else 0.0,
        "aes_alerts": by_level,
        "aes_rules": dict(sorted(by_rule.items())),
        "words_to_answer": words_to_answer,
        "answer_found": None if not answer else words_to_answer is not None,
        "facts_kept": [f for f in facts if re.search(f, doc.raw, re.IGNORECASE)],
        "facts_total": len(facts),
        "fields_found": fields_found,
        **find_result(doc, result),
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

    if m.get("result_place") is not None:
        p["result"] = {"top": 0.0, "linked": RESULT_CAP / 2}.get(m["result_place"], RESULT_CAP)
    return {k: round(v, 1) for k, v in p.items()}


def score_file(path: str, alerts, kind=None, answer=None, facts=(), proselint=None, result=None) -> dict:
    raw = Path(path).read_text()
    doc = parse(path, raw)
    m = measure(doc, alerts, kind, answer, list(facts), result)
    m["proselint"] = proselint
    p = penalties(m, kind, answer)
    return {
        "path": os.path.relpath(path, REPO_ROOT),
        "kind": kind,
        "score": round(max(0.0, 100 - sum(p.values())), 1),
        # The score without the penalties only AES asks for, to compare styles more fairly.
        "core_score": round(max(0.0, 100 - sum(v for k, v in p.items() if k not in AES_ONLY)), 1),
        "penalties": p,
        "metrics": m,
    }


def fmt_alerts(a: dict) -> str:
    return f"{a['error']}/{a['warning']}/{a['suggestion']}"


def report_pairs(rows: list[dict]) -> str:
    out = []
    out.append("### Scores\n")
    out.append(
        "| Example | Kind | Score before → after | Words | Words to answer | Result first "
        "| AES alerts E/W/S | proselint | Facts kept |"
    )
    out.append("|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        b, a = r["before"], r["after"]
        bm, am = b["metrics"], a["metrics"]
        wta = lambda m: "not found" if m["answer_found"] is False else ("–" if m["words_to_answer"] is None else str(m["words_to_answer"]))
        pl = lambda m: "–" if m["proselint"] is None else str(m["proselint"])
        kept = f"{len(bm['facts_kept'])}/{bm['facts_total']} → {len(am['facts_kept'])}/{am['facts_total']}"
        res = "–" if bm["result_place"] is None else f"{bm['result_place']} → {am['result_place']}"
        out.append(
            f"| {r['id']} | {r['kind']} | {b['score']} → **{a['score']}** | {bm['words']} → {am['words']} "
            f"| {wta(bm)} → {wta(am)} | {res} | {fmt_alerts(bm['aes_alerts'])} → {fmt_alerts(am['aes_alerts'])} "
            f"| {pl(bm)} → {pl(am)} | {kept} |"
        )
    bs = [r["before"]["score"] for r in rows]
    as_ = [r["after"]["score"] for r in rows]
    out.append(
        f"| **mean** | | {statistics.mean(bs):.1f} → **{statistics.mean(as_):.1f}** "
        f"| {statistics.mean(r['before']['metrics']['words'] for r in rows):.0f} → "
        f"{statistics.mean(r['after']['metrics']['words'] for r in rows):.0f} | | | | | |"
    )

    out.append("\n### Text and format metrics\n")
    out.append(
        "| Example | Version | FK grade | Fog | Reading ease | Mean / max sentence | Sentences > 25 words "
        "| Markup per 100 words | Headings | Bold | Emoji | List depth | Links |"
    )
    out.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        for ver in ("before", "after"):
            m = r[ver]["metrics"]
            out.append(
                f"| {r['id']} | {ver} | {m.get('fk_grade', '–')} | {m.get('gunning_fog', '–')} "
                f"| {m.get('flesch_reading_ease', '–')} | {m['mean_sentence']} / {m['max_sentence']} "
                f"| {m['long_sentences']} | {m['markup_per_100w']} | {m['headings']} | {m['bold']} "
                f"| {m['emoji']} | {m['max_list_depth']} | {m['links']} |"
            )

    out.append("\n### Penalties (points off 100)\n")
    keys = ["lint", "format", "readability", "sentences", "answer", "length", "fields", "result"]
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


def mean(xs) -> float | None:
    xs = [x for x in xs if x is not None]
    return statistics.mean(xs) if xs else None


def f1(x) -> str:
    return "–" if x is None else f"{x:.1f}"


def pct(kept: int, total: int) -> str:
    return "–" if not total else f"{100 * kept / total:.1f}%"


def load_matrix(path: str) -> tuple[dict, list[dict]]:
    """Read a matrix manifest (bench/live/matrix.toml) and score every run in it."""
    manifest_path = Path(path).resolve()
    manifest = tomllib.loads(manifest_path.read_text())
    runs = manifest.get("run", [])
    for r in runs:
        r["path"] = str((manifest_path.parent / r["path"]).resolve())
    return manifest, runs


def score_matrix(manifest: dict, runs: list[dict], use_proselint: bool) -> list[dict]:
    paths = [r["path"] for r in runs]
    vale = run_vale(paths)
    prose = run_proselint(paths) if use_proselint else None
    scenarios = {s["id"]: s for s in manifest["scenario"]}
    rows = []
    for r in runs:
        s = scenarios[r["scenario"]]
        scored = score_file(r["path"], vale.get(r["path"], []), s["kind"], s.get("answer"), s.get("facts", []),
                            prose.get(r["path"]) if prose else None, s.get("result"))
        lost = [f for f in s.get("facts", []) if f not in scored["metrics"]["facts_kept"]]
        rows.append({"model": r["model"], "style": r["style"], "scenario": r["scenario"], **scored, "facts_lost": lost})
    return rows


def report_matrix(manifest: dict, rows: list[dict]) -> str:
    styles = [(s["id"], s["name"]) for s in manifest["style"]]
    models = [m["name"] for m in manifest["model"]]
    by = lambda **kw: [r for r in rows if all(r[k] == v for k, v in kw.items())]
    facts = lambda rs: (sum(len(r["metrics"]["facts_kept"]) for r in rs), sum(r["metrics"]["facts_total"] for r in rs))
    out = []

    out.append("### Score by model and style\n")
    out.append("Mean AES score (0 to 100) of every message each model wrote in each style. In brackets: the share of facts kept.\n")
    out.append("| Style | " + " | ".join(models) + " | All models |")
    out.append("|---|" + "---|" * (len(models) + 1))
    for sid, name in styles:
        cells = []
        for m in [*models, None]:
            rs = by(style=sid, model=m) if m else by(style=sid)
            cells.append("–" if not rs else f"{f1(mean(r['score'] for r in rs))} ({pct(*facts(rs))})")
        out.append(f"| {name} | " + " | ".join(cells) + " |")

    out.append("\n### What each style does, all models\n")
    out.append(
        "| Style | Messages | Score | Core score | Facts kept | Words | Words to answer | Answer found "
        "| FK grade | Hard words per 100 | \"To be\" per 100 words | Markup per 100 words | AES errors and warnings | proselint |"
    )
    out.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for sid, name in styles:
        rs = by(style=sid)
        if not rs:
            continue
        ms = [r["metrics"] for r in rs]
        kept, total = facts(rs)
        found = [m["answer_found"] for m in ms if m["answer_found"] is not None]
        be = mean(100 * m["be_forms"] / m["words"] for m in ms if m["words"])
        lint = mean(m["aes_alerts"]["error"] + m["aes_alerts"]["warning"] for m in ms)
        out.append(
            f"| {name} | {len(rs)} | {f1(mean(r['score'] for r in rs))} | {f1(mean(r['core_score'] for r in rs))} "
            f"| {kept} of {total} | {mean(m['words'] for m in ms):.0f} | {f1(mean(m['words_to_answer'] for m in ms))} "
            f"| {pct(sum(found), len(found))} | {f1(mean(m.get('fk_grade') for m in ms))} "
            f"| {f1(mean(m['hard_words_per_100w'] for m in ms))} | {f1(be)} | {f1(mean(m['markup_per_100w'] for m in ms))} "
            f"| {f1(lint)} | {f1(mean(m['proselint'] for m in ms))} |"
        )

    out.append("\n### Facts lost\n")
    out.append("The facts each style dropped most often, all models, with the scenario number and the count. "
               "A fact is a pattern from the scenario notes in scenarios.toml; ¦ stands for the pattern's |.\n")
    out.append("| Style | Facts lost | Lost most often |")
    out.append("|---|---|---|")
    for sid, name in styles:
        rs = by(style=sid)
        if not rs:
            continue
        counts: dict[tuple[str, str], int] = {}
        for r in rs:
            for f in r["facts_lost"]:
                counts[(r["scenario"], f)] = counts.get((r["scenario"], f), 0) + 1
        top = sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))[:4]
        kept, total = facts(rs)
        lost = ", ".join(f"`{f.replace('|', '¦')}` in {sc.split('-', 1)[0]} ({n})" for (sc, f), n in top) or "none"
        out.append(f"| {name} | {total - kept} | {lost} |")

    out.append("\n### Score by scenario and style, all models\n")
    scen_ids = list(dict.fromkeys(r["scenario"] for r in rows))
    out.append("| Scenario | " + " | ".join(name for _, name in styles) + " |")
    out.append("|---|" + "---|" * len(styles))
    for sc in scen_ids:
        out.append(f"| {sc} | " + " | ".join(f1(mean(r["score"] for r in by(style=sid, scenario=sc))) for sid, _ in styles) + " |")

    out.append("\n### AES rules hit, by style, all models\n")
    out.append("Alerts per message, for the rules that fired most.\n")
    totals: dict[str, int] = {}
    for r in rows:
        for rule, n in r["metrics"]["aes_rules"].items():
            totals[rule] = totals.get(rule, 0) + n
    top_rules = [k for k, _ in sorted(totals.items(), key=lambda kv: -kv[1])[:12]]
    out.append("| Rule | " + " | ".join(name for _, name in styles) + " |")
    out.append("|---|" + "---|" * len(styles))
    for rule in top_rules:
        cells = []
        for sid, _ in styles:
            rs = by(style=sid)
            cells.append(f"{sum(r['metrics']['aes_rules'].get(rule, 0) for r in rs) / len(rs):.2f}" if rs else "–")
        out.append(f"| {rule} | " + " | ".join(cells) + " |")
    return "\n".join(out) + "\n"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("files", nargs="*", help="markdown files to score; none runs the dataset")
    ap.add_argument("--dataset", default=str(DEFAULT_DATASET), help="dataset manifest (TOML)")
    ap.add_argument("--kind", choices=sorted(BUDGETS), help="kind of message, for the length budget and fields")
    ap.add_argument("--answer", help="regex for the bottom line, for the words-to-answer metric")
    ap.add_argument("--result", help="regex for the link to the result of the work, for the result penalty (F16)")
    ap.add_argument("--json", help="also write every metric and penalty to this JSON file")
    ap.add_argument("--no-proselint", action="store_true", help="skip proselint")
    ap.add_argument("--matrix", help="score a live-test manifest (models x styles), such as bench/live/matrix.toml")
    args = ap.parse_args()

    if args.matrix:
        manifest, runs = load_matrix(args.matrix)
        result = score_matrix(manifest, runs, not args.no_proselint)
        print(report_matrix(manifest, result))
    elif args.files:
        paths = [os.path.abspath(f) for f in args.files]
        vale = run_vale(paths)
        prose = None if args.no_proselint else run_proselint(paths)
        rows = [
            score_file(p, vale.get(p, []), args.kind, args.answer, (), prose.get(p) if prose else None, args.result)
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
                    prose.get(p) if prose else None, pair.get("result"),
                )
            rows.append(row)
        print(report_pairs(rows))
        result = rows

    if args.json:
        Path(args.json).write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
