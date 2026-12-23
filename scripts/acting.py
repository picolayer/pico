"""How the stand-ins for coding agents act (acting-claude, acting-codex), in end-to-end tests: by a
few rules on what they're told, with no model and no network.

As the lead (told THE USER SAID …):
  "hello…"      answers, and starts nothing
  "usage…"      is out of usage
  "sign…"       isn't signed in
  "crash…"      goes wrong, every time
  anything else starts one piece of work called that, in the project its last word names, if any
As a run (told # The task: …), by what the user said:
  "choose…"     asks which way, then finishes with the answer
  "run…"        asks to run a command, and finishes either way
  "slow…"       never finishes by itself
  "break…"      goes wrong, the first time
  anything else finishes, with proof, having committed a file if it's in a repo

Its account is in ~/acting.json, for a test to change: {"claude": {"signed_in": false}}, or
{"codex": {"used": [100, 40], "back": 1796245800}}: the percent used of its 5 hours and its week, and
when the 5 hours are back (seconds since 1970). Signing in works, at once.
"""

import json
import os
import subprocess
import sys
import time

OUT_OF_USAGE = "You've hit your 5-hour limit · resets 2:10am (America/New_York)"


class Account:
    """The account `agent` is signed in to."""

    def __init__(self, agent):
        self.agent = agent
        self.file = os.path.expanduser("~/acting.json")
        said = self.read().get(agent, {})
        self.signed_in = said.get("signed_in", True)
        self.back = said.get("back", int(time.time()) + 3 * 3600)
        five_hours, self.week = said.get("used", [21, 40])
        self.five_hours = five_hours if self.back > time.time() else 0

    def read(self):
        try:
            with open(self.file) as f:
                return json.load(f)
        except FileNotFoundError:
            return {}

    def out(self):
        return self.five_hours >= 100

    def sign_in(self):
        said = self.read()
        said.setdefault(self.agent, {})["signed_in"] = True
        with open(self.file, "w") as f:
            json.dump(said, f)


class OutOfUsage(Exception):
    pass


class SignedOut(Exception):
    pass


class Never(Exception):
    """It never finishes."""


def act(prompt, account, allowed):
    """What `prompt` makes of it: its structured answer. `allowed(command)` asks to run one."""
    if not account.signed_in:
        raise SignedOut
    if account.out():
        raise OutOfUsage
    return lead(prompt) if "\nTHE USER SAID\n" in prompt else run(prompt, allowed)


def crash():
    print("something broke", file=sys.stderr)
    sys.exit(1)


def lead(prompt):
    said = prompt.split("\nTHE USER SAID\n", 1)[1].split("\n\n", 1)[0].strip()
    if said.startswith("hello"):
        return {"reply": "Hello."}
    if said.startswith("usage"):
        raise OutOfUsage
    if said.startswith("sign"):
        raise SignedOut
    if said.startswith("crash"):
        crash()
    title = said.splitlines()[0]
    work = {"title": title[0].upper() + title[1:], "instructions": said}
    projects = [line[2:].split(" (")[0] for line in prompt.split("\nWORK", 1)[0].splitlines() if line.startswith("- ")]
    if said.split()[-1] in projects:
        work["project"] = said.split()[-1]
    return {"reply": "On it.", "start": [work]}


def run(prompt, allowed):
    said = prompt.split("word for word:\n> ", 1)[1].splitlines()[0]
    report = {"status": "done", "handover": "Nothing is left.", "proof": "cargo test: 12 passed"}
    if said.startswith("choose") and "The user chose: " not in prompt:
        return {
            "status": "needs_decision", "summary": "There are two ways", "handover": "Looked at both ways.",
            "question": "Which way should it go?", "context": "Both work.",
            "options": [
                {"label": "The quick way", "does": "Changes one line", "pros": ["done today"], "cons": ["not for long"]},
                {"label": "The right way", "does": "Rewrites the parser", "one_way": True},
            ],
            "why": "It's enough for now",
        }
    if said.startswith("choose"):
        chose = prompt.rsplit("The user chose: ", 1)[1].splitlines()[0]
        return {**report, "summary": f"Went {chose[0].lower()}{chose[1:]}"}
    if said.startswith("run"):
        return {**report, "summary": "The tests pass" if allowed("cargo test") else "Left the tests alone"}
    if said.startswith("slow"):
        raise Never
    if said.startswith("break") and "What's been done so far" not in prompt:
        crash()
    # Only in a checkout Pico made: run by hand anywhere else, it leaves what's there alone.
    branch = subprocess.run(["git", "branch", "--show-current"], capture_output=True, text=True, check=False).stdout
    if branch.startswith("pico/"):
        with open("made.txt", "w") as f:
            f.write("made\n")
        subprocess.run(["git", "add", "."], check=True)
        subprocess.run(["git", "commit", "-qm", "Make it"], check=True)
    return {**report, "summary": "It's done", "checks": [{"name": "Unit tests", "passed": True, "result": "12 passed"}],
            "next": [{"label": "Open a pull request", "result": "Others can review it", "instructions": "Open one."}]}
