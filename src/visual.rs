//! `barrierlab visual <screenshot.png> <boxes.json>`: the `visual-audit` rules
//! over a screenshot and layout boxes captured elsewhere (this tool has no
//! browser). Optional baseline comparison and evidence images.
//!
//! The boxes file is the JSON of the barrierlab collector (`visual_audit::VisualCapture`).

use crate::{FailOn, exit_code, output, score};
use a11y_dom::Rect;
use a11y_report::{Report, RuleRun};
use pixel_diff::{RgbaImage, png_codec};
use visual_audit::{
    BaselinePolicy, Locale, VisualCapture, VisualSnapshot, baseline_report_in, compare_baseline,
    css_to_device_rect,
};
use visual_evidence::{
    Annotation, EvidenceItem, EvidenceManifest, RgbaColor, crop_with_padding, encode_png,
    render_overlay,
};

struct Args {
    screenshot: String,
    boxes: String,
    baseline: Option<String>,
    evidence_dir: Option<String>,
    json: bool,
    fail_on: FailOn,
    scoring: score::Options,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Option<Args>, String> {
    let usage = "usage: barrierlab visual <screenshot.png> <boxes.json> [--baseline <png>] [--evidence-dir <dir>] [--json] [--fail-on <fail|review>] [--score <profile>] [--gate] [--gate-policy <file>]";
    let mut a = Args {
        screenshot: String::new(),
        boxes: String::new(),
        baseline: None,
        evidence_dir: None,
        json: false,
        fail_on: FailOn::Fail,
        scoring: score::Options::default(),
    };
    let mut positional = Vec::new();
    while let Some(arg) = args.next() {
        if a.scoring.take(&arg, &mut args)? {
            continue;
        }
        match arg.as_str() {
            "--json" => a.json = true,
            "--baseline" => a.baseline = Some(args.next().ok_or("--baseline needs a value")?),
            "--evidence-dir" => {
                a.evidence_dir = Some(args.next().ok_or("--evidence-dir needs a value")?)
            }
            "--fail-on" => a.fail_on = crate::fail_on(&mut args)?,
            "-h" | "--help" => {
                println!("{usage}");
                return Ok(None);
            }
            _ => positional.push(arg),
        }
    }
    let [screenshot, boxes] = <[String; 2]>::try_from(positional).map_err(|_| usage)?;
    a.screenshot = screenshot;
    a.boxes = boxes;
    Ok(Some(a))
}

fn load_png(path: &str) -> Result<RgbaImage, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    png_codec::decode_png(&bytes).map_err(|e| format!("{path}: {e}"))
}

pub fn main(args: impl Iterator<Item = String>) -> i32 {
    let args = match parse(args) {
        Ok(Some(a)) => a,
        Ok(None) => return 0,
        Err(e) => {
            eprintln!("barrierlab: {e}");
            return 2;
        }
    };
    match run(&args) {
        Ok(report) => {
            let scoring = args.scoring.evaluate(&report);
            if args.json {
                println!("{}", output::json(&report, scoring.as_ref()));
            } else {
                output::print(&args.screenshot, &report, scoring.as_ref());
            }
            exit_code(&report, args.fail_on, scoring.as_ref())
        }
        Err(e) => {
            eprintln!("barrierlab: {e}");
            2
        }
    }
}

fn run(args: &Args) -> Result<Report, String> {
    let shot = load_png(&args.screenshot)?;
    let text = std::fs::read_to_string(&args.boxes).map_err(|e| format!("{}: {e}", args.boxes))?;
    let capture: VisualCapture =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", args.boxes))?;
    let snapshot = capture.snapshot(Some(shot.as_view()));
    let mut report = visual_audit::run_in(&snapshot, Locale::En);
    if let Some(path) = &args.baseline {
        let base = load_png(path)?;
        let verdict = compare_baseline(
            Some(base.as_view()),
            shot.as_view(),
            &BaselinePolicy::default(),
        )
        .map_err(|e| format!("baseline: {e}"))?;
        let extra = baseline_report_in(&verdict, Locale::En);
        report.extend(extra.findings);
        for r in extra.rule_runs {
            report.record(r);
        }
    } else {
        report.record(RuleRun::not_run(
            "visual/regression",
            a11y_report::NotRun::CapabilityMissing,
        ));
    }
    let report = report.finish();
    if let Some(dir) = &args.evidence_dir {
        write_evidence(dir, &args.screenshot, &report, &snapshot, &shot)?;
    }
    Ok(report)
}

/// One crop per finding that points at a box, one overlay with all of them,
/// and `manifest.json` tying finding ids to crop hashes.
fn write_evidence(
    dir: &str,
    source: &str,
    report: &Report,
    snapshot: &VisualSnapshot<'_>,
    shot: &RgbaImage,
) -> Result<(), String> {
    let io = |e: std::io::Error| format!("{dir}: {e}");
    std::fs::create_dir_all(dir).map_err(io)?;
    let mut manifest = EvidenceManifest::from_screenshot(shot.as_view());
    manifest.source_url = Some(source.to_string());
    let mut annotations = Vec::new();
    for finding in &report.findings {
        let Some(node) = &finding.location.node else {
            continue;
        };
        let Some(b) = snapshot.boxes.iter().find(|b| &b.node_id == node) else {
            continue;
        };
        let Some(region) = css_to_device_rect(
            offset(b.rect, snapshot.viewport),
            snapshot.device_pixel_ratio,
            shot.width,
            shot.height,
        ) else {
            continue;
        };
        let n = annotations.len() as u32 + 1;
        let crop = crop_with_padding(shot.as_view(), region, 16)
            .map_err(|e| format!("evidence for {node}: {e}"))?;
        let png = encode_png(crop.image.as_view()).map_err(|e| e.to_string())?;
        std::fs::write(format!("{dir}/crop-{n}.png"), &png).map_err(io)?;
        let mut item = EvidenceItem::new(finding.id().as_str(), region);
        item.crop_sha256 = Some(visual_evidence::sha256_hex(&png));
        item.note = Some(finding.rule_id.clone());
        manifest.items.push(item);
        annotations.push(Annotation {
            rect: region,
            stroke: RgbaColor::rgb(255, 0, 0),
            stroke_width: 2,
            fill: None,
            badge_index: Some(n),
        });
    }
    let overlay = encode_png(render_overlay(shot.as_view(), &annotations).as_view())
        .map_err(|e| e.to_string())?;
    std::fs::write(format!("{dir}/overlay.png"), overlay).map_err(io)?;
    std::fs::write(
        format!("{dir}/manifest.json"),
        manifest.to_json().map_err(|e| e.to_string())?,
    )
    .map_err(io)?;
    Ok(())
}

/// Boxes share the viewport's coordinate system; the screenshot starts at the
/// viewport origin.
fn offset(r: Rect, viewport: Rect) -> Rect {
    Rect {
        x: r.x - viewport.x,
        y: r.y - viewport.y,
        ..r
    }
}
