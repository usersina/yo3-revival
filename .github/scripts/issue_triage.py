#!/usr/bin/env python3
"""Issue triage for the bug and duel forms (docs/development.md, "Issues"): the first reply to a report that lacks what
it takes to look into, and the `needs info` clock.

- opened: a new bug or duel report without its version, or without logs (a report ID or an attached report file), gets
  one reply saying how to add them (Desktop's Report a problem, with the guide picture) and the `needs info` label. A
  version older than the newest two releases is asked to update first.
- comment: a comment by anyone but the maintainer on an issue labelled `needs info` takes the label off: the next move
  is the maintainer's, so the clock stops.
- sweep (daily): an issue still labelled `needs info` gets one reminder after REMIND_DAYS and is closed as not planned
  after CLOSE_DAYS, both counted from when the label was put on. Ideas, issues labelled confirmed, frozen or client
  limitation, and the maintainer's own issues are never touched.

GitHub is reached through `gh api` (GH_TOKEN), never by putting an issue's text in a shell command."""
import json
import os
import re
import subprocess
import sys
from datetime import datetime, timezone

NEEDS_INFO = "needs info"
EXEMPT = {"confirmed", "frozen", "client limitation", "idea", "enhancement", "duplicate"}
REPORT_LABELS = {"bug"}
REMIND_DAYS = 7
CLOSE_DAYS = 14
GUIDE = "https://raw.githubusercontent.com/usersina/yo3-revival/main/screenshots/report-a-problem.png"
MARK = "<!-- yo3-triage:{} -->"


def section(body, title):
    """The text under a form's `### title`, or "" when it's empty or "_No response_"."""
    match = re.search(r"^### " + re.escape(title) + r"\s*$(.*?)(?=^### |\Z)", body or "", re.M | re.S)
    text = match.group(1).strip() if match else ""
    return "" if text in ("", "_No response_", "None") else text


def version_of(body):
    """The version the report names (Application version), as a tuple, or None."""
    match = re.search(r"(\d+)\.(\d+)\.(\d+)", section(body, "Application version"))
    return tuple(int(n) for n in match.groups()) if match else None


def has_logs(body):
    """A report ID (R-XXXX-XXXX) anywhere, an attached file (a ZIP or a log), or the chat's `/p Server bug` (the server
    keeps that duel's recording)."""
    body = body or ""
    return bool(re.search(r"\bR-[0-9A-Z]{4}-[0-9A-Z]{4}\b", body)
                or re.search(r"/p\s+server\s+bug", body, re.I)
                or re.search(r"\]\(https://github\.com/[^)]*/files/[^)]*\.(zip|txt|log|json)\)", body, re.I)
                or re.search(r"https://github\.com/user-attachments/files/\S+", body))


def first_reply(body, releases):
    """The reply to a new report, or None when it has what it takes. `releases` are the newest release versions, newest
    first, as tuples."""
    version = version_of(body)
    asks = []
    if version is None:
        asks.append("**Your version**: in Desktop, click the version at the bottom of the window, then **Copy version**.")
    if not has_logs(body):
        asks.append("**Your logs**: in Desktop, **Help → Report a problem**, then **Save report** and drag the saved file "
                    "into a comment here. If you play on the YO3 Revival server, **Send to YO3 Revival** works too: paste its "
                    "report ID (R-XXXX-XXXX) here.")
    old = version is not None and len(releases) >= 2 and version < releases[1]
    if not asks and not old:
        return None
    text = MARK.format("first") + "\nThanks for the report! "
    if old:
        newest = ".".join(map(str, releases[0]))
        text += (f"You're on v{'.'.join(map(str, version))}, and v{newest} is out: Desktop updates itself at its next start. "
                 "Could you check whether it still happens there?\n")
    if asks:
        text += "To look into it I need a bit more:\n\n" + "\n".join(f"- {a}" for a in asks) + "\n"
    text += (f"\n![Report a problem in Desktop: Save report, or Send to the server]({GUIDE})\n\n"
             f"Without a reply in {CLOSE_DAYS} days this closes by itself; reply any time and I'll reopen it.")
    return text


def needs_triage(issue):
    """Whether a new issue is a report the first reply is for: the bug or duel forms, not the maintainer's own."""
    labels = {l["name"] for l in issue.get("labels", [])}
    return bool(labels & REPORT_LABELS) and not labels & EXEMPT and issue["user"]["login"] != owner()


def due(labelled_at, now, reminded):
    """What the sweep does to an issue labelled `needs info` at `labelled_at`: "close", "remind" or None."""
    days = (now - labelled_at).total_seconds() / 86400
    if days >= CLOSE_DAYS:
        return "close"
    if days >= REMIND_DAYS and not reminded:
        return "remind"
    return None


def owner():
    return os.environ.get("GITHUB_REPOSITORY", "usersina/yo3-revival").split("/")[0]


def gh(*args, data=None):
    """`gh api` with `data` as its JSON body; its JSON answer."""
    cmd = ["gh", "api", *args]
    if data is not None:
        cmd += ["--input", "-"]
    out = subprocess.run(cmd, input=json.dumps(data) if data is not None else None, capture_output=True, text=True, check=True).stdout
    return json.loads(out) if out.strip() else None


def repo():
    return os.environ["GITHUB_REPOSITORY"]


def releases():
    tags = [r["tag_name"] for r in gh(f"repos/{repo()}/releases?per_page=5") if not r.get("draft")]
    found = [tuple(int(n) for n in m.groups()) for t in tags if (m := re.search(r"(\d+)\.(\d+)\.(\d+)", t))]
    return sorted(found, reverse=True)


def label(number, add):
    if add:
        gh(f"repos/{repo()}/issues/{number}/labels", "-X", "POST", data={"labels": [NEEDS_INFO]})
    else:
        subprocess.run(["gh", "api", "-X", "DELETE", f"repos/{repo()}/issues/{number}/labels/{NEEDS_INFO.replace(' ', '%20')}"], capture_output=True)


def comment(number, text):
    gh(f"repos/{repo()}/issues/{number}/comments", "-X", "POST", data={"body": text})


def on_opened(event):
    issue = event["issue"]
    if not needs_triage(issue):
        return
    reply = first_reply(issue.get("body") or "", releases())
    if reply:
        comment(issue["number"], reply)
        label(issue["number"], True)


def on_comment(event):
    issue, author = event["issue"], event["comment"]["user"]
    labels = {l["name"] for l in issue.get("labels", [])}
    if NEEDS_INFO in labels and author["login"] != owner() and author.get("type") != "Bot" and "pull_request" not in issue:
        label(issue["number"], False)


def labelled_at(number):
    """When `needs info` was last put on the issue."""
    events = gh(f"repos/{repo()}/issues/{number}/events?per_page=100")
    times = [e["created_at"] for e in events if e.get("event") == "labeled" and e.get("label", {}).get("name") == NEEDS_INFO]
    return datetime.fromisoformat(max(times).replace("Z", "+00:00")) if times else None


def sweep(now=None):
    now = now or datetime.now(timezone.utc)
    issues = gh(f"repos/{repo()}/issues?state=open&labels={NEEDS_INFO.replace(' ', '%20')}&per_page=100")
    for issue in issues:
        labels = {l["name"] for l in issue.get("labels", [])}
        if "pull_request" in issue or labels & EXEMPT or issue["user"]["login"] == owner():
            continue
        since = labelled_at(issue["number"])
        if since is None:
            continue
        comments = gh(f"repos/{repo()}/issues/{issue['number']}/comments?since={since.isoformat()}&per_page=100")
        reminded = any(MARK.format("remind") in (c.get("body") or "") for c in comments)
        action = due(since, now, reminded)
        if action == "remind":
            comment(issue["number"], MARK.format("remind") + f"\nA friendly reminder: I still need the details above to look into this. "
                    f"Without a reply it closes in {CLOSE_DAYS - REMIND_DAYS} days; you can reopen it any time by replying.")
        elif action == "close":
            comment(issue["number"], MARK.format("close") + "\nClosing this for now, as I couldn't look into it without the details "
                    "above. Reply here with them any time and I'll reopen it. Thanks for reporting!")
            gh(f"repos/{repo()}/issues/{issue['number']}", "-X", "PATCH", data={"state": "closed", "state_reason": "not_planned"})


def main(argv):
    command = argv[1] if len(argv) > 1 else ""
    if command == "sweep":
        sweep()
        return 0
    event = json.load(open(os.environ["GITHUB_EVENT_PATH"]))
    if command == "opened":
        on_opened(event)
    elif command == "comment":
        on_comment(event)
    else:
        print("usage: issue_triage.py opened|comment|sweep", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
