//! The date a movie was released, as exactly as it is known.
//!
//! Pattern: Value Object - ISO 8601 with reduced precision (`1974`, `1974-05`, `1974-05-12`); checked where it is made (parse, do not
//! validate). A year stays a year: nothing makes up a 1 January. Never a bare number in a signature.

use std::fmt;

use crate::MovieProblem;

/// A release date: a year, a year and month, or a full day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReleaseDate {
    year: u16,
    month: Option<u8>,
    day: Option<u8>,
}

fn leap(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

fn days_in(year: u16, month: u8) -> u8 {
    match month {
        2 if leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl ReleaseDate {
    /// Only the year is known.
    ///
    /// # Errors
    /// [`MovieProblem::DateBad`] unless it has four digits (1000 to 9999).
    pub fn year(year: u16) -> Result<Self, MovieProblem> {
        if (1000..=9999).contains(&year) {
            Ok(Self {
                year,
                month: None,
                day: None,
            })
        } else {
            Err(MovieProblem::DateBad)
        }
    }

    /// The date read from ISO 8601 text: `YYYY`, `YYYY-MM` or `YYYY-MM-DD`.
    ///
    /// # Errors
    /// [`MovieProblem::DateBad`] for anything else, or a month or day that does not exist.
    pub fn parse(text: &str) -> Result<Self, MovieProblem> {
        let mut parts = text.trim().split('-');
        let number = |p: Option<&str>, width: usize| -> Result<Option<u16>, MovieProblem> {
            match p {
                None => Ok(None),
                Some(s) if s.len() == width && s.bytes().all(|b| b.is_ascii_digit()) => {
                    s.parse().map(Some).map_err(|_| MovieProblem::DateBad)
                }
                Some(_) => Err(MovieProblem::DateBad),
            }
        };
        let year = number(parts.next(), 4)?.ok_or(MovieProblem::DateBad)?;
        let month = number(parts.next(), 2)?;
        let day = number(parts.next(), 2)?;
        if parts.next().is_some() || (month.is_none() && day.is_some()) {
            return Err(MovieProblem::DateBad);
        }
        let mut date = Self::year(year)?;
        if let Some(m) = month {
            let m = u8::try_from(m).map_err(|_| MovieProblem::DateBad)?;
            if !(1..=12).contains(&m) {
                return Err(MovieProblem::DateBad);
            }
            date.month = Some(m);
            if let Some(d) = day {
                let d = u8::try_from(d).map_err(|_| MovieProblem::DateBad)?;
                if d == 0 || d > days_in(year, m) {
                    return Err(MovieProblem::DateBad);
                }
                date.day = Some(d);
            }
        }
        Ok(date)
    }

    /// The year, whatever the precision.
    #[must_use]
    pub fn in_year(self) -> u16 {
        self.year
    }

    /// Whether the day is known.
    #[must_use]
    pub fn is_full(self) -> bool {
        self.day.is_some()
    }
}

impl fmt::Display for ReleaseDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}", self.year)?;
        if let Some(m) = self.month {
            write!(f, "-{m:02}")?;
        }
        if let Some(d) = self.day {
            write!(f, "-{d:02}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::ReleaseDate;

    #[test]
    fn a_year_stays_a_year() {
        let d = ReleaseDate::parse("1974").unwrap();
        assert_eq!(d.to_string(), "1974");
        assert!(!d.is_full());
    }

    #[test]
    fn a_month_and_a_day_keep_their_precision() {
        assert_eq!(
            ReleaseDate::parse("1974-05").unwrap().to_string(),
            "1974-05"
        );
        let d = ReleaseDate::parse("1974-05-12").unwrap();
        assert_eq!(d.to_string(), "1974-05-12");
        assert!(d.is_full());
        assert_eq!(d.in_year(), 1974);
    }

    #[test]
    fn what_does_not_exist_is_refused() {
        for bad in [
            "",
            "74",
            "1974-13",
            "1974-00",
            "1974-02-30",
            "1975-02-29",
            "1974--05",
            "1974-05-1",
            "1974-5",
            "1974-05-12-01",
            "abcd",
            "0999",
        ] {
            assert!(ReleaseDate::parse(bad).is_err(), "{bad}");
        }
        assert!(ReleaseDate::parse("1976-02-29").is_ok());
    }
}
