//! The most recent real-input run, written by solution binaries and read by
//! `xaoc submit` so it never has to rerun a slow solution.

use crate::{setup_dir, write_json_atomic, Day, Part, Year};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Serialize, Deserialize)]
pub struct LastRun {
    pub year: u16,
    pub day: u16,
    /// Account whose input was solved.
    pub token_id: u64,
    /// Solution source; answers are stale if it was modified after `started`.
    pub source: PathBuf,
    pub started: SystemTime,
    pub part1: Option<String>,
    pub part2: Option<String>,
}

fn path() -> Result<PathBuf> {
    Ok(setup_dir()?.join("last_run.json"))
}

impl LastRun {
    pub fn new(year: Year, day: Day, token_id: u64, source: PathBuf) -> Self {
        LastRun {
            year: year.0,
            day: day.0,
            token_id,
            source,
            started: SystemTime::now(),
            part1: None,
            part2: None,
        }
    }

    pub fn load() -> Result<Self> {
        let path = path()?;
        let f = std::fs::File::open(&path).with_context(|| format!("read {path:?}"))?;
        Ok(serde_json::from_reader(f)?)
    }

    pub fn save(&self) -> Result<()> {
        write_json_atomic(&path()?, self)
    }

    pub fn answer(&self, part: Part) -> Option<&str> {
        match part {
            Part::One => self.part1.as_deref(),
            Part::Two => self.part2.as_deref(),
        }
    }

    pub fn record(&mut self, part: Part, answer: String) -> Result<()> {
        match part {
            Part::One => self.part1 = Some(answer),
            Part::Two => self.part2 = Some(answer),
        }
        self.save()
    }
}
