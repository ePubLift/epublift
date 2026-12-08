//! The Published date: what `dc:date` holds (W3C date-time, often only a
//! year or a year and month; Calibre writes `1999-08-02T21:00:00+00:00`),
//! read for display and written back as `YYYY-MM-DD` when a day is picked.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Date {
    Year(i32),
    Month(i32, u32),
    Day(i32, u32, u32),
}

/// The date at the start of `s`, or `None` when it is not one. The time
/// part is ignored: the day shown is the one written.
pub fn parse(s: &str) -> Option<Date> {
    let s = s.trim();
    let head = s.split(['T', ' ']).next().unwrap_or("");
    let mut it = head.split('-');
    let y = it.next()?;
    if y.len() != 4 || !y.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let y: i32 = y.parse().ok()?;
    let num = |p: Option<&str>| -> Option<Option<u32>> {
        match p {
            None => Some(None),
            Some(v) if v.len() == 2 && v.bytes().all(|b| b.is_ascii_digit()) => {
                Some(Some(v.parse().ok()?))
            }
            Some(_) => None,
        }
    };
    let m = num(it.next())?;
    let d = num(it.next())?;
    if it.next().is_some() {
        return None;
    }
    match (m, d) {
        (None, _) => Some(Date::Year(y)),
        (Some(m), None) if (1..=12).contains(&m) => Some(Date::Month(y, m)),
        (Some(m), Some(d)) if (1..=12).contains(&m) && (1..=days_in_month(y, m)).contains(&d) => {
            Some(Date::Day(y, m, d))
        }
        _ => None,
    }
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// 0 Monday … 6 Sunday (Sakamoto's method, proleptic Gregorian).
pub fn weekday(y: i32, m: u32, d: u32) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    let sun0 = (y + y.div_euclid(4) - y.div_euclid(100)
        + y.div_euclid(400)
        + T[m as usize - 1]
        + d as i32)
        .rem_euclid(7);
    ((sun0 + 6) % 7) as u32
}

pub fn iso(y: i32, m: u32, d: u32) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

/// Today in UTC (enough for "where the calendar opens" on an empty field).
pub fn today() -> (i32, u32, u32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    civil(secs.div_euclid(86_400))
}

/// Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
pub fn civil(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400 + i64::from(m <= 2)) as i32;
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_books_carry() {
        assert_eq!(
            parse("1999-08-02T21:00:00+00:00"),
            Some(Date::Day(1999, 8, 2))
        );
        assert_eq!(parse("2005-03-01"), Some(Date::Day(2005, 3, 1)));
        assert_eq!(parse("2005-03"), Some(Date::Month(2005, 3)));
        assert_eq!(parse(" 1867 "), Some(Date::Year(1867)));
        assert_eq!(parse("2001-02-29"), None);
        assert_eq!(parse("2000-02-29"), Some(Date::Day(2000, 2, 29)));
        assert_eq!(parse("Unknown"), None);
        assert_eq!(parse("05/03/2001"), None);
        assert_eq!(parse(""), None);
    }

    #[test]
    fn weekdays_and_today() {
        assert_eq!(weekday(2026, 12, 1), 1); // a Tuesday
        assert_eq!(weekday(1970, 1, 1), 3); // a Thursday
        assert_eq!(weekday(2000, 2, 29), 1); // a Tuesday
        let (y, m, d) = today();
        assert!(y >= 2026 && (1..=12).contains(&m) && d >= 1 && d <= days_in_month(y, m));
        assert_eq!(iso(987, 1, 9), "0987-01-09");
    }
}
