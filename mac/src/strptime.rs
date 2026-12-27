//! strptime of the C locale in UTC, as the cases expect it: the conversions of FreeBSD with what
//! macOS was recorded doing where it differs.

use crate::calendar::{self, Fields};

/// what an int of the struct holds before the call (the cases fill it with bytes of 1)
const UNSET: i64 = 0x0101_0101;
/// the same for tm_gmtoff
const UNSET_OFFSET: i64 = 0x0101_0101_0101_0101;
const DAY: i64 = 86_400;
const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// which of the date's fields the text has given
#[derive(Default)]
struct Seen {
    year: bool,
    month: bool,
    day: bool,
    yearday: bool,
    weekday: bool,
}

struct Reading<'a> {
    input: &'a [u8],
    at: usize,
    tm: Fields,
    summer: i64,
    offset: i64,
    seen: Seen,
    century: Option<i64>,
    of_century: Option<i64>,
    /// the week's number and the weekday it starts on
    week: Option<(i64, i64)>,
    /// seconds east of UTC that %z gave
    east: i64,
    /// the fields are of UTC, and are made anew from the time they give
    universal: bool,
}

const fn space(byte: u8) -> bool {
    matches!(byte, b' ' | 9..=13)
}

/// 1 January of `year` and the 1st of `month`, as days since 1970
fn first_of(year: i64, month: i64) -> i64 {
    calendar::seconds(&Fields { second: 0, minute: 0, hour: 0, day: 1, month, year, weekday: 0, yearday: 0 }).div_euclid(DAY)
}

fn days_before(year: i64, month: i64) -> i64 {
    first_of(year, month).saturating_sub(first_of(year, 0))
}

fn weekday_of_new_year(year: i64) -> i64 {
    first_of(year, 0).saturating_add(4).rem_euclid(7)
}

impl Reading<'_> {
    fn peek(&self) -> Option<u8> {
        self.input.get(self.at).copied()
    }

    const fn advance(&mut self, by: usize) {
        self.at = self.at.saturating_add(by);
    }

    fn take(&mut self, wanted: u8) -> Option<()> {
        (self.peek() == Some(wanted)).then(|| self.advance(1))
    }

    fn skip_spaces(&mut self) {
        while self.peek().is_some_and(space) {
            self.advance(1);
        }
    }

    fn ends_field(&self) -> bool {
        self.peek().is_none_or(space)
    }

    /// up to `width` digits and their value
    fn digits(&mut self, width: usize) -> (usize, i64) {
        let mut read = 0;
        let mut value = 0_i64;
        while read < width {
            let Some(digit) = self.peek().filter(u8::is_ascii_digit) else { break };
            value = value.saturating_mul(10).saturating_add(i64::from(digit.saturating_sub(b'0')));
            self.advance(1);
            read = read.saturating_add(1);
        }
        (read, value)
    }

    /// at least one digit, up to `width`, within `low..=high`
    fn number(&mut self, width: usize, low: i64, high: i64) -> Option<i64> {
        let (read, value) = self.digits(width);
        (read > 0 && (low..=high).contains(&value)).then_some(value)
    }

    /// a year's part: a sign counts to the width, and may stand alone
    fn signed(&mut self, width: usize) -> Option<i64> {
        let sign = self.peek().filter(|&byte| byte == b'+' || byte == b'-');
        if sign.is_some() {
            self.advance(1);
        }
        let (read, value) = self.digits(width.saturating_sub(usize::from(sign.is_some())));
        (sign.is_some() || read > 0).then(|| if sign == Some(b'-') { value.saturating_neg() } else { value })
    }

    /// a name in full, or its first three letters, in either case
    fn name(&mut self, names: &[&str]) -> Option<i64> {
        let rest = self.input.get(self.at..)?;
        let found = |length: fn(&str) -> usize| {
            (0_i64..).zip(names).find_map(|(number, name)| {
                let length = length(name);
                let text = rest.get(..length)?;
                let wanted = name.as_bytes().get(..length)?;
                text.eq_ignore_ascii_case(wanted).then_some((number, length))
            })
        };
        let (number, length) = found(str::len).or_else(|| found(|_| 3))?;
        self.advance(length);
        Some(number)
    }

    fn year_part(&mut self, conversion: u8) -> Option<()> {
        match conversion {
            b'C' => {
                let century = self.signed(2)?;
                self.century = Some(century);
                self.tm.year = century.saturating_mul(100).saturating_add(self.of_century.unwrap_or(0));
            }
            b'y' | b'Y' if self.ends_field() => return Some(()),
            b'y' => {
                let year = self.signed(2)?;
                self.of_century = Some(year);
                let century = self.century.map_or_else(|| if year < 69 { 2000 } else { 1900 }, |century| century.saturating_mul(100));
                self.tm.year = century.saturating_add(year);
            }
            _ => {
                self.tm.year = self.signed(4)?;
                self.century = None;
                self.of_century = None;
            }
        }
        self.seen.year = true;
        Some(())
    }

    fn zone_offset(&mut self) -> Option<()> {
        let sign = match self.peek()? {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        self.advance(1);
        let (read, value) = self.digits(4);
        if read != 4 {
            return None;
        }
        let seconds = (value / 100).saturating_mul(3600).saturating_add((value % 100).saturating_mul(60));
        self.east = seconds.saturating_mul(sign);
        self.offset = self.east;
        self.universal = true;
        Some(())
    }

    fn zone_name(&mut self) -> Option<()> {
        let rest = self.input.get(self.at..)?;
        let length = rest.iter().take_while(|byte| byte.is_ascii_uppercase()).count();
        match rest.get(..length)? {
            b"GMT" => self.universal = true,
            b"UTC" => self.summer = 0,
            _ => return None,
        }
        self.advance(length);
        Some(())
    }

    /// seconds since 1970, read as strtol reads them: none leaves the text where it was, as 0
    fn since_1970(&mut self) -> Option<()> {
        let start = self.at;
        self.skip_spaces();
        let sign = self.peek().filter(|&byte| byte == b'+' || byte == b'-');
        if sign.is_some() {
            self.advance(1);
        }
        let mut time = 0_i64;
        let mut read = false;
        while let Some(digit) = self.peek().filter(u8::is_ascii_digit) {
            let digit = i64::from(digit.saturating_sub(b'0'));
            let digit = if sign == Some(b'-') { digit.saturating_neg() } else { digit };
            time = time.checked_mul(10)?.checked_add(digit)?;
            self.advance(1);
            read = true;
        }
        if !read {
            self.at = start;
        }
        self.tm = calendar::broken_down(time);
        self.summer = 0;
        self.offset = 0;
        self.seen = Seen { year: true, month: true, day: true, yearday: true, weekday: true };
        self.universal = true;
        Some(())
    }

    fn half_of_day(&mut self) -> Option<()> {
        let text = self.input.get(self.at..self.at.saturating_add(2))?;
        let afternoon = if text.eq_ignore_ascii_case(b"am") {
            false
        } else if text.eq_ignore_ascii_case(b"pm") {
            true
        } else {
            return None;
        };
        if self.tm.hour > 12 {
            return None;
        }
        if afternoon && self.tm.hour != 12 {
            self.tm.hour = self.tm.hour.saturating_add(12);
        } else if !afternoon && self.tm.hour == 12 {
            self.tm.hour = 0;
        }
        self.advance(2);
        Some(())
    }

    fn time_of_day(&mut self, conversion: u8) -> Option<()> {
        match conversion {
            b'H' | b'k' => self.tm.hour = self.number(2, 0, 23)?,
            b'I' | b'l' => self.tm.hour = self.number(2, 0, 12)?,
            b'M' if !self.ends_field() => self.tm.minute = self.number(2, 0, 59)?,
            b'S' if !self.ends_field() => self.tm.second = self.number(2, 0, 60)?,
            _ => {}
        }
        Some(())
    }

    fn date_part(&mut self, conversion: u8) -> Option<()> {
        match conversion {
            b'a' | b'A' => {
                self.tm.weekday = self.name(&WEEKDAYS)?;
                self.seen.weekday = true;
            }
            b'w' => {
                self.tm.weekday = self.number(1, 0, 6)?;
                self.seen.weekday = true;
            }
            b'u' => {
                self.tm.weekday = self.number(1, 1, 7)? % 7;
                self.seen.weekday = true;
            }
            b'b' | b'B' | b'h' => {
                self.tm.month = self.name(&MONTHS)?;
                self.seen.month = true;
            }
            b'm' => {
                self.tm.month = self.number(2, 1, 12)?.saturating_sub(1);
                self.seen.month = true;
            }
            b'd' | b'e' => {
                // (%e takes a blank of its own and then does what %d does, which takes one)
                for _ in 0..if conversion == b'e' { 2 } else { 1 } {
                    if self.peek().is_some_and(space) {
                        self.advance(1);
                    }
                }
                self.tm.day = self.number(2, 0, 31)?;
                self.seen.day = true;
            }
            b'j' => {
                self.tm.yearday = self.number(3, 1, 366)?.saturating_sub(1);
                self.seen.yearday = true;
            }
            b'U' => self.week = Some((self.number(2, 0, 53)?, 0)),
            b'W' => self.week = Some((self.number(2, 0, 53)?, 1)),
            _ => {
                self.number(2, 0, 53)?;
            }
        }
        Some(())
    }

    fn convert(&mut self, conversion: u8) -> Option<()> {
        match conversion {
            b'%' => self.take(b'%'),
            b'c' => self.run(b"%a %b %e %H:%M:%S %Y"),
            b'D' | b'x' => self.run(b"%m/%d/%y"),
            b'F' => self.run(b"%Y-%m-%d"),
            b'R' => self.run(b"%H:%M"),
            b'T' | b'X' => self.run(b"%H:%M:%S"),
            b'r' => self.run(b"%I:%M:%S %p"),
            b'n' | b't' => {
                self.skip_spaces();
                Some(())
            }
            b'C' | b'y' | b'Y' => self.year_part(conversion),
            b'H' | b'k' | b'I' | b'l' | b'M' | b'S' => self.time_of_day(conversion),
            b'a' | b'A' | b'w' | b'u' | b'b' | b'B' | b'h' | b'm' | b'd' | b'e' | b'j' | b'U' | b'W' | b'V' => self.date_part(conversion),
            b'p' => self.half_of_day(),
            b's' => self.since_1970(),
            b'z' => self.zone_offset(),
            b'Z' => self.zone_name(),
            _ => None,
        }
    }

    fn run(&mut self, format: &[u8]) -> Option<()> {
        let mut format = format.iter().copied();
        while let Some(wanted) = format.next() {
            if space(wanted) {
                self.skip_spaces();
            } else if wanted == b'%' {
                let conversion = format.find(|&byte| byte != b'E' && byte != b'O')?;
                self.convert(conversion)?;
            } else {
                self.take(wanted)?;
            }
        }
        Some(())
    }

    /// the fields of the date that the others give
    fn complete(&mut self) -> Option<()> {
        if !self.seen.year {
            return Some(());
        }
        if !self.seen.yearday {
            if self.seen.month && self.seen.day {
                self.tm.yearday = days_before(self.tm.year, self.tm.month).saturating_add(self.tm.day).saturating_sub(1);
                self.seen.yearday = true;
            } else if let Some((number, first)) = self.week {
                let new_year = weekday_of_new_year(self.tm.year);
                // (a year that starts on the week's first day has no week 0)
                if number == 0 && new_year == first {
                    return None;
                }
                if !self.seen.weekday {
                    self.tm.weekday = first;
                    self.seen.weekday = true;
                }
                let to_first = 7_i64.saturating_sub(new_year).saturating_add(first) % 7;
                let within = self.tm.weekday.saturating_sub(first).saturating_add(7) % 7;
                let yearday = number.saturating_sub(1).saturating_mul(7).saturating_add(to_first).saturating_add(within);
                if yearday < 0 {
                    return None;
                }
                self.tm.yearday = yearday;
                self.seen.yearday = true;
            }
        }
        if self.seen.yearday {
            if !self.seen.month {
                let mut month = 0_i64;
                while month < 12 && self.tm.yearday >= days_before(self.tm.year, month.saturating_add(1)) {
                    month = month.saturating_add(1);
                }
                if month == 12 {
                    self.tm.yearday = self.tm.yearday.saturating_sub(days_before(self.tm.year, 12));
                    self.tm.year = self.tm.year.saturating_add(1);
                    month = 0;
                }
                self.tm.month = month;
                self.seen.month = true;
            }
            if !self.seen.day {
                self.tm.day = self.tm.yearday.saturating_sub(days_before(self.tm.year, self.tm.month)).saturating_add(1);
            }
            if !self.seen.weekday {
                self.tm.weekday = weekday_of_new_year(self.tm.year).saturating_add(self.tm.yearday) % 7;
            }
        }
        Some(())
    }
}

/// what a case prints: how far strptime got (-1 if it failed), then the struct's numbers
pub fn answer(input: &str, format: &str) -> String {
    let unset = Fields { second: UNSET, minute: UNSET, hour: UNSET, day: UNSET, month: UNSET, year: UNSET.saturating_add(1900), weekday: UNSET, yearday: UNSET };
    let mut reading = Reading { input: input.as_bytes(), at: 0, tm: unset, summer: UNSET, offset: UNSET_OFFSET, seen: Seen::default(), century: None, of_century: None, week: None, east: 0, universal: false };
    let done = reading.run(format.as_bytes()).and_then(|()| reading.complete());
    if done.is_some() && reading.universal {
        reading.tm = calendar::broken_down(calendar::seconds(&reading.tm).saturating_sub(reading.east));
        reading.summer = 0;
        reading.offset = 0;
    }
    let used = done.and_then(|()| i64::try_from(reading.at).ok()).unwrap_or(-1);
    let Fields { second, minute, hour, day, month, year, weekday, yearday } = reading.tm;
    let year = year.saturating_sub(1900);
    format!("{used}:{second},{minute},{hour},{day},{month},{year},{weekday},{yearday},{},{};", reading.summer, reading.offset)
}
