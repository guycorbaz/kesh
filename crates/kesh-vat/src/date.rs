//! Dates (`xs:date`) et horodatage UTC (`xs:dateTime`), sans dépendance et sans horloge.
//!
//! La crate ne lit jamais l'heure : `generationTime` est fourni par l'appelant (fiche tva3-5a, D4).

use std::fmt;

use crate::amount::ParseError;

/// Date civile valide (`AAAA-MM-JJ`, années 1 à 9999).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

/// Nombre de jours d'un mois du calendrier grégorien.
pub fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// Date à partir de l'année, du mois et du jour ; refuse une date inexistante.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Date, ParseError> {
        if !(1..=9999).contains(&year)
            || !(1..=12).contains(&month)
            || day == 0
            || day > days_in_month(year, month)
        {
            return Err(ParseError(format!(
                "date inexistante : {year:04}-{month:02}-{day:02}"
            )));
        }
        Ok(Date { year, month, day })
    }

    /// Lit `AAAA-MM-JJ`.
    pub fn parse(s: &str) -> Result<Date, ParseError> {
        let b = s.as_bytes();
        let shape = b.len() == 10
            && b[4] == b'-'
            && b[7] == b'-'
            && b.iter()
                .enumerate()
                .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
        if !shape {
            return Err(ParseError(format!("date AAAA-MM-JJ attendue, lu {s:?}")));
        }
        let num = |r: std::ops::Range<usize>| s[r].parse::<u16>().unwrap_or(0);
        Date::new(num(0..4), num(5..7) as u8, num(8..10) as u8)
    }

    /// Année.
    pub fn year(self) -> u16 {
        self.year
    }

    /// Mois (1 à 12).
    pub fn month(self) -> u8 {
        self.month
    }

    /// Jour du mois.
    pub fn day(self) -> u8 {
        self.day
    }

    /// Vrai si la date est le dernier jour de son mois.
    pub fn is_last_day_of_month(self) -> bool {
        self.day == days_in_month(self.year, self.month)
    }

    /// Rang du mois depuis l'an 0 (`année × 12 + mois − 1`), pour compter des mois.
    pub(crate) fn month_index(self) -> i32 {
        i32::from(self.year) * 12 + i32::from(self.month) - 1
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Horodatage UTC à la seconde, écrit `AAAA-MM-JJThh:mm:ssZ` (la norme exige l'UTC, § 4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp {
    date: Date,
    hour: u8,
    minute: u8,
    second: u8,
}

impl Timestamp {
    /// Horodatage à partir de secondes Unix (calendrier civil, algorithme de H. Hinnant).
    /// Refuse une date hors des années 1 à 9999.
    pub fn from_unix_seconds(secs: i64) -> Result<Timestamp, ParseError> {
        let (days, s) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = yoe + era * 400 + i64::from(m <= 2);
        if !(1..=9999).contains(&y) {
            return Err(ParseError(format!(
                "horodatage hors des années 1 à 9999 : {secs}"
            )));
        }
        Ok(Timestamp {
            date: Date::new(y as u16, m as u8, d as u8)?,
            hour: (s / 3600) as u8,
            minute: (s % 3600 / 60) as u8,
            second: (s % 60) as u8,
        })
    }

    /// Lit `AAAA-MM-JJThh:mm:ssZ` (UTC, sans fraction de seconde).
    pub fn parse(s: &str) -> Result<Timestamp, ParseError> {
        let bad = || {
            ParseError(format!(
                "horodatage UTC AAAA-MM-JJThh:mm:ssZ attendu, lu {s:?}"
            ))
        };
        let b = s.as_bytes();
        if !s.is_ascii() || b.len() != 20 || b[10] != b'T' || b[19] != b'Z' {
            return Err(bad());
        }
        let date = Date::parse(&s[..10]).map_err(|_| bad())?;
        let part = |i: usize| -> Option<u8> {
            let p = &s[i..i + 2];
            if p.bytes().all(|c| c.is_ascii_digit()) {
                p.parse().ok()
            } else {
                None
            }
        };
        if b[13] != b':' || b[16] != b':' {
            return Err(bad());
        }
        let (h, mi, se) = (
            part(11).ok_or_else(bad)?,
            part(14).ok_or_else(bad)?,
            part(17).ok_or_else(bad)?,
        );
        if h > 23 || mi > 59 || se > 59 {
            return Err(bad());
        }
        Ok(Timestamp {
            date,
            hour: h,
            minute: mi,
            second: se,
        })
    }

    /// Date du jour UTC de l'horodatage.
    pub fn date(self) -> Date {
        self.date
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}T{:02}:{:02}:{:02}Z",
            self.date, self.hour, self.minute, self.second
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(Date::parse("2024-02-29").unwrap().to_string(), "2024-02-29");
        assert!(Date::parse("2025-02-29").is_err());
        assert!(Date::parse("2025-12-32").is_err());
        assert!(Date::parse("2025-13-01").is_err());
        assert!(Date::parse("2025-1-01").is_err());
        assert!(Date::parse("0000-01-01").is_err());
        assert!(Date::parse("1900-02-29").is_err());
        assert!(Date::parse("2000-02-29").is_ok());
        assert!(Date::new(2025, 6, 30).unwrap().is_last_day_of_month());
        assert!(!Date::new(2025, 6, 29).unwrap().is_last_day_of_month());
    }

    #[test]
    fn timestamps() {
        let t = |s| Timestamp::from_unix_seconds(s).unwrap().to_string();
        assert_eq!(t(0), "1970-01-01T00:00:00Z");
        assert_eq!(t(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(t(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(t(-1), "1969-12-31T23:59:59Z");
        assert!(Timestamp::from_unix_seconds(i64::MAX / 2).is_err());
        assert_eq!(
            Timestamp::parse("2023-11-14T09:30:47Z")
                .unwrap()
                .to_string(),
            "2023-11-14T09:30:47Z"
        );
        for bad in [
            "2023-11-14T09:30:47",
            "2023-11-14 09:30:47Z",
            "2023-11-14T24:00:00Z",
            "2023-11-14T09:60:00Z",
            "2023-11-14T09:30:47.5Z",
            "2023-11-14T09:30:47+01:00",
            "2001-02-30T09:30:47Z",
        ] {
            assert!(Timestamp::parse(bad).is_err(), "{bad}");
        }
    }
}
