//! Julian day is the continuous count of days since the beginning of the Julian Period.
//! This crate implements a method to convert a JulianDay to and from
//! [`chrono::NaiveDate`](::chrono::NaiveDate) and [`jiff::civil::Date`](::jiff::civil::Date).
//!
//! # Example
//!
//! ```
//! use julianday::JulianDay;
//! use chrono::NaiveDate;
//!
//! let naivedate = NaiveDate::from_ymd(2020, 2, 18);
//! let julianday = JulianDay::from(naivedate);
//!
//! let date = julianday.to_date();
//! ```
//!
//! ```
//! use julianday::JulianDay;
//! use jiff::civil::Date;
//!
//! let naivedate = Date::default().with().year(2020).month(2).day(18).build().unwrap();
//! let julianday = JulianDay::from(naivedate);
//!
//! let date = julianday.to_date();
//! ```
//!
//! Modified Julian Days are translated Julian Days, starting on November 17 1858 at midnight
//!
//! # Example
//! ```
//! use chrono::NaiveDate;
//! use julianday::{JulianDay, ModifiedJulianDay};
//!
//! let date = NaiveDate::from_ymd(1858, 11, 17);
//! let mjd = ModifiedJulianDay::from(date);
//! assert_eq!(mjd, ModifiedJulianDay::new(0));
//! let jd : JulianDay = mjd.into();
//! assert_eq!(jd, JulianDay::new(2400001));
//! ```
//!
//! ```
//! use jiff::civil::Date;
//! use julianday::{JulianDay, ModifiedJulianDay};
//!
//! let date = Date::default().with().year(1858).month(11).day(17).build().unwrap();
//! let mjd = ModifiedJulianDay::from(date);
//! assert_eq!(mjd, ModifiedJulianDay::new(0));
//! let jd : JulianDay = mjd.into();
//! assert_eq!(jd, JulianDay::new(2400001));
//! ```

use std::convert::From;

#[cfg(feature = "chrono")]
mod chrono;

#[cfg(feature = "jiff")]
mod jiff;

#[derive(Clone, Debug, PartialEq)]
pub struct JulianDay(i32);

impl From<i32> for JulianDay {
    fn from(date: i32) -> Self {
        JulianDay::new(date)
    }
}

impl From<JulianDay> for i32 {
    fn from(val: JulianDay) -> Self {
        val.inner()
    }
}

impl From<JulianDay> for ModifiedJulianDay {
    fn from(val: JulianDay) -> Self {
        ModifiedJulianDay(val.inner() - 2400001)
    }
}

impl JulianDay {
    /// Construct a new JulianDay
    pub fn new(day: i32) -> Self {
        JulianDay(day)
    }

    /// Get the value of JulianDay as i32
    pub fn inner(self) -> i32 {
        let JulianDay(day) = self;
        day
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModifiedJulianDay(i32);

impl From<i32> for ModifiedJulianDay {
    fn from(date: i32) -> Self {
        ModifiedJulianDay::new(date)
    }
}

impl From<ModifiedJulianDay> for i32 {
    fn from(val: ModifiedJulianDay) -> Self {
        val.inner()
    }
}

impl From<ModifiedJulianDay> for JulianDay {
    fn from(val: ModifiedJulianDay) -> Self {
        JulianDay(val.inner() + 2400001)
    }
}

impl ModifiedJulianDay {
    pub fn new(day: i32) -> Self {
        ModifiedJulianDay(day)
    }

    pub fn inner(self) -> i32 {
        let ModifiedJulianDay(day) = self;
        day
    }
}

#[cfg(test)]
mod tests {
    use crate::{JulianDay, ModifiedJulianDay};

    #[test]
    fn test_casts() {
        let jd = JulianDay(2458898);
        let days: i32 = jd.into();
        assert_eq!(days, 2458898);

        let mjd = ModifiedJulianDay(58897);
        let days: i32 = mjd.into();
        assert_eq!(days, 58897);

        let mjd = ModifiedJulianDay(1);
        let jd: JulianDay = mjd.into();
        assert_eq!(jd, JulianDay::new(2400002));

        let jd = JulianDay(2400010);
        let mjd: ModifiedJulianDay = jd.into();
        assert_eq!(mjd, ModifiedJulianDay::new(9));

        let days: i32 = 2458898;
        let jd: JulianDay = days.into();
        assert_eq!(jd, JulianDay(2458898));

        let days: i32 = 2458898;
        let mjd: ModifiedJulianDay = days.into();
        assert_eq!(mjd, ModifiedJulianDay(2458898));
    }
}
