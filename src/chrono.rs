use chrono::{self, Datelike, NaiveDate};

use crate::{JulianDay, ModifiedJulianDay};

impl From<NaiveDate> for JulianDay {
    /// Get a JulianDay from a NaiveDate
    fn from(date: NaiveDate) -> Self {
        let day = date.day();
        let month = date.month();
        let year = date.year() as u32;

        let a = (14 - month) / 12;
        let y = year + 4800 - a;
        let m = month + 12 * a - 3;

        let jd = day + (153 * m + 2) / 5 + y * 365 + y / 4 - y / 100 + y / 400 - 32045;

        JulianDay(jd as i32)
    }
}

impl JulianDay {
    /// Convert a JulianDay to a NaiveDate
    #[deprecated(since = "1.3.0", note = "will be removed in the next release in favor of From<JulianDay> for NaiveDate")]
    pub fn to_date(self) -> NaiveDate {
        self.into()
    }
}

impl From<JulianDay> for NaiveDate {
    fn from(date: JulianDay) -> Self {
        let jd = date.inner();

        let a = jd + 32044;
        let b = (4 * a + 3) / 146097;
        let c = a - (b * 146097) / 4;

        let d = (4 * c + 3) / 1461;
        let e = c - (1461 * d) / 4;
        let m = (5 * e + 2) / 153;

        let day = e - (153 * m + 2) / 5 + 1;
        let month = m + 3 - 12 * (m / 10);
        let year = b * 100 + d - 4800 + m / 10;

        NaiveDate::from_ymd(year, month as u32, day as u32)
    }
}

impl From<NaiveDate> for ModifiedJulianDay {
    /// Get a ModifiedJulianDay from a NaiveDate
    fn from(date: NaiveDate) -> Self {
        let jd: JulianDay = date.into();
        ModifiedJulianDay(jd.inner() - 2400001)
    }
}

impl ModifiedJulianDay {
    #[deprecated(since = "1.3.0", note = "will be removed in the next release in favor of From<ModifiedJulianDay> for NaiveDate")]
    pub fn to_date(self) -> NaiveDate {
        self.into()
    }
}

impl From<ModifiedJulianDay> for NaiveDate {
    fn from(date: ModifiedJulianDay) -> Self {
        let jd = JulianDay(date.inner() + 2400001);
        jd.into()
    }
}

#[cfg(test)]
mod tests {
    use crate::{JulianDay, ModifiedJulianDay};
    use chrono::NaiveDate;

    #[test]
    fn julian_to_naivedate() {
        let jd = JulianDay::new(2458898);
        let naivedate = NaiveDate::from_ymd(2020, 2, 18);
        let date = NaiveDate::from(jd);

        assert_eq!(date, naivedate)
    }

    #[test]
    fn naivedate_to_julian() {
        let jd = JulianDay::new(2458898);
        let naivedate = NaiveDate::from_ymd(2020, 2, 18);
        let date = JulianDay::from(naivedate);

        assert_eq!(date, jd)
    }

    #[test]
    fn mjd_to_naivedate() {
        let mjd = ModifiedJulianDay::new(58897);
        let naivedate = NaiveDate::from_ymd(2020, 2, 18);
        let date = NaiveDate::from(mjd);
        assert_eq!(date, naivedate);
        let mjd = ModifiedJulianDay::new(57005);
        let naivedate = NaiveDate::from_ymd(2014, 12, 14);
        let date = NaiveDate::from(mjd);
        assert_eq!(date, naivedate);
    }

    #[test]
    fn naivedate_to_mjd() {
        let date = NaiveDate::from_ymd(2014, 12, 14);
        let mjd = ModifiedJulianDay::from(date);
        assert_eq!(mjd, ModifiedJulianDay(57005));
        let date = NaiveDate::from_ymd(1858, 11, 17);
        let mjd = ModifiedJulianDay::from(date);
        assert_eq!(mjd, ModifiedJulianDay(0));
        let date = NaiveDate::from_ymd(1858, 11, 18);
        let mjd = ModifiedJulianDay::from(date);
        assert_eq!(mjd, ModifiedJulianDay(1));
        let date = NaiveDate::from_ymd(1858, 11, 16);
        let mjd = ModifiedJulianDay::from(date);
        assert_eq!(mjd, ModifiedJulianDay(-1));
    }
}
