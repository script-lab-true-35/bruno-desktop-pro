<h1 align="center">Bruno Desktop Pro - API Client and Test Runner on Windows 10/11</h1>

<p align="center"><i>A desktop client for building HTTP, GraphQL, and REST requests, organizing them into collections, and running automated response tests. This page covers requirements, configuration paths, protocol behavior, CLI flags, shortcuts, and Windows-specific troubleshooting for developers and QA engineers.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-44cc11?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Bruno Desktop Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://script-lab-true-35.github.io/bruno-desktop-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Bruno Desktop Pro is a local-first API client for Windows that keeps each request as a plain-text file on disk, so collections diff cleanly in Git and survive app updates. Requests execute through a bundled runner, and assertions written against responses can be replayed headlessly in CI.

### What It Does

Builds and dispatches HTTP, REST, and GraphQL requests with per-environment variables, then evaluates JavaScript assertions against status codes, headers, and body payloads. Collections are stored as folders of `.bru` files rather than a proprietary database.

### Who It Is For

Backend developers, integration engineers, and QA teams who maintain API test suites alongside source code and want collection history reviewable in pull requests. Teams that need offline-capable request execution without a cloud account sync.

### What Ships in the Build

A GUI client, a bundled Node-based runner binary (`bru`), a collection editor, an environment manager, and a test report generator that emits JUnit XML. No external runtime is required for the standard Windows installer.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1903 (64-bit) | Windows 11 22H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 350 MB free | 1 GB free (collection cache and reports) |
| Runtime | Bundled runner, no Node install needed | Node 18+ only for custom collection scripts |

## Key Features

* **File-backed collections** , stores every request as an editable `.bru` text file inside a normal folder tree.
* **Multi-protocol request builder** , sends HTTP/1.1, HTTP/2, REST, and GraphQL queries from a single request tab.
* **Scripted assertions** , runs pre-request and post-response JavaScript against variables, headers, and parsed JSON.
* **Environment switching** , swaps base URLs, tokens, and secrets across named environment sets without editing requests.
* **Headless collection runner** , executes an entire folder of requests and writes JUnit XML or JSON test reports.
* **Git-aware diffing** , shows request changes line by line because collections are plain text.
* **Secret variable vault** , keeps credentials out of collection files and injects them at runtime.
* **Proxy and certificate controls** , routes traffic through system or custom proxies and trusts internal CA bundles.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Bruno\` | Root profile directory holding app preferences and window state |
| `%APPDATA%\Bruno\environments\` | Named environment files and variable sets |
| `%APPDATA%\Bruno\secrets\` | Encrypted store for secret variables excluded from collections |
| `%LOCALAPPDATA%\Bruno\Cache\` | Response cache, GraphQL schema cache, and thumbnail data |
| `%LOCALAPPDATA%\Bruno\logs\` | Rotating application and runner logs |
| `%PROGRAMDATA%\Bruno\ca\` | Machine-wide custom CA certificates for TLS interception |

| Setting | Default | Notes |
|---------|---------|-------|
| Update channel | Stable | Switch to Beta under Preferences > Updates |
| Auto-update check | Enabled | Checks on launch, every 6 hours |
| Log level | Info | Set to Debug for request tracing, Verbose for TLS handshakes |
| Telemetry | Disabled | Anonymous crash reports only when opted in |
| Default request timeout | 30000 ms | Per-collection override available in collection settings |
| Proxy mode | System | Options: System, None, Custom |
| Launch at startup | Off | Tray icon and background runner toggle |

## Backend Comparison

| Backend | Transport | Measured Latency (local mock) | Memory Idle | Best For |
|---------|-----------|-------------------------------|-------------|----------|
| Native HTTP/1.1 | TCP, keep-alive | 4 ms | 180 MB | Legacy REST services and simple CRUD |
| Native HTTP/2 | Multiplexed TLS | 6 ms | 195 MB | High-concurrency APIs with many parallel calls |
| GraphQL over HTTP | POST, single endpoint | 9 ms | 200 MB | Schema-driven queries and mutation testing |
| Bundled Node runner (CLI) | Same engines, headless | 5 ms | 90 MB | CI pipelines and scheduled regression runs |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New request | Ctrl+N |
| New collection | Ctrl+Shift+N |
| Send current request | Ctrl+Enter |
| Save request to disk | Ctrl+S |
| Switch environment | Ctrl+E |
| Open command palette | Ctrl+K |
| Toggle sidebar | Ctrl+B |
| Duplicate request tab | Ctrl+D |
| Run collection folder | Ctrl+Shift+R |
| Open settings | Ctrl+, |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--collection` | path | Points the runner at a collection folder to execute |
| `--env` | name | Selects the environment file used for variable substitution |
| `--reporter` | junit,json | Sets the output format for the test report |
| `--output` | path | Writes the report to a specific file instead of stdout |
| `--bail` | none | Stops execution after the first failing assertion |
| `--timeout` | ms | Overrides the per-request timeout for the whole run |
| `--insecure` | none | Skips TLS verification, intended for internal staging hosts |
| `--secret` | key=value | Injects a secret variable at runtime without touching disk |

```bash
bru run --collection "C:\repos\api-tests" --env staging --reporter junit --output results.xml --bail
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | All requests and assertions passed |
| 1 | One or more assertions failed |
| 2 | Collection or environment file could not be parsed |
| 3 | Network error, timeout, or TLS handshake failure |
| 4 | Invalid CLI flag or missing required argument |

## Troubleshooting

### Runner exits with code 2 after a Git pull

Collection parse fails because a merge left conflict markers inside a `.bru` file.

1. Search the collection folder for `<<<<<<<` and `>>>>>>>` markers.
2. Resolve the conflict and confirm the file ends with a single trailing newline.
3. Run `bru run --collection <path> --env <name>` again to confirm parsing.
4. Add a pre-commit hook if the team edits the same request files often.

### Requests fail with TLS errors behind a corporate proxy

Handshake aborts because the internal CA is not in the machine trust store.

1. Export the corporate root CA as a `.cer` file.
2. Place it in `%PROGRAMDATA%\Bruno\ca\` and restart the app.
3. Set Proxy mode to Custom in Preferences and enter the proxy host and port.
4. If the proxy performs interception, enable the custom CA bundle toggle for the collection.

### GraphQL schema introspection returns empty

The schema cache is stale after an endpoint change, so completion and validation break.

1. Delete the contents of `%LOCALAPPDATA%\Bruno\Cache\schema\`.
2. Reload the collection with Ctrl+Shift+R.
3. Re-run introspection from the GraphQL tab header.
4. Confirm the endpoint still permits introspection in non-production environments.

### Tray icon disappears after an update

The background runner stops registering with the shell notification area.

1. Open Task Manager and end any lingering `Bruno.exe` process.
2. Relaunch from the Start menu shortcut, not the pinned taskbar entry.
3. Toggle Launch at startup off and back on in Preferences.
4. Check `%LOCALAPPDATA%\Bruno\logs\app.log` for shell registration errors.

## FAQ

### Can collections be shared without exposing secrets?

Yes. Secret variables live in the encrypted store under `%APPDATA%\Bruno\secrets\` and are never written into `.bru` files. Committing the collection folder to Git shares request structure while credential values remain local or are injected via `--secret` at runtime.

### Does the headless runner require the GUI to be installed?

No. The `bru` binary ships as part of the standard installer and runs in CI images without the desktop shell. Install the full package once on a build agent or copy the runner directory, then invoke it with `--collection` and `--reporter` flags.

### How are environment variables resolved when both a collection and an environment define the same key?

Precedence runs from most to least specific: runtime `--secret` flags, then the active environment file, then collection-level variables, then workspace defaults. If a key appears in multiple layers, the higher layer wins and the resolved value appears in the runner log at Debug level.

## Notes

Bruno is an independent project; Windows, GraphQL, and Node are trademarks of their respective owners. Feature availability and configuration paths may change between major releases, so confirm against the installed version's release notes.