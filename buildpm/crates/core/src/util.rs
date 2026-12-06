//! Small dependency-free helpers: calendar dates, money formatting, text matching.
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// A calendar date stored as days since 1970-01-01. Serialises as "YYYY-MM-DD".
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Date(pub i32);

impl Date {
    pub fn from_ymd(y: i32, m: u32, d: u32) -> Date {
        // Howard Hinnant's days_from_civil
        let y = if m <= 2 { y - 1 } else { y };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = (y - era * 400) as i64;
        let mp = (m as i64 + 9) % 12;
        let doy = (153 * mp + 2) / 5 + d as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Date((era as i64 * 146097 + doe - 719468) as i32)
    }
    pub fn ymd(self) -> (i32, u32, u32) {
        let z = self.0 as i64 + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        ((if m <= 2 { y + 1 } else { y }) as i32, m, d)
    }
    pub fn parse(s: &str) -> Option<Date> {
        let s = s.trim();
        let s = s.get(..10).unwrap_or(s);
        let mut it = s.split('-');
        let y: i32 = it.next()?.parse().ok()?;
        let m: u32 = it.next()?.parse().ok()?;
        let d: u32 = it.next()?.parse().ok()?;
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return None;
        }
        Some(Date::from_ymd(y, m, d))
    }
    /// 0 = Monday .. 6 = Sunday.
    pub fn weekday(self) -> u32 {
        ((self.0 as i64 + 3).rem_euclid(7)) as u32
    }
    pub fn is_workday(self) -> bool {
        self.weekday() < 5
    }
    pub fn add_days(self, n: i32) -> Date {
        Date(self.0 + n)
    }
    /// Move forward to the next workday if on a weekend.
    pub fn next_workday_on_or_after(self) -> Date {
        let mut d = self;
        while !d.is_workday() {
            d = d.add_days(1);
        }
        d
    }
    /// Add `n` working days (n may be 0 or negative).
    pub fn add_workdays(self, n: i32) -> Date {
        let mut d = self;
        let step = if n >= 0 { 1 } else { -1 };
        let mut left = n.abs();
        while left > 0 {
            d = d.add_days(step);
            if d.is_workday() {
                left -= 1;
            }
        }
        d
    }
    /// Working days from self to other (other - self), counting weekdays in (self, other].
    pub fn workdays_until(self, other: Date) -> i32 {
        if other == self {
            return 0;
        }
        let (a, b, sign) = if other > self { (self, other, 1) } else { (other, self, -1) };
        let mut n = 0;
        let mut d = a;
        while d < b {
            d = d.add_days(1);
            if d.is_workday() {
                n += 1;
            }
        }
        n * sign
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (y, m, d) = self.ymd();
        write!(f, "{:04}-{:02}-{:02}", y, m, d)
    }
}
impl Serialize for Date {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}
impl<'de> Deserialize<'de> for Date {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Date, D::Error> {
        let s = String::deserialize(d)?;
        Date::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("bad date '{s}', want YYYY-MM-DD")))
    }
}

/// Money in cents.
pub type Cents = i64;

pub fn money(c: Cents) -> String {
    let neg = c < 0;
    let c = c.abs();
    let dollars = c / 100;
    let cents = c % 100;
    let mut s = dollars.to_string();
    let mut out = String::new();
    while s.len() > 3 {
        let tail = s.split_off(s.len() - 3);
        out = format!(",{tail}{out}");
    }
    out = format!("{s}{out}");
    let body = if cents == 0 { format!("${out}") } else { format!("${out}.{cents:02}") };
    if neg { format!("-{body}") } else { body }
}

/// Money rounded to whole dollars, for aggregates (forecasts, totals).
pub fn money_round(c: Cents) -> String {
    money(((c as f64) / 100.0).round() as Cents * 100)
}

pub fn dollars(d: f64) -> Cents {
    (d * 100.0).round() as Cents
}

/// Lowercase and strip non-alphanumerics so "Joe's Plumbing" == "joes plumbing".
pub fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn fmt_len_in(inches: f64) -> String {
    let total = inches.round() as i64;
    let ft = total / 12;
    let inch = total % 12;
    if ft == 0 {
        format!("{inch}\"")
    } else if inch == 0 {
        format!("{ft}'")
    } else {
        format!("{ft}'-{inch}\"")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_roundtrip() {
        let d = Date::from_ymd(2026, 12, 6);
        assert_eq!(d.to_string(), "2026-12-06");
        assert_eq!(d.weekday(), 6); // Sunday
        assert_eq!(Date::parse("2027-01-01").unwrap().ymd(), (2027, 1, 1));
        assert_eq!(Date::from_ymd(1970, 1, 1).0, 0);
        assert_eq!(Date::from_ymd(2024, 2, 29).add_days(1).to_string(), "2024-03-01");
    }
    #[test]
    fn workdays() {
        let fri = Date::from_ymd(2026, 12, 4);
        assert_eq!(fri.weekday(), 4);
        assert_eq!(fri.add_workdays(1).to_string(), "2026-12-07");
        assert_eq!(fri.workdays_until(Date::from_ymd(2026, 12, 11)), 5);
        assert_eq!(Date::from_ymd(2026, 12, 11).workdays_until(fri), -5);
    }
    #[test]
    fn money_fmt() {
        assert_eq!(money(123456789), "$1,234,567.89");
        assert_eq!(money(500000), "$5,000");
        assert_eq!(money(-250), "-$2.50");
    }
    #[test]
    fn norm_names() {
        assert_eq!(norm("Joe's  Plumbing, LLC"), "joes plumbing llc");
    }
}
