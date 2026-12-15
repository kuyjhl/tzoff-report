use super::*;

#[test]
fn parses_minute_precision() {
    assert_eq!(parse_instant("2024-03-31T01:30Z").unwrap(), 1_711_848_600);
}

#[test]
fn parses_seconds_and_epoch() {
    assert_eq!(parse_instant("1970-01-01T00:00:00Z").unwrap(), 0);
    assert_eq!(parse_instant("1970-01-01T00:00:01Z").unwrap(), 1);
}

#[test]
fn rejects_bad_instants() {
    assert!(parse_instant("2024-03-31 01:30Z").is_err());
    assert!(parse_instant("2024-02-30T00:00Z").is_err());
    assert!(parse_instant("2024-03-31T24:00Z").is_err());
    assert!(parse_instant("2024-03-31T01:30").is_err());
}

#[test]
fn formats_offsets() {
    assert_eq!(format_offset(0), "+00:00");
    assert_eq!(format_offset(7200), "+02:00");
    assert_eq!(format_offset(-18000), "-05:00");
}

#[test]
fn berlin_dst_boundary() {
    let before = parse_instant("2024-03-31T00:30Z").unwrap();
    let after = parse_instant("2024-03-31T01:30Z").unwrap();
    assert_eq!(offset_for("Europe/Berlin", before).unwrap().offset_seconds, 3600);
    let info = offset_for("Europe/Berlin", after).unwrap();
    assert_eq!(info.offset_seconds, 7200);
    assert_eq!(info.abbreviation, "CEST");
    assert_eq!(format_local(after, info.offset_seconds), "2024-03-31T03:30:00+02:00");
}

#[test]
fn new_york_fall_back() {
    let before = parse_instant("2024-11-03T05:30Z").unwrap();
    let after = parse_instant("2024-11-03T06:30Z").unwrap();
    assert_eq!(offset_for("America/New_York", before).unwrap().offset_seconds, -14_400);
    assert_eq!(offset_for("America/New_York", after).unwrap().offset_seconds, -18_000);
}

#[test]
fn describe_includes_zone_and_abbreviation() {
    let instant = parse_instant("2024-03-31T01:30Z").unwrap();
    let line = describe("Europe/Berlin", instant).unwrap();
    assert!(line.contains("Europe/Berlin"));
    assert!(line.contains("+02:00"));
    assert!(line.contains("CEST"));
}

#[test]
fn unknown_zone_is_reported() {
    let instant = parse_instant("2024-03-31T01:30Z").unwrap();
    assert!(offset_for("Mars/Olympus", instant).is_err());
}
