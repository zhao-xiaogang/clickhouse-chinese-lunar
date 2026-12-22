#!/usr/bin/env python3
"""Generate src/lunar_table.rs from Hong Kong Observatory calendar text files.

The HKO Gregorian-Lunar Calendar Conversion Table covers 1901-2100. Each yearly
text file is downloaded from the official HKO site and verified against
tools/hko_sha256.txt before parsing.
"""

import argparse
import concurrent.futures
import datetime
import hashlib
import os
import re
import sys
import urllib.request

FIRST_YEAR = 1901
LAST_YEAR = 2100
URL_TEMPLATE = "https://www.hko.gov.hk/en/gts/time/calendar/text/files/T{year}e.txt"
EPOCH = datetime.date(1970, 1, 1)

# Critical new moon events listed by HKO as possibly differing by one day.
# Each entry is (Gregorian year, lunar month) whose first day is affected.
CRITICAL_MONTH_STARTS = [
    (2057, 9),
    (2089, 8),
    (2097, 7),
]

# Critical solar terms listed by HKO as possibly differing by one day.
# The 2021 Winter Solstice has already occurred and is confirmed as 2021-12-21,
# so it is no longer marked as uncertain.
CRITICAL_SOLAR_TERMS = [
    (2051, "Vernal Equinox"),
    (2083, "Spring Commences"),
    (2084, "Vernal Equinox"),
]

# Solar terms in the order they occur within a Gregorian year.
SOLAR_TERM_NAMES = [
    "Moderate Cold",
    "Severe Cold",
    "Spring Commences",
    "Spring Showers",
    "Insects Waken",
    "Vernal Equinox",
    "Bright & Clear",
    "Corn Rain",
    "Summer Commences",
    "Corn Forms",
    "Corn on Ear",
    "Summer Solstice",
    "Moderate Heat",
    "Great Heat",
    "Autumn Commences",
    "End of Heat",
    "White Dew",
    "Autumnal Equinox",
    "Cold Dew",
    "Frost",
    "Winter Commences",
    "Light Snow",
    "Heavy Snow",
    "Winter Solstice",
]
SOLAR_TERM_INDEX = {name: index for index, name in enumerate(SOLAR_TERM_NAMES)}

LINE_RE = re.compile(r"(\d{4})/(\d{1,2})/(\d{1,2})\s+(.*?)\s*$")
MONTH_RE = re.compile(r"(\d+)(?:st|nd|rd|th)\s+Lunar\s+month", re.IGNORECASE)


def day_number(year, month, day):
    return (datetime.date(year, month, day) - EPOCH).days


def load_manifest(manifest_path):
    expected = {}
    with open(manifest_path, "r", encoding="utf-8") as handle:
        for line in handle:
            line = line.strip()
            if not line:
                continue
            digest, name = line.split()
            expected[name.lstrip("*")] = digest.lower()
    return expected


def load_expected_hashes(manifest_path, skip_checksum):
    if skip_checksum:
        return {year: None for year in range(FIRST_YEAR, LAST_YEAR + 1)}

    if not os.path.exists(manifest_path):
        raise RuntimeError(
            "SHA256 manifest not found: {} (pass --skip-checksum to bypass verification)".format(manifest_path)
        )
    manifest = load_manifest(manifest_path)
    hashes = {}
    missing = []
    for year in range(FIRST_YEAR, LAST_YEAR + 1):
        name = "T{}e.txt".format(year)
        if name not in manifest:
            missing.append(name)
        else:
            hashes[year] = manifest[name]
    if missing:
        raise RuntimeError(
            "manifest {} is missing {} of {} entries (e.g. {})".format(
                manifest_path, len(missing), LAST_YEAR - FIRST_YEAR + 1, ", ".join(missing[:5])
            )
        )
    return hashes


def download_year(year, cache_dir, expected_hash):
    name = "T{}e.txt".format(year)
    path = os.path.join(cache_dir, name)
    if os.path.exists(path):
        with open(path, "rb") as handle:
            cached = handle.read()
        if expected_hash is None or hashlib.sha256(cached).hexdigest() == expected_hash:
            return path
        # Cached file does not match the expected hash; fetch a fresh copy below.

    url = URL_TEMPLATE.format(year=year)
    with urllib.request.urlopen(url, timeout=30) as response:
        data = response.read()

    if expected_hash is not None:
        actual = hashlib.sha256(data).hexdigest()
        if actual != expected_hash:
            raise RuntimeError(
                "checksum mismatch for {}: expected {}, got {}".format(name, expected_hash, actual)
            )

    # Write atomically only after checksum verification so failed downloads never poison the cache.
    tmp_path = path + ".tmp"
    with open(tmp_path, "wb") as handle:
        handle.write(data)
    os.replace(tmp_path, path)
    return path


def parse_hko_files(paths):
    starts = []
    solar_terms = []
    first_day_lunar = None
    month_start_day = None
    previous_day = None
    day_count = 0
    for year in range(FIRST_YEAR, LAST_YEAR + 1):
        year_terms = []
        with open(paths[year], "r", encoding="latin-1") as handle:
            for line in handle:
                match = LINE_RE.match(line.rstrip("\r\n"))
                if not match:
                    continue
                gy, gm, gd = int(match.group(1)), int(match.group(2)), int(match.group(3))
                parts = [
                    part.strip()
                    for part in re.split(r"\s{2,}", match.group(4).strip())
                    if part.strip()
                ]
                if not parts:
                    continue

                lunar_field = parts[0]
                current_day = day_number(gy, gm, gd)
                if previous_day is not None and current_day != previous_day + 1:
                    raise RuntimeError(
                        "non-consecutive Gregorian date at {:04d}-{:02d}-{:02d} in {}".format(
                            gy, gm, gd, paths[year]
                        )
                    )
                previous_day = current_day
                day_count += 1

                month_match = MONTH_RE.match(lunar_field)
                if month_match:
                    starts.append([gy, gm, gd, int(month_match.group(1))])
                    month_start_day = current_day
                else:
                    if not lunar_field.isdigit():
                        raise RuntimeError(
                            "unexpected lunar day field {!r} on {:04d}-{:02d}-{:02d}".format(
                                lunar_field, gy, gm, gd
                            )
                        )
                    lunar_day = int(lunar_field)
                    if month_start_day is None:
                        # 1901-01-01 falls inside the 11th lunar month of 1900.
                        first_day_lunar = lunar_day
                        month_start_day = current_day - (lunar_day - 1)
                    expected_lunar_day = current_day - month_start_day + 1
                    if not (1 <= lunar_day <= 30) or lunar_day != expected_lunar_day:
                        raise RuntimeError(
                            "lunar day mismatch on {:04d}-{:02d}-{:02d}: HKO says {}, expected {}".format(
                                gy, gm, gd, lunar_day, expected_lunar_day
                            )
                        )

                if len(parts) >= 3 and parts[2]:
                    term_name = parts[2]
                    if term_name not in SOLAR_TERM_INDEX:
                        raise RuntimeError("unknown solar term {!r} in {}".format(term_name, paths[year]))
                    year_terms.append((day_number(gy, gm, gd), SOLAR_TERM_INDEX[term_name]))

        year_terms.sort()
        if [index for _, index in year_terms] != list(range(len(SOLAR_TERM_NAMES))):
            raise RuntimeError("solar terms for {} are incomplete or out of order".format(year))
        solar_terms.extend(year_terms)

    if first_day_lunar is None:
        raise RuntimeError("could not read lunar day of 1901-01-01 from HKO data")

    expected_days = (datetime.date(LAST_YEAR, 12, 31) - datetime.date(FIRST_YEAR, 1, 1)).days + 1
    if day_count != expected_days:
        raise RuntimeError("expected {} daily records, parsed {}".format(expected_days, day_count))

    # 1901-01-01 belongs to the 11th lunar month of lunar year 1900. Reconstruct
    # the start of that month from the lunar day shown by HKO.
    first = datetime.date(FIRST_YEAR, 1, 1)
    month_start = first - datetime.timedelta(days=first_day_lunar - 1)
    starts.insert(0, [month_start.year, month_start.month, month_start.day, 11])
    return starts, solar_terms, day_count


def build_records(raw_starts):
    records = []
    lunar_year = 1900
    previous_month = None
    for index, (gy, gm, gd, month_number) in enumerate(raw_starts):
        is_leap = False
        if index > 0 and month_number == previous_month:
            is_leap = True
        elif index > 0 and month_number == 1:
            lunar_year = gy
        records.append({
            "start_day": day_number(gy, gm, gd),
            "year": lunar_year,
            "month": month_number,
            "is_leap": is_leap,
        })
        previous_month = month_number

    # Validate month ordering and month lengths.
    for index in range(len(records) - 1):
        current = records[index]
        following = records[index + 1]
        length = following["start_day"] - current["start_day"]
        if length not in (29, 30):
            raise RuntimeError("invalid lunar month length {} at index {}".format(length, index))
        current["length"] = length
        if following["is_leap"] and following["month"] != current["month"]:
            raise RuntimeError("leap month does not repeat previous month at index {}".format(index + 1))
        if not following["is_leap"]:
            expected_next = current["month"] % 12 + 1
            if following["month"] != expected_next:
                raise RuntimeError(
                    "unexpected month transition {} -> {} at index {}".format(
                        current["month"], following["month"], index
                    )
                )

    # HKO data ends at 2100-12-31, which is the first day of lunar 2100's 12th
    # month. The next lunar new year is 2101-01-29, so that month has 29 days.
    last = records[-1]
    if (last["year"], last["month"], last["is_leap"]) != (2100, 12, False):
        raise RuntimeError("unexpected last lunar month record")
    last["length"] = 29
    return records


def build_lunar_uncertain_ranges(records):
    ranges = []
    for year, month in CRITICAL_MONTH_STARTS:
        index = next(
            i for i, rec in enumerate(records)
            if rec["year"] == year and rec["month"] == month and not rec["is_leap"]
        )
        # A one-day shift of this month start also changes the length (big/small
        # month status) of the previous month, so mark both months as uncertain.
        range_start = records[index - 1]["start_day"]
        next_start = records[index + 1]["start_day"]
        ranges.append((range_start, next_start - 1))
    ranges.sort()
    return ranges


def build_solar_term_uncertain_ranges(solar_terms):
    solar_term_days = {}
    for day, index in solar_terms:
        year = (EPOCH + datetime.timedelta(days=day)).year
        solar_term_days[(year, SOLAR_TERM_NAMES[index])] = day
    ranges = []
    for year, term_name in CRITICAL_SOLAR_TERMS:
        day = solar_term_days[(year, term_name)]
        # The solar term may move one day earlier or later.
        ranges.append((day - 1, day + 1))
    ranges.sort()
    return ranges


def render(records, solar_terms, lunar_uncertain_ranges, solar_term_uncertain_ranges):
    min_day = day_number(1901, 1, 1)
    lines = [
        "// Generated by tools/generate_table.py. Do not edit by hand.",
        "//",
        "// Data source: Hong Kong Observatory Gregorian-Lunar Calendar Conversion",
        "// Table, 1901-2100 (https://www.hko.gov.hk/en/gts/time/conversion.htm).",
        "",
        "use crate::lunar::{MonthRecord, UncertainRange};",
        "",
        "pub const MIN_GREGORIAN_DAY: i32 = {};".format(min_day),
        "pub const MAX_GREGORIAN_DAY: i32 = {};".format(day_number(2100, 12, 31)),
        "",
        "pub const MIN_LUNAR_YEAR: u16 = 1900;",
        "pub const MAX_LUNAR_YEAR: u16 = 2100;",
        "",
        "pub const MONTHS: &[MonthRecord] = &[",
    ]
    for rec in records:
        lines.append(
            "    MonthRecord {{ start_day: {}, year: {}, month: {}, is_leap: {}, length: {} }},".format(
                rec["start_day"], rec["year"], rec["month"], "true" if rec["is_leap"] else "false", rec["length"]
            )
        )
    lines.append("];")
    lines.append("")
    lines.append("// Packed as ((day - MIN_GREGORIAN_DAY) << 5) | solar_term_index.")
    lines.append("pub const SOLAR_TERMS: &[u32] = &[")
    for offset in range(0, len(solar_terms), 8):
        chunk = solar_terms[offset:offset + 8]
        packed = [((day - min_day) << 5) | index for day, index in chunk]
        lines.append("    " + ", ".join(str(value) for value in packed) + ",")
    lines.append("];")
    lines.append("")
    lines.append("pub const LUNAR_UNCERTAIN_RANGES: &[UncertainRange] = &[")
    for start, end in lunar_uncertain_ranges:
        lines.append(
            "    UncertainRange {{ start_day: {}, end_day: {} }},".format(start, end)
        )
    lines.append("];")
    lines.append("")
    lines.append("pub const SOLAR_TERM_UNCERTAIN_RANGES: &[UncertainRange] = &[")
    for start, end in solar_term_uncertain_ranges:
        lines.append(
            "    UncertainRange {{ start_day: {}, end_day: {} }},".format(start, end)
        )
    lines.append("];")
    lines.append("")
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--cache-dir", default="tmp/hko_calendar", help="directory for cached HKO text files")
    parser.add_argument("--output", default="src/lunar_table.rs", help="output Rust source file")
    parser.add_argument("--manifest", default="tools/hko_sha256.txt", help="SHA256 manifest for HKO files")
    parser.add_argument("--skip-checksum", action="store_true", help="skip SHA256 manifest verification (for custom inputs)")
    args = parser.parse_args()

    os.makedirs(args.cache_dir, exist_ok=True)
    hashes = load_expected_hashes(args.manifest, args.skip_checksum)

    paths = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as executor:
        futures = {
            executor.submit(download_year, year, args.cache_dir, hashes[year]): year
            for year in range(FIRST_YEAR, LAST_YEAR + 1)
        }
        for future in concurrent.futures.as_completed(futures):
            year = futures[future]
            paths[year] = future.result()

    raw_starts, solar_terms, verified_days = parse_hko_files(paths)
    records = build_records(raw_starts)
    lunar_uncertain_ranges = build_lunar_uncertain_ranges(records)
    solar_term_uncertain_ranges = build_solar_term_uncertain_ranges(solar_terms)
    output = render(records, solar_terms, lunar_uncertain_ranges, solar_term_uncertain_ranges)
    os.makedirs(os.path.dirname(os.path.abspath(args.output)), exist_ok=True)
    with open(args.output, "w", encoding="utf-8") as handle:
        handle.write(output)
    checksum_note = "checksum verification skipped" if args.skip_checksum else "{} SHA256 checksums verified".format(len(hashes))
    print("wrote {} with {} lunar months, {} solar terms, {} lunar uncertain range(s) and {} solar term uncertain range(s); {}; verified {} daily lunar dates".format(
        args.output,
        len(records),
        len(solar_terms),
        len(lunar_uncertain_ranges),
        len(solar_term_uncertain_ranges),
        checksum_note,
        verified_days,
    ))


if __name__ == "__main__":
    sys.exit(main())
