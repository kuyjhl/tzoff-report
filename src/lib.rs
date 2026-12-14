pub mod zones;

use zones::{civil_from_days, days_from_civil, days_in_month, lookup, offset_at, SECS_PER_DAY};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetInfo {
    pub offset_seconds: i32,
    pub abbreviation: &'static str,
    pub is_dst: bool,
}

pub fn supported_zones() -> String {
    zones::ZONES.iter().map(|zone| zone.name).collect::<Vec<_>>().join(", ")
}

pub fn parse_instant(input: &str) -> Result<i64, String> {
    let text = input.trim();
    let (date, time) = text
        .split_once('T')
        .or_else(|| text.split_once('t'))
        .ok_or_else(|| format!("instant must use YYYY-MM-DDTHH:MMZ: {text}"))?;
    let mut date_parts = date.split('-');
    let year = parse_digits(date_parts.next(), 4, "year")? as i32;
    let month = parse_digits(date_parts.next(), 2, "month")?;
    let day = parse_digits(date_parts.next(), 2, "day")?;
    if date_parts.next().is_some() {
        return Err(format!("invalid date: {date}"));
    }
    if !time.ends_with('Z') && !time.ends_with('z') {
        return Err(format!("instant must end with Z: {text}"));
    }
    let time = &time[..time.len() - 1];
    let mut time_parts = time.split(':');
    let hour = parse_digits(time_parts.next(), 2, "hour")?;
    let minute = parse_digits(time_parts.next(), 2, "minute")?;
    let second = match time_parts.next() {
        Some(value) => parse_digits(Some(value), 2, "second")?,
        None => 0,
    };
    if time_parts.next().is_some() {
        return Err(format!("invalid time: {time}"));
    }
    if !(1..=9999).contains(&year) {
        return Err(format!("year out of range: {year}"));
    }
    if !(1..=12).contains(&month) {
        return Err(format!("month out of range: {month}"));
    }
    let max_day = days_in_month(year, month);
    if day < 1 || day > max_day {
        return Err(format!("day out of range for {year}-{month:02}: {day}"));
    }
    if hour > 23 || minute > 59 || second > 59 {
        return Err(format!("time out of range: {hour:02}:{minute:02}:{second:02}"));
    }
    let days = days_from_civil(year, month, day);
    Ok(days * SECS_PER_DAY + hour as i64 * 3600 + minute as i64 * 60 + second as i64)
}

fn parse_digits(input: Option<&str>, width: usize, label: &str) -> Result<u32, String> {
    let value = input.ok_or_else(|| format!("missing {label}"))?;
    if value.len() != width || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("invalid {label}: {value}"));
    }
    value.parse::<u32>().map_err(|_| format!("invalid {label}: {value}"))
}

pub fn format_offset(seconds: i32) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let total = seconds.abs();
    format!("{sign}{:02}:{:02}", total / 3600, (total % 3600) / 60)
}

pub fn format_local(instant: i64, offset_seconds: i32) -> String {
    let local = instant + offset_seconds as i64;
    let days = local.div_euclid(SECS_PER_DAY);
    let secs = local.rem_euclid(SECS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    let hour = secs / 3600;
    let minute = (secs % 3600) / 60;
    let second = secs % 60;
    format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}{}",
        format_offset(offset_seconds)
    )
}

pub fn offset_for(name: &str, instant: i64) -> Result<OffsetInfo, String> {
    let zone = lookup(name).ok_or_else(|| format!("unknown zone '{name}'; supported: {}", supported_zones()))?;
    let (offset_seconds, abbreviation, is_dst) = offset_at(zone, instant);
    Ok(OffsetInfo { offset_seconds, abbreviation, is_dst })
}

pub fn describe(name: &str, instant: i64) -> Result<String, String> {
    let info = offset_for(name, instant)?;
    Ok(format!(
        "{name:<16} {:>6}  {:<4}  {}",
        format_offset(info.offset_seconds),
        info.abbreviation,
        format_local(instant, info.offset_seconds)
    ))
}

#[cfg(test)]
mod tests;
