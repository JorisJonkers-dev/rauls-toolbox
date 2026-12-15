# nvbase-time

UTC time as whole seconds, with no time zone database.

- `Clock`: the time now, as a parameter. `SystemClock` reads the system clock, `EnvClock` reads a variable of whole
  seconds first (the test seam `NVMOD_NOW` of the nvmod crates), `FixedClock` is the fake for tests of other crates.
- `civil`: days and seconds since the epoch from a date and back, the compact id form `20231114T221320Z`
  (`format_utc`, `parse_utc`), and `day_of`. Pure functions; the date arithmetic is checked against a plain
  year-by-year count in the property tests.

Only `src/system.rs` reads the system clock and the environment. No game knowledge.
