//! Python bindings for `logscope`.
//!
//! Everything interesting already lives in the `logscope` crate from
//! project 2. This file only translates between Rust and Python types.

use std::fs::File;
use std::io::BufReader;

use logscope::stats::Summary;
use logscope::{Stats, parse_line as rs_parse_line};
use pyo3::exceptions::PyOSError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

fn summary_to_dict<'py>(py: Python<'py>, s: &Summary) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("lines", s.lines)?;
    d.set_item("parsed", s.parsed)?;
    d.set_item("malformed", s.malformed)?;
    d.set_item("bytes", s.bytes)?;

    let status = PyDict::new(py);
    status.set_item("info", s.status.info)?;
    status.set_item("success", s.status.success)?;
    status.set_item("redirect", s.status.redirect)?;
    status.set_item("client_error", s.status.client_error)?;
    status.set_item("server_error", s.status.server_error)?;
    d.set_item("status", status)?;

    // Vec<(String, u64)> becomes list[tuple[str, int]] automatically.
    d.set_item("top_paths", s.top_paths.clone())?;
    d.set_item("top_ips", s.top_ips.clone())?;
    d.set_item("unique_ips", s.unique_ips)?;

    match &s.latency {
        Some(l) => {
            let lat = PyDict::new(py);
            lat.set_item("p50", l.p50)?;
            lat.set_item("p95", l.p95)?;
            lat.set_item("p99", l.p99)?;
            lat.set_item("max", l.max)?;
            d.set_item("latency", lat)?;
        }
        None => d.set_item("latency", py.None())?,
    }
    match s.busiest_hour {
        Some((hour, n)) => d.set_item("busiest_hour", vec![u64::from(hour), n])?,
        None => d.set_item("busiest_hour", py.None())?,
    }
    Ok(d)
}

/// parse_line(line: str) -> dict | None
///
/// Parse one combined-format log line.
#[pyfunction]
fn parse_line<'py>(py: Python<'py>, line: &str) -> PyResult<Option<Bound<'py, PyDict>>> {
    let Some(e) = rs_parse_line(line) else { return Ok(None) };
    let d = PyDict::new(py);
    d.set_item("ip", e.ip)?;
    d.set_item("hour", e.hour)?;
    d.set_item("method", e.method)?;
    d.set_item("path", e.path)?;
    d.set_item("status", e.status)?;
    d.set_item("bytes", e.bytes)?;
    d.set_item("latency_ms", e.latency_ms)?;
    Ok(Some(d))
}

/// analyze_file(path: str, top: int = 5) -> dict
///
/// Stream a log file and return the same summary dict as the pure-Python
/// `logscope.Stats().summary()`. The GIL is released while the file is read,
/// so other Python threads keep running.
#[pyfunction]
#[pyo3(signature = (path, top = 5))]
fn analyze_file<'py>(py: Python<'py>, path: &str, top: usize) -> PyResult<Bound<'py, PyDict>> {
    let path = path.to_owned();
    let summary = py
        .detach(move || -> std::io::Result<Summary> {
            let mut stats = Stats::default();
            stats.read_from(BufReader::with_capacity(1 << 16, File::open(&path)?))?;
            Ok(stats.summary(top))
        })
        .map_err(|e| PyOSError::new_err(e.to_string()))?;
    summary_to_dict(py, &summary)
}

/// A streaming analyser you can feed line by line, e.g. from a socket.
#[pyclass(name = "LogStats")]
#[derive(Default)]
struct PyLogStats {
    inner: Stats,
}

#[pymethods]
impl PyLogStats {
    #[new]
    fn new() -> Self {
        Self::default()
    }

    /// Feed one line.
    fn feed(&mut self, line: &str) {
        self.inner.feed(line.trim_end_matches(['\n', '\r']));
    }

    /// Feed many lines at once. Much faster than calling feed() in a loop,
    /// because it crosses the Python/Rust boundary once instead of per line.
    fn feed_many(&mut self, lines: Vec<String>) {
        for line in lines {
            self.inner.feed(line.trim_end_matches(['\n', '\r']));
        }
    }

    #[getter]
    fn lines(&self) -> u64 {
        self.inner.lines
    }

    #[pyo3(signature = (top = 5))]
    fn summary<'py>(&self, py: Python<'py>, top: usize) -> PyResult<Bound<'py, PyDict>> {
        summary_to_dict(py, &self.inner.summary(top))
    }

    fn __repr__(&self) -> String {
        format!("LogStats(lines={}, malformed={})", self.inner.lines, self.inner.malformed)
    }
}

/// The module definition. Its name must match `[lib] name` in Cargo.toml.
#[pymodule]
fn logscope_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_line, m)?)?;
    m.add_function(wrap_pyfunction!(analyze_file, m)?)?;
    m.add_class::<PyLogStats>()?;
    Ok(())
}
