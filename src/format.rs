/// Chinese lunar date formatter.
use crate::lunar::{civil_from_days, to_gregorian, validate_lunar, LunarDate};
use crate::solar_terms::{solar_term_index, solar_term_name};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    Simplified,
    Traditional,
}

const HANS_PREFIX: &[u8] = b"%zh-Hans";
const HANT_PREFIX: &[u8] = b"%zh-Hant";

/// Default locale when the format string has no script prefix.
/// It can be fixed at build time with CHINESE_LUNAR_DEFAULT_LOCALE.
fn default_locale() -> Locale {
    match option_env!("CHINESE_LUNAR_DEFAULT_LOCALE") {
        Some("zh-Hant") | Some("zh-TW") | Some("zh-HK") | Some("zh-MO") | Some("zh-Hant-TW")
        | Some("zh-Hant-HK") => Locale::Traditional,
        _ => Locale::Simplified,
    }
}

/// Resolve the output locale from the format prefix and strip that prefix.
fn resolve_locale<'a>(format: &'a [u8]) -> (Locale, &'a [u8]) {
    if format.starts_with(HANS_PREFIX) {
        (Locale::Simplified, &format[HANS_PREFIX.len()..])
    } else if format.starts_with(HANT_PREFIX) {
        (Locale::Traditional, &format[HANT_PREFIX.len()..])
    } else {
        (default_locale(), format)
    }
}

const DIGITS: [&str; 10] = ["", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
const YEAR_DIGITS: [&str; 10] = ["〇", "一", "二", "三", "四", "五", "六", "七", "八", "九"];

const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];

const ZODIAC_HANS: [&str; 12] = [
    "鼠", "牛", "虎", "兔", "龙", "蛇", "马", "羊", "猴", "鸡", "狗", "猪",
];
const ZODIAC_HANT: [&str; 12] = [
    "鼠", "牛", "虎", "兔", "龍", "蛇", "馬", "羊", "猴", "雞", "狗", "豬",
];

const LUNAR_MONTHS_HANS: [&str; 12] = [
    "正月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "冬月", "腊月",
];
const LUNAR_MONTHS_HANT: [&str; 12] = [
    "正月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "冬月", "臘月",
];
const GREGORIAN_MONTHS: [&str; 12] = [
    "一月",
    "二月",
    "三月",
    "四月",
    "五月",
    "六月",
    "七月",
    "八月",
    "九月",
    "十月",
    "十一月",
    "十二月",
];
const WEEKDAYS: [&str; 7] = [
    "星期一",
    "星期二",
    "星期三",
    "星期四",
    "星期五",
    "星期六",
    "星期日",
];

const MOON_PHASES: [&str; 8] = ["🌑", "🌒", "🌓", "🌔", "🌕", "🌖", "🌗", "🌘"];

fn push_str(out: &mut Vec<u8>, value: &str) {
    out.extend_from_slice(value.as_bytes());
}

fn push_arabic(out: &mut Vec<u8>, mut value: u32) {
    if value == 0 {
        out.push(b'0');
        return;
    }
    let mut buffer = [0u8; 10];
    let mut length = 0usize;
    while value > 0 {
        buffer[length] = b'0' + (value % 10) as u8;
        value /= 10;
        length += 1;
    }
    while length > 0 {
        length -= 1;
        out.push(buffer[length]);
    }
}

fn push_chinese_year(out: &mut Vec<u8>, year: u32) {
    let digits = [
        (year / 1000) % 10,
        (year / 100) % 10,
        (year / 10) % 10,
        year % 10,
    ];
    for digit in digits {
        push_str(out, YEAR_DIGITS[digit as usize]);
    }
}

fn push_lunar_month(out: &mut Vec<u8>, month: u8, is_leap: bool, locale: Locale) {
    if is_leap {
        push_str(
            out,
            match locale {
                Locale::Simplified => "闰",
                Locale::Traditional => "閏",
            },
        );
    }
    let names = match locale {
        Locale::Simplified => &LUNAR_MONTHS_HANS,
        Locale::Traditional => &LUNAR_MONTHS_HANT,
    };
    if (1..=12).contains(&month) {
        push_str(out, names[(month - 1) as usize]);
    }
}

fn push_lunar_day(out: &mut Vec<u8>, day: u8) {
    match day {
        1..=10 => {
            push_str(out, "初");
            if day == 10 {
                push_str(out, "十");
            } else {
                push_str(out, DIGITS[day as usize]);
            }
        }
        11..=19 => {
            push_str(out, "十");
            push_str(out, DIGITS[(day - 10) as usize]);
        }
        20 => push_str(out, "二十"),
        21..=29 => {
            push_str(out, "廿");
            push_str(out, DIGITS[(day - 20) as usize]);
        }
        30 => push_str(out, "三十"),
        _ => {}
    }
}

fn push_gregorian_day(out: &mut Vec<u8>, day: u8) {
    match day {
        1..=10 => {
            if day == 10 {
                push_str(out, "十");
            } else {
                push_str(out, DIGITS[day as usize]);
            }
        }
        11..=19 => {
            push_str(out, "十");
            push_str(out, DIGITS[(day - 10) as usize]);
        }
        20 => push_str(out, "二十"),
        21..=29 => {
            push_str(out, "二十");
            push_str(out, DIGITS[(day - 20) as usize]);
        }
        30 => push_str(out, "三十"),
        31 => push_str(out, "三十一"),
        _ => {}
    }
    push_str(out, "日");
}

fn push_ganzhi_year(out: &mut Vec<u8>, year: u16) {
    let index = ((year as i64 - 4) % 60 + 60) % 60;
    push_str(out, STEMS[(index % 10) as usize]);
    push_str(out, BRANCHES[(index % 12) as usize]);
}

fn push_zodiac(out: &mut Vec<u8>, year: u16, locale: Locale) {
    let index = (((year as i64 - 4) % 12 + 12) % 12) as usize;
    let names = match locale {
        Locale::Simplified => &ZODIAC_HANS,
        Locale::Traditional => &ZODIAC_HANT,
    };
    push_str(out, names[index]);
}

fn moon_phase_index(day: u8) -> usize {
    match day {
        1 => 0,
        2..=6 => 1,
        7..=8 => 2,
        9..=14 => 3,
        15..=16 => 4,
        17..=21 => 5,
        22..=23 => 6,
        24..=29 => 7,
        30 => 0,
        _ => 0,
    }
}

fn append_lunar_specifier(
    out: &mut Vec<u8>,
    spec: u8,
    date: LunarDate,
    locale: Locale,
) -> Result<(), &'static str> {
    match spec {
        b'Y' => push_chinese_year(out, date.year as u32),
        b'y' => push_arabic(out, date.year as u32),
        b'M' => push_lunar_month(out, date.month, date.is_leap, locale),
        b'm' => push_arabic(out, date.month as u32),
        b'L' => {
            if date.is_leap {
                push_str(
                    out,
                    match locale {
                        Locale::Simplified => "闰",
                        Locale::Traditional => "閏",
                    },
                );
            }
        }
        b'D' => push_lunar_day(out, date.day),
        b'd' => push_arabic(out, date.day as u32),
        b'G' => push_ganzhi_year(out, date.year),
        b'Z' => push_zodiac(out, date.year, locale),
        b'P' => push_str(out, MOON_PHASES[moon_phase_index(date.day)]),
        _ => return Err("unknown format specifier"),
    }
    Ok(())
}

fn append_gregorian_specifier(
    out: &mut Vec<u8>,
    spec: u8,
    day_number: i32,
) -> Result<(), &'static str> {
    let (year, month, day) = civil_from_days(day_number);
    match spec {
        b'Y' => push_arabic(out, year as u32),
        b'C' => push_chinese_year(out, year as u32),
        b'm' => push_arabic(out, month as u32),
        b'M' => {
            if (1..=12).contains(&month) {
                push_str(out, GREGORIAN_MONTHS[(month - 1) as usize]);
            }
        }
        b'd' => push_arabic(out, day as u32),
        b'D' => push_gregorian_day(out, day),
        b'A' => {
            let weekday = (day_number + 3).rem_euclid(7) as usize;
            push_str(out, WEEKDAYS[weekday]);
        }
        _ => return Err("unknown format specifier"),
    }
    Ok(())
}

const MAX_CONDITIONAL_DEPTH: usize = 5;

enum Token<'a> {
    Literal(&'a [u8]),
    LunarSpec(u8),
    GregorianSpec(u8),
    Conditional {
        kind: u8,
        true_branch: Vec<Token<'a>>,
        false_branch: Vec<Token<'a>>,
    },
}

fn is_conditional_delimiter(byte: u8) -> bool {
    matches!(byte, b'/' | b'|' | b'~' | b'@' | b'#' | b'^')
}

fn is_lunar_spec(spec: u8) -> bool {
    matches!(
        spec,
        b'Y' | b'y' | b'M' | b'm' | b'L' | b'D' | b'd' | b'G' | b'Z' | b'T' | b'P'
    )
}

fn is_gregorian_spec(spec: u8) -> bool {
    matches!(spec, b'Y' | b'C' | b'm' | b'M' | b'd' | b'D' | b'A')
}

/// Scan a syntactically valid conditional placeholder and return the position
/// immediately after its trailing delimiter. Used to keep over-deeply nested
/// conditionals as literal text without breaking outer branch delimiters.
fn scan_conditional_end(format: &[u8], l_position: usize, depth: usize) -> Option<usize> {
    if depth > 64 || l_position + 3 >= format.len() {
        return None;
    }
    if format[l_position] != b'l' || format[l_position + 1] != b'b' {
        return None;
    }
    let kind = format[l_position + 2];
    let delimiter = format[l_position + 3];
    if !matches!(kind, b'M' | b'D' | b'S' | b'B' | b'E' | b'T')
        || !is_conditional_delimiter(delimiter)
    {
        return None;
    }
    let mut cursor = l_position + 4;
    for _ in 0..2 {
        loop {
            if cursor >= format.len() {
                return None;
            }
            if format[cursor] == delimiter {
                cursor += 1;
                break;
            }
            if format[cursor] == b'%'
                && cursor + 2 < format.len()
                && format[cursor + 1] == b'l'
                && format[cursor + 2] == b'b'
            {
                if let Some(end) = scan_conditional_end(format, cursor + 1, depth + 1) {
                    cursor = end;
                    continue;
                }
            }
            cursor += 1;
        }
    }
    Some(cursor)
}

/// Parse a format string into tokens. Invalid format fragments are kept as literal text.
fn parse_sequence<'a>(
    format: &'a [u8],
    position: &mut usize,
    stop: Option<u8>,
    depth: usize,
) -> Vec<Token<'a>> {
    let mut tokens = Vec::new();
    while *position < format.len() {
        if stop.is_some_and(|delimiter| format[*position] == delimiter) {
            break;
        }
        if format[*position] != b'%' {
            let start = *position;
            while *position < format.len()
                && format[*position] != b'%'
                && !stop.is_some_and(|delimiter| format[*position] == delimiter)
            {
                *position += 1;
            }
            tokens.push(Token::Literal(&format[start..*position]));
            continue;
        }

        let start = *position;
        *position += 1;
        if *position >= format.len() {
            tokens.push(Token::Literal(&format[start..start + 1]));
            continue;
        }

        let prefix = format[*position];
        if prefix == b'%' {
            tokens.push(Token::Literal(&format[start..start + 1]));
            *position += 1;
            continue;
        }

        if prefix == b'l' || prefix == b'g' {
            if *position + 1 < format.len() {
                let spec = format[*position + 1];
                if prefix == b'l' && spec == b'b' {
                    if *position + 3 < format.len() {
                        let kind = format[*position + 2];
                        let delimiter = format[*position + 3];
                        if matches!(kind, b'M' | b'D' | b'S' | b'B' | b'E' | b'T')
                            && is_conditional_delimiter(delimiter)
                        {
                            if depth >= MAX_CONDITIONAL_DEPTH {
                                if let Some(end) = scan_conditional_end(format, *position, 0) {
                                    tokens.push(Token::Literal(&format[start..end]));
                                    *position = end;
                                    continue;
                                }
                            } else {
                                let mut cursor = *position + 4;
                                let true_branch =
                                    parse_sequence(format, &mut cursor, Some(delimiter), depth + 1);
                                if cursor < format.len() && format[cursor] == delimiter {
                                    cursor += 1;
                                    let false_branch = parse_sequence(
                                        format,
                                        &mut cursor,
                                        Some(delimiter),
                                        depth + 1,
                                    );
                                    if cursor < format.len() && format[cursor] == delimiter {
                                        cursor += 1;
                                        tokens.push(Token::Conditional {
                                            kind,
                                            true_branch,
                                            false_branch,
                                        });
                                        *position = cursor;
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                    tokens.push(Token::Literal(&format[start..start + 1]));
                    *position = start + 1;
                    continue;
                }
                if prefix == b'l' && is_lunar_spec(spec) {
                    tokens.push(Token::LunarSpec(spec));
                    *position += 2;
                    continue;
                }
                if prefix == b'g' && is_gregorian_spec(spec) {
                    tokens.push(Token::GregorianSpec(spec));
                    *position += 2;
                    continue;
                }
            }
        }

        tokens.push(Token::Literal(&format[start..start + 1]));
        *position = start + 1;
    }
    tokens
}

fn resolve_gregorian_day(date: LunarDate, cache: &mut Option<i32>) -> Result<i32, &'static str> {
    if let Some(day_number) = *cache {
        return Ok(day_number);
    }
    let day_number = to_gregorian(date.year, date.month, date.day, date.is_leap)?;
    *cache = Some(day_number);
    Ok(day_number)
}

fn render_tokens(
    tokens: &[Token],
    date: LunarDate,
    locale: Locale,
    gregorian_day: &mut Option<i32>,
    out: &mut Vec<u8>,
) -> Result<(), &'static str> {
    for token in tokens {
        match token {
            Token::Literal(bytes) => out.extend_from_slice(bytes),
            Token::LunarSpec(b'T') => {
                let day_number = resolve_gregorian_day(date, gregorian_day)?;
                if let Some(term_index) = solar_term_index(day_number) {
                    push_str(
                        out,
                        solar_term_name(term_index, locale == Locale::Traditional),
                    );
                }
            }
            Token::LunarSpec(spec) => append_lunar_specifier(out, *spec, date, locale)?,
            Token::GregorianSpec(spec) => {
                let day_number = resolve_gregorian_day(date, gregorian_day)?;
                append_gregorian_specifier(out, *spec, day_number)?;
            }
            Token::Conditional {
                kind,
                true_branch,
                false_branch,
            } => {
                let condition = match kind {
                    b'M' => date.is_big_month,
                    b'D' => date.is_lunar_uncertain,
                    b'S' => date.is_solar_term_uncertain,
                    b'B' => date.day == 1,
                    b'E' => date.day == if date.is_big_month { 30 } else { 29 },
                    b'T' => {
                        let day_number = resolve_gregorian_day(date, gregorian_day)?;
                        solar_term_index(day_number).is_some()
                    }
                    _ => false,
                };
                let branch = if condition { true_branch } else { false_branch };
                render_tokens(branch, date, locale, gregorian_day, out)?;
            }
        }
    }
    Ok(())
}

/// Format a lunar date into a UTF-8 byte string.
///
/// Supported specifiers use a calendar prefix: `%l...` for lunar fields and
/// `%g...` for Gregorian fields. `%%` emits a literal percent sign. A leading
/// `%zh-Hans` or `%zh-Hant` selects the script and is removed from the output;
/// occurrences elsewhere are treated as literal text. Invalid format fragments
/// are emitted as literal text.
pub fn format_lunar(date: LunarDate, format: &[u8], out: &mut Vec<u8>) -> Result<(), &'static str> {
    let (locale, format) = resolve_locale(format);
    format_lunar_with_locale(date, format, locale, out)
}

pub(crate) fn format_lunar_with_locale(
    date: LunarDate,
    format: &[u8],
    locale: Locale,
    out: &mut Vec<u8>,
) -> Result<(), &'static str> {
    validate_lunar(date.year, date.month, date.day, date.is_leap)?;
    let mut position = 0usize;
    let tokens = parse_sequence(format, &mut position, None, 0);
    let mut gregorian_day = None;
    render_tokens(&tokens, date, locale, &mut gregorian_day, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lunar(year: u16, month: u8, day: u8, is_leap: bool) -> LunarDate {
        LunarDate {
            year,
            month,
            day,
            is_leap,
            is_lunar_uncertain: false,
            is_solar_term_uncertain: false,
            is_big_month: false,
        }
    }

    fn fmt(date: LunarDate, format: &str, locale: Locale) -> String {
        let mut out = Vec::new();
        format_lunar_with_locale(date, format.as_bytes(), locale, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    fn fmt_public(date: LunarDate, format: &str) -> String {
        let mut out = Vec::new();
        format_lunar(date, format.as_bytes(), &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn basic_formats() {
        let date = lunar(2025, 1, 1, false);
        assert_eq!(
            fmt(date, "%lY年%lM%lD", Locale::Simplified),
            "二〇二五年正月初一"
        );
        assert_eq!(
            fmt(date, "%lG年(%lZ) %lM%lD", Locale::Simplified),
            "乙巳年(蛇) 正月初一"
        );
        assert_eq!(fmt(date, "%ly-%lm-%ld", Locale::Simplified), "2025-1-1");
        assert_eq!(fmt(date, "%gY-%gm-%gd", Locale::Simplified), "2025-1-29");
        assert_eq!(
            fmt(date, "%gC年%gM%gD", Locale::Simplified),
            "二〇二五年一月二十九日"
        );
        assert_eq!(fmt(date, "%lY%%", Locale::Simplified), "二〇二五%");
        assert_eq!(
            fmt(date, "%gY-%gm-%gd %gA", Locale::Simplified),
            "2025-1-29 星期三"
        );
    }

    #[test]
    fn leap_month_and_traditional() {
        let date = lunar(2023, 2, 1, true);
        assert_eq!(
            fmt(date, "%lY年%lM%lD", Locale::Simplified),
            "二〇二三年闰二月初一"
        );
        assert_eq!(
            fmt(date, "%lY年%lM%lD", Locale::Traditional),
            "二〇二三年閏二月初一"
        );
        assert_eq!(fmt(date, "%lL|%lm", Locale::Traditional), "閏|2");

        let twelfth = lunar(2023, 12, 30, false);
        assert_eq!(fmt(twelfth, "%lM%lD", Locale::Simplified), "腊月三十");
        assert_eq!(fmt(twelfth, "%lM%lD", Locale::Traditional), "臘月三十");

        assert_eq!(
            fmt(lunar(2024, 1, 1, false), "%lZ", Locale::Simplified),
            "龙"
        );
        assert_eq!(
            fmt(lunar(2024, 1, 1, false), "%lZ", Locale::Traditional),
            "龍"
        );
    }

    #[test]
    fn solar_term_format() {
        let lichun = lunar(2025, 1, 6, false);
        assert_eq!(
            fmt(lichun, "%lY年%lM%lD %lT", Locale::Simplified),
            "二〇二五年正月初六 立春"
        );
        let jingzhe = lunar(2025, 2, 6, false);
        assert_eq!(fmt(jingzhe, "%lT", Locale::Simplified), "惊蛰");
        assert_eq!(fmt(jingzhe, "%lT", Locale::Traditional), "驚蟄");
        assert_eq!(fmt(lunar(2025, 1, 1, false), "%lT", Locale::Simplified), "");
    }

    #[test]
    fn weekday_names() {
        let expected = [
            (2025, 2, 3, "星期一"),
            (2025, 2, 4, "星期二"),
            (2025, 1, 29, "星期三"),
            (2025, 1, 30, "星期四"),
            (2025, 1, 31, "星期五"),
            (2025, 2, 1, "星期六"),
            (2025, 2, 2, "星期日"),
        ];
        for (year, month, day, name) in expected {
            let lunar_date = crate::lunar::to_lunar(crate::lunar::days_from_civil(
                year,
                month as u32,
                day as u32,
            ))
            .unwrap();
            assert_eq!(fmt_public(lunar_date, "%gA"), name);
        }
    }

    #[test]
    fn nested_conditional_variants() {
        let mut date = lunar(2057, 9, 1, false);
        date.is_big_month = true;
        date.is_lunar_uncertain = true;
        // Outer delimiter '/' and inner delimiter '|'.
        assert_eq!(
            fmt(date, "%lbM/%lbD|是|否|/不是/", Locale::Simplified),
            "是"
        );
        date.is_lunar_uncertain = false;
        assert_eq!(
            fmt(date, "%lbM/%lbD|是|否|/不是/", Locale::Simplified),
            "否"
        );
        // Nested conditional in the false branch.
        let mut small = lunar(2023, 3, 22, false);
        small.is_big_month = false;
        assert_eq!(fmt(small, "%lbM/大/%lbD/是/否//", Locale::Simplified), "否");
        // Nested solar term condition.
        let mut term_date = lunar(2025, 1, 6, false);
        term_date.is_big_month = true;
        assert_eq!(
            fmt(term_date, "%lbM/%lbT/节气///大/", Locale::Simplified),
            "节气"
        );
    }

    #[test]
    fn moon_phase_formats() {
        let expected = [
            (1, "🌑"),
            (2, "🌒"),
            (6, "🌒"),
            (7, "🌓"),
            (8, "🌓"),
            (9, "🌔"),
            (15, "🌕"),
            (16, "🌕"),
            (17, "🌖"),
            (22, "🌗"),
            (23, "🌗"),
            (24, "🌘"),
            (29, "🌘"),
            (30, "🌑"),
        ];
        for (day, phase) in expected {
            assert_eq!(
                fmt(lunar(2025, 1, day, false), "%lP", Locale::Simplified),
                phase
            );
        }
    }

    #[test]
    fn day_names() {
        let expected = [
            (1, "初一"),
            (10, "初十"),
            (11, "十一"),
            (19, "十九"),
            (20, "二十"),
            (21, "廿一"),
            (29, "廿九"),
            (30, "三十"),
        ];
        for (day, name) in expected {
            assert_eq!(
                fmt(lunar(2025, 1, day, false), "%lD", Locale::Simplified),
                name
            );
        }
    }

    #[test]
    fn gregorian_month_day() {
        let date = lunar(2024, 12, 1, false);
        assert_eq!(fmt(date, "%gY-%gm-%gd", Locale::Simplified), "2024-12-31");
        let date2 = lunar(2024, 1, 1, false);
        assert_eq!(
            fmt(date2, "%gC年%gM%gD", Locale::Simplified),
            "二〇二四年二月十日"
        );
    }

    #[test]
    fn conditional_formats() {
        let mut date = lunar(2025, 1, 1, false);
        date.is_big_month = true;
        assert_eq!(
            fmt(date, "%lY年%lM%lD %lbM/大月/小月/", Locale::Simplified),
            "二〇二五年正月初一 大月"
        );
        assert_eq!(fmt(date, "%lbM/%lM大/%lM小/", Locale::Simplified), "正月大");
        date.is_big_month = false;
        assert_eq!(fmt(date, "%lbM/大月/小月/", Locale::Simplified), "小月");
        assert_eq!(fmt(date, "%lbM/%lM大/%lM小/", Locale::Simplified), "正月小");

        let mut date = lunar(2057, 9, 1, false);
        date.is_lunar_uncertain = true;
        assert_eq!(
            fmt(date, "%lY年%lM%lD%lbD/不确定//", Locale::Simplified),
            "二〇五七年九月初一不确定"
        );
        date.is_lunar_uncertain = false;
        assert_eq!(fmt(date, "%lbD/不确定//", Locale::Simplified), "");

        let mut date = lunar(2051, 2, 8, false);
        date.is_solar_term_uncertain = true;
        assert_eq!(fmt(date, "%lbS/可能是//", Locale::Simplified), "可能是");
        date.is_solar_term_uncertain = false;
        assert_eq!(fmt(date, "%lbS/可能是//", Locale::Simplified), "");

        let mut date = lunar(2025, 1, 1, false);
        date.is_big_month = true;
        assert_eq!(fmt(date, "%lbB/月初//", Locale::Simplified), "月初");
        assert_eq!(fmt(date, "%lbE/月末//", Locale::Simplified), "");

        let mut last_day = lunar(2025, 1, 30, false);
        last_day.is_big_month = true;
        assert_eq!(fmt(last_day, "%lbB/月初//", Locale::Simplified), "");
        assert_eq!(fmt(last_day, "%lbE/月末//", Locale::Simplified), "月末");

        let mut small_last = lunar(2023, 2, 29, false);
        small_last.is_leap = true;
        small_last.is_big_month = false;
        assert_eq!(fmt(small_last, "%lbE/月末//", Locale::Simplified), "月末");

        let feb3 = lunar(2025, 1, 6, false);
        // Lunar 2025-01-06 corresponds to 2025-02-03, which is 立春.
        assert_eq!(fmt(feb3, "%lbT/节气//", Locale::Simplified), "节气");
        let non_term = lunar(2025, 1, 1, false);
        assert_eq!(fmt(non_term, "%lbT/节气//", Locale::Simplified), "");

        let mut date = lunar(2025, 1, 1, false);
        date.is_big_month = true;
        for delimiter in ['/', '|', '~', '@', '#', '^'] {
            let format = format!("%lbM{}大月{}小月{}", delimiter, delimiter, delimiter);
            assert_eq!(fmt(date, &format, Locale::Simplified), "大月");
        }
    }

    #[test]
    fn nested_conditional_formats() {
        let mut date = lunar(2025, 1, 1, false);
        date.is_big_month = true;
        date.is_lunar_uncertain = false;

        // Two levels: outer %lbS (solar term uncertain = true), inner %lbM.
        date.is_solar_term_uncertain = true;
        let nested = "%lbS/%lbM/%lM大/%lM小//N/";
        assert_eq!(fmt(date, nested, Locale::Simplified), "正月大");
        date.is_big_month = false;
        assert_eq!(fmt(date, nested, Locale::Simplified), "正月小");
        date.is_solar_term_uncertain = false;
        date.is_big_month = true;
        assert_eq!(fmt(date, nested, Locale::Simplified), "N");

        // Five nesting levels are allowed.
        let mut format = String::from("%lM");
        for _ in 0..5 {
            format = format!("%lbM/{format}//");
        }
        date.is_big_month = true;
        assert_eq!(fmt(date, &format, Locale::Simplified), "正月");

        // The sixth nested level becomes literal text.
        let format_six = format!("%lbM/{format}//");
        assert_eq!(fmt(date, &format_six, Locale::Simplified), "%lbM/%lM//");
    }

    #[test]
    fn invalid_formats_are_literal() {
        let date = lunar(2025, 1, 1, false);
        assert_eq!(fmt(date, "%l", Locale::Simplified), "%l");
        assert_eq!(fmt(date, "%x", Locale::Simplified), "%x");
        assert_eq!(fmt(date, "%lX", Locale::Simplified), "%lX");
        assert_eq!(fmt(date, "%lbM", Locale::Simplified), "%lbM");
        assert_eq!(
            fmt(date, "%lbM?大月?小月?", Locale::Simplified),
            "%lbM?大月?小月?"
        );
        assert_eq!(
            fmt(date, "%lbM!大月!小月!", Locale::Simplified),
            "%lbM!大月!小月!"
        );
        assert_eq!(
            fmt(date, "%lbM/大月/小月", Locale::Simplified),
            "%lbM/大月/小月"
        );
        assert_eq!(fmt(date, "a%x b%%", Locale::Simplified), "a%x b%");
        assert_eq!(
            fmt_public(date, "%zh-Hans%lY年%lM%lD"),
            "二〇二五年正月初一"
        );
        assert_eq!(fmt_public(date, "%zh-Hant%lM"), "正月");
        assert_eq!(fmt_public(lunar(2023, 12, 1, false), "%zh-Hant%lM"), "臘月");
        assert_eq!(fmt_public(date, "%lY%zh-Hant%lM"), "二〇二五%zh-Hant正月");
        assert_eq!(fmt_public(date, "%zh-Hans"), "");
        assert_eq!(fmt_public(date, "%lY%zh-Hans"), "二〇二五%zh-Hans");
    }
}
