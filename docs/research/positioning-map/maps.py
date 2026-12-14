#!/usr/bin/env python3
"""Draws the positioning maps in docs/research/positioning-map.md.

Every placement lives in TOOLS below, with the one-line reason and the sources
the table in the doc is built from. Change a score here, then run:

    python3 docs/research/positioning-map/maps.py          # SVGs + the table in the doc
    python3 docs/research/positioning-map/maps.py --png    # also PNGs (needs Google Chrome)

No dependencies beyond Python 3 (and Chrome for the PNGs).
"""

import html
import math
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DOC = os.path.join(os.path.dirname(HERE), "positioning-map.md")

# ---------------------------------------------------------------------------
# Groups: shape and colour. Palette checked with the dataviz validator
# (light: passes all-pairs, amber/magenta need visible labels, which every dot has;
# dark: passes all-pairs except pico's teal, which is brighter on purpose: it's the
# one mark meant to stand out). Shapes carry the group too, so colour is never alone.
# ---------------------------------------------------------------------------

GROUPS = {
    "harness": {"name": "Agent harness or CLI", "shape": "circle",
                "light": "#257de0", "dark": "#338ced"},
    "ade": {"name": "ADE: editor, workbench or cloud agent", "shape": "square",
            "light": "#f2a600", "dark": "#d28e05"},
    "lead": {"name": "Lead agent or always-on assistant", "shape": "diamond",
             "light": "#ee7fac", "dark": "#e24d8b"},
    "pico": {"name": "pico", "shape": "star", "light": "#0e9682", "dark": "#00f0c8"},
}

THEMES = {
    "light": {"bg": "#ffffff", "ink": "#191919", "ink2": "#5f5f5f", "grid": "#ececec",
              "axis": "#b5b5b5", "link": "#9a9a9a", "halo": 0.16, "fill": 0.10},
    "dark": {"bg": "#0b0c0e", "ink": "#efefef", "ink2": "#9c9c9c", "grid": "#1c1e22",
             "axis": "#474747", "link": "#6b6b6b", "halo": 0.20, "fill": 0.12},
}

# ---------------------------------------------------------------------------
# The maps: axes, with a rubric anchor at 1, 3, 5, 7, 9.
# ---------------------------------------------------------------------------

MAPS = {
    "a": {
        "title": "Who drives, and how much of your day it covers",
        "x": {"low": "You drive, hands-on", "high": "You delegate and supervise outcomes",
              "ticks": {1: "it assists in your editor", 3: "you steer one agent",
                        5: "you run parallel sessions", 7: "a task comes back as a PR",
                        9: "a lead brings you decisions"}},
        "y": {"low": "One coding session", "high": "Your whole workday",
              "ticks": {1: "one session, one repo", 3: "parallel tasks, a few repos",
                        5: "many repos, issue trackers", 7: "team channels, schedules",
                        9: "your messages, promises, code"}},
        "links": [("claudecode", "ccprojects"), ("cursor", "cursorprojects"),
                  ("devindesktop", "devin"), ("devin", "devinbots"),
                  ("codexcli", "codexcloud"), ("codexcloud", "dots"),
                  ("gemini", "antigravity"), ("kiro", "kiroagent"), ("warp", "warpoz"),
                  ("copilotws", "copilotagent")],
        "clusters": [],
        "arrows": [],
        "regions": [{"x0": 7.0, "y0": 7.0, "x1": 10, "y1": 10,
                     "label": "the lead agents' corner"}],
    },
    "b": {
        "title": "Where it runs, and what reaches you",
        "x": {"low": "Runs on your machine", "high": "Runs in the vendor's cloud",
              "ticks": {1: "local only", 3: "local, optional relay", 5: "both",
                        7: "cloud first", 9: "cloud only"}},
        "y": {"low": "You watch every session", "high": "Only what needs you",
              "ticks": {1: "the live session", 3: "sessions + status",
                        5: "a 'needs you' list", 7: "PRs and reports",
                        9: "decisions, proof"}},
        "links": [],
        "clusters": [
            {"id": "clis_b", "group": "harness", "cx": 1.2, "cy": 1.3, "rx": 0.85, "ry": 0.62,
             "label": ["Agent CLIs: Claude Code, Codex CLI,", "Gemini CLI, OpenCode, Aider, Goose, Cline"],
             "lx": 2.25, "ly": 0.95, "anchor": "start"},
            {"id": "async_b", "group": "ade", "cx": 9.2, "cy": 6.4, "rx": 0.7, "ry": 0.55,
             "label": ["Cloud async agents: Codex cloud, Devin,", "Copilot agent, Kiro agent, Jules †"],
             "lx": 9.75, "ly": 4.95, "anchor": "end"},
        ],
        "arrows": [
            {"from": (7.6, 7.8), "to": (5.9, 7.8), "label": "a thread can run on your computer",
             "lx": 5.95, "ly": 7.5, "anchor": "start"},
            {"from": (2.5, 4.85), "to": (2.5, 6.3), "label": "Orca: phone 'Needs you' list, coordinator",
             "lx": 2.65, "ly": 6.05, "anchor": "start"},
        ],
        "regions": [{"x0": 0, "y0": 7.0, "x1": 3.6, "y1": 10,
                     "label": "local, and only what needs you"}],
    },
    "c": {
        "title": "Whose agents it runs, and how much it orchestrates",
        "x": {"low": "Its own agent only", "high": "Any vendor's agents",
              "ticks": {1: "one vendor", 3: "two vendors", 5: "three or four",
                        7: "five or more", 9: "any (ACP, any CLI)"}},
        "y": {"low": "One agent session", "high": "A lead agent is the interface",
              "ticks": {1: "one session", 3: "parallel sessions",
                        5: "agents start agents", 7: "a coordinator feature",
                        9: "the lead is the interface"}},
        "links": [],
        "clusters": [
            {"id": "clis_c", "group": "harness", "cx": 0.8, "cy": 1.5, "rx": 0.6, "ry": 0.6,
             "label": ["Agent CLIs: Claude Code, Codex CLI, Gemini CLI,", "OpenCode, Aider, Goose, Cline"],
             "lx": 1.55, "ly": 1.15, "anchor": "start"},
            {"id": "par_c", "group": "ade", "cx": 0.8, "cy": 3.6, "rx": 0.6, "ry": 0.65,
             "label": ["Vendor parallel agents: Cursor, Codex cloud,", "Devin + Devin Desktop, Kiro agent, Jules †"],
             "lx": 1.55, "ly": 3.25, "anchor": "start"},
            {"id": "leads_c", "group": "lead", "cx": 0.9, "cy": 8.9, "rx": 0.7, "ry": 0.75,
             "label": ["Vendor lead agents, own agent only: Claude Code", "Projects, Cursor Projects, Devin Bots, dots, Amp"],
             "lx": 1.75, "ly": 8.7, "anchor": "start"},
        ],
        "arrows": [
            {"from": (3.4, 9.4), "to": (8.3, 9.4), "label": "ACP workers (planned)",
             "lx": 5.9, "ly": 9.6, "anchor": "middle", "teal": True},
        ],
        "regions": [{"x0": 6.0, "y0": 7.5, "x1": 10, "y1": 10,
                     "label": "a lead over anyone's agents"}],
    },
}

# ---------------------------------------------------------------------------
# The tools. a/b/c: (x, y) on each map, or a cluster id, or None (not on that map).
# lab: preferred label side per map ("r", "l", "t", "b", "tr", "tl", "br", "bl").
# ---------------------------------------------------------------------------

T = []


def tool(id, name, group, a=None, b=None, c=None, why="", src=(), retired=False, lab=None):
    T.append(dict(id=id, name=name, group=group, a=a, b=b, c=c, why=why, src=list(src),
                  retired=retired, lab=lab or {}))


tool("pico", "pico", "pico", a=(9.4, 8.6), b=(1.0, 9.2), c=(3.0, 9.4),
     why="One lead you talk to; it runs Claude Code and Codex in all your repos, reads your Slack (DMs, threads, promises), "
         "and shows only cards and decisions, never transcripts; a local daemon on your Mac, iPhone over Tailscale; no email yet, two worker agents",
     src=[("README", "../../README.md"), ("design", "../design.md")], lab={"a": "r", "b": "r", "c": "l"})

# Agent harnesses and CLIs
tool("aider", "Aider", "harness", a=(1.3, 1.0), b="clis_b", c="clis_c",
     why="A pair programmer in your terminal: you add files and approve each edit, every change is a git commit; no release since Feb 2026",
     src=[("modes", "https://aider.chat/docs/usage/modes.html"), ("PyPI", "https://pypi.org/project/aider-chat/")])
tool("gemini", "Gemini CLI", "harness", a=(3.0, 1.5), b="clis_b", c="clis_c",
     why="One agent in your terminal; consumer access moved to the Antigravity CLI on Jun 18, 2026 (API keys still work)",
     src=[("Google", "https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/")],
     lab={"a": "l"})
tool("claudecode", "Claude Code", "harness", a=(3.6, 2.4), b="clis_b", c="clis_c",
     why="You steer one session turn by turn; subagents and experimental agent teams inside it; also IDE, desktop, web and phone surfaces",
     src=[("overview", "https://code.claude.com/docs/en/overview"), ("agent teams", "https://code.claude.com/docs/en/agent-teams")],
     lab={"a": "r"})
tool("codexcli", "Codex CLI", "harness", a=(3.3, 2.0), b="clis_b", c="clis_c",
     why="You steer one session; subagents on by default; Apache-2.0",
     src=[("subagents", "https://learn.chatgpt.com/docs/agent-configuration/subagents"), ("repo", "https://github.com/openai/codex")],
     lab={"a": "b"})
tool("opencode", "OpenCode", "harness", a=(3.9, 1.6), b="clis_b", c="clis_c",
     why="A TUI agent for any model; background subagents, no worktrees; one session",
     src=[("agents", "https://opencode.ai/docs/agents/")], lab={"a": "r"})
tool("goose", "Goose", "harness", a=(4.6, 3.2), b="clis_b", c="clis_c",
     why="A general local agent, autonomous by default, with scheduled recipes and MCP extensions beyond code",
     src=[("permissions", "https://goose-docs.ai/docs/guides/goose-permissions"), ("AAIF", "https://aaif.io/projects/goose")],
     lab={"a": "r"})
tool("cline", "Cline", "harness", a=(3.6, 3.8), b="clis_b", c="clis_c",
     why="A VS Code agent and CLI you approve step by step; its Kanban runs agents in worktrees, connectors reach Slack and Linear",
     src=[("Kanban", "https://cline.bot/blog/announcing-kanban"), ("CLI", "https://cline.bot/cli")], lab={"a": "l"})

# ADEs: editors and workbenches
tool("zed", "Zed", "ade", a=(1.8, 2.6), b=(1.3, 2.5), c=(8.6, 3.0),
     why="An editor; parallel agent threads in one window, its own agent or any ACP agent; no coordinator",
     src=[("parallel agents", "https://zed.dev/blog/parallel-agents"), ("docs", "https://zed.dev/docs/ai/parallel-agents")],
     lab={"a": "l", "b": "r"})
tool("cursor", "Cursor (Grok Build)", "ade", a=(2.5, 3.2), b=(3.6, 2.6), c="par_c",
     why="Editor first; Cursor 3's Agents Window runs its own local and cloud agents across repos; renamed Grok Build under SpaceX",
     src=[("Cursor 3", "https://cursor.com/blog/cursor-3"), ("Grok Build", "https://docs.grok.com/build.md")],
     lab={"a": "l", "b": "r"})
tool("copilotws", "Copilot Workspace", "ade", a=(4.3, 2.0), retired=True,
     why="Issue → spec → plan → code, with you editing each step; the preview ended May 30, 2025, succeeded by the coding agent",
     src=[("GitHub Next", "https://githubnext.com/projects/copilot-workspace")], lab={"a": "r"})
tool("kiro", "Kiro", "ade", a=(4.0, 2.7), b=(1.6, 2.1),
     why="A spec-driven IDE: you approve requirements, design and tasks, then the agent works through them",
     src=[("kiro.dev", "https://kiro.dev/")], lab={"a": "r", "b": "r"})
tool("warp", "Warp", "ade", a=(3.0, 2.9), b=(2.0, 1.9),
     why="An agentic terminal where you prompt and watch agents; client AGPL since April",
     src=[("open source", "https://www.warp.dev/newsroom/2026/4/28/warp-open-sources-its-agentic-development-environment")],
     lab={"a": "l", "b": "r"})
tool("antigravity", "Antigravity", "ade", a=(5.6, 3.0), b=(2.6, 3.0), c=(0.9, 6.0),
     why="Google's agent-first desktop, CLI and SDK: an orchestrator with parallel subagents and scheduled tasks, Gemini only, local first",
     src=[("TNW", "https://thenextweb.com/news/google-antigravity-2-desktop-cli-sdk-io-2026"), ("pricing", "https://antigravity.google/pricing")],
     lab={"a": "br", "b": "r", "c": "r"})
tool("devindesktop", "Devin Desktop (ex-Windsurf)", "ade", a=(4.8, 3.6), b=(3.4, 3.3), c="par_c",
     why="Windsurf renamed on Jun 2, 2026; the Agent Command Center is its default view, local and cloud Devins side by side",
     src=[("FAQ", "https://docs.devin.ai/desktop/devin-desktop-faq"), ("blog", "https://devin.ai/blog/windsurf-is-now-devin-desktop")],
     lab={"a": "tl", "b": "r"})
tool("sculptor", "Sculptor", "ade", a=(5.0, 2.5), b=(1.2, 3.1),
     why="Parallel agents, each in an isolated copy of the repo, with a Pairing Mode; research preview",
     src=[("Imbue", "https://imbue.com/sculptor/"), ("repo", "https://github.com/imbue-ai/sculptor")],
     lab={"a": "r", "b": "l"})
tool("conductor", "Conductor", "ade", a=(5.4, 3.9), b=(2.4, 3.7), c=(5.6, 5.2),
     why="A Mac app for parallel Claude Code, Codex, Cursor and OpenCode agents in isolated workspaces; agents can start agents since 0.95 "
         "(its agent-skill doc still says only you create workspaces); bought by Meta Nov 4",
     src=[("docs", "https://www.conductor.build/docs"), ("0.95", "https://www.conductor.build/changelog/0.95.0-agents-that-manage-your-local-workspaces"),
          ("TechCrunch", "https://techcrunch.com/2026/11/04/meta-acquires-ai-coding-startup-conductor/")],
     lab={"a": "l", "b": "r", "c": "r"})
tool("t3code", "T3 Code", "ade", a=(5.9, 4.3), b=(1.5, 3.9), c=(9.2, 5.3),
     why="A local control plane for Claude Code, Codex, OpenCode and any ACP agent; worktree threads, cross-provider delegate_task; push to the phone; no Slack",
     src=[("README", "https://github.com/pingdotgg/t3code"), ("subagents", "https://github.com/pingdotgg/t3code/blob/main/docs/user/subagents.md")],
     lab={"a": "r", "b": "l", "c": "l"})
tool("orca", "Orca", "ade", a=(6.2, 5.4), b=(2.5, 4.6), c=(9.6, 6.0),
     why="An agent IDE for 27-35+ agents in parallel worktrees; experimental coordinator; Orca Bots asked from Slack, Linear, GitHub; phone 'Needs you' list",
     src=[("orchestration", "https://orca.dev/docs/cli/orchestration"), ("bots", "https://orca.dev/bots"), ("README", "https://github.com/stablyai/orca")],
     lab={"a": "r", "b": "r", "c": "l"})
tool("jetbrainsair", "JetBrains Air", "ade", c=(8.6, 6.9),
     why="Directs and orchestrates several vendors' agents in JetBrains IDEs over ACP, with team governance; early access",
     src=[("JetBrains", "https://blog.jetbrains.com/blog/2026/09/22/introducing-jetbrains-air/")], lab={"c": "l"})

# ADEs: cloud agents and platforms
tool("codexcloud", "Codex cloud", "ade", a=(7.5, 4.0), b="async_b", c="par_c",
     why="Parallel cloud tasks that come back as PRs; @ChatGPT in Slack; worktree chats in the app",
     src=[("docs", "https://learn.chatgpt.com/docs"), ("OpenAI", "https://openai.com/index/codex-for-knowledge-work")],
     lab={"a": "r"})
tool("jules", "Jules", "ade", a=(7.4, 3.1), b="async_b", c="par_c", retired=True,
     why="Assign a task, get a PR; read-only since Nov 11, closes Dec 31, 2026, folded into Antigravity",
     src=[("changelog", "https://jules.google/docs/changelog/")], lab={"a": "r"})
tool("copilotagent", "Copilot agent + Agent HQ", "ade", a=(7.7, 4.8), b="async_b", c=(5.0, 4.2),
     why="Assign an issue, get a draft PR from a sandbox; Agent HQ runs Claude and Codex beside Copilot; Copilot projects across repos; Slack, Teams, Linear, Jira triggers",
     src=[("risks", "https://docs.github.com/en/copilot/concepts/agents/coding-agent/risks-and-mitigations"),
          ("Agent HQ", "https://blog.github.com/news-insights/company-news/pick-your-agent-use-claude-and-codex-on-agent-hq/")],
     lab={"a": "r", "c": "r"})
tool("kiroagent", "Kiro autonomous agent", "ade", a=(7.5, 5.6), b="async_b", c="par_c",
     why="Up to 10 concurrent sandboxed tasks that open PRs for review; Slack, Jira, GitHub; preview",
     src=[("Kiro", "https://kiro.dev/blog/introducing-kiro-autonomous-agent/")], lab={"a": "l"})
tool("devin", "Devin", "ade", a=(8.0, 5.0), b="async_b", c="par_c",
     why="A cloud engineer agent on its own VM, assigned from Slack, Linear or Jira; results come back as PRs",
     src=[("docs", "https://docs.devin.ai/"), ("pricing", "https://devin.ai/pricing")], lab={"a": "r"})
tool("warpoz", "Warp Oz", "ade", a=(7.7, 6.3), b=(8.0, 5.5), c=(5.0, 6.8),
     why="Cloud orchestration over Claude Code, Codex and Warp Agent, with parent and child agents; Slack, Linear, GitHub; Factories bill per agent-hour",
     src=[("Oz", "https://warp.dev/blog/multi-harness-cloud-agent-orchestration"), ("pricing", "https://www.warp.dev/pricing")],
     lab={"a": "l", "b": "l", "c": "r"})
tool("factory", "Factory", "ade", a=(8.3, 6.0), b=(5.6, 6.0), c=(0.9, 6.8),
     why="Droids across CLI, desktop, Slack, Teams, Jira, Linear and CI; Missions add an orchestrator with worker and validator roles; local or cloud",
     src=[("Missions", "https://docs.factory.com/missions/overview"), ("factory.com", "https://factory.com/")],
     lab={"a": "r", "b": "r", "c": "r"})

# Lead agents and always-on assistants
tool("ccprojects", "Claude Code Projects", "lead", a=(8.7, 6.9), b=(7.8, 7.8), c="leads_c",
     why="A coordinator conversation starts parallel threads across repos and 'sees what threads report back, not every step'; Waiting on you; "
         "cloud by default, a thread can run on your computer; Slack only through the separate Claude Tag",
     src=[("docs", "https://code.claude.com/docs/en/claude-projects"), ("blog", "https://claude.com/blog/projects-redesigned")],
     lab={"a": "l", "b": "r"})
tool("cursorprojects", "Cursor Projects", "lead", a=(8.4, 7.4), b=(7.2, 7.0), c="leads_c",
     why="A coordinator that doesn't write code itself, with shared context; subscribes to Slack channels, PRs and schedules; cloud first",
     src=[("docs", "https://docs.grok.com/build/agents-window/agent/projects.md")], lab={"a": "l", "b": "l"})
tool("devinbots", "Devin Bots", "lead", a=(9.3, 7.5), b=(9.5, 8.7), c="leads_c",
     why="Persistent leads over teams of Devins, each on its own cloud VM; reached in Slack or iMessage; a 'Needs You' inbox of decisions and PRs",
     src=[("devin.ai/bots", "https://devin.ai/bots"), ("Fortune", "https://fortune.com/2026/11/17/exclusive-cognition-bets-on-devin-bots-coding-agents-in-challenge-to-anthropics-duet-and-openais-dots/"),
          ("The New Stack", "https://thenewstack.io/cognition-devin-bots-management/")],
     lab={"a": "r", "b": "l"})
tool("dots", "OpenAI dots", "lead", a=(9.1, 9.2), b=(8.6, 8.3), c="leads_c",
     why="An always-on agent in ChatGPT, Slack, Teams and voice; hands heavy work to Codex or ChatGPT Work, checks it and reports back; cloud, can connect your computer",
     src=[("docs", "https://learn.chatgpt.com/docs/dots.md"), ("OpenAI", "https://openai.com/index/introducing-dots/"),
          ("TechCrunch", "https://techcrunch.com/2026/09/29/openai-launches-dots-its-bubbly-agentic-avatar/")],
     lab={"a": "l", "b": "l"})
tool("amp", "Amp (Puck, Spaces)", "lead", a=(8.9, 8.1), b=(7.5, 6.5), c="leads_c",
     why="Began as a CLI; now cloud-first (Orbs, local Runners). Puck is a personal assistant that starts and tracks agents, also in Slack; Spaces coordinate agents for you",
     src=[("Puck", "https://ampcode.com/news/meet-puck"), ("Spaces", "https://ampcode.com/news/spaces"), ("Slack", "https://ampcode.com/docs/puck/slack-integration")],
     lab={"a": "l", "b": "l"})
tool("openclaw", "OpenClaw", "lead", a=(7.6, 9.4), b=(1.6, 4.8), c=(7.4, 8.6),
     why="A personal assistant on your computer that you chat with from 30+ apps (Slack, WhatsApp, iMessage...), with email and calendar tools; "
         "delegates to Claude Code, Codex, Gemini CLI over ACP; replies arrive as chat",
     src=[("openclaw.ai", "https://openclaw.ai/"), ("channels", "https://docs.openclaw.ai/channels"), ("ACP agents", "https://docs.openclaw.ai/tools/acp-agents/")],
     lab={"a": "l", "b": "r", "c": "l"})

BY_ID = {t["id"]: t for t in T}

# ---------------------------------------------------------------------------
# Drawing
# ---------------------------------------------------------------------------

W, H = 1320, 960
ML, MR, MT, MB = 245, 40, 150, 120  # plot margins
PW, PH = W - ML - MR, H - MT - MB
FONT = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif"
FS = 13.5  # label size


def px(x):
    return ML + x / 10 * PW


def py(y):
    return MT + (10 - y) / 10 * PH


def text_w(s, fs=FS, bold=False):
    return len(s) * fs * (0.6 if bold else 0.56)


def esc(s):
    return html.escape(s, quote=True)


def marker(shape, cx, cy, r, fill, ring, hollow=False, stroke_w=2):
    fa = f'fill="{ring}" stroke="{fill}" stroke-width="{stroke_w}"' if hollow else f'fill="{fill}" stroke="{ring}" stroke-width="2"'
    if shape == "circle":
        return f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r}" {fa}/>'
    if shape == "square":
        s = r * 1.8
        return f'<rect x="{cx - s / 2:.1f}" y="{cy - s / 2:.1f}" width="{s:.1f}" height="{s:.1f}" rx="2" {fa}/>'
    if shape == "diamond":
        d = r * 1.35
        return f'<path d="M{cx:.1f},{cy - d:.1f} L{cx + d:.1f},{cy:.1f} L{cx:.1f},{cy + d:.1f} L{cx - d:.1f},{cy:.1f} Z" {fa}/>'
    if shape == "star":
        pts = []
        for i in range(10):
            a = -math.pi / 2 + i * math.pi / 5
            rr = r if i % 2 == 0 else r * 0.45
            pts.append(f"{cx + rr * math.cos(a):.1f},{cy + rr * math.sin(a):.1f}")
        return f'<polygon points="{" ".join(pts)}" {fa}/>'
    raise ValueError(shape)


def overlap(a, b):
    x = max(0, min(a[2], b[2]) - max(a[0], b[0]))
    y = max(0, min(a[3], b[3]) - max(a[1], b[1]))
    return x * y


OFFS = {  # label anchor offsets (dx, dy, text-anchor), relative to marker centre
    "r": (1, 0, "start"), "l": (-1, 0, "end"), "t": (0, -1, "middle"), "b": (0, 1, "middle"),
    "tr": (0.75, -0.75, "start"), "br": (0.75, 0.75, "start"),
    "tl": (-0.75, -0.75, "end"), "bl": (-0.75, 0.75, "end"),
}


def label_box(cx, cy, side, s, fs, bold, gap):
    dx, dy, anchor = OFFS[side]
    w, h = text_w(s, fs, bold), fs * 1.15
    tx, ty = cx + dx * gap, cy + dy * gap + (fs * 0.35 if dy == 0 else (fs * 0.9 if dy > 0 else -fs * 0.15))
    if anchor == "start":
        x0 = tx
    elif anchor == "end":
        x0 = tx - w
    else:
        x0 = tx - w / 2
    return (x0, ty - fs * 0.85, x0 + w, ty - fs * 0.85 + h), (tx, ty, anchor)


def draw(map_id, theme_name):
    m, th = MAPS[map_id], THEMES[theme_name]
    out = []
    add = out.append
    add(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" '
        f'font-family="{FONT}" role="img" aria-labelledby="t{map_id} d{map_id}">')
    add(f'<title id="t{map_id}">Map {map_id.upper()}: {esc(m["title"])}</title>')
    add(f'<desc id="d{map_id}">Positioning map of AI agent harnesses, ADEs and lead agents, December 2026, '
        f'with pico highlighted. The placement table is in docs/research/positioning-map.md.</desc>')
    add(f'<rect width="{W}" height="{H}" fill="{th["bg"]}"/>')

    # title, subtitle
    add(f'<text x="{ML - 175}" y="44" font-size="24" font-weight="650" fill="{th["ink"]}">'
        f'Map {map_id.upper()} · {esc(m["title"])}</text>')
    add(f'<text x="{ML - 175}" y="70" font-size="14" fill="{th["ink2"]}">'
        f'Agent harnesses, ADEs and lead agents vs pico, December 2026. Scores are rubric judgements (±0.5); '
        f'reasons and sources: docs/research/positioning-map.md</text>')

    # legend
    lx, ly = ML - 175, 104
    items = [(g, GROUPS[g]["name"]) for g in ("harness", "ade", "lead", "pico")]
    for g, name in items:
        add(marker(GROUPS[g]["shape"], lx + 7, ly - 5, 9 if g == "pico" else 6, GROUPS[g][theme_name], th["bg"]))
        add(f'<text x="{lx + 20}" y="{ly}" font-size="13.5" fill="{th["ink2"]}">{esc(name)}</text>')
        lx += 36 + text_w(name, 13.5)
    add(marker("circle", lx + 7, ly - 5, 6, th["ink2"], th["bg"], hollow=True))
    add(f'<text x="{lx + 20}" y="{ly}" font-size="13.5" fill="{th["ink2"]}">† retired or closing</text>')
    lx += 36 + text_w("† retired or closing", 13.5)
    if m["links"]:
        add(f'<line x1="{lx}" y1="{ly - 5}" x2="{lx + 22}" y2="{ly - 5}" stroke="{th["link"]}" stroke-width="1.5" stroke-dasharray="4 3"/>')
        add(f'<text x="{lx + 30}" y="{ly}" font-size="13.5" fill="{th["ink2"]}">same vendor</text>')
    if m["clusters"]:
        add(f'<ellipse cx="{lx + 11}" cy="{ly - 5}" rx="11" ry="7" fill="{th["ink2"]}" fill-opacity="0.12" stroke="{th["ink2"]}" stroke-width="1.2"/>')
        add(f'<text x="{lx + 30}" y="{ly}" font-size="13.5" fill="{th["ink2"]}">several tools in one spot</text>')

    # grid at the rubric anchors, frame
    for v in (1, 3, 5, 7, 9):
        add(f'<line x1="{px(v):.1f}" y1="{MT}" x2="{px(v):.1f}" y2="{MT + PH}" stroke="{th["grid"]}" stroke-width="1"/>')
        add(f'<line x1="{ML}" y1="{py(v):.1f}" x2="{ML + PW}" y2="{py(v):.1f}" stroke="{th["grid"]}" stroke-width="1"/>')
    add(f'<rect x="{ML}" y="{MT}" width="{PW}" height="{PH}" fill="none" stroke="{th["axis"]}" stroke-width="1"/>')

    # highlighted region
    for r in m["regions"]:
        x0, y0, x1, y1 = px(r["x0"]), py(r["y1"]), px(r["x1"]), py(r["y0"])
        add(f'<rect x="{x0:.1f}" y="{y0:.1f}" width="{x1 - x0:.1f}" height="{y1 - y0:.1f}" '
            f'fill="{GROUPS["pico"][theme_name]}" fill-opacity="{th["fill"] * 0.6:.3f}"/>')
        add(f'<text x="{x1 - 8 if r["x1"] == 10 else x0 + 8:.1f}" y="{y1 - 9:.1f}" font-size="12.5" font-style="italic" '
            f'text-anchor="{"end" if r["x1"] == 10 else "start"}" fill="{th["ink2"]}">{esc(r["label"])}</text>')

    # axis ticks (rubric anchors)
    for v, s in m["x"]["ticks"].items():
        add(f'<text x="{px(v):.1f}" y="{MT + PH + 22}" font-size="12.5" text-anchor="middle" fill="{th["ink2"]}">{esc(s)}</text>')
    for v, s in m["y"]["ticks"].items():
        add(f'<text x="{ML - 10}" y="{py(v) + 4:.1f}" font-size="12.5" text-anchor="end" fill="{th["ink2"]}">{esc(s)}</text>')
    # axis poles
    yb = MT + PH + 56
    add(f'<text x="{ML}" y="{yb}" font-size="14.5" font-weight="600" fill="{th["ink"]}">← {esc(m["x"]["low"])}</text>')
    add(f'<text x="{ML + PW}" y="{yb}" font-size="14.5" font-weight="600" text-anchor="end" fill="{th["ink"]}">{esc(m["x"]["high"])} →</text>')
    add(f'<text x="{ML - 10}" y="{MT + PH + 2}" font-size="0" fill="none"></text>')
    add(f'<text transform="translate({ML - 222},{MT + PH}) rotate(-90)" font-size="14.5" font-weight="600" fill="{th["ink"]}">← {esc(m["y"]["low"])}</text>')
    add(f'<text transform="translate({ML - 222},{MT}) rotate(-90)" font-size="14.5" font-weight="600" text-anchor="end" fill="{th["ink"]}">{esc(m["y"]["high"])} →</text>')
    add(f'<text x="{ML + PW}" y="{H - 18}" font-size="12" text-anchor="end" fill="{th["ink2"]}">As of 2026-12-06</text>')

    obstacles = []  # boxes labels must avoid

    # clusters
    for c in m["clusters"]:
        col = GROUPS[c["group"]][theme_name]
        cx, cy = px(c["cx"]), py(c["cy"])
        rx, ry = c["rx"] / 10 * PW, c["ry"] / 10 * PH
        add(f'<ellipse cx="{cx:.1f}" cy="{cy:.1f}" rx="{rx:.1f}" ry="{ry:.1f}" fill="{col}" fill-opacity="{th["fill"] + 0.06:.2f}" stroke="{col}" stroke-width="1.5"/>')
        n = sum(1 for t in T if t[map_id] == c["id"])
        add(marker(GROUPS[c["group"]]["shape"], cx, cy, 6, col, th["bg"]))
        add(f'<text x="{cx:.1f}" y="{cy + 22:.1f}" font-size="12" text-anchor="middle" fill="{th["ink2"]}">×{n}</text>')
        obstacles.append((cx - rx, cy - ry, cx + rx, cy + ry))
        tx, ty = px(c["lx"]), py(c["ly"])
        for i, line in enumerate(c["label"]):
            add(f'<text x="{tx:.1f}" y="{ty + i * 17:.1f}" font-size="13" text-anchor="{c["anchor"]}" fill="{th["ink"]}">{esc(line)}</text>')
            w = text_w(line, 13)
            x0 = tx if c["anchor"] == "start" else (tx - w if c["anchor"] == "end" else tx - w / 2)
            obstacles.append((x0, ty + i * 17 - 12, x0 + w, ty + i * 17 + 4))

    # vendor links
    for a, b in m["links"]:
        pa, pb = BY_ID[a][map_id], BY_ID[b][map_id]
        if isinstance(pa, tuple) and isinstance(pb, tuple):
            add(f'<line x1="{px(pa[0]):.1f}" y1="{py(pa[1]):.1f}" x2="{px(pb[0]):.1f}" y2="{py(pb[1]):.1f}" '
                f'stroke="{th["link"]}" stroke-width="1" stroke-dasharray="3 4" stroke-opacity="0.45"/>')

    # arrows
    for ar in m["arrows"]:
        col = GROUPS["pico"][theme_name] if ar.get("teal") else th["link"]
        x1, y1, x2, y2 = px(ar["from"][0]), py(ar["from"][1]), px(ar["to"][0]), py(ar["to"][1])
        ang = math.atan2(y2 - y1, x2 - x1)
        h1 = (x2 - 9 * math.cos(ang - 0.45), y2 - 9 * math.sin(ang - 0.45))
        h2 = (x2 - 9 * math.cos(ang + 0.45), y2 - 9 * math.sin(ang + 0.45))
        add(f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" stroke="{col}" stroke-width="1.6" stroke-dasharray="6 4"/>')
        add(f'<path d="M{h1[0]:.1f},{h1[1]:.1f} L{x2:.1f},{y2:.1f} L{h2[0]:.1f},{h2[1]:.1f}" fill="none" stroke="{col}" stroke-width="1.6"/>')
        tx, ty = px(ar["lx"]), py(ar["ly"])
        add(f'<text x="{tx:.1f}" y="{ty:.1f}" font-size="12.5" font-style="italic" text-anchor="{ar["anchor"]}" fill="{th["ink2"]}">{esc(ar["label"])}</text>')
        w = text_w(ar["label"], 12.5)
        x0 = tx if ar["anchor"] == "start" else (tx - w if ar["anchor"] == "end" else tx - w / 2)
        obstacles.append((x0, ty - 12, x0 + w, ty + 4))

    # points
    pts = [t for t in T if isinstance(t[map_id], tuple)]
    for t in pts:
        x, y = px(t[map_id][0]), py(t[map_id][1])
        r = 11 if t["group"] == "pico" else 6.5
        obstacles.append((x - r - 2, y - r - 2, x + r + 2, y + r + 2))

    marks, labels = [], []
    order = sorted(pts, key=lambda t: (t["group"] != "pico", t["id"]))
    for t in order:
        x, y = px(t[map_id][0]), py(t[map_id][1])
        g = GROUPS[t["group"]]
        is_pico = t["group"] == "pico"
        r = 11 if is_pico else 6.5
        if is_pico:
            marks.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="24" fill="{g[theme_name]}" fill-opacity="{th["halo"]}"/>')
        marks.append(marker(g["shape"], x, y, r, g[theme_name], th["bg"], hollow=t["retired"]))
        name = t["name"] + (" †" if t["retired"] else "")
        fs = 16 if is_pico else FS
        bold = is_pico
        gap = r + 7
        pref = t["lab"].get(map_id)
        cands = ([pref] if pref else []) + [s for s in ("r", "l", "tr", "br", "tl", "bl", "t", "b") if s != pref]
        best = None
        for i, side in enumerate(cands):
            box, anc = label_box(x, y, side, name, fs, bold, gap)
            own = (x - r - 2, y - r - 2, x + r + 2, y + r + 2)
            cost = sum(overlap(box, o) for o in obstacles if o != own) * 4
            if box[0] < ML + 2 or box[2] > ML + PW - 2 or box[1] < MT + 2 or box[3] > MT + PH - 2:
                cost += 5000
            cost += i * 30  # prefer the stated side
            if best is None or cost < best[0]:
                best = (cost, box, anc)
        _, box, (tx, ty, anchor) = best
        obstacles.append(box)
        weight = ' font-weight="700"' if bold else ""
        labels.append(f'<text x="{tx:.1f}" y="{ty:.1f}" font-size="{fs}"{weight} text-anchor="{anchor}" '
                      f'fill="{th["ink"]}">{esc(name)}</text>')
    out += marks + labels
    add("</svg>")
    return "\n".join(out)


# ---------------------------------------------------------------------------
# The table in the doc
# ---------------------------------------------------------------------------

GROUP_SHORT = {"harness": "harness", "ade": "ADE", "lead": "lead agent", "pico": "pico"}


def coord(t, map_id):
    v = t[map_id]
    if v is None:
        return "–"
    if isinstance(v, str):
        c = next(c for c in MAPS[map_id]["clusters"] if c["id"] == v)
        return f"{c['cx']:.1f}, {c['cy']:.1f}*"
    return f"{v[0]:.1f}, {v[1]:.1f}"


def table():
    rows = ["| Tool | Group | A: drives, scope | B: runs, reaches you | C: agents, orchestration | Why it sits there | Sources |",
            "|---|---|---|---|---|---|---|"]
    order = {"pico": 0, "harness": 1, "ade": 2, "lead": 3}
    for t in sorted(T, key=lambda t: order[t["group"]]):
        name = f"**{t['name']}**" + (" †" if t["retired"] else "")
        src = ", ".join(f"[{s}]({u})" for s, u in t["src"])
        rows.append(f"| {name} | {GROUP_SHORT[t['group']]} | {coord(t, 'a')} | {coord(t, 'b')} | {coord(t, 'c')} | {t['why']} | {src} |")
    return "\n".join(rows)


def main():
    for map_id in MAPS:
        for theme in THEMES:
            path = os.path.join(HERE, f"map-{map_id}-{theme}.svg")
            with open(path, "w") as f:
                f.write(draw(map_id, theme) + "\n")
    if os.path.exists(DOC):
        with open(DOC) as f:
            doc = f.read()
        new = re.sub(r"(<!-- table:start -->\n).*?(<!-- table:end -->)",
                     lambda mm: mm.group(1) + table() + "\n" + mm.group(2), doc, flags=re.S)
        if new != doc:
            with open(DOC, "w") as f:
                f.write(new)
    if "--png" in sys.argv:
        chrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
        for map_id in MAPS:
            for theme in THEMES:
                svg = os.path.join(HERE, f"map-{map_id}-{theme}.svg")
                png = os.path.join(HERE, f"map-{map_id}-{theme}.png")
                subprocess.run([chrome, "--headless=new", "--disable-gpu", "--hide-scrollbars",
                                f"--window-size={W},{H}", "--force-device-scale-factor=2",
                                f"--screenshot={png}", "file://" + svg],
                               check=True, capture_output=True)
    print("ok")


if __name__ == "__main__":
    main()
