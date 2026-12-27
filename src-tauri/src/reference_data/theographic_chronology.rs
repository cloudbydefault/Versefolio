//! Theographic ISO astronomical chronology (Jones/Ussher event model).
//! See: theographic-bible-metadata docs/chronology-and-dates.md

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatePrecision {
    Unknown,
    YearAstronomical,
    ApproximateYear,
    CalendarDay,
}

#[derive(Debug, Clone)]
pub struct ParsedTheographicDate {
    /// ISO astronomical year for sorting (includes year 0).
    pub astronomical_year: Option<i64>,
    pub precision: DatePrecision,
    pub raw: String,
    /// User-facing label (BCE/CE, no historical year 0).
    pub display_label: String,
}

/// ISO astronomical → BCE/CE label (`-4003` → `4004 BCE`, `0` → `1 BCE`, `30` → `30 CE`).
pub fn format_astronomical_year(year: i64) -> String {
    if year <= 0 {
        let bce = 1 - year;
        return format!("{bce} BCE");
    }
    format!("{year} CE")
}

pub fn parse_start_date(raw: &str) -> ParsedTheographicDate {
    let s = raw.trim();
    if s.is_empty() {
        return ParsedTheographicDate {
            astronomical_year: None,
            precision: DatePrecision::Unknown,
            raw: s.to_string(),
            display_label: "Unknown".into(),
        };
    }
    if let Ok(y) = s.parse::<i64>() {
        let approx = false;
        return ParsedTheographicDate {
            astronomical_year: Some(y),
            precision: if approx {
                DatePrecision::ApproximateYear
            } else {
                DatePrecision::YearAstronomical
            },
            raw: s.to_string(),
            display_label: format_astronomical_year(y),
        };
    }
    if s.len() >= 10 && s.as_bytes().get(4) == Some(&b'-') {
        let y_str = &s[0..4];
        if let Ok(y) = y_str.parse::<i64>() {
            let label = format!("{} ({})", format_calendar_label(s), format_astronomical_year(y));
            return ParsedTheographicDate {
                astronomical_year: Some(y),
                precision: DatePrecision::CalendarDay,
                raw: s.to_string(),
                display_label: label,
            };
        }
    }
    ParsedTheographicDate {
        astronomical_year: None,
        precision: DatePrecision::Unknown,
        raw: s.to_string(),
        display_label: s.to_string(),
    }
}

fn format_calendar_label(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    if parts.len() != 3 {
        return iso.to_string();
    }
    let y: i64 = parts[0].parse().unwrap_or(0);
    let m: u32 = parts[1].parse().unwrap_or(0);
    let d: u32 = parts[2].parse().unwrap_or(0);
    let y_label = if y <= 0 {
        format!("{} BCE", 1 - y)
    } else {
        format!("{y} CE")
    };
    format!("{m:02}/{d:02} {y_label}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchor_dates_iso_astronomical() {
        assert_eq!(format_astronomical_year(-4003), "4004 BCE");
        assert_eq!(format_astronomical_year(-2347), "2348 BCE");
        assert_eq!(format_astronomical_year(-1895), "1896 BCE");
        assert_eq!(format_astronomical_year(-1490), "1491 BCE");
        assert_eq!(format_astronomical_year(-1011), "1012 BCE");
        assert_eq!(format_astronomical_year(-974), "975 BCE");
        assert_eq!(format_astronomical_year(-1), "2 BCE");
        assert_eq!(format_astronomical_year(0), "1 BCE");
        assert_eq!(format_astronomical_year(1), "1 CE");
        assert_eq!(format_astronomical_year(30), "30 CE");
    }

    #[test]
    fn parses_calendar_crucifixion_shape() {
        let p = parse_start_date("0030-04-04");
        assert_eq!(p.astronomical_year, Some(30));
        assert_eq!(p.precision, DatePrecision::CalendarDay);
    }

    #[test]
    fn aaron_death_astronomical_display() {
        assert_eq!(format_astronomical_year(-1699), "1700 BCE");
    }
}