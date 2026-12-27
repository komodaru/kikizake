//! The calendar of the C locale in UTC, as the cases of gmtime_r, timegm and strftime expect it.
//! Whole cycles of 400 years are taken at once, and the years within a cycle one at a time.

const DAY: i64 = 86_400;
/// the days of 400 years, from any year on
const CYCLE: i64 = 146_097;
const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

#[derive(Clone, Copy)]
/// the number fields of a struct tm, the year whole
pub struct Fields {
    pub second: i64,
    pub minute: i64,
    pub hour: i64,
    pub day: i64,
    /// from 0
    pub month: i64,
    pub year: i64,
    /// 0 is Sunday
    pub weekday: i64,
    /// from 0
    pub yearday: i64,
}

const fn leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

const fn days_of_year(year: i64) -> i64 {
    if leap(year) { 366 } else { 365 }
}

fn days_of_month(year: i64, month: i64) -> i64 {
    match month {
        1 => 28_i64.saturating_add(i64::from(leap(year))),
        3 | 5 | 8 | 10 => 30,
        _ => 31,
    }
}

/// gmtime_r
pub fn broken_down(time: i64) -> Fields {
    let mut days = time.div_euclid(DAY);
    let rest = time.rem_euclid(DAY);
    let weekday = days.saturating_add(4).rem_euclid(7);
    let mut year = days.div_euclid(CYCLE).saturating_mul(400).saturating_add(1970);
    days = days.rem_euclid(CYCLE);
    while days >= days_of_year(year) {
        days = days.saturating_sub(days_of_year(year));
        year = year.saturating_add(1);
    }
    let yearday = days;
    let mut month = 0;
    while days >= days_of_month(year, month) {
        days = days.saturating_sub(days_of_month(year, month));
        month = i64::saturating_add(month, 1);
    }
    Fields { second: rest % 60, minute: rest / 60 % 60, hour: rest / 3600, day: days.saturating_add(1), month, year, weekday, yearday }
}

/// timegm: fields out of range are carried
pub fn seconds(fields: &Fields) -> i64 {
    let year = fields.year.saturating_add(fields.month.div_euclid(12));
    let month = fields.month.rem_euclid(12);
    let cycles = year.saturating_sub(1970).div_euclid(400);
    let mut days = cycles.saturating_mul(CYCLE);
    for passed in 1970..year.saturating_sub(cycles.saturating_mul(400)) {
        days = days.saturating_add(days_of_year(passed));
    }
    for passed in 0..month {
        days = days.saturating_add(days_of_month(year, passed));
    }
    days = days.saturating_add(fields.day).saturating_sub(1);
    days.saturating_mul(DAY).saturating_add(fields.hour.saturating_mul(3600)).saturating_add(fields.minute.saturating_mul(60)).saturating_add(fields.second)
}

/// what macOS's timegm answers, None where it gives -1. The minute the fields carry to (the
/// seconds left out when they are out of range), or else the whole time with the seconds
/// carried too, must not be before 1900, and the year must fit tm_year
pub fn timegm(fields: &Fields) -> Option<i64> {
    let fits = |second| {
        let year = broken_down(seconds(&Fields { second, ..*fields })).year.saturating_sub(1900);
        (0..=i64::from(i32::MAX)).contains(&year)
    };
    let second = if (0..60).contains(&fields.second) { fields.second } else { 0 };
    let time = seconds(fields);
    let held = broken_down(time).year.saturating_sub(1900) <= i64::from(i32::MAX);
    (held && (fits(second) || fits(fields.second))).then_some(time)
}

/// the ISO 8601 week: its year and number (the week of a day is the week of its Thursday)
fn week(fields: &Fields) -> (i64, i64) {
    let from_monday = fields.weekday.saturating_add(6) % 7;
    let thursday = seconds(fields).saturating_add(3_i64.saturating_sub(from_monday).saturating_mul(DAY));
    let thursday = broken_down(thursday);
    (thursday.year, (thursday.yearday / 7).saturating_add(1))
}

fn name(names: &[&str], at: i64) -> String {
    usize::try_from(at).ok().and_then(|at| names.get(at)).map_or_else(|| "?".to_owned(), |name| (*name).to_owned())
}

/// the first three letters
fn short(name: &str) -> String {
    name.chars().take(3).collect()
}

/// a year of four digits or more (the cases have none below 0)
fn four(year: i64) -> String {
    format!("{year:04}")
}

fn convert(conversion: char, fields: &Fields) -> String {
    let twelve = match fields.hour % 12 {
        0 => 12,
        hour => hour,
    };
    match conversion {
        'A' => name(&WEEKDAYS, fields.weekday),
        'a' => short(&name(&WEEKDAYS, fields.weekday)),
        'B' => name(&MONTHS, fields.month),
        'b' | 'h' => short(&name(&MONTHS, fields.month)),
        'C' => format!("{:02}", fields.year / 100),
        'c' => format_of("%a %b %e %H:%M:%S %Y", fields),
        'D' | 'x' => format_of("%m/%d/%y", fields),
        'd' => format!("{:02}", fields.day),
        'e' => format!("{:2}", fields.day),
        'F' => format_of("%Y-%m-%d", fields),
        'H' => format!("{:02}", fields.hour),
        'I' => format!("{twelve:02}"),
        'j' => format!("{:03}", fields.yearday.saturating_add(1)),
        'k' => format!("{:2}", fields.hour),
        'l' => format!("{twelve:2}"),
        'M' => format!("{:02}", fields.minute),
        'm' => format!("{:02}", fields.month.saturating_add(1)),
        'n' => "\n".to_owned(),
        'p' => if fields.hour >= 12 { "PM" } else { "AM" }.to_owned(),
        'R' => format_of("%H:%M", fields),
        'r' => format_of("%I:%M:%S %p", fields),
        'S' => format!("{:02}", fields.second),
        's' => timegm(fields).unwrap_or(-1).to_string(),
        'T' | 'X' => format_of("%H:%M:%S", fields),
        't' => "\t".to_owned(),
        'U' => format!("{:02}", fields.yearday.saturating_add(7).saturating_sub(fields.weekday) / 7),
        'u' => if fields.weekday == 0 { 7 } else { fields.weekday }.to_string(),
        'V' => format!("{:02}", week(fields).1),
        'G' => four(week(fields).0),
        'g' => format!("{:02}", week(fields).0 % 100),
        'v' => format_of("%e-%b-%Y", fields),
        'W' => format!("{:02}", fields.yearday.saturating_add(7).saturating_sub(fields.weekday.saturating_add(6) % 7) / 7),
        'w' => fields.weekday.to_string(),
        'y' => format!("{:02}", fields.year % 100),
        'Y' => four(fields.year),
        'Z' => "UTC".to_owned(),
        'z' => "+0000".to_owned(),
        '+' => format_of("%a %b %e %H:%M:%S %Z %Y", fields),
        other => other.to_string(),
    }
}

/// strftime
pub fn format_of(pattern: &str, fields: &Fields) -> String {
    let mut out = String::new();
    let mut characters = pattern.chars().peekable();
    while let Some(character) = characters.next() {
        if character != '%' {
            out.push(character);
            continue;
        }
        while characters.next_if(|next| matches!(next, 'E' | 'O')).is_some() {}
        match characters.next() {
            Some(conversion) => out.push_str(&convert(conversion, fields)),
            None => out.push('%'),
        }
    }
    out
}
