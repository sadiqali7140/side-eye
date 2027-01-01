//! Days and wording for time. A day can start at any hour from midnight to 6 AM.
use chrono::{Datelike, Duration, Local, LocalResult, NaiveDate, NaiveDateTime, TimeZone, Timelike};

/// Seconds since 1970, UTC.
pub type Ts = i64;
/// A calendar day as a day count, so a week is a plain subtraction.
pub type Day = i32;

pub fn now() -> Ts {
    chrono::Utc::now().timestamp()
}
pub fn local(t: Ts) -> NaiveDateTime {
    Local.timestamp_opt(t, 0).single().map(|d| d.naive_local()).unwrap_or_default()
}
pub fn from_local(n: NaiveDateTime) -> Ts {
    match Local.from_local_datetime(&n) {
        LocalResult::Single(d) | LocalResult::Ambiguous(d, _) => d.timestamp(),
        // the hour that daylight saving skips
        LocalResult::None => Local.from_local_datetime(&(n + Duration::hours(1))).earliest().map(|d| d.timestamp()).unwrap_or(0),
    }
}
pub fn day_of(t: Ts, start_hour: u32) -> Day {
    (local(t) - Duration::hours(start_hour as i64)).date().num_days_from_ce()
}
pub fn day_start(day: Day, start_hour: u32) -> Ts {
    from_local(date(day).and_hms_opt(start_hour, 0, 0).unwrap_or_default())
}
pub fn date(day: Day) -> NaiveDate {
    NaiveDate::from_num_days_from_ce_opt(day).unwrap_or_default()
}
/// The same date three months earlier, or the last day of a shorter month.
pub fn three_months_before(day: Day) -> Day {
    date(day).checked_sub_months(chrono::Months::new(3)).map_or(0, |d| d.num_days_from_ce())
}
/// Monday is 0.
pub fn weekday(day: Day) -> i32 {
    date(day).weekday().num_days_from_monday() as i32
}
/// The same clock time a number of days earlier, whatever daylight saving did in between.
pub fn days_ago(t: Ts, days: i64) -> Ts {
    from_local(local(t) - Duration::days(days))
}
pub fn hour(t: Ts) -> u32 {
    local(t).hour()
}

pub const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// "3h 02m", "48m", "<1m". Minutes always round down, so totals never overstate.
pub fn span(secs: i64) -> String {
    let m = secs.max(0) / 60;
    if m >= 60 { format!("{}h {:02}m", m / 60, m % 60) } else if m == 0 && secs > 0 { "<1m".into() } else { format!("{m}m") }
}
/// The same, as Cece says it.
pub fn spoken(secs: i64) -> String {
    let m = secs / 60;
    let one = |n: i64, w: &str| if n == 1 { format!("1 {w}") } else { format!("{n} {w}s") };
    if secs < 60 { one(secs.max(1), "second") } else if m < 60 { one(m, "minute") } else if m % 60 < 5 { one(m / 60, "hour") } else { format!("{}h {:02}m", m / 60, m % 60) }
}
/// "2:14 AM"
pub fn clock(t: Ts) -> String {
    let n = local(t);
    let (pm, h) = n.hour12();
    format!("{h}:{:02} {}", n.minute(), if pm { "PM" } else { "AM" })
}
/// "11 to 17 January", "28 December to 3 January"
pub fn week_label(monday: Day) -> String {
    let (a, b) = (date(monday), date(monday + 6));
    let m = |d: NaiveDate| MONTHS[d.month0() as usize];
    if a.month() == b.month() { format!("{} to {} {}", a.day(), b.day(), m(b)) } else { format!("{} {} to {} {}", a.day(), &m(a)[..3], b.day(), &m(b)[..3]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> Ts {
        from_local(NaiveDate::from_ymd_opt(y, mo, d).unwrap().and_hms_opt(h, mi, 0).unwrap())
    }
    #[test]
    fn a_day_starts_at_four() {
        let a = day_of(at(2027, 1, 19, 3, 59), 4);
        assert_eq!(a + 1, day_of(at(2027, 1, 19, 4, 0), 4));
        assert_eq!(day_start(a + 1, 4), at(2027, 1, 19, 4, 0));
        assert_eq!(weekday(a), 0);
    }
    #[test]
    fn words() {
        assert_eq!(span(3 * 3600 + 125), "3h 02m");
        assert_eq!(span(59), "<1m");
        assert_eq!(span(0), "0m");
        assert_eq!(spoken(40), "40 seconds");
        assert_eq!(spoken(3700), "1 hour");
        assert_eq!(clock(at(2027, 1, 19, 0, 14)), "12:14 AM");
        let mon = day_of(at(2027, 1, 11, 12, 0), 4);
        assert_eq!(week_label(mon), "11 to 17 January");
        assert_eq!(week_label(mon - 14), "28 Dec to 3 Jan");
    }
}
