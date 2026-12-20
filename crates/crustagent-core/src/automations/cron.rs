use chrono::{DateTime, Datelike, Duration, Local, Timelike, Utc};

use crate::error::{CoreError, CoreResult};

/// Validate `HH:MM` 24-hour time string and return `(hour, minute)`.
pub fn parse_hhmm(raw: &str) -> CoreResult<(u32, u32)> {
    let trimmed = raw.trim();
    let (h_str, m_str) = trimmed
        .split_once(':')
        .ok_or_else(|| CoreError::Validation(format!("invalid time '{raw}': expected HH:MM")))?;
    let h: u32 = h_str
        .parse()
        .map_err(|_| CoreError::Validation(format!("invalid hour in '{raw}'")))?;
    let m: u32 = m_str
        .parse()
        .map_err(|_| CoreError::Validation(format!("invalid minute in '{raw}'")))?;
    if h > 23 || m > 59 {
        return Err(CoreError::Validation(format!(
            "time '{raw}' out of range (00:00..=23:59)"
        )));
    }
    Ok((h, m))
}

/// Convert UI cadence preset into a canonical 5-field cron expression (`min hour dom mon dow`).
pub fn cadence_to_cron(cadence: &str, time_hhmm: &str, custom_cron: Option<&str>) -> CoreResult<String> {
    let (hour, minute) = parse_hhmm(time_hhmm)?;
    match cadence.trim().to_ascii_lowercase().as_str() {
        "hourly" => Ok(format!("{minute} * * * *")),
        "daily" => Ok(format!("{minute} {hour} * * *")),
        "weekday" => Ok(format!("{minute} {hour} * * 1-5")),
        "weekly" => Ok(format!("{minute} {hour} * * 1")),
        "custom" => {
            let expr = custom_cron
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| CoreError::Validation("custom cadence requires cron_expr".into()))?;
            validate_cron(expr)?;
            Ok(expr.to_string())
        }
        other => Err(CoreError::Validation(format!(
            "unsupported cadence '{other}' (expected hourly, daily, weekday, weekly, custom)"
        ))),
    }
}

/// Validate a standard 5-field cron expression (`min hour dom mon dow`).
pub fn validate_cron(expr: &str) -> CoreResult<()> {
    let fields: Vec<&str> = expr.split_whitespace().collect();
    if fields.len() != 5 {
        return Err(CoreError::Validation(format!(
            "cron expression '{expr}' must have exactly 5 fields (min hour dom mon dow)"
        )));
    }
    parse_field(fields[0], 0, 59)?;
    parse_field(fields[1], 0, 23)?;
    parse_field(fields[2], 1, 31)?;
    parse_field(fields[3], 1, 12)?;
    parse_field(fields[4], 0, 6)?;
    Ok(())
}

/// Compute the next UTC RFC-3339 fire time strictly after `from_utc` (scanning up to 366 days).
pub fn compute_next_run_at(
    cadence: &str,
    time_hhmm: &str,
    custom_cron: Option<&str>,
    from_utc: DateTime<Utc>,
) -> CoreResult<String> {
    let expr = cadence_to_cron(cadence, time_hhmm, custom_cron)?;
    let fields: Vec<&str> = expr.split_whitespace().collect();
    let mins = parse_field(fields[0], 0, 59)?;
    let hours = parse_field(fields[1], 0, 23)?;
    let doms = parse_field(fields[2], 1, 31)?;
    let mons = parse_field(fields[3], 1, 12)?;
    let dows = parse_field(fields[4], 0, 6)?;

    let local_start = from_utc.with_timezone(&Local);
    let mut cursor = local_start
        .with_second(0)
        .and_then(|d| d.with_nanosecond(0))
        .unwrap_or(local_start)
        + Duration::minutes(1);

    let max_steps = 366 * 24 * 60;
    for _ in 0..max_steps {
        let dow = cursor.weekday().num_days_from_sunday();
        if mons.contains(&cursor.month())
            && doms.contains(&cursor.day())
            && dows.contains(&dow)
            && hours.contains(&cursor.hour())
            && mins.contains(&cursor.minute())
        {
            return Ok(cursor.with_timezone(&Utc).to_rfc3339());
        }
        cursor += Duration::minutes(1);
    }
    Err(CoreError::Validation(format!(
        "cron expression '{expr}' has no matching time within 366 days"
    )))
}

fn parse_field(field: &str, min: u32, max: u32) -> CoreResult<Vec<u32>> {
    let mut values = Vec::new();
    for part in field.split(',') {
        let part = part.trim();
        let (range_str, step) = match part.split_once('/') {
            Some((r, s)) => {
                let st: u32 = s
                    .parse()
                    .ok()
                    .filter(|&v| v > 0)
                    .ok_or_else(|| CoreError::Validation(format!("invalid cron step '{part}'")))?;
                (r, st)
            }
            None => (part, 1),
        };
        let (start, end) = if range_str == "*" {
            (min, max)
        } else if let Some((a, b)) = range_str.split_once('-') {
            let lo = parse_num(a, min, max)?;
            let hi = parse_num(b, min, max)?;
            if lo > hi {
                return Err(CoreError::Validation(format!("inverted cron range '{part}'")));
            }
            (lo, hi)
        } else {
            let v = parse_num(range_str, min, max)?;
            (v, v)
        };
        let mut cur = start;
        while cur <= end {
            if !values.contains(&cur) {
                values.push(cur);
            }
            cur += step;
        }
    }
    if values.is_empty() {
        return Err(CoreError::Validation(format!("empty cron field '{field}'")));
    }
    Ok(values)
}

fn parse_num(raw: &str, min: u32, max: u32) -> CoreResult<u32> {
    let v: u32 = raw
        .trim()
        .parse()
        .map_err(|_| CoreError::Validation(format!("invalid cron number '{raw}'")))?;
    if v < min || v > max {
        return Err(CoreError::Validation(format!(
            "cron value {v} out of range ({min}..={max})"
        )));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_cadences_and_computes_next_fire_time() {
        assert_eq!(cadence_to_cron("hourly", "09:15", None).unwrap(), "15 * * * *");
        assert_eq!(cadence_to_cron("daily", "09:00", None).unwrap(), "0 9 * * *");
        assert_eq!(cadence_to_cron("weekday", "08:30", None).unwrap(), "30 8 * * 1-5");
        assert_eq!(cadence_to_cron("weekly", "10:00", None).unwrap(), "0 10 * * 1");
        assert!(validate_cron("*/15 9-17 * * 1-5").is_ok());
        assert!(validate_cron("61 9 * * *").is_err());

        let now = Utc::now();
        let next = compute_next_run_at("hourly", "00:30", None, now).unwrap();
        let parsed = DateTime::parse_from_rfc3339(&next).unwrap().with_timezone(&Utc);
        assert!(parsed > now);
        assert_eq!(parsed.minute(), 30);
    }
}
