use jiff::civil::Date;

use crate::{JulianDay, ModifiedJulianDay};

impl From<Date> for JulianDay {
    /// Get a JulianDay from a NaiveDate
    fn from(date: Date) -> Self {
        let day = date.day() as u32;
        let month = date.month() as u32;
        let year = date.year() as u32;

        let a = (14 - month) / 12;
        let y = year + 4800 - a;
        let m = month + 12 * a - 3;

        let jd = day + (153 * m + 2) / 5 + y * 365 + y / 4 - y / 100 + y / 400 - 32045;

        JulianDay(jd as i32)
    }
}

impl From<JulianDay> for Date {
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

        Date::default()
            .with()
            .year(year as i16)
            .month(month as i8)
            .day(day as i8)
            .build()
            .unwrap()
    }
}

impl From<Date> for ModifiedJulianDay {
    /// Get a ModifiedJulianDay from a NaiveDate
    fn from(date: Date) -> Self {
        let jd: JulianDay = date.into();
        ModifiedJulianDay(jd.inner() - 2400001)
    }
}

impl From<ModifiedJulianDay> for Date {
    fn from(val: ModifiedJulianDay) -> Self {
        let jd = JulianDay(val.inner() + 2400001);
        jd.into()
    }
}

#[cfg(test)]
mod tests {
    use crate::{JulianDay, ModifiedJulianDay};
    use jiff::civil::Date;

    #[test]
    fn julian_to_naivedate() {
        let jd = JulianDay::new(2458898);
        let naivedate = Date::default().with().year(2020).month(2).day(18).build().unwrap();
        let date = Date::from(jd);

        assert_eq!(date, naivedate)
    }

    #[test]
    fn naivedate_to_julian() {
        let jd = JulianDay::new(2458898);
        let naivedate = Date::default().with().year(2020).month(2).day(18).build().unwrap();
        let date = JulianDay::from(naivedate);

        assert_eq!(date, jd)
    }

    #[test]
    fn mjd_to_naivedate() {
        let mjd = ModifiedJulianDay::new(58897);
        let naivedate = Date::default().with().year(2020).month(2).day(18).build().unwrap();
        let date = Date::from(mjd);
        assert_eq!(date, naivedate);
        let mjd = ModifiedJulianDay::new(57005);
        let naivedate = Date::default().with().year(2014).month(12).day(14).build().unwrap();
        let date = Date::from(mjd);
        assert_eq!(date, naivedate);
    }

    #[test]
    fn naivedate_to_mjd() {
        let date = Date::default().with().year(2014).month(12).day(14).build().unwrap();
        let mjd = ModifiedJulianDay::from(date);
        assert_eq!(mjd, ModifiedJulianDay(57005));
        let date = Date::default().with().year(1858).month(11).day(17).build().unwrap();
        let mjd = ModifiedJulianDay::from(date);
        assert_eq!(mjd, ModifiedJulianDay(0));
        let date = Date::default().with().year(1858).month(11).day(18).build().unwrap();
        let mjd = ModifiedJulianDay::from(date);
        assert_eq!(mjd, ModifiedJulianDay(1));
        let date = Date::default().with().year(1858).month(11).day(16).build().unwrap();
        let mjd = ModifiedJulianDay::from(date);
        assert_eq!(mjd, ModifiedJulianDay(-1));
    }
}
