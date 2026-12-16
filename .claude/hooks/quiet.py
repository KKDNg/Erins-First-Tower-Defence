#!/usr/bin/env python3
"""PreToolUse hook for Bash: makes a few noisy commands quiet before they run.

- cargo build/test/run without -q  -> adds -q
- the balance bot's report          -> only the rounds that lost lives, and the verdict
- gh run view --log / --log-failed  -> only the last 40 lines

It only rewrites the command. It makes no permission decision, so the normal
approval rules still apply to the rewritten command. Anything else passes through.
"""
import json, re, sys

def quiet(cmd: str) -> str:
    # cargo build / test / run: add -q right after the subcommand
    cmd = re.sub(r"\bcargo (build|test|run)\b(?![^;&|]*\s-q\b)", r"cargo \1 -q", cmd)
    # the bot's full table is ~100 long lines: keep rounds that lost lives and WON/LOST
    if re.search(r"balance report\b", cmd) and "|" not in cmd:
        cmd += " 2>&1 | awk '$2 > 0 || /WON|LOST/'"
    # CI logs
    if re.search(r"\bgh run view\b.*--log", cmd) and "|" not in cmd:
        cmd += " 2>&1 | tail -40"
    return cmd

def main():
    try:
        data = json.load(sys.stdin)
    except Exception:
        return
    if data.get("tool_name") != "Bash":
        return
    tool_input = data.get("tool_input") or {}
    cmd = tool_input.get("command", "")
    new = quiet(cmd)
    if new != cmd:
        print(json.dumps({"hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "updatedInput": {**tool_input, "command": new},
            "additionalContext": "A hook made this command quieter: " + new,
        }}))

if __name__ == "__main__":
    main()
