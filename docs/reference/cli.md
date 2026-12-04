---
title: Command line
description: Options, output formats and exit codes of the barrierlab command.
order: 1
---

```text
barrierlab [--json] [--bot] [--user-agent <ua>] [--base-url <url>]
           [--width <px>] [--dark] [--fail-on <fail|review>]
           [--score <profile>] [--gate] [--gate-policy <file>] <url|file>

barrierlab visual <screenshot.png> <boxes.json> [--baseline <png>]
           [--evidence-dir <dir>] [--json] [--fail-on <fail|review>]
           [--score <profile>] [--gate] [--gate-policy <file>]
```

| Option | Effect |
|---|---|
| `--json` | Prints the report as JSON, using the `a11y-report` finding model, instead of text. Every finding also carries `id`, its stable identity (`Finding::id()`): the rule and element pattern, or rule, file and start position where there is no selector. |
| `--version` | Prints `barrierlab <version>` and exits 0 without fetching anything. |
| `--bot` | Identifies itself as `barrierlab` and sends no browser navigation headers. |
| `--user-agent <ua>` | Sends this `User-Agent` instead of the default. |
| `--base-url <url>` | Base for resolving `<link href>`. Needed for a local file, which has none; without it linked stylesheets are not loaded. For a URL the page's own address is the default. |
| `--width <px>` | Viewport width for media queries. Default 1280. |
| `--dark` | Evaluates `prefers-color-scheme: dark` as true. Default is the light scheme. |
| `--fail-on <fail\|review>` | `fail` (default) exits 1 when a rule failed; `review` also when a finding needs review. |
| `--score <profile>` | Adds a score (0 to 100) and a coverage (0 to 100 %) next to the counts. Profiles: `wcag-strict`, `balanced`, `visual-focus`. The two numbers are never combined: a score of 100 with a coverage of 40 % means little was checked. With `--json` they appear as `score` (including the per-rule breakdown). |
| `--gate` | Adds a CI gate. Without `--gate-policy` the default policy applies: fail below score 70, coverage 0.5 or with any high or critical failure; warn below score 90 or coverage 0.8. Uses the `balanced` profile unless `--score` is given. A `fail` decision exits 1. |
| `--gate-policy <file>` | A JSON gate policy instead of the default (implies `--gate`), e.g. `{"min_score": 85, "min_coverage": 0.9, "max_blocking_fails": 0, "blocking_severity": "high"}`. All fields are optional; `blocking_severity` defaults to `high`. |

## Visual input

`barrierlab visual` has no browser either. It audits a screenshot and layout boxes that something
else captured (a browser, a test runner), with the `visual-audit` rules: text overlap, viewport overflow,
clipped containers, fixed elements covering content, blank viewport and broken images.

```sh
barrierlab visual shot.png boxes.json --baseline last-good.png --evidence-dir evidence --score visual-focus
```

`boxes.json` is the format of the barrierlab collector
([`xtask/collect.mjs`](https://github.com/casoon/barrierlab/blob/main/crates/visual-audit/xtask/collect.mjs)
in the barrierlab repository), which writes `<name>.png` and `<name>.boxes.json` per viewport:

```sh
node collect.mjs https://example.com --out shots --name page --viewport 1280x800
barrierlab visual shots/page.1280x800.png shots/page.1280x800.boxes.json --evidence-dir evidence
```

All rectangles are CSS pixels in the coordinate system of `viewport`; the screenshot shows exactly
that area. The file is the `visual_audit::VisualCapture` type:

```json
{
  "viewport": {"x": 0, "y": 0, "width": 1280, "height": 800},
  "device_pixel_ratio": 1.0,
  "boxes": [
    {"node_id": "title", "rect": {"x": 100, "y": 200, "width": 400, "height": 60},
     "is_text": true, "text_color": {"r": 0, "g": 0, "b": 0, "a": 255}},
    {"node_id": "bar", "rect": {"x": 0, "y": 0, "width": 1280, "height": 64},
     "is_fixed_or_sticky": true, "top_nodes": ["bar"]}
  ]
}
```

A box takes the optional fields `parent_id`, `is_text`, `is_interactive`, `is_image`,
`is_fixed_or_sticky`, `overflow_clips`, `text_color`, `font_size_px`, `font_weight`,
`in_running_text`, `inline_level`, `native_control`, `essential`, `destination`, `two_dimensional`
and `top_nodes` (the paint order at the box's sample points); list only boxes that are rendered and
visible. `visual/fixed-obscures-content` needs `top_nodes`; without it the rule is not run. Without
`--baseline`, `visual/regression` is reported as not run.

`--baseline` compares with the default policy (0.1 % differing pixels, SSIM 0.99); a regression or a
changed size is a finding to review. `--evidence-dir` writes `crop-N.png` for each finding that points
at a box, `overlay.png` with all of them numbered, and `manifest.json` (finding ids, regions, SHA-256
of the screenshot and the crops). Exit codes are those below.

## Fetching

By default the request looks like one from a normal browser: `Accept`, `Accept-Language`, the
`Sec-Fetch-*` navigation headers and a current browser `User-Agent`. Many servers turn away bare
clients, so this keeps ordinary pages reachable. Requests time out after 30 seconds, follow up to
ten redirects and are repeated up to three times on connection errors, `429` and `5xx`, with
back-off and a `Retry-After` of at most ten seconds.

Page and stylesheet bodies are capped (10 MiB and 2 MiB); a larger response is an error, not
truncated. A stylesheet that cannot be loaded (no base URL, HTTP error, too large) is not dropped
silently: the report lists it under `inputs` with the reason, and the contrast rules come out as
untested instead of passed.

A refusal (`401`, `403`, `429`) is reported as such; the tool does not try to get past a login or a
bot challenge. Save the page from a browser and pass the file instead.

## Exit codes

| Code | Meaning |
|---|---|
| `0` | No rule failed. Findings that need review do not fail the run, unless `--fail-on review`. |
| `1` | At least one rule failed (or, with `--fail-on review`, needs review). |
| `2` | The page could not be read, or the arguments were wrong. |

## Output width

The text report wraps to the width in the `COLUMNS` environment variable, if it is set. Without it,
lines are not wrapped. Colour follows the terminal: none when the output is redirected, `NO_COLOR` is set
and not empty, or `TERM=dumb`.
