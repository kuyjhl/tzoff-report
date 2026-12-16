# tzoff-report

`tzoff` reports the UTC offset for a small, curated set of named time zones at a supplied UTC instant. The implementation is a teaching-scale model of civil time rather than a replacement for the IANA time zone database.

## Usage

cargo run -- Europe/Berlin --at 2024-03-31T01:30Z

Output:

Europe/Berlin    +02:00  CEST  2024-03-31T03:30:00+02:00

Multiple zones:

cargo run -- UTC Europe/Berlin America/New_York --at 2024-11-03T05:30Z

## Behaviour

- Accepts `YYYY-MM-DDTHH:MMZ` and `YYYY-MM-DDTHH:MM:SSZ`.
- Requires `--at`; no implicit clock read.
- Prints offset, abbreviation, and local civil time.
- Supports UTC, Europe/Berlin, Europe/London, America/New_York, Asia/Tokyo.
- Applies European and United States DST rules for the modelled zones.
- Rejects unknown zone names and malformed instants with a non-zero exit code.

## Edge cases

- The March and October European transitions are evaluated at 01:00 UTC.
- The United States transitions are evaluated at 07:00 UTC and 06:00 UTC.
- `Asia/Tokyo` is fixed at +09:00.
- Leap seconds are not modelled.
- Historical offsets before 1970 are outside scope.

## Limits

This is not a complete tzdb reader. It does not load system zoneinfo, handle political boundary changes, or support arbitrary zones. The fixed table keeps the example auditable.

## Tests

cargo test

## License

MIT. See LICENSE.
