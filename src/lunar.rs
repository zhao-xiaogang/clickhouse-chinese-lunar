/// Core Chinese lunar calendar conversion logic.
use crate::lunar_table::{
    LUNAR_UNCERTAIN_RANGES, MAX_GREGORIAN_DAY, MAX_LUNAR_YEAR, MIN_GREGORIAN_DAY, MIN_LUNAR_YEAR,
    MONTHS, SOLAR_TERM_UNCERTAIN_RANGES,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonthRecord {
    pub start_day: i32,
    pub year: u16,
    pub month: u8,
    pub is_leap: bool,
    pub length: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UncertainRange {
    pub start_day: i32,
    pub end_day: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LunarDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub is_leap: bool,
    pub is_lunar_uncertain: bool,
    pub is_solar_term_uncertain: bool,
    pub is_big_month: bool,
}

pub const DATE_RANGE_ERROR: &str =
    "date is outside the supported Gregorian range 1901-01-01..2100-12-31";
pub const LUNAR_YEAR_ERROR: &str = "lunar year is outside the supported range 1900..2100";
pub const LUNAR_MONTH_ERROR: &str = "lunar month must be between 1 and 12";
pub const LUNAR_DAY_ERROR: &str = "lunar day must be between 1 and 30";
pub const LEAP_MONTH_ERROR: &str = "the requested lunar leap month does not exist in that year";
pub const LUNAR_DATE_NOT_FOUND_ERROR: &str = "the lunar date does not exist in the supported range";
pub const DAY_TOO_LARGE_ERROR: &str = "lunar day exceeds the length of that lunar month";
pub const RESULT_RANGE_ERROR: &str =
    "the resulting Gregorian date is outside the supported range 1901-01-01..2100-12-31";

/// Convert a Gregorian civil date to days since 1970-01-01.
pub fn days_from_civil(year: i32, month: u32, day: u32) -> i32 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u32;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i32 - 719468
}

/// Convert days since 1970-01-01 to a Gregorian civil date.
pub fn civil_from_days(days: i32) -> (i32, u8, u8) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i32 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m as u8, d as u8)
}

fn month_key(year: u16, month: u8, is_leap: bool) -> u32 {
    ((year as u32) << 16) | ((month as u32) << 8) | (is_leap as u32)
}

fn find_month_index(year: u16, month: u8, is_leap: bool) -> Option<usize> {
    let target = month_key(year, month, is_leap);
    let mut low = 0usize;
    let mut high = MONTHS.len();
    while low < high {
        let mid = (low + high) / 2;
        let rec = MONTHS[mid];
        let key = month_key(rec.year, rec.month, rec.is_leap);
        if key < target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    if low < MONTHS.len() {
        let rec = MONTHS[low];
        if month_key(rec.year, rec.month, rec.is_leap) == target {
            return Some(low);
        }
    }
    None
}

fn find_month_for_day(day: i32) -> usize {
    let mut low = 0usize;
    let mut high = MONTHS.len();
    while low + 1 < high {
        let mid = (low + high) / 2;
        if MONTHS[mid].start_day <= day {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

fn month_length(index: usize) -> i32 {
    MONTHS[index].length as i32
}

pub fn is_lunar_uncertain_day(day: i32) -> bool {
    LUNAR_UNCERTAIN_RANGES
        .iter()
        .any(|range| day >= range.start_day && day <= range.end_day)
}

pub fn is_solar_term_uncertain_day(day: i32) -> bool {
    SOLAR_TERM_UNCERTAIN_RANGES
        .iter()
        .any(|range| day >= range.start_day && day <= range.end_day)
}

/// Convert a Gregorian day number (days since 1970-01-01) to a lunar date.
pub fn to_lunar(day: i32) -> Result<LunarDate, &'static str> {
    if day < MIN_GREGORIAN_DAY || day > MAX_GREGORIAN_DAY {
        return Err(DATE_RANGE_ERROR);
    }

    let index = find_month_for_day(day);
    let record = MONTHS[index];
    let day_of_month = day - record.start_day + 1;
    if day_of_month < 1 || day_of_month > 30 {
        return Err(LUNAR_DATE_NOT_FOUND_ERROR);
    }

    Ok(LunarDate {
        year: record.year,
        month: record.month,
        day: day_of_month as u8,
        is_leap: record.is_leap,
        is_lunar_uncertain: is_lunar_uncertain_day(day),
        is_solar_term_uncertain: is_solar_term_uncertain_day(day),
        is_big_month: month_length(index) == 30,
    })
}

/// Validate a lunar date and return its Gregorian day number.
pub fn to_gregorian(year: u16, month: u8, day: u8, is_leap: bool) -> Result<i32, &'static str> {
    if !(MIN_LUNAR_YEAR..=MAX_LUNAR_YEAR).contains(&year) {
        return Err(LUNAR_YEAR_ERROR);
    }
    if !(1..=12).contains(&month) {
        return Err(LUNAR_MONTH_ERROR);
    }
    if !(1..=30).contains(&day) {
        return Err(LUNAR_DAY_ERROR);
    }

    let index = match find_month_index(year, month, is_leap) {
        Some(index) => index,
        None => {
            if is_leap {
                return Err(LEAP_MONTH_ERROR);
            }
            return Err(LUNAR_DATE_NOT_FOUND_ERROR);
        }
    };

    if day as i32 > month_length(index) {
        return Err(DAY_TOO_LARGE_ERROR);
    }

    let result = MONTHS[index].start_day + day as i32 - 1;
    if result < MIN_GREGORIAN_DAY || result > MAX_GREGORIAN_DAY {
        return Err(RESULT_RANGE_ERROR);
    }
    Ok(result)
}

/// Validate a lunar date without producing a Gregorian date.
pub fn validate_lunar(year: u16, month: u8, day: u8, is_leap: bool) -> Result<(), &'static str> {
    if !(MIN_LUNAR_YEAR..=MAX_LUNAR_YEAR).contains(&year) {
        return Err(LUNAR_YEAR_ERROR);
    }
    if !(1..=12).contains(&month) {
        return Err(LUNAR_MONTH_ERROR);
    }
    if !(1..=30).contains(&day) {
        return Err(LUNAR_DAY_ERROR);
    }
    let index = match find_month_index(year, month, is_leap) {
        Some(index) => index,
        None => {
            if is_leap {
                return Err(LEAP_MONTH_ERROR);
            }
            return Err(LUNAR_DATE_NOT_FOUND_ERROR);
        }
    };
    if day as i32 > month_length(index) {
        return Err(DAY_TOO_LARGE_ERROR);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lunar_table::MONTHS;

    fn days(year: i32, month: u32, day: u32) -> i32 {
        days_from_civil(year, month, day)
    }

    #[test]
    fn gregorian_roundtrip() {
        for day in (days(1901, 1, 1)..=days(2100, 12, 31)).step_by(97) {
            let (y, m, d) = civil_from_days(day);
            assert_eq!(days_from_civil(y, m as u32, d as u32), day);
        }
    }

    #[test]
    fn known_dates() {
        let cases = [
            (2025, 1, 29, 2025u16, 1u8, 1u8, false),
            (2024, 2, 10, 2024, 1, 1, false),
            (2023, 2, 20, 2023, 2, 1, false),
            (2023, 3, 22, 2023, 2, 1, true),
            (2033, 11, 22, 2033, 11, 1, false),
            (2033, 12, 22, 2033, 11, 1, true),
            (2020, 5, 23, 2020, 4, 1, true),
        ];
        for (gy, gm, gd, ly, lm, ld, leap) in cases {
            let lunar = to_lunar(days(gy, gm, gd)).unwrap();
            assert_eq!(
                (lunar.year, lunar.month, lunar.day, lunar.is_leap),
                (ly, lm, ld, leap)
            );
        }
    }

    #[test]
    fn big_and_small_months() {
        // 2025 first lunar month: 2025-01-29 .. 2025-02-27 (30 days, big).
        let date = to_lunar(days(2025, 1, 29)).unwrap();
        assert_eq!((date.month, date.is_big_month), (1, true));
        // 2023 leap 2nd month: 2023-03-22 .. 2023-04-19 (29 days, small).
        let date = to_lunar(days(2023, 3, 22)).unwrap();
        assert_eq!(
            (date.month, date.is_leap, date.is_big_month),
            (2, true, false)
        );
        // 2023 regular 2nd month: 2023-02-20 .. 2023-03-21 (30 days, big).
        let date = to_lunar(days(2023, 2, 20)).unwrap();
        assert_eq!(
            (date.month, date.is_leap, date.is_big_month),
            (2, false, true)
        );
        // Last supported month: lunar 2100 12th month (29 days, small).
        let date = to_lunar(days(2100, 12, 31)).unwrap();
        assert_eq!(
            (date.year, date.month, date.is_big_month),
            (2100, 12, false)
        );
        // 2057 9th month according to HKO table (30 days, big, uncertain).
        let date = to_lunar(days(2057, 9, 28)).unwrap();
        assert_eq!((date.month, date.is_big_month), (9, true));
    }

    #[test]
    fn boundaries() {
        let first = to_lunar(days(1901, 1, 1)).unwrap();
        assert_eq!(
            (first.year, first.month, first.day, first.is_leap),
            (1900, 11, 11, false)
        );
        assert_eq!(to_gregorian(1900, 11, 11, false).unwrap(), days(1901, 1, 1));
        assert!(to_gregorian(1900, 11, 10, false).is_err());

        let last = to_lunar(days(2100, 12, 31)).unwrap();
        assert_eq!(
            (last.year, last.month, last.day, last.is_leap),
            (2100, 12, 1, false)
        );
        assert_eq!(
            to_gregorian(2100, 12, 1, false).unwrap(),
            days(2100, 12, 31)
        );
        assert!(to_gregorian(2100, 12, 2, false).is_err());

        assert_eq!(to_lunar(days(1900, 12, 31)).unwrap_err(), DATE_RANGE_ERROR);
        assert_eq!(to_lunar(days(2101, 1, 1)).unwrap_err(), DATE_RANGE_ERROR);
    }

    #[test]
    fn uncertainty_ranges() {
        let date = to_lunar(days(2057, 9, 27)).unwrap();
        assert!(date.is_lunar_uncertain);
        assert!(!date.is_solar_term_uncertain);
        let date = to_lunar(days(2057, 9, 28)).unwrap();
        assert!(date.is_lunar_uncertain);
        assert!(!date.is_solar_term_uncertain);
        assert!(to_lunar(days(2057, 10, 27)).unwrap().is_lunar_uncertain);
        assert!(!to_lunar(days(2057, 10, 28)).unwrap().is_lunar_uncertain);
        assert!(to_lunar(days(2057, 8, 30)).unwrap().is_lunar_uncertain);
        assert!(!to_lunar(days(2057, 8, 29)).unwrap().is_lunar_uncertain);
        assert!(to_lunar(days(2089, 9, 4)).unwrap().is_lunar_uncertain);
        assert!(to_lunar(days(2089, 8, 6)).unwrap().is_lunar_uncertain);
        assert!(to_lunar(days(2097, 8, 7)).unwrap().is_lunar_uncertain);
        assert!(to_lunar(days(2097, 7, 9)).unwrap().is_lunar_uncertain);

        let date = to_lunar(days(2051, 3, 20)).unwrap();
        assert!(!date.is_lunar_uncertain);
        assert!(date.is_solar_term_uncertain);
        assert!(to_lunar(days(2051, 3, 19)).unwrap().is_solar_term_uncertain);
        assert!(to_lunar(days(2051, 3, 21)).unwrap().is_solar_term_uncertain);
        assert!(to_lunar(days(2083, 2, 3)).unwrap().is_solar_term_uncertain);
        assert!(to_lunar(days(2084, 3, 19)).unwrap().is_solar_term_uncertain);
        let date = to_lunar(days(2051, 3, 23)).unwrap();
        assert!(!date.is_lunar_uncertain);
        assert!(!date.is_solar_term_uncertain);

        let date = to_lunar(days(2021, 12, 21)).unwrap();
        assert!(!date.is_lunar_uncertain);
        assert!(!date.is_solar_term_uncertain);
        assert!(
            !to_lunar(days(2021, 12, 20))
                .unwrap()
                .is_solar_term_uncertain
        );
        assert!(
            !to_lunar(days(2021, 12, 22))
                .unwrap()
                .is_solar_term_uncertain
        );
    }

    #[test]
    fn full_range_roundtrip() {
        let mut day = days(1901, 1, 1);
        let last = days(2100, 12, 31);
        while day <= last {
            let lunar = to_lunar(day).unwrap();
            let back = to_gregorian(lunar.year, lunar.month, lunar.day, lunar.is_leap).unwrap();
            assert_eq!(
                back, day,
                "roundtrip failed at day {} lunar {:?}",
                day, lunar
            );
            day += 1;
        }
    }

    #[test]
    fn month_table_invariants() {
        for index in 0..MONTHS.len() - 1 {
            let length = MONTHS[index + 1].start_day - MONTHS[index].start_day;
            assert!(
                length == 29 || length == 30,
                "invalid month length {}",
                length
            );
        }
    }

    #[test]
    fn invalid_lunar_inputs() {
        assert_eq!(
            to_gregorian(1899, 12, 1, false).unwrap_err(),
            LUNAR_YEAR_ERROR
        );
        assert_eq!(
            to_gregorian(2101, 1, 1, false).unwrap_err(),
            LUNAR_YEAR_ERROR
        );
        assert_eq!(
            to_gregorian(2025, 0, 1, false).unwrap_err(),
            LUNAR_MONTH_ERROR
        );
        assert_eq!(
            to_gregorian(2025, 13, 1, false).unwrap_err(),
            LUNAR_MONTH_ERROR
        );
        assert_eq!(
            to_gregorian(2025, 1, 0, false).unwrap_err(),
            LUNAR_DAY_ERROR
        );
        assert_eq!(
            to_gregorian(2025, 1, 31, false).unwrap_err(),
            LUNAR_DAY_ERROR
        );
        assert_eq!(
            to_gregorian(2025, 2, 1, true).unwrap_err(),
            LEAP_MONTH_ERROR
        );
        assert_eq!(
            to_gregorian(2025, 6, 31, true).unwrap_err(),
            LUNAR_DAY_ERROR
        );
    }
}
