# Changelog

All notable changes to this project are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- **Scoring:** `--score <wcag-strict|balanced|visual-focus>` adds a score and a coverage (`audit-score`) to the text report and, as `score`, to `--json`. They stay separate numbers: the score is the deductions, the coverage is the share of rules that could run at all.
- **Gate:** `--gate` (default policy, `balanced` profile unless `--score` is given) and `--gate-policy <file>` (a JSON `GatePolicy`) add a pass/warn/fail decision with its reasons (`gate` in `--json`); a failed gate exits 1.
- **Visual:** `barrierlab visual <screenshot.png> <boxes.json>` runs the `visual-audit` rules over a screenshot and layout boxes captured elsewhere (`boxes.json` is the barrierlab collector format, `visual_audit::VisualCapture`), with `--baseline <png>` (baseline comparison), `--evidence-dir <dir>` (crops, overlay and `manifest.json` through `visual-evidence`) and the same `--json`, `--fail-on`, `--score` and `--gate` options.
- **Output:** `--json` adds `id` (the stable `Finding::id()`) as the first field of every finding, so hosts can compare runs and group findings without recomputing it.
- **CLI:** `--version` (`-V`) prints the version and exits; before, it was read as a file name.
- **Audit:** `barrierlab <url|file>` fetches a page, parses it without a browser and runs the
  structure, semantics and stylesheet rules of `a11y-rules`.
- **Output:** text report through runemark, or `--json` with the `a11y-report` model; exit code 1
  when a rule fails.
- **Contrast:** styles are computed from the page's stylesheets with `style-cascade`; contrast is checked where colours can be determined and reported as undetermined otherwise.
- **Audit:** `--base-url` resolves linked stylesheets of a local file; `--width` and `--dark` set the
  media-query environment.
- **Exit code:** `--fail-on review` also exits 1 when a finding needs review.
- **Input:** a stylesheet that cannot be loaded is listed under `inputs` in `--json` and in the text
  report, with the reason; contrast is then untested instead of passed.
- **Fetching:** page and stylesheet bodies are size-limited (10 MiB and 2 MiB).
- **Fetching:** browser-like request headers, retries with back-off, `--bot` and `--user-agent`.

### Changed

- **Dependencies:** `a11y-static` 0.6.1, `a11y-report` and `a11y-dom` 0.31.5, `audit-score`, `visual-audit`, `visual-evidence` and `pixel-diff` 0.1, all from crates.io.
- **Output:** the "Not run" note counts rules that lack their input, rules that failed to run and rules with nothing to check on this page separately, instead of calling all of them missing data.
- **Rules:** built on `a11y-static` 0.5.2 and `a11y-rules` 0.30.12: reading order, pointer-only controls and endless animations are checked from the stylesheets instead of reported as not measured.
- **Rules:** built on `a11y-static` 0.5.1 and `a11y-rules` 0.30.2, which agree with the W3C ACT test cases (23 consistent rules instead of 8): fewer false alarms on `role="none"`, gradients and focus styles, new failures for whitespace-only `alt`, `role="img"` without a name, unknown `lang` subtags and header cells without data. Details: [ACT results](https://casoon.github.io/barrierlab/docs/testing/act/).
- **Pages:** the project site uses the current shared theme (0.22.1).
- **Audit:** parsing, stylesheet discovery (`<link media>`, `disabled`, `rel=alternate`, `<style media>`, `hidden`) and the cascade wiring come from `a11y-static`; the CLI only fetches.
- **Dependencies:** barrierlab crates come from crates.io (`a11y-static` 0.1, `a11y-report` 0.28) instead of a sibling checkout; `cargo install --git` works on its own.
- **Dependencies:** `runemark` 0.10. In a terminal, an empty `NO_COLOR` no longer turns colour off, and `TERM=dumb` does; piped output is unchanged.
- **Dependencies:** `a11y-static` 0.2; a sheet that cannot be loaded is passed as `Sheet::failed` with its reason, so the CLI no longer rewrites the report notes itself.
- **Dependencies:** `a11y-static` 0.5 and `a11y-report` 0.30: every finding now carries `help_url` (link to its rule on the barrierlab site), the start-tag end in `location.end` and the same stable `Finding::id()` as the other tools.
