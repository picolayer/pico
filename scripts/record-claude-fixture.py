#!/usr/bin/env python3
"""Record a Claude Code stream-json transcript as a test fixture.

Drives the real `claude` CLI (cheapest model, project settings only, no MCP servers) and writes
every line in the format `fake-claude` replays:  `>> {sent}`  /  `<< {received}`.
Permission requests are answered with allow. Paths and session-specific data are scrubbed.

    scripts/record-claude-fixture.py crates/agents/tests/fixtures/claude/report.jsonl \
        "Report status done with summary 'hello'."
    scripts/record-claude-fixture.py out.jsonl "first prompt|||second prompt" --tools Bash

Costs a fraction of a cent per run. Re-record after a Claude Code upgrade, then run
`cargo test -p monism-agents` (the contract test checks the new lines against claude-codes).
"""

import argparse, json, os, re, subprocess, sys, tempfile, time

SCHEMA = {
    "type": "object",
    "properties": {
        "status": {"type": "string", "enum": ["done", "blocked", "needs_decision", "in_progress"]},
        "summary": {"type": "string"},
        "question": {"type": "string"},
        "options": {"type": "array", "items": {"type": "string"}},
        "proof": {"type": "string"},
    },
    "required": ["status", "summary"],
}
PARENT_VARS = ("CLAUDECODE", "CLAUDE_PID", "CLAUDE_EFFORT")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("prompts", help="one or more prompts separated by |||")
    ap.add_argument("--tools", default="", help='built-in tools to enable, e.g. "Bash" (default: none)')
    ap.add_argument("--model", default="haiku")
    args = ap.parse_args()

    work = tempfile.mkdtemp(prefix="monism-fixture-")
    env = {k: v for k, v in os.environ.items() if not (k.startswith("CLAUDE_CODE") or k in PARENT_VARS)}
    cmd = ["claude", "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose",
           "--model", args.model, "--setting-sources", "project", "--strict-mcp-config",
           "--json-schema", json.dumps(SCHEMA), "--tools", args.tools,
           "--permission-prompt-tool", "stdio"]
    p = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                         text=True, env=env, cwd=work)
    prompts = args.prompts.split("|||")
    lines = []

    def send(obj):
        line = json.dumps(obj)
        lines.append(">> " + line)
        p.stdin.write(line + "\n")
        p.stdin.flush()

    send({"type": "user", "message": {"role": "user", "content": prompts.pop(0)}})
    deadline = time.time() + 180
    for line in p.stdout:
        lines.append("<< " + line.rstrip("\n"))
        msg = json.loads(line)
        if msg.get("type") == "control_request" and msg.get("request", {}).get("subtype") == "can_use_tool":
            send({"type": "control_response", "response": {"subtype": "success", "request_id": msg["request_id"],
                  "response": {"behavior": "allow", "updatedInput": msg["request"].get("input", {})}}})
        if msg.get("type") == "result":
            if not prompts:
                break
            send({"type": "user", "message": {"role": "user", "content": prompts.pop(0)}})
        if time.time() > deadline:
            sys.exit("timed out")
    p.stdin.close()
    p.wait(timeout=30)

    text = "\n".join(lines) + "\n"
    text = text.replace(work, "/work").replace(os.path.realpath(work), "/work")
    text = text.replace(os.path.expanduser("~"), "/home/me")
    text = re.sub(r"-private-[A-Za-z0-9_-]*monism-fixture-[A-Za-z0-9_]+", "-work", text)
    with open(args.out, "w") as f:
        f.write(text)
    print(f"wrote {len(lines)} lines to {args.out}")


if __name__ == "__main__":
    main()
