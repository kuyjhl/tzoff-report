pub const SECS_PER_DAY: i64 = 86_400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DstRule {
    None,
    European,
    UnitedStates,
}

#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub name: &'static str,
    pub std_offset: i32,
    pub dst_offset: i32,
    pub std_abbrev: &'static str,
    pub dst_abbrev: &'static str,
    pub rule: DstRule,
}

pub const ZONES: &[Zone] = &[
    Zone { name: "UTC", std_offset: 0, dst_offset: 0, std_abbrev: "UTC", dst_abbrev: "UTC", rule: DstRule::None },
    Zone { name: "Europe/Berlin", std_offset: 3600, dst_offset: 7200, std_abbrev: "CET", dst_abbrev: "CEST", rule: DstRule::European },
    Zone { name: "Europe/London", std_offset: 0, dst_offset: 3600, std_abbrev: "GMT", dst_abbrev: "BST", rule: DstRule::European },
    Zone { name: "America/New_York", std_offset: -18_000, dst_offset: -14_400, std_abbrev: "EST", dst_abbrev: "EDT", rule: DstRule::UnitedStates },
    Zone { name: "Asia/Tokyo", std_offset: 32_400, dst_offset: 32_400, std_abbrev: "JST", dst_abbrev: "JST", rule: DstRule::None },
];

pub fn lookup(name: &str) -> Option<&'static Zone> {
    ZONES.iter().find(|zone| zone.name == name)
}

pub fn offset_at(zone: &Zone, instant: i64) -> (i32, &'static str, bool) {
    let is_dst = match zone.rule {
        DstRule::None => false,
        DstRule::European => in_european_dst(instant),
        DstRule::UnitedStates => in_us_dst(instant),
    };
    if is_dst {
        (zone.dst_offset, zone.dst_abbrev, true)
    } else {
        (zone.std_offset, zone.std_abbrev, false)
    }
}

fn in_european_dst(instant: i64) -> bool {
    let (year, _, _) = civil_from_days(instant.div_euclid(SECS_PER_DAY));
    let start = timestamp_of_day(year, 3, last_sunday(year, 3), 1, 0, 0);
    let end = timestamp_of_day(year, 10, last_sunday(year, 10), 1, 0, 0);
    instant >= start && instant < end
}

fn in_us_dst(instant: i64) -> bool {
    let (year, _, _) = civil_from_days(instant.div_euclid(SECS_PER_DAY));
    let start = timestamp_of_day(year, 3, nth_sunday(year, 3, 2), 7, 0, 0);
    let end = timestamp_of_day(year, 11, nth_sunday(year, 11, 1), 6, 0, 0);
    instant >= start && instant < end
}

pub fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = (if month <= 2 { year - 1 } else { year }) as i64;
    let era = (if y >= 0 { y } else { y - 399 }) / 400;
    let yoe = y - era * 400;
    let mp = (month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = (if z >= 0 { z } else { z - 146_096 }) / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    (year as i32, month as u32, day as u32)
}

fn weekday(days: i64) -> i64 {
    (days + 4).rem_euclid(7)
}

fn nth_sunday(year: i32, month: u32, nth: u32) -> u32 {
    let first = days_from_civil(year, month, 1);
    let first_wd = weekday(first);
    1 + ((7 - first_wd) % 7) as u32 + (nth - 1) * 7
}

fn last_sunday(year: i32, month: u32) -> u32 {
    let last = days_in_month(year, month);
    let days = days_from_civil(year, month, last);
    last - weekday(days) as u32
}

fn timestamp_of_day(year: i32, month: u32, day: u32, hour: i64, minute: i64, second: i64) -> i64 {
    days_from_civil(year, month, day) * SECS_PER_DAY + hour * 3600 + minute * 60 + second
}
