//! Assign Explorer timeline period buckets from Jones astronomical years (Theographic events).
//! Boundaries follow seeded `historical_periods` labels; NT church era splits at Pentecost `sort_key`.

/// Pentecost (Acts 2) and later narrative use `sort_key` ≥ this threshold within astronomical year 30.
const CHURCH_SORT_KEY_MIN: f64 = 30.440_020_000_001;

/// Classify an event into a historical period id (or `None` when `start_year` is missing).
pub fn classify_event_period(start_year: Option<i64>, sort_key: Option<f64>) -> Option<&'static str> {
    let y = start_year?;
    if y < -1994 {
        return Some("creation");
    }
    if y < -1490 {
        return Some("patriarchs");
    }
    if y < -1423 {
        return Some("exodus");
    }
    if y < -1094 {
        return Some("judges");
    }
    if y < -974 {
        return Some("united");
    }
    if y < -605 {
        return Some("divided");
    }
    if y < -5 {
        return Some("exile");
    }
    if y < 30 {
        return Some("jesus");
    }
    if y > 30 {
        return Some("church");
    }
  if sort_key.is_some_and(|sk| sk >= CHURCH_SORT_KEY_MIN) {
        return Some("church");
    }
    Some("jesus")
}

pub fn backfill_event_periods(conn: &rusqlite::Connection) -> crate::error::AppResult<()> {
    let mut stmt = conn.prepare("SELECT id, start_year, sort_key FROM biblical_events")?;
    let rows: Vec<(String, Option<i64>, Option<f64>)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<Result<_, _>>()?;
    let mut upd = conn.prepare("UPDATE biblical_events SET period_id = ?1 WHERE id = ?2")?;
    for (id, start_year, sort_key) in rows {
        let period = classify_event_period(start_year, sort_key).map(str::to_string);
        upd.execute(rusqlite::params![period, id])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_anchor_periods() {
        assert_eq!(classify_event_period(Some(-4003), Some(-4002.99)), Some("creation"));
        assert_eq!(classify_event_period(Some(-1994), None), Some("patriarchs"));
        assert_eq!(classify_event_period(Some(-1490), None), Some("exodus"));
        assert_eq!(classify_event_period(Some(-3), None), Some("jesus"));
        assert_eq!(classify_event_period(Some(30), Some(30.40)), Some("jesus"));
        assert_eq!(classify_event_period(Some(30), Some(30.44002014)), Some("church"));
        assert_eq!(classify_event_period(Some(54), None), Some("church"));
    }
}