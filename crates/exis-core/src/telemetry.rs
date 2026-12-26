use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// MacBook battery health metrics (returns `Metric::Unsupported` on desktop Macs such as Mac mini / Studio).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatteryHealth {
    pub cycle_count: u32,
    pub max_capacity_pct: f64,
    pub current_charge_pct: u8,
    pub is_charging: bool,
    pub external_connected: bool,
    pub adapter_watts: Option<u32>,
}

/// User-level macOS LaunchAgent (`~/Library/LaunchAgents/*.plist`) entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchAgentItem {
    pub label: String,
    pub plist_path: String,
    pub program: String,
    pub run_at_load: bool,
    pub disabled: bool,
    pub is_exis: bool,
}

/// Bounded 60-sample ring buffer for live Cockpit sparklines (RAM %, GPU %, CPU °C).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TelemetryHistory {
    pub ram_pct: Vec<f64>,
    pub gpu_pct: Vec<f64>,
    pub cpu_temp_c: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct TelemetryRingBuffer {
    cap: usize,
    ram_pct: VecDeque<f64>,
    gpu_pct: VecDeque<f64>,
    cpu_temp_c: VecDeque<f64>,
}

impl TelemetryRingBuffer {
    pub fn new(cap: usize) -> Self {
        let cap = cap.max(2);
        Self {
            cap,
            ram_pct: VecDeque::with_capacity(cap),
            gpu_pct: VecDeque::with_capacity(cap),
            cpu_temp_c: VecDeque::with_capacity(cap),
        }
    }

    pub fn push(&mut self, ram: Option<f64>, gpu: Option<f64>, cpu_temp: Option<f64>) {
        if let Some(v) = ram.filter(|x| x.is_finite()) {
            push_capped(&mut self.ram_pct, v, self.cap);
        }
        if let Some(v) = gpu.filter(|x| x.is_finite()) {
            push_capped(&mut self.gpu_pct, v, self.cap);
        }
        if let Some(v) = cpu_temp.filter(|x| x.is_finite()) {
            push_capped(&mut self.cpu_temp_c, v, self.cap);
        }
    }

    pub fn snapshot(&self) -> TelemetryHistory {
        TelemetryHistory {
            ram_pct: self.ram_pct.iter().copied().collect(),
            gpu_pct: self.gpu_pct.iter().copied().collect(),
            cpu_temp_c: self.cpu_temp_c.iter().copied().collect(),
        }
    }
}

fn push_capped(q: &mut VecDeque<f64>, val: f64, cap: usize) {
    if q.len() >= cap {
        q.pop_front();
    }
    q.push_back((val * 10.0).round() / 10.0);
}

/// Generates SVG `<polyline points="...">` coordinates strictly in pure Rust (zero JS chart libs, zero inline style=).
pub fn build_sparkline_points(
    samples: &[f64],
    width: f64,
    height: f64,
    min_val: f64,
    max_val: f64,
) -> String {
    if samples.is_empty() || width <= 0.0 || height <= 0.0 || max_val <= min_val {
        return String::new();
    }
    let pad_y = 3.0;
    let usable_h = (height - 2.0 * pad_y).max(1.0);
    let span = max_val - min_val;
    let n = samples.len();
    let mut out = String::with_capacity(n * 12);
    for (idx, &v) in samples.iter().enumerate() {
        let x = if n == 1 {
            width
        } else {
            (idx as f64 / (n - 1) as f64) * width
        };
        let norm = ((v - min_val) / span).clamp(0.0, 1.0);
        let y = pad_y + (1.0 - norm) * usable_h;
        if idx > 0 {
            out.push(' ');
        }
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{x:.1},{y:.1}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_buffer_caps_at_60_and_generates_valid_svg_points() {
        let mut rb = TelemetryRingBuffer::new(60);
        for i in 0..80 {
            rb.push(Some(40.0 + (i % 20) as f64), Some(15.0), Some(48.5));
        }
        let snap = rb.snapshot();
        assert_eq!(snap.ram_pct.len(), 60);
        let pts = build_sparkline_points(&snap.ram_pct, 200.0, 36.0, 0.0, 100.0);
        assert!(pts.starts_with("0.0,"));
        assert!(pts.contains("200.0,"));
        assert!(!pts.contains("NaN"));
    }
}
