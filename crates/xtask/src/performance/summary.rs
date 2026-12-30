use std::{
    collections::{BTreeMap, HashMap},
    fs::File,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Deserializer as _, de};
use serde_json::{Map, Value, json};

use super::decode_error;
use crate::error::{Result, XtaskError};

#[derive(Deserialize)]
struct Event {
    ph: String,
    tid: Option<u64>,
    ts: Option<f64>,
    name: String,
    cat: Option<String>,
    args: Option<Map<String, Value>>,
}

impl Event {
    fn arg(&self, key: &str) -> Option<&str> {
        self.args
            .as_ref()?
            .get(key)?
            .as_str()
            .map(|v| v.trim_matches('"'))
    }

    fn measurement(&self) -> Option<String> {
        match self.name.as_str() {
            "draw"
                if self
                    .cat
                    .as_deref()
                    .is_some_and(|cat| cat.starts_with("gpui")) =>
            {
                Some("draw".into())
            }
            "home.render"
            | "composer.render"
            | "sidebar.render"
            | "titlebar.render"
            | "composer.attach.render"
            | "sidebar.footer.render" => Some(self.name.clone()),
            "ui.prepaint" if self.arg("region") == Some("home") => Some("home.prepaint".into()),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
struct Span {
    start: f64,
    duration: f64,
}

#[derive(Default)]
struct Timeline {
    // Untracked spans still occupy a slot, so nested exits pair on each thread.
    open: HashMap<u64, Vec<Option<(String, f64)>>>,
    completed: BTreeMap<String, Vec<Span>>,
    rpc: Vec<(String, f64)>,
}

impl Timeline {
    fn visit(&mut self, event: Event) {
        let (Some(thread), Some(timestamp)) = (event.tid, event.ts) else {
            return;
        };
        if event.ph == "B" {
            if event.name == "rpc.deliver_event"
                && let Some(kind) = event.arg("kind")
            {
                self.rpc.push((kind.to_owned(), timestamp));
            }
            self.open
                .entry(thread)
                .or_default()
                .push(event.measurement().map(|name| (name, timestamp)));
        } else if event.ph == "E"
            && let Some(Some((name, start))) = self.open.entry(thread).or_default().pop()
        {
            self.completed.entry(name).or_default().push(Span {
                start,
                duration: timestamp - start,
            });
        }
    }

    fn read(path: &Path) -> Result<Self> {
        struct TraceReader;
        impl<'de> de::Visitor<'de> for TraceReader {
            type Value = Timeline;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a Gupi trace event array")
            }

            fn visit_seq<A: de::SeqAccess<'de>>(
                self,
                mut sequence: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                let mut timeline = Timeline::default();
                while let Some(event) = sequence.next_element()? {
                    timeline.visit(event);
                }
                Ok(timeline)
            }
        }
        let mut parser = serde_json::Deserializer::from_reader(BufReader::new(File::open(path)?));
        let trace = (&mut parser)
            .deserialize_seq(TraceReader)
            .map_err(decode_error)?;
        parser.end().map_err(decode_error)?;
        Ok(trace)
    }

    fn boundary(&self, kind: &str) -> Result<f64> {
        let mut matches = self.rpc.iter().filter(|(name, _)| name == kind);
        match (matches.next(), matches.next()) {
            (Some((_, timestamp)), None) => Ok(*timestamp),
            _ => Err(XtaskError::msg(format!(
                "Expected exactly one {kind} event"
            ))),
        }
    }

    fn metrics(&self, window: Window) -> Metrics {
        let spans = |name: &str| {
            self.completed
                .get(name)
                .into_iter()
                .flatten()
                .filter(move |span| window.contains(span.start))
        };
        let total = |name| spans(name).map(|span| span.duration).sum::<f64>();
        let mut draws: Vec<_> = spans("draw").map(|span| span.duration / 1000.).collect();
        draws.sort_unstable_by(f64::total_cmp);

        let mut metrics = BTreeMap::from([
            ("seconds", Some((window.end - window.start) / 1_000_000.)),
            ("draws", Some(draws.len() as f64)),
            ("draw_ms_median", median(&draws)),
            ("draw_ms_p95", percentile_95(&draws)),
            (
                "home_prepaint_draw_percent",
                ratio(total("home.prepaint"), total("draw")),
            ),
            (
                "composer_home_render_percent",
                ratio(total("composer.render"), total("home.render")),
            ),
        ]);
        for name in [
            "home.render",
            "composer.render",
            "sidebar.render",
            "titlebar.render",
            "composer.attach.render",
            "sidebar.footer.render",
        ] {
            metrics.insert(name, Some(spans(name).count() as f64));
        }
        metrics
    }
}

#[derive(Clone, Copy)]
struct Window {
    start: f64,
    end: f64,
}

impl Window {
    fn contains(self, timestamp: f64) -> bool {
        self.start <= timestamp && timestamp < self.end
    }
}

type Metrics = BTreeMap<&'static str, Option<f64>>;

fn ratio(top: f64, bottom: f64) -> Option<f64> {
    if bottom > 0. {
        Some(top * 100. / bottom)
    } else {
        None
    }
}

fn median(sorted: &[f64]) -> Option<f64> {
    let upper = *sorted.get(sorted.len() / 2)?;
    let lower = sorted[(sorted.len() - 1) / 2];
    Some((lower + upper) / 2.)
}

fn percentile_95(sorted: &[f64]) -> Option<f64> {
    let rank = (sorted.len() as f64 * 0.95).ceil() as usize;
    rank.checked_sub(1).map(|index| sorted[index])
}

#[derive(Deserialize)]
struct Mark {
    wall_ns: u64,
    origin_ns: Option<u64>,
    #[serde(alias = "user_ns")]
    user_ticks: Option<u64>,
    #[serde(alias = "system_ns")]
    system_ticks: Option<u64>,
    timebase_numer: Option<u32>,
    timebase_denom: Option<u32>,
}

fn marks(path: &Path) -> Result<Vec<Mark>> {
    BufReader::new(File::open(path)?)
        .lines()
        .map(|line| serde_json::from_str(&line?).map_err(decode_error))
        .collect()
}

fn legacy_timebase() -> Option<(u32, u32)> {
    #[cfg(target_os = "macos")]
    return super::record::timebase().ok();
    #[cfg(not(target_os = "macos"))]
    None
}

fn cpu_percent(samples: &[Mark], start: f64, end: f64) -> Option<f64> {
    let cpu = |sample: &Mark| sample.user_ticks.zip(sample.system_ticks);
    let first = samples
        .iter()
        .rev()
        .find(|sample| sample.wall_ns as f64 <= start && cpu(sample).is_some())?;
    let last = samples
        .iter()
        .find(|sample| sample.wall_ns as f64 >= end && cpu(sample).is_some())?;
    let (numer, denom) = samples
        .iter()
        .find_map(|sample| sample.timebase_numer.zip(sample.timebase_denom))
        .or_else(legacy_timebase)?;
    let ((u0, s0), (u1, s1)) = (cpu(first)?, cpu(last)?);
    let ticks = (u1 + s1).checked_sub(u0 + s0)?;
    ratio(
        ticks as f64 * f64::from(numer) / f64::from(denom),
        last.wall_ns.checked_sub(first.wall_ns)? as f64,
    )
}

#[derive(serde::Serialize)]
struct Run {
    run: PathBuf,
    stream: Metrics,
    stream_rpc: BTreeMap<String, usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scroll: Option<Metrics>,
}

fn analyze(directory: &Path, scroll_ms: Option<u64>) -> Result<Run> {
    let timeline = Timeline::read(&directory.join("trace.json"))?;
    let samples = marks(&directory.join("cpu.jsonl"))?;
    let origin = samples
        .iter()
        .find_map(|mark| mark.origin_ns)
        .ok_or_else(|| XtaskError::msg("Missing trace creation timestamp"))?
        as f64;
    let stream = Window {
        start: timeline.boundary("agent_start")?,
        end: timeline.boundary("agent_end")?,
    };
    if stream.end <= stream.start {
        return Err(XtaskError::msg("Invalid streaming interval"));
    }
    let metrics = |window: Window| {
        let mut result = timeline.metrics(window);
        result.insert(
            "cpu_percent_of_one_core",
            cpu_percent(
                &samples,
                origin + window.start * 1000.,
                origin + window.end * 1000.,
            ),
        );
        result
    };
    let mut stream_rpc = BTreeMap::new();
    for (kind, timestamp) in &timeline.rpc {
        if stream.start <= *timestamp && *timestamp <= stream.end {
            *stream_rpc.entry(kind.clone()).or_default() += 1;
        }
    }
    let scroll = directory.join("scroll.jsonl");
    let scroll = if scroll.is_file() {
        let marks = marks(&scroll)?;
        let [start, end] = marks.as_slice() else {
            return Err(XtaskError::msg("Expected two scroll timestamps"));
        };
        let start = (start.wall_ns as f64 - origin) / 1000.;
        let end = scroll_ms
            .map(|ms| start + ms as f64 * 1000.)
            .unwrap_or((end.wall_ns as f64 - origin) / 1000.);
        if start < stream.end || end <= start {
            return Err(XtaskError::msg("Scroll must follow the streaming interval"));
        }
        Some(metrics(Window { start, end }))
    } else {
        None
    };
    Ok(Run {
        run: directory.to_path_buf(),
        stream: metrics(stream),
        stream_rpc,
        scroll,
    })
}

fn aggregate<'a>(runs: impl Iterator<Item = &'a Metrics>) -> Value {
    let mut values: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut count = 0;
    for run in runs {
        count += 1;
        for (&metric, value) in run {
            if let Some(value) = value {
                values.entry(metric).or_default().push(*value);
            }
        }
    }
    let stats: BTreeMap<_, _> = values
        .into_iter()
        .filter(|(_, series)| series.len() == count)
        .map(|(metric, series)| {
            let n = series.len() as f64;
            let mean = series.iter().sum::<f64>() / n;
            let variance =
                series.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.).max(1.);
            (
                metric,
                json!({
                    "mean": mean,
                    "sample_stddev": variance.sqrt(),
                    "min": series.iter().copied().reduce(f64::min),
                    "max": series.iter().copied().reduce(f64::max),
                }),
            )
        })
        .collect();
    json!(stats)
}

pub(super) fn run(paths: &[PathBuf], scroll_ms: Option<u64>) -> Result<()> {
    let runs = paths
        .iter()
        .map(|path| analyze(path, scroll_ms))
        .collect::<Result<Vec<_>>>()?;
    let mut totals = json!({"stream": aggregate(runs.iter().map(|run| &run.stream))});
    if runs.iter().all(|run| run.scroll.is_some()) {
        totals["scroll"] = aggregate(runs.iter().filter_map(|run| run.scroll.as_ref()));
    }
    let mut stdout = std::io::stdout().lock();
    serde_json::to_writer_pretty(&mut stdout, &json!({"runs": runs, "aggregate": totals}))
        .map_err(decode_error)?;
    writeln!(stdout)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_recorded_draws_and_cpu_in_each_phase() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path();
        let event = |phase, ts, name, cat, args| json!({"ph":phase, "ts":ts, "tid":0, "name":name, "cat":cat, "args":args});
        let mut trace = Vec::new();
        let mut span = |name, cat, start, end, args: Value| {
            trace.push(event("B", start, name, cat, args.clone()));
            trace.push(event("E", end, name, cat, args));
        };
        span(
            "rpc.deliver_event",
            "gupi::performance",
            1000,
            1001,
            json!({"kind":"\"agent_start\""}),
        );
        span("draw", "gpui::window", 1001, 4001, Value::Null);
        span("draw", "gpui::window", 5000, 6000, Value::Null);
        span(
            "rpc.deliver_event",
            "gupi::performance",
            10_000,
            10_001,
            json!({"kind":"\"agent_end\""}),
        );
        span("draw", "gpui::window", 12_000, 13_000, Value::Null);
        std::fs::write(path.join("trace.json"), serde_json::to_vec(&trace).unwrap()).unwrap();
        let mut cpu = File::create(path.join("cpu.jsonl")).unwrap();
        for mark in [
            json!({"wall_ns":1, "origin_ns":0, "timebase_numer":1, "timebase_denom":1}),
            json!({"wall_ns":1_000_000, "user_ticks":0, "system_ticks":0}),
            json!({"wall_ns":10_000_000, "user_ticks":1_800_000, "system_ticks":0}),
            json!({"wall_ns":11_000_000, "user_ticks":2_000_000, "system_ticks":0}),
            json!({"wall_ns":16_000_000, "user_ticks":3_000_000, "system_ticks":0}),
        ] {
            writeln!(cpu, "{mark}").unwrap();
        }
        std::fs::write(
            path.join("scroll.jsonl"),
            "{\"wall_ns\":11000000}\n{\"wall_ns\":16000000}\n",
        )
        .unwrap();
        let run = analyze(path, None).unwrap();
        assert_eq!(run.stream["draws"], Some(2.));
        assert_eq!(run.stream["draw_ms_median"], Some(2.));
        assert_eq!(run.stream["draw_ms_p95"], Some(3.));
        assert_eq!(run.stream["cpu_percent_of_one_core"], Some(20.));
        assert_eq!(run.stream_rpc["agent_end"], 1);
        let scroll = run.scroll.unwrap();
        assert_eq!(scroll["draws"], Some(1.));
        assert_eq!(scroll["cpu_percent_of_one_core"], Some(20.));
    }
}
