# Security policy

This is an independent source preview. Include the exact commit when reporting a problem. There is no published FORMA support window.

## Reporting a vulnerability

Avoid posting sensitive details in public issues. Check the [repository security tab](https://github.com/hermonai/forma/security) for private reporting. If it is unavailable, ask a maintainer for a private reporting channel without disclosing the issue. Include a minimal reproduction, platform and affected version. Remove credentials and private designs.

## What counts as a security issue

Advisories are for problems where someone gets something they shouldn't, without already having
access to your computer or your account. For example:

- opening a design, STEP, STL or 3MF file from someone else runs code, or reads or overwrites files
  it shouldn't
- a website or another computer can reach or control FORMA
- an agent gets past a prompt that promised to ask you first
- the web app reaches beyond the page's own storage
- a release package or an update can be tampered with
- an API key or token gets sent somewhere it shouldn't go

## What to report as a normal bug

Please [open an issue](https://github.com/hermonai/forma/issues/new) for these. They're
still worth fixing, but they aren't security issues:

- anything that needs a program already running on your computer, or the control token. A program
  running as you can already do what you can.
- MCP's allowed folders. They guard against accidents, they aren't a security boundary, and an agent
  with a shell of its own can already reach those files. Getting around them isn't a vulnerability.
- crashes, hangs, or heavy memory or CPU use, unless they also lead to something in the list above
- anything that only happens in an unusual setup you'd have to choose on purpose

## Before you send it

- **Run it.** Reproduce the problem on the latest release. If you only read the code, say so, and
  expect it to wait.
- **Check it yourself.** If a scanner or an AI agent found it, read the code and confirm it first.
  These tools tend to overrate what they find.
- **Say what's gained.** Name what the attacker needs and what they get. I set the final severity.

Reports that don't fit will be closed with a short note, or moved to the issue tracker.
