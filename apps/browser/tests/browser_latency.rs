//! The repeatable view-latency harness for the 1,000-record corpus.
//!
//! Protocol (TECH-035, NFR-007.002): 1,000 active records, 10 warm-up requests
//! followed by 100 measured sequential requests per target, reporting the
//! server-observed p50 and p95. Timing is taken at the server handler entry
//! point, so loopback client overhead is excluded. The run emits the exact
//! harness command, the corpus definition, and a hardware/OS description with
//! its result. The reference hardware is a release build with LTO and strip on
//! 4 vCPU, 8 GiB RAM, an SSD, and Linux; the release report records the actual
//! host.

// TASK-023: the browser test targets share one helper module; remove this
// allowance once each target carries only the helpers it uses.
#[allow(dead_code)]
mod common;

use std::time::{Duration, Instant};

use common::{MOCK_TYPES, Project, browser, document, formatted};
use papyrus_browser::{Browser, Response};

const SIMPLE_RECORDS: usize = 749;
const GROUP_MEMBERS: usize = 200;
const FORMATTED_RECORDS: usize = 50;
const WARM_UP: usize = 10;
const MEASURED: usize = 100;
const LIMIT: Duration = Duration::from_millis(100);

#[test]
fn should_keep_view_p95_below_100_ms_at_1000_records() {
    let project = corpus();
    let server = browser(&project);
    let simple = measure(&server, "/records/WGT-0001");
    let group = measure(&server, "/records/BND-001");
    let member = measure(&server, "/records/BND-001.100");
    let targets: [(&str, &[Duration]); 3] = [
        ("simple view", &simple),
        ("grouped group view (200 members)", &group),
        ("grouped member view", &member),
    ];
    report(&targets);
    for (label, samples) in targets {
        let p95 = percentile(samples, 0.95);
        assert!(p95 < LIMIT, "{label} p95 {p95:?}");
    }
}

fn report(targets: &[(&str, &[Duration])]) {
    let total = SIMPLE_RECORDS + 1 + GROUP_MEMBERS + FORMATTED_RECORDS;
    println!("harness: {}", harness_command());
    println!(
        "corpus: {total} active records = {SIMPLE_RECORDS} simple widget records + 1 grouped bundle with {GROUP_MEMBERS} members + {FORMATTED_RECORDS} formatted mock records"
    );
    println!("hardware: {}", hardware());
    println!(
        "measurement: server-side Browser::handle entry, {WARM_UP} warm-up and {MEASURED} measured sequential requests per target"
    );
    for (label, samples) in targets {
        println!(
            "{label}: p50 {:?}, p95 {:?}",
            percentile(samples, 0.50),
            percentile(samples, 0.95)
        );
    }
}

fn harness_command() -> &'static str {
    if cfg!(debug_assertions) {
        "cargo test -p papyrus-browser --test browser_latency -- --nocapture"
    } else {
        "cargo test --release -p papyrus-browser --test browser_latency -- --nocapture"
    }
}

fn hardware() -> String {
    format!(
        "host {} {}; {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        cpu()
    )
}

fn cpu() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|text| {
            let model = text.lines().find_map(|line| {
                let value = line.strip_prefix("model name")?.split_once(':')?.1;
                Some(value.trim().to_owned())
            })?;
            let count = text
                .lines()
                .filter(|line| line.starts_with("processor"))
                .count();
            Some(format!("{count} logical CPUs ({model})"))
        })
        .unwrap_or_else(|| "host CPU unavailable".to_owned())
}

fn corpus() -> Project {
    let project = Project::new(&latency_types());
    for number in 1..=SIMPLE_RECORDS {
        let id = format!("WGT-{number:04}");
        project.write(
            &format!("docs/widgets/{id}.md"),
            &document(
                &id,
                &format!("Widget {number}"),
                "active",
                "owner: platform\n",
            ),
        );
    }
    project.write(
        "docs/bundles/BND-001.md",
        &document("BND-001", "Bundle", "active", "owner: platform\n"),
    );
    for number in 1..=GROUP_MEMBERS {
        let id = format!("BND-001.{number}");
        project.write(
            &format!("docs/bundles/{id}.md"),
            &document(
                &id,
                &format!("Member {number}"),
                "active",
                "group: BND-001\nowner: platform\n",
            ),
        );
    }
    for number in 1..=FORMATTED_RECORDS {
        project.write(
            &format!("docs/mockups/MCK-{number:03}.html"),
            &formatted(&format!("Artifact {number}"), "draft"),
        );
    }
    project
}

fn latency_types() -> String {
    format!(
        "  widget:\n    prefix: WGT\n    directory: widgets/\n  bundle:\n    model: grouped-record\n    prefix: BND\n    directory: bundles/\n    group:\n      fields:\n        - key: owner\n          kind: text\n    member:\n      fields:\n        - key: notes\n          heading: Notes\n          kind: multiline\n{MOCK_TYPES}"
    )
}

fn measure(server: &Browser, target: &str) -> Vec<Duration> {
    for _ in 0..WARM_UP {
        assert_ok(&server.handle(target));
    }
    let mut samples = Vec::with_capacity(MEASURED);
    for _ in 0..MEASURED {
        let started = Instant::now();
        let response = server.handle(target);
        let elapsed = started.elapsed();
        assert_ok(&response);
        samples.push(elapsed);
    }
    samples.sort();
    samples
}

fn assert_ok(response: &Response) {
    assert_eq!(
        response.status, 200,
        "unexpected status with body: {}",
        response.body
    );
}

fn percentile(samples: &[Duration], fraction: f64) -> Duration {
    let last = samples.len() - 1;
    let index = (last as f64 * fraction).round() as usize;
    samples[index]
}
