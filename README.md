# moment-guru

**Moment.js-style date handling for Rust** — construction from unix milliseconds, add/subtract of days/months/years with day clamping, diffs, token formatting (YYYY/MM/DD/HH/mm/ss), unix conversions and start-of units over the proleptic Gregorian calendar (Howard Hinnant's civil algorithms). Zero dependencies.

## Install

```toml
[dependencies]
moment-guru = "0.1"
```

## Use

```rust,ignore
use moment_guru::Moment;

let moment = Moment::from_utc(2023, 5, 10, 15, 42, 0);
assert_eq!(moment.format("YYYY-MM-DD HH:mm"), "2023-05-10 15:42");
assert_eq!(moment.add_days(5).format("YYYY-MM-DD"), "2023-05-15");
```

## What is covered

- **Construction**: unix ms, civil UTC date-time with month wrap and day clamping.
- **Math**: add/subtract days, add months/years with day clamping (Feb 29 to Feb 28), diffs in days/hours, start of day/month/year.
- **Formatting**: YYYY/MM/DD/HH/mm/ss tokens; Display prints YYYY-MM-DD HH:mm:ss.
- **Calendar**: leap years, days in month, days-civil conversion.
