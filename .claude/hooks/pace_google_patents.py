#!/usr/bin/env python3
"""Claude Code hook for WebFetch: paces requests to Google Patents.

Before a fetch (PreToolUse) it:
  - waits, so that requests from every agent and worktree start at least SPACING seconds apart;
  - blocks (exit code 2, reason on stderr) a page the site's robots.txt disallows, a robot check,
    and any fetch while Google Patents is refusing requests.

After a fetch (PostToolUse) it reads the answer. HTTP 429, HTTP 503 or a redirect to Google's robot
check is a refusal. It stops all fetches for as long as Retry-After says or, without that header,
for FIRST_BLOCK, doubled each time the next trial is refused too. When the time is up, one trial
fetch goes out alone, and an answer to it opens the site again.

The state is one JSON file in the git directory that all worktrees share. Deleting it resets the
pacing. See docs/architecture/patents.md "Google Patents requests". Standard library only; Python
3.9+, on macOS or Linux.
Run `python3 pace_google_patents.py --self-test` to check its behaviour.
"""

import email.utils
import fcntl
import json
import os
import re
import subprocess
import sys
import tempfile
import time
from urllib.parse import urlsplit

HOST = "patents.google.com"
STATE_FILE = "google-patents-pacing.json"

SPACING = 15
# A longer queue is turned away. Stays well under the hook's timeout in .claude/settings.json.
MAX_WAIT = 120
FIRST_BLOCK = 15 * 60
LONGEST_BLOCK = 24 * 60 * 60
# How long an unanswered trial holds other fetches back, in case its result never arrives.
TRIAL_LEASE = 3 * 60

# From https://patents.google.com/robots.txt, read 2026-12-31.
ALLOWED_PATHS = re.compile(r"/patent/.*|/sitemap/.*|/|/advanced|/robots\.txt", re.DOTALL)

DEFER = "Mark what is left as deferred, go on without this site, and do not try another route to it."


class Block(Exception):
    """The fetch must not run; the message says why."""


def clock(when):
    return time.strftime("%Y-%m-%d %H:%M", time.localtime(when))


def target(url):
    """Returns "patents", "robot check" or None for any other address."""
    try:
        parts = urlsplit(url.strip())
        host = (parts.hostname or "").rstrip(".")
    except ValueError:
        return None
    if host == HOST:
        return "patents"
    if re.fullmatch(r"(www\.)?google\.com", host) and re.match(r"/sorry(/|$)", parts.path):
        return "robot check"
    return None


def check_allowed(url):
    """Raises Block for an address that must never be fetched."""
    kind = target(url)
    if kind == "robot check":
        raise Block("this is Google's robot check; never follow it. " + DEFER)
    if kind == "patents":
        parts = urlsplit(url.strip())
        path = (parts.path or "/") + ("?" + parts.query if parts.query else "")
        if not ALLOWED_PATHS.fullmatch(path):
            raise Block("Google Patents' robots.txt disallows this address. Fetch only /patent/ "
                        "pages, and search with WebSearch limited to patents.google.com.")


def reserve(state, now):
    """Reserves the next slot and returns when it starts; raises Block if there is none."""
    blocked_until = state.get("blocked_until", 0)
    if now < blocked_until:
        raise Block(f"Google Patents is refusing requests; no fetches until {clock(blocked_until)}. "
                    + DEFER)
    if blocked_until:
        if now < state.get("trial_until", 0):
            raise Block("one trial fetch is checking whether Google Patents answers again. "
                        "Try once more in a minute.")
    start = max(now, state.get("next_start", 0))
    if start - now > MAX_WAIT:
        raise Block(f"too many Google Patents fetches are queued. Fetch one page at a time, "
                    f"starting again after {clock(start)}.")
    if blocked_until:
        state["trial_until"] = start + TRIAL_LEASE
    state["next_start"] = start + SPACING
    return start


def retry_after(text, now):
    """Returns the seconds a Retry-After line asks for, or None if there is no usable one."""
    # WebFetch puts the header in the lines above the first blank one.
    match = re.search(r"^Retry-After:[ \t]*(.+)$", text.split("\n\n")[0], re.MULTILINE | re.IGNORECASE)
    if not match:
        return None
    value = match.group(1).strip()
    if re.fullmatch(r"[0-9]{1,9}", value):
        return int(value)
    try:
        return max(0, email.utils.parsedate_to_datetime(value).timestamp() - now)
    except (TypeError, ValueError, OverflowError):
        return None


def refused(response):
    """Returns whether a WebFetch answer from Google Patents is a refusal."""
    code = response.get("code")
    if code in (429, 503):
        return True
    if not isinstance(code, int) or not 300 <= code < 400:
        return False
    match = re.search(r"^\s*Redirect URL[^\n]*?: (https?://\S+)", response.get("result", ""), re.MULTILINE)
    return bool(match) and target(match.group(1)) == "robot check"


def record(state, response, now):
    """Updates the state from an answer."""
    blocked = now < state.get("blocked_until", 0)
    if not refused(response):
        # An answer to a fetch sent before the block says nothing about the block.
        if not blocked:
            for key in ("blocked_until", "trial_until", "refusals"):
                state.pop(key, None)
        return
    wait = retry_after(response.get("result", ""), now)
    if wait is None:
        if blocked:
            return  # Sent before the block began, so it is not a failed trial.
        refusals = state.get("refusals", 0)
        wait = min(FIRST_BLOCK * 2 ** min(refusals, 20), LONGEST_BLOCK)
        state["refusals"] = refusals + 1
    state["blocked_until"] = max(state.get("blocked_until", 0), now + wait)
    state.pop("trial_until", None)


def state_path(project_dir):
    try:
        folder = subprocess.run(
            ["git", "rev-parse", "--git-common-dir"],
            cwd=project_dir, capture_output=True, text=True, check=True,
        ).stdout.strip()
        folder = os.path.join(project_dir, folder)
    except (OSError, subprocess.CalledProcessError):
        folder = tempfile.gettempdir()
    return os.path.join(folder, STATE_FILE)


def with_state(path, change):
    """Runs `change(state)` on the shared state under a lock, saves it, and returns the result."""
    with open(path, "a+", encoding="utf-8") as file:
        fcntl.flock(file, fcntl.LOCK_EX)
        file.seek(0)
        try:
            state = json.load(file)
        except ValueError:
            state = {}
        if not isinstance(state, dict):
            state = {}
        result = change(state)
        file.seek(0)
        file.truncate()
        json.dump(state, file)
        return result


def before_fetch(url, path):
    check_allowed(url)
    if target(url) != "patents":
        return
    start = with_state(path, lambda state: reserve(state, time.time()))
    time.sleep(max(0, start - time.time()))

    def recheck(state):
        # A refusal may have arrived during the wait.
        if time.time() < state.get("blocked_until", 0):
            reserve(state, time.time())

    with_state(path, recheck)


def after_fetch(url, response, path):
    if target(url) == "patents" and isinstance(response, dict):
        with_state(path, lambda state: record(state, response, time.time()))


def self_test():
    failures = []
    checks = 0

    def expect(name, got, wanted):
        nonlocal checks
        checks += 1
        if got != wanted:
            failures.append(f"FAIL {name}: got {got!r}, expected {wanted!r}")

    def blocks(action):
        try:
            action()
        except Block:
            return True
        return False

    for url, blocked in [
        ("https://patents.google.com/patent/US1234567B2/en", False),
        ("https://patents.google.com/patent/US1234567B2/en?oq=x", False),
        ("https://patents.google.com/", False),
        ("https://patents.google.com/robots.txt", False),
        ("https://patents.google.com/xhr/query?url=q%3Dx", True),
        ("https://patents.google.com/?q=x", True),
        ("https://PATENTS.google.com./xhr/query", True),
        ("https://www.google.com/sorry/index?continue=x", True),
        ("https://www.google.com/search?q=x", False),
        ("https://example.com/xhr/query?u=patents.google.com", False),
        ("not a url", False),
        ("http://[bad", False),
    ]:
        expect(url, blocks(lambda: check_allowed(url)), blocked)

    def answer(code, header="", body="page"):
        return {"code": code, "result": f"The server returned HTTP {code} X.{header}\n\n{body}"}

    sorry = {"code": 302, "result": "REDIRECT DETECTED: x\n\n    Original URL: https://a\n    Redirect "
             "URL (from the server's Location header): https://www.google.com/sorry/index?continue=x\n"}
    moved = {"code": 301, "result": "    Redirect URL (x): https://patents.google.com/patent/US1/en\n"
             "    - prompt: is https://www.google.com/sorry/ mentioned?"}
    page = {"code": 200, "result": "HTTP 503 and https://www.google.com/sorry/ in a page"}
    for name, response, wanted in [
        ("429", answer(429), True), ("503", answer(503), True), ("robot check", sorry, True),
        ("404", answer(404), False), ("moved", moved, False), ("page", page, False), ("empty", {}, False),
    ]:
        expect(f"refused {name}", refused(response), wanted)

    date = email.utils.formatdate(1600, usegmt=True)
    for header, wanted in [
        ("", None), ("\nRetry-After: 0", 0), ("\nRetry-After: 90", 90), ("\nretry-after: soon", None),
        (f"\nRetry-After: {date}", 600), ("\n\nRetry-After: 5", None),
    ]:
        expect(f"retry_after {header!r}", retry_after(answer(503, header)["result"], 1000), wanted)

    state = {}
    expect("spacing", [reserve(state, 1000) for _ in range(3)], [1000, 1000 + SPACING, 1000 + 2 * SPACING])
    expect("queue limit", blocks(lambda: [reserve(state, 1000) for _ in range(20)]), True)

    # Without Retry-After: 15 minutes, then doubled after each refused trial, up to the limit.
    state, now, waits = {}, 1000, []
    for _ in range(9):
        reserve(state, now)
        record(state, answer(503), now)
        waits.append((state["blocked_until"] - now) / 60)
        expect("blocked", blocks(lambda: reserve(state, now + 1)), True)
        now = state["blocked_until"]
    expect("backoff minutes", waits, [15, 30, 60, 120, 240, 480, 960, 1440, 1440])

    expect("trial starts", reserve(state, now), now)
    expect("second fetch waits for the trial", blocks(lambda: reserve(state, now + SPACING)), True)
    expect("lost trial", reserve(dict(state), now + TRIAL_LEASE), now + TRIAL_LEASE)
    record(state, page, now + 1)
    expect("answer ends the block", reserve(state, now + SPACING), now + SPACING)
    record(state, answer(429), now)
    expect("backoff starts over", state["blocked_until"] - now, FIRST_BLOCK)

    # Answers to fetches sent before the block neither lengthen nor lift it.
    record(state, answer(503), now + 5)
    record(state, page, now + 6)
    expect("late answers", (state["blocked_until"] - now, state["refusals"]), (FIRST_BLOCK, 1))

    state = {}
    record(state, answer(503, "\nRetry-After: 60"), 1000)
    expect("Retry-After sets the wait", state["blocked_until"], 1060)
    record(state, answer(503), 1060)
    expect("backoff after Retry-After", state["blocked_until"], 1060 + FIRST_BLOCK)

    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, STATE_FILE)
        with open(path, "w", encoding="utf-8") as file:
            file.write("{broken")
        url = "https://patents.google.com/patent/US1/en"
        before_fetch(url, path)
        after_fetch(url, answer(503), path)
        expect("saved between calls", blocks(lambda: before_fetch(url, path)), True)

    print("\n".join(failures + [f"{checks - len(failures)}/{checks} checks passed"]))
    return 1 if failures else 0


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    try:
        event = json.load(sys.stdin)
        url = event["tool_input"]["url"]
        name = event["hook_event_name"]
        if target(url) is None:
            return 0
    except (ValueError, KeyError, TypeError, AttributeError):
        return 0
    path = state_path(os.environ.get("CLAUDE_PROJECT_DIR", os.getcwd()))
    try:
        if name == "PreToolUse":
            before_fetch(url, path)
        elif name == "PostToolUse":
            after_fetch(url, event.get("tool_response"), path)
    except Block as block:
        print(f"Blocked: {block}", file=sys.stderr)
        return 2
    except OSError as error:
        print(f"Blocked: cannot pace Google Patents fetches ({error}).", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
