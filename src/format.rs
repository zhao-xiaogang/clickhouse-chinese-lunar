/// Chinese lunar date formatter (Simplified Chinese).
use crate::lunar::{civil_from_days, LunarDate};
use crate::solar_terms::{solar_term_index, solar_term_name};

const DIGITS: [&str; 10] = ["", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
const YEAR_DIGITS: [&str; 10] = ["〇", "一", "二", "三", "四", "五", "六", "七", "八", "九"];

const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];

const ZODIAC: [&str; 12] = [
    "鼠", "牛", "虎", "兔", "龙", "蛇", "马", "羊", "猴", "鸡", "狗", "猪",
];

const LUNAR_MONTHS: [&str; 12] = [
    "正月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "冬月", "腊月",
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

fn push_lunar_month(out: &mut Vec<u8>, month: u8, is_leap: bool) {
    if is_leap {
        push_str(out, "闰");
    }
    if (1..=12).contains(&month) {
        push_str(out, LUNAR_MONTHS[(month - 1) as usize]);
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

fn push_zodiac(out: &mut Vec<u8>, year: u16) {
    let index = (((year as i64 - 4) % 12 + 12) % 12) as usize;
    push_str(out, ZODIAC[index]);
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

fn append_lunar_specifier(out: &mut Vec<u8>, spec: u8, date: LunarDate) {
    match spec {
        b'Y' => push_chinese_year(out, date.year as u32),
        b'y' => push_arabic(out, date.year as u32),
        b'M' => push_lunar_month(out, date.month, date.is_leap),
        b'm' => push_arabic(out, date.month as u32),
        b'L' => {
            if date.is_leap {
                push_str(out, "闰");
            }
        }
        b'D' => push_lunar_day(out, date.day),
        b'd' => push_arabic(out, date.day as u32),
        b'G' => push_ganzhi_year(out, date.year),
        b'Z' => push_zodiac(out, date.year),
        b'P' => push_str(out, MOON_PHASES[moon_phase_index(date.day)]),
        _ => {}
    }
}

fn append_gregorian_specifier(out: &mut Vec<u8>, spec: u8, (year, month, day): (i32, u8, u8)) {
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
        _ => {}
    }
}

enum Token<'a> {
    Literal(&'a [u8]),
    LunarSpec(u8),
    GregorianSpec(u8),
    Conditional {
        kind: u8,
        true_branch: &'a [u8],
        false_branch: &'a [u8],
    },
}

/// Borrows the last format from the current input block. Reuse token storage
/// even when adjacent rows have different formats.
#[derive(Default)]
pub(crate) struct ParsedFormat<'a> {
    source: &'a [u8],
    tokens: Vec<Token<'a>>,
    pub(crate) has_throw: bool,
}

impl<'a> ParsedFormat<'a> {
    pub(crate) fn update(&mut self, format: &'a [u8]) {
        if self.source != format {
            self.source = format;
            self.tokens.clear();
            self.has_throw = parse_tokens(format, &mut self.tokens);
        }
    }

    pub(crate) fn render(&self, date: LunarDate, day_number: i32, out: &mut Vec<u8>) {
        render_tokens(&self.tokens, date, day_number, out);
    }
}

fn is_conditional_delimiter(byte: u8) -> bool {
    matches!(byte, b'/' | b'|' | b'~' | b'@' | b'#' | b'^')
}

fn is_conditional_kind(kind: u8) -> bool {
    matches!(kind, b'M' | b'D' | b'S' | b'B' | b'E' | b'T')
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

/// Fill the token list and return whether a top-level `%throw` was present.
/// Conditional branches are literal slices (never parsed for placeholders), and
/// invalid fragments emit their leading `%` as literal text so scanning continues.
fn parse_tokens<'a>(format: &'a [u8], tokens: &mut Vec<Token<'a>>) -> bool {
    let mut has_throw = false;
    let mut position = 0usize;

    while position < format.len() {
        if format[position] != b'%' {
            let start = position;
            while position < format.len() && format[position] != b'%' {
                position += 1;
            }
            tokens.push(Token::Literal(&format[start..position]));
            continue;
        }

        let start = position;
        if start + 1 >= format.len() {
            tokens.push(Token::Literal(&format[start..start + 1]));
            break;
        }

        let next = format[start + 1];
        if next == b'%' {
            tokens.push(Token::Literal(&format[start..start + 1]));
            position = start + 2;
            continue;
        }

        if format[start + 1..].starts_with(b"throw") {
            has_throw = true;
            position = start + 6;
            continue;
        }

        if next == b'l' && start + 4 < format.len() && format[start + 2] == b'b' {
            let kind = format[start + 3];
            let delimiter = format[start + 4];
            if is_conditional_kind(kind) && is_conditional_delimiter(delimiter) {
                let rest_start = start + 5;
                let rest = &format[rest_start..];
                if let Some(first_end) = rest.iter().position(|&b| b == delimiter) {
                    let second_start = rest_start + first_end + 1;
                    let rest2 = &format[second_start..];
                    if let Some(second_end) = rest2.iter().position(|&b| b == delimiter) {
                        tokens.push(Token::Conditional {
                            kind,
                            true_branch: &format[rest_start..rest_start + first_end],
                            false_branch: &rest2[..second_end],
                        });
                        position = second_start + second_end + 1;
                        continue;
                    }
                }
            }
        }

        if (next == b'l' || next == b'g') && start + 2 < format.len() {
            let spec = format[start + 2];
            if next == b'l' && is_lunar_spec(spec) {
                tokens.push(Token::LunarSpec(spec));
                position = start + 3;
                continue;
            }
            if next == b'g' && is_gregorian_spec(spec) {
                tokens.push(Token::GregorianSpec(spec));
                position = start + 3;
                continue;
            }
        }

        tokens.push(Token::Literal(&format[start..start + 1]));
        position = start + 1;
    }

    has_throw
}

fn render_tokens(tokens: &[Token], date: LunarDate, day_number: i32, out: &mut Vec<u8>) {
    // Cache both hits and misses for this day, never across rows.
    let mut term_index = None;
    let mut term = || *term_index.get_or_insert_with(|| solar_term_index(day_number));
    let mut gregorian = None;
    for token in tokens {
        match token {
            Token::Literal(bytes) => out.extend_from_slice(bytes),
            Token::LunarSpec(b'T') => {
                if let Some(index) = term() {
                    push_str(out, solar_term_name(index));
                }
            }
            Token::LunarSpec(spec) => append_lunar_specifier(out, *spec, date),
            Token::GregorianSpec(b'A') => {
                let weekday = (day_number + 3).rem_euclid(7) as usize;
                push_str(out, WEEKDAYS[weekday]);
            }
            Token::GregorianSpec(spec) => {
                let civil = gregorian.get_or_insert_with(|| civil_from_days(day_number));
                append_gregorian_specifier(out, *spec, *civil);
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
                    b'T' => term().is_some(),
                    _ => false,
                };
                out.extend_from_slice(if condition { true_branch } else { false_branch });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ParsedFormat;
    use crate::lunar::{days_from_civil, to_lunar};

    fn fmt_at(year: i32, month: u32, day: u32, format: &str) -> String {
        let day_number = days_from_civil(year, month, day);
        let date = to_lunar(day_number).unwrap();
        let mut parsed = ParsedFormat::default();
        parsed.update(format.as_bytes());
        let mut out = Vec::new();
        parsed.render(date, day_number, &mut out);
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn repeated_and_changed_formats_use_the_current_row() {
        let mut parsed = ParsedFormat::default();
        let mut out = Vec::new();
        for (day, format, expected, strict) in [
            (3, "%lD%lT%throw", "初六立春", true),
            (4, "%lD%lT%throw", "初七", true),
            (4, "", "", false),
            (4, "%lM", "正月", false),
            (4, "%lD", "初七", false),
            (3, "%lD%lT%throw", "初六立春", true),
        ] {
            let day_number = days_from_civil(2025, 2, day);
            parsed.update(format.as_bytes());
            out.clear();
            parsed.render(to_lunar(day_number).unwrap(), day_number, &mut out);
            assert_eq!(out, expected.as_bytes(), "{format:?}");
            assert_eq!(parsed.has_throw, strict, "{format:?}");
        }
    }

    #[test]
    fn basic_formats() {
        assert_eq!(fmt_at(2025, 1, 29, "%lY年%lM%lD"), "二〇二五年正月初一");
        assert_eq!(
            fmt_at(2025, 1, 29, "%lG年(%lZ) %lM%lD"),
            "乙巳年(蛇) 正月初一"
        );
        assert_eq!(fmt_at(2025, 1, 29, "%ly-%lm-%ld"), "2025-1-1");
        assert_eq!(fmt_at(2025, 1, 29, "%gY-%gm-%gd"), "2025-1-29");
        assert_eq!(fmt_at(2025, 1, 29, "%gC年%gM%gD"), "二〇二五年一月二十九日");
        assert_eq!(fmt_at(2025, 1, 29, "%lY%%"), "二〇二五%");
        assert_eq!(fmt_at(2025, 1, 29, "%gY-%gm-%gd %gA"), "2025-1-29 星期三");
    }

    #[test]
    fn leap_month_and_month_names() {
        assert_eq!(fmt_at(2023, 3, 22, "%lY年%lM%lD"), "二〇二三年闰二月初一");
        assert_eq!(fmt_at(2023, 3, 22, "%lL|%lm"), "闰|2");
        assert_eq!(fmt_at(2024, 2, 9, "%lM%lD"), "腊月三十");
        assert_eq!(fmt_at(2023, 1, 22, "%lZ"), "兔");
        assert_eq!(fmt_at(2024, 2, 10, "%lZ"), "龙");
    }

    #[test]
    fn solar_term_format() {
        assert_eq!(
            fmt_at(2025, 2, 3, "%lY年%lM%lD %lT"),
            "二〇二五年正月初六 立春"
        );
        assert_eq!(fmt_at(2025, 3, 5, "%lT"), "惊蛰");
        assert_eq!(fmt_at(2025, 1, 29, "%lT"), "");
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
            assert_eq!(fmt_at(year, month, day, "%gA"), name);
        }
    }

    #[test]
    fn moon_phase_formats() {
        let expected = [
            (2025, 1, 29, "🌑"),
            (2025, 1, 30, "🌒"),
            (2025, 2, 4, "🌓"),
            (2025, 2, 12, "🌕"),
            (2025, 2, 19, "🌗"),
            (2025, 2, 26, "🌘"),
            (2025, 2, 27, "🌑"),
        ];
        for (year, month, day, phase) in expected {
            assert_eq!(fmt_at(year, month, day, "%lP"), phase);
        }
    }

    #[test]
    fn day_names() {
        let expected = [
            (2025, 1, 29, "初一"),
            (2025, 2, 7, "初十"),
            (2025, 2, 8, "十一"),
            (2025, 2, 17, "二十"),
            (2025, 2, 18, "廿一"),
            (2025, 2, 26, "廿九"),
            (2025, 2, 27, "三十"),
        ];
        for (year, month, day, name) in expected {
            assert_eq!(fmt_at(year, month, day, "%lD"), name);
        }
    }

    #[test]
    fn gregorian_month_day() {
        assert_eq!(fmt_at(2024, 12, 31, "%gY-%gm-%gd"), "2024-12-31");
        assert_eq!(fmt_at(2024, 2, 10, "%gC年%gM%gD"), "二〇二四年二月十日");
    }

    #[test]
    fn conditional_formats() {
        assert_eq!(
            fmt_at(2025, 1, 29, "%lY年%lM%lD %lbM/大月/小月/"),
            "二〇二五年正月初一 大月"
        );
        assert_eq!(fmt_at(2023, 3, 22, "%lbM/大月/小月/"), "小月");

        assert_eq!(
            fmt_at(2057, 9, 28, "%lY年%lM%lD%lbD/不确定//"),
            "二〇五七年九月初一不确定"
        );
        assert_eq!(fmt_at(2025, 1, 29, "%lbD/不确定//"), "");
        assert_eq!(fmt_at(2051, 3, 20, "%lbS/可能是//"), "可能是");
        assert_eq!(fmt_at(2025, 3, 20, "%lbS/可能是//"), "");

        assert_eq!(fmt_at(2025, 1, 29, "%lbB/月初//"), "月初");
        assert_eq!(fmt_at(2025, 1, 30, "%lbB/月初//"), "");
        assert_eq!(fmt_at(2025, 2, 27, "%lbE/月末//"), "月末");
        assert_eq!(fmt_at(2025, 2, 26, "%lbE/月末//"), "");

        assert_eq!(fmt_at(2025, 2, 3, "%lbT/节气//"), "节气");
        assert_eq!(fmt_at(2025, 1, 29, "%lbT/节气//"), "");

        for delimiter in ['/', '|', '~', '@', '#', '^'] {
            let format = format!("%lbM{}大月{}小月{}", delimiter, delimiter, delimiter);
            assert_eq!(fmt_at(2025, 1, 29, &format), "大月");
        }
    }

    #[test]
    fn conditional_branches_are_literal() {
        // Branch text is never parsed for placeholders or nested conditionals.
        assert_eq!(fmt_at(2025, 1, 29, "%lbM/%lM大/%lM小/"), "%lM大");
        assert_eq!(fmt_at(2023, 3, 22, "%lbM/%lM大/%lM小/"), "%lM小");
        assert_eq!(fmt_at(2025, 1, 29, "%lM%lbM/大/小/"), "正月大");
        assert_eq!(fmt_at(2025, 1, 29, "%lbM/%lbD|是|否|/不是/"), "%lbD|是|否|");
        assert_eq!(fmt_at(2057, 9, 28, "%lbD/%throw//"), "%throw");
        assert_eq!(fmt_at(2025, 1, 29, "%lbD/A/%throw/"), "%throw");
    }

    #[test]
    fn incomplete_conditional_does_not_swallow_later_specifiers() {
        // %lbM/ fails (only one more '/'), %lbT|X|Y/| is still parsed successfully.
        // For %lbT, true branch is "X" and false branch is "Y/".
        assert_eq!(fmt_at(2025, 2, 3, "%lbM/A%lbT|X|Y/|"), "%lbM/AX");
        assert_eq!(fmt_at(2025, 1, 29, "%lbM/A%lbT|X|Y/|"), "%lbM/AY/");

        // A long run of conditionals must finish quickly without exponential backtracking.
        let mut s = "%lbM/".repeat(200);
        s.push_str("%lM");
        let out = fmt_at(2025, 1, 29, &s);
        assert!(out.ends_with("正月"));
        assert!(out.starts_with("%lbM"));
    }

    #[test]
    fn invalid_formats_are_literal() {
        assert_eq!(fmt_at(2025, 1, 29, "%l"), "%l");
        assert_eq!(fmt_at(2025, 1, 29, "%x"), "%x");
        assert_eq!(fmt_at(2025, 1, 29, "%lX"), "%lX");
        assert_eq!(fmt_at(2025, 1, 29, "%lbM"), "%lbM");
        assert_eq!(fmt_at(2025, 1, 29, "%lbM?大月?小月?"), "%lbM?大月?小月?");
        assert_eq!(fmt_at(2025, 1, 29, "%lbM/大月/小月"), "%lbM/大月/小月");
        assert_eq!(fmt_at(2025, 1, 29, "a%x b%%"), "a%x b%");
        assert_eq!(fmt_at(2025, 1, 29, "%lbM?%lY?"), "%lbM?二〇二五?");
    }

    #[test]
    fn throw_marker_rules() {
        assert_eq!(
            fmt_at(2025, 1, 29, "%lY年%lM%lD%throw"),
            "二〇二五年正月初一"
        );
        assert_eq!(fmt_at(2025, 1, 29, "%%throw"), "%throw");
        assert_eq!(fmt_at(2025, 1, 29, "%%%throw"), "%");

        let mut parsed = ParsedFormat::default();
        for (format, strict) in [
            ("%throw", true),
            ("%lY%throw", true),
            ("%%%throw", true),
            ("%%throw", false),
            ("%lY%%throw", false),
            ("%thro", false),
            ("%lbD/%throw//", false),
            ("%lbD/A/%throw/", false),
            ("%throws", true),
        ] {
            parsed.update(format.as_bytes());
            assert_eq!(parsed.has_throw, strict, "{format:?}");
        }
        assert_eq!(fmt_at(2025, 1, 29, "%throws"), "s");
    }
}
