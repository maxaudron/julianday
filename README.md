![](https://img.shields.io/badge/git-repo-cba6f7?logo=git){link="https://git.vapor.systems/julianday.git"}
![](https://img.shields.io/badge/github-repo-blue?logo=github){link="https://github.com/maxaudron/julianday"}
![](https://img.shields.io/badge/gitlab-repo-orange?logo=gitlab){link="https://gitlab.com/audron/julianday"}
![](https://img.shields.io/badge/codeberg-repo-violet?logo=codeberg){link="https://codeberg.org/maxaudron/julianday"}
[![crates.io](https://img.shields.io/crates/v/julianday.svg)](https://crates.io/crates/julianday)
[![docs.rs](https://docs.rs/julianday/badge.svg)](https://docs.rs/julianday)

Julian day is the continuous count of days since the beginning of the Julian Period.

This crate implements a method to convert a JulianDay to and from [`chrono::NaiveDate`] and
[`jiff::civil::DateTime`].

```


## JulianDay (JD)

```rust
use julianday::JulianDay;
use chrono::NaiveDate;

let naivedate = NaiveDate::from_ymd(2020, 2, 18);
let julianday = JulianDay::from(naivedate);

let date = julianday.to_date();
```

```rust
use julianday::JulianDay;
use jiff::civil::Date;

let naivedate = Date::default().with().year(2020).month(2).day(18).build().unwrap();
let julianday = JulianDay::from(naivedate);

let date = julianday.to_date();
```


## Modified Julian Day (`MJD`)
Modified Julian Days are translated Julian Days, starting on November 17 1858 at midnight

```rust
use chrono::NaiveDate;
use julianday::{JulianDay, ModifiedJulianDay};

let date = NaiveDate::from_ymd(1858, 11, 17);
let mjd = ModifiedJulianDay::from(date);
assert_eq!(mjd, ModifiedJulianDay::new(0));
let jd : JulianDay = mjd.into();
assert_eq!(jd, JulianDay::new(2400001));
```

```rust
use jiff::civil::Date;
use julianday::{JulianDay, ModifiedJulianDay};

let date = Date::default().with().year(1858).month(11).day(17).build().unwrap();
let mjd = ModifiedJulianDay::from(date);
assert_eq!(mjd, ModifiedJulianDay::new(0));
let jd : JulianDay = mjd.into();
assert_eq!(jd, JulianDay::new(2400001));
```
