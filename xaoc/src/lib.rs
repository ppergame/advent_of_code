pub mod auth;
pub mod last_run;
pub mod puzzle;
pub mod runner;

use anyhow::{bail, Context, Result};
use md5::{Digest, Md5};
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, USER_AGENT};
use std::fmt::Display;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn md5(
    s: impl AsRef<[u8]>,
) -> md5::digest::generic_array::GenericArray<u8, md5::digest::typenum::U16> {
    let mut md5 = Md5::new();
    md5.update(s);
    md5.finalize()
}

pub fn client() -> Result<Client> {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, "xaoc by ppergame@gmail.com".parse()?);
    let client = Client::builder().default_headers(headers).build()?;
    Ok(client)
}

/// Serializes xaoc commands that touch the network or the answer cache.
pub fn lock() -> Result<std::os::unix::net::UnixListener> {
    use uds::UnixListenerExt;
    let name = format!("{}_xaoc_lock", whoami::username());
    let addr = uds::UnixSocketAddr::from_abstract(name.as_bytes())?;
    let g = std::os::unix::net::UnixListener::bind_unix_addr(&addr).context("acquire lock")?;
    Ok(g)
}

pub fn setup_dir() -> Result<PathBuf> {
    (|| {
        let path = xdg::BaseDirectories::new()?.create_config_directory("xaoc")?;
        anyhow::Ok(path)
    })()
    .context("setup_dir")
}

/// Write JSON via temp file + rename so readers never see a partial file.
pub fn write_json_atomic(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{}.temp", std::process::id()));
    let temp = path.with_file_name(name);
    {
        let mut f = File::create(&temp)?;
        serde_json::to_writer(&mut f, value)?;
        f.sync_all()?;
    }
    std::fs::rename(temp, path)?;
    Ok(())
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Year(pub u16);

impl Year {
    /// AoC shrank to 12 days starting 2025.
    pub fn days(self) -> u16 {
        if self.0 >= 2025 {
            12
        } else {
            25
        }
    }
}

impl Display for Year {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Day(pub u16);

/// Puzzles unlock at midnight US Eastern (UTC-5, no DST in December).
pub fn unlock_time(year: Year, day: Day) -> SystemTime {
    let days = days_from_civil(year.0 as i64, 12, day.0 as i64);
    UNIX_EPOCH + Duration::from_secs((days * 86400 + 5 * 3600) as u64)
}

// Howard Hinnant's algorithm: days since 1970-01-01 for a proleptic Gregorian date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

impl Display for Day {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Part {
    One,
    Two,
}

impl Part {
    pub fn new(part: u16) -> Result<Self> {
        match part {
            1 => Ok(Part::One),
            2 => Ok(Part::Two),
            _ => bail!("bad part {part}"),
        }
    }
}

impl Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let n = match self {
            Part::One => 1,
            Part::Two => 2,
        };
        write!(f, "{}", n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlock() {
        // 2026-12-02T05:00:00Z
        let t = unlock_time(Year(2026), Day(2));
        assert_eq!(t.duration_since(UNIX_EPOCH).unwrap().as_secs(), 1796187600);
    }
}
