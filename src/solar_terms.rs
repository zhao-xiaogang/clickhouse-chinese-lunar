/// 24 solar terms lookup.
use crate::lunar_table::{MIN_GREGORIAN_DAY, SOLAR_TERMS};

pub const SOLAR_TERM_COUNT: u8 = 24;

/// All 24 solar terms in the order they occur within a Gregorian year,
/// starting with Minor Cold (小寒).
pub const SOLAR_TERM_NAMES_HANS: [&str; 24] = [
    "小寒", "大寒", "立春", "雨水", "惊蛰", "春分", "清明", "谷雨", "立夏", "小满", "芒种", "夏至",
    "小暑", "大暑", "立秋", "处暑", "白露", "秋分", "寒露", "霜降", "立冬", "小雪", "大雪", "冬至",
];

pub const SOLAR_TERM_NAMES_HANT: [&str; 24] = [
    "小寒", "大寒", "立春", "雨水", "驚蟄", "春分", "清明", "穀雨", "立夏", "小滿", "芒種", "夏至",
    "小暑", "大暑", "立秋", "處暑", "白露", "秋分", "寒露", "霜降", "立冬", "小雪", "大雪", "冬至",
];

/// Return the solar term index (0..23) if the Gregorian day is a solar term day.
pub fn solar_term_index(day: i32) -> Option<u8> {
    let offset = day - MIN_GREGORIAN_DAY;
    if offset < 0 {
        return None;
    }
    let target = offset as u32;
    let mut low = 0usize;
    let mut high = SOLAR_TERMS.len();
    while low < high {
        let mid = (low + high) / 2;
        let current = SOLAR_TERMS[mid] >> 5;
        if current < target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    if low < SOLAR_TERMS.len() && (SOLAR_TERMS[low] >> 5) == target {
        Some((SOLAR_TERMS[low] & 31) as u8)
    } else {
        None
    }
}

/// Return 0 for a non-solar-term day, or 1..24 for the solar term index + 1.
pub fn solar_term_code(day: i32) -> u8 {
    solar_term_index(day).map(|index| index + 1).unwrap_or(0)
}

pub fn solar_term_name(index: u8, traditional: bool) -> &'static str {
    let names = if traditional {
        &SOLAR_TERM_NAMES_HANT
    } else {
        &SOLAR_TERM_NAMES_HANS
    };
    if index < SOLAR_TERM_COUNT {
        names[index as usize]
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lunar::days_from_civil;
    use crate::lunar_table::MAX_GREGORIAN_DAY;

    #[test]
    fn known_solar_terms() {
        assert_eq!(solar_term_index(days_from_civil(2025, 2, 3)), Some(2));
        assert_eq!(solar_term_name(2, false), "立春");
        assert_eq!(solar_term_index(days_from_civil(2025, 3, 5)), Some(4));
        assert_eq!(solar_term_name(4, false), "惊蛰");
        assert_eq!(solar_term_name(4, true), "驚蟄");
        assert_eq!(solar_term_index(days_from_civil(2025, 1, 29)), None);
        assert_eq!(solar_term_code(days_from_civil(2025, 2, 3)), 3);
        assert_eq!(solar_term_code(days_from_civil(2025, 3, 5)), 5);
        assert_eq!(solar_term_code(days_from_civil(2025, 1, 29)), 0);
        assert_eq!(solar_term_index(days_from_civil(2021, 12, 21)), Some(23));
        assert_eq!(solar_term_index(days_from_civil(2051, 3, 20)), Some(5));
        assert_eq!(solar_term_index(days_from_civil(2083, 2, 3)), Some(2));
        assert_eq!(solar_term_index(days_from_civil(2084, 3, 19)), Some(5));
    }

    #[test]
    fn term_count_in_range() {
        let mut count = 0usize;
        for day in MIN_GREGORIAN_DAY..=MAX_GREGORIAN_DAY {
            if solar_term_index(day).is_some() {
                count += 1;
            }
        }
        assert_eq!(count, 200 * 24);
    }
}
