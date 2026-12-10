# Changelog

All notable changes to this project are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- **Contributors:** the crate is published to crates.io from a tag workflow (`release-crates.yml`) through Trusted Publishing, after approval in the `crates-io` environment.
- **Pages:** the project site uses the current shared theme (0.27.0).
- **Pages:** the footer links the matching CASOON service page.


## [0.1.0] - 2026-12-04

First release.

### Added

- **Audit:** `barrierlab <url|file>` fetches a page and its stylesheets, parses them without a browser and runs the structure, semantics, forms, tables, landmarks, language and stylesheet rules of `a11y-rules` (via `a11y-static`). The rules agree with the W3C ACT test cases; details: [ACT results](https://casoon.github.io/barrierlab/docs/testing/act/).
- **Audit:** `--base-url` resolves linked stylesheets of a local file; `--width` and `--dark` set the media-query environment.
- **Contrast:** styles are computed from the page's stylesheets with `style-cascade`; contrast is checked where colours can be determined and reported as undetermined otherwise.
- **Findings:** the `a11y-report` model shared with the other barrierlab tools; every finding carries `help_url` (its rule on the barrierlab site), the start-tag end in `location.end` and the stable `Finding::id()`, which `--json` adds as the first field (`id`).
- **Output:** text report through runemark, or `--json`. The "Not run" note counts rules that lack their input, rules that failed to run and rules with nothing to check on this page separately.
- **Exit code:** 1 when a rule fails, 2 when the page cannot be read; `--fail-on review` also exits 1 when a finding needs review.
- **Input:** a stylesheet that cannot be loaded is listed under `inputs` in `--json` and in the text report with the reason; contrast is then untested instead of passed.
- **Fetching:** browser-like request headers, retries with back-off, `--bot` and `--user-agent`; page and stylesheet bodies are size-limited (10 MiB and 2 MiB).
- **Scoring:** `--score <wcag-strict|balanced|visual-focus>` adds a score and a coverage (`audit-score`) to the text report and, as `score`, to `--json`. They stay separate numbers: the score is the deductions, the coverage is the share of rules that could run at all.
- **Gate:** `--gate` (default policy, `balanced` profile unless `--score` is given) and `--gate-policy <file>` (a JSON `GatePolicy`) add a pass/warn/fail decision with its reasons (`gate` in `--json`); a failed gate exits 1.
- **Visual:** `barrierlab visual <screenshot.png> <boxes.json>` runs the `visual-audit` rules over a screenshot and layout boxes captured elsewhere, with `--baseline <png>` and `--evidence-dir <dir>` (crops, overlay and `manifest.json`); `--json`, `--fail-on`, `--score` and `--gate` work as for the audit. Format of `boxes.json`: [documentation](https://casoon.github.io/barrierlab-cli/).
- **CLI:** `--version` (`-V`) prints the version.
