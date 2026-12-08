"""Provider adapters for the live test: one function per way of calling a model.

Each adapter takes a model entry from models.toml, a system prompt and a user message, and
returns a Reply. To add a provider, write one function with that signature and add it to
PROVIDERS. Most providers need none: any model behind an OpenAI-compatible chat endpoint
(OpenAI, Gemini, Mistral, OpenRouter, a local Ollama or vLLM server) uses "openai-compatible",
and any command-line tool uses "command".
"""

from __future__ import annotations

import getpass
import json
import os
import re
import subprocess
import tempfile
import time
from functools import cache
import urllib.request
from dataclasses import dataclass, field
from pathlib import Path

TIMEOUT = 600  # seconds for one model call
# The claude command runs in an empty folder, so the model sees no repository, path or git status.
NEUTRAL_DIR = Path(tempfile.gettempdir()) / "aes-live-neutral"


@dataclass
class Reply:
    text: str
    model_id: str  # the exact model that answered, as the provider reports it
    cost_usd: float | None = None  # list-price cost, when the provider reports it
    extra: dict = field(default_factory=dict)


def claude_cli(entry: dict, system: str, user: str) -> Reply:
    """The `claude` command, logged in. Headless: no tools, no MCP servers, no settings or hooks,
    no saved session. It bills the login, not an API key.

    The command still tells the model the login's email address and the date. scrub() removes
    the user's name and email from the output."""
    cmd = [
        "claude", "-p",
        "--tools", "",
        "--setting-sources", "",
        "--strict-mcp-config",
        "--disable-slash-commands",
        "--no-session-persistence",
        "--output-format", "json",
        "--system-prompt", system,
        "--model", entry["model"],
    ]
    NEUTRAL_DIR.mkdir(exist_ok=True)
    proc = subprocess.run(cmd, input=user, capture_output=True, text=True, timeout=TIMEOUT, cwd=NEUTRAL_DIR)
    try:
        data = json.loads(proc.stdout)
    except json.JSONDecodeError:
        raise RuntimeError(f"claude exited {proc.returncode}: {proc.stderr or proc.stdout}")
    if data.get("is_error") or data.get("subtype") != "success":
        raise RuntimeError(f"claude failed: {data.get('result') or data}")
    if data.get("stop_reason") == "refusal":
        raise RuntimeError("the model refused")
    models = sorted(data.get("modelUsage", {}))
    return Reply(text=data["result"], model_id=",".join(models) or entry["model"], cost_usd=data.get("total_cost_usd"))


def anthropic_sdk(entry: dict, system: str, user: str) -> Reply:
    """The Anthropic Python SDK: needs `uv run --with anthropic` and ANTHROPIC_API_KEY or an
    `ant auth login` profile. It bills the API account.

    No server-side refusal fallback here: a fallback would answer with another model, and the
    test would score that text under this model's name. A refusal fails the call instead."""
    import anthropic  # imported here so the other providers need no extra packages

    client = anthropic.Anthropic()
    response = client.messages.create(
        model=entry["model"],
        max_tokens=entry.get("max_tokens", 16000),
        system=system,
        messages=[{"role": "user", "content": user}],
    )
    if response.stop_reason == "refusal":
        raise RuntimeError("the model refused")
    text = "".join(block.text for block in response.content if block.type == "text")
    return Reply(text=text, model_id=response.model)


def openai_compatible(entry: dict, system: str, user: str) -> Reply:
    """Any server with an OpenAI-compatible /chat/completions endpoint, called with the standard
    library. Set base_url, and api_key_env to the name of the variable that holds the key."""
    key = os.environ.get(entry["api_key_env"], "") if entry.get("api_key_env") else ""
    if entry.get("api_key_env") and not key:
        raise RuntimeError(f"{entry['api_key_env']} is not set")
    body = {
        "model": entry["model"],
        "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}],
        **entry.get("params", {}),
    }
    req = urllib.request.Request(
        entry["base_url"].rstrip("/") + "/chat/completions",
        data=json.dumps(body).encode(),
        headers={"Content-Type": "application/json", **({"Authorization": f"Bearer {key}"} if key else {})},
    )
    with urllib.request.urlopen(req, timeout=TIMEOUT) as resp:
        data = json.load(resp)
    return Reply(text=data["choices"][0]["message"]["content"] or "", model_id=data.get("model", entry["model"]))


def command(entry: dict, system: str, user: str) -> Reply:
    """Any command-line tool. `command` is a list of arguments in which {system}, {user},
    {prompt} (system and user together) and {model} are filled in. When no argument holds
    {user} or {prompt}, the user message goes to standard input."""
    values = {"system": system, "user": user, "prompt": f"{system}\n\n{user}", "model": entry.get("model", "")}
    args = [arg.format(**values) for arg in entry["command"]]
    takes_user = any("{user}" in a or "{prompt}" in a for a in entry["command"])
    proc = subprocess.run(args, input=None if takes_user else user, capture_output=True, text=True, timeout=TIMEOUT)
    if proc.returncode != 0:
        raise RuntimeError(f"{args[0]} exited {proc.returncode}: {proc.stderr.strip()}")
    return Reply(text=proc.stdout, model_id=entry.get("model") or args[0])


PROVIDERS = {
    "claude-cli": claude_cli,
    "anthropic": anthropic_sdk,
    "openai-compatible": openai_compatible,
    "command": command,
}


def _git(key: str) -> str:
    try:
        return subprocess.run(["git", "config", key], capture_output=True, text=True).stdout.strip()
    except OSError:
        return ""


@cache
def _personal() -> tuple[list[str], list[str]]:
    """The user's email addresses and name parts, read at run time and never stored."""
    emails = [e for e in {_git("user.email")} if e]
    parts = {getpass.getuser(), *_git("user.name").split()}
    for e in emails:
        parts.update(re.split(r"[._+-]", e.split("@")[0]))
    return emails, sorted((p for p in parts if len(p) >= 4), key=len, reverse=True)


def scrub(text: str) -> str:
    """Keep committed outputs anonymous: the home directory becomes "~", email addresses other
    than example.com become user@example.com, and the user's name becomes "User"."""
    text = text.replace(str(Path.home()) + "/", "~/")
    emails, names = _personal()
    for e in emails:
        text = re.sub(re.escape(e), "user@example.com", text, flags=re.I)
    # Any other real address, such as the login's: the scenarios use only example.com addresses.
    text = re.sub(r"\b[\w.+-]+@(?!example\.(?:com|org)\b)[\w-]+(?:\.[\w-]+)+", "user@example.com", text)
    for name in names:
        text = re.sub(rf"\b{re.escape(name)}\b",
                      lambda m: "USER" if m.group().isupper() else "User" if m.group()[0].isupper() else "user",
                      text, flags=re.I)
    return text


def call(entry: dict, system: str, user: str, attempts: int = 3) -> Reply:
    """Call the entry's provider, with retries for errors such as rate limits."""
    fn = PROVIDERS.get(entry["provider"])
    if fn is None:
        raise ValueError(f"unknown provider {entry['provider']!r}; known: {', '.join(PROVIDERS)}")
    for attempt in range(1, attempts + 1):
        try:
            reply = fn(entry, system, user)
            if not reply.text.strip():
                raise RuntimeError("empty reply")
            reply.text = scrub(reply.text.strip()) + "\n"
            return reply
        except Exception:
            if attempt == attempts:
                raise
            time.sleep(10 * attempt)
    raise AssertionError("unreachable")
