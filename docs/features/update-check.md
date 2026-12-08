---
id: update-check
title: Update notice
status: stable
since: 1.5.0
updated: 2026-12-08
area: tooling
settings: [updates.check]
commands: [goh update]
env: [GOH_UPDATE_CHECK, GOH_UPDATE_STATE]
---

# Update notice

Opt in with `updates.check`: once a day goh reads the latest release number and prints one line when a shell
starts if a newer one exists. `goh update` checks once on request.

## Behaviour

- One `curl` request for GitHub's public release page; nothing about you or your commands is sent.
- On Windows the notice names the `install.ps1` command to update with.

## Limits

- Off by default.

## Changes

- unreleased: on Windows, `goh update` says how to update with `install.ps1`.
- 1.5.0: first release.
