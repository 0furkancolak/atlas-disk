//! Reads the values of options.

use std::ffi::OsString;

use crate::filetype::FileType;
use crate::plain::Topic;

pub const MAX_COUNT: usize = 100_000;
const UNITS: [&str; 4] = ["K", "M", "G", "T"];

pub fn count(value: Option<OsString>) -> Result<usize, String> {
    let number = text(value, "--count needs a number")?.parse().ok();
    let accepted = number.filter(|count| (1..=MAX_COUNT).contains(count));
    accepted.ok_or_else(|| format!("--count must be a number from 1 to {MAX_COUNT}"))
}

/// A number of bytes, or a number with a unit such as "10M". Units are multiples of 1024.
pub fn size(value: Option<OsString>) -> Result<u64, String> {
    let text = text(value, "--min-size needs a size")?.to_uppercase();
    let number_end = text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len());
    let (number, unit) = text.split_at(number_end);
    let unit = unit.trim_end_matches('B').trim_end_matches('I');
    let power = match UNITS.iter().position(|known| *known == unit) {
        Some(position) => position as u32 + 1,
        None if unit.is_empty() => 0,
        None => return Err(bad_size()),
    };
    let factor = 1024_u64.pow(power);
    number.parse::<u64>().ok().and_then(|number| number.checked_mul(factor)).ok_or_else(bad_size)
}

fn bad_size() -> String {
    "--min-size must look like 500K, 10M or 2G".to_string()
}

pub fn days(option: &str, value: Option<OsString>) -> Result<u32, String> {
    let message = format!("{option} needs a number of days");
    text(value, &message)?.parse().map_err(|_| message)
}

pub fn file_type(value: Option<OsString>) -> Result<FileType, String> {
    let known = FileType::ALL.map(|kind| kind.label().to_lowercase()).join(", ");
    let message = format!("--type must be one of {known}");
    FileType::from_label(&text(value, &message)?).ok_or(message)
}

pub fn topic(value: Option<OsString>) -> Result<Topic, String> {
    let message = "--show must be one of folders, files, old, types, cleanup, duplicates";
    match text(value, message)?.as_str() {
        "folders" => Ok(Topic::Folders),
        "files" => Ok(Topic::Files),
        "old" => Ok(Topic::OldFiles),
        "types" => Ok(Topic::Types),
        "cleanup" => Ok(Topic::Cleanup),
        "duplicates" => Ok(Topic::Duplicates),
        _ => Err(message.to_string()),
    }
}

fn text(value: Option<OsString>, message: &str) -> Result<String, String> {
    value.and_then(|value| value.into_string().ok()).ok_or_else(|| message.to_string())
}

#[cfg(test)]
mod tests;
