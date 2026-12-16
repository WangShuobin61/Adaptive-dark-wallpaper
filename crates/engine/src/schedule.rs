use super::{Config, Mode};
use chrono::{DateTime, Days, Duration, Local, NaiveDate, TimeZone};
use sunrise::{Coordinates, SolarDay, SolarEvent};

#[derive(Debug, Clone)]
pub struct Plan {
    pub light: bool,
    pub next: Option<DateTime<Local>>,
    pub scheduled_next: Option<DateTime<Local>>,
    pub today: [Option<DateTime<Local>>; 2],
    pub overridden: bool,
    pub polar: bool,
}

// Resolve the first possible local time in a DST gap, and the first in a fold.
fn clock(date: NaiveDate, minutes: u16) -> Option<DateTime<Local>> {
    let start = date.and_hms_opt(0, 0, 0)? + Duration::minutes(minutes.into());
    (0..=180).find_map(|n| {
        Local
            .from_local_datetime(&(start + Duration::minutes(n)))
            .earliest()
    })
}
fn times(c: &Config, date: NaiveDate) -> [Option<DateTime<Local>>; 2] {
    if c.mode == Mode::Clock {
        return [clock(date, c.day_time), clock(date, c.night_time)];
    }
    if c.mode != Mode::Solar {
        return [None, None];
    }
    let Some(coords) = Coordinates::new(c.latitude, c.longitude) else {
        return [None, None];
    };
    let solar = SolarDay::new(coords, date);
    let event = |kind, offset: i16| {
        let t = solar.event_time(kind).with_timezone(&Local);
        // sunrise 1.x uses Unix epoch when the solar angle has no real solution.
        (t.date_naive().signed_duration_since(date).num_days().abs() <= 2 && t.timestamp() != 0)
            .then_some(t + Duration::minutes(offset.into()))
    };
    [
        event(SolarEvent::Sunrise, c.day_offset),
        event(SolarEvent::Sunset, c.night_offset),
    ]
}
pub fn plan(c: &Config, now: DateTime<Local>, system_light: bool) -> Plan {
    let date = now.date_naive();
    let today = times(c, date);
    let mut light = match c.mode {
        Mode::Manual => c.manual_light,
        _ => system_light,
    };
    let mut next = None;
    let mut polar = false;
    if matches!(c.mode, Mode::Clock | Mode::Solar) {
        let mut points = Vec::with_capacity(14);
        for delta in -3..=3 {
            let d = date + Duration::days(delta);
            for (i, time) in times(c, d).into_iter().enumerate() {
                if let Some(t) = time {
                    points.push((t, i == 0))
                }
            }
        }
        points.sort_by_key(|p| p.0);
        if let Some(p) = points.iter().rev().find(|p| p.0 <= now) {
            light = p.1
        }
        next = points.iter().find(|p| p.0 > now).map(|p| p.0);
        if c.mode == Mode::Solar && today == [None, None] {
            use chrono::Datelike;
            let summer = (80..=265).contains(&date.ordinal());
            light = summer == (c.latitude >= 0.);
            polar = true;
        }
    }
    let scheduled_next = next;
    let overridden =
        c.hold_until.is_some_and(|t| t == 0 || t > now.timestamp()) && c.mode != Mode::Follow;
    if overridden {
        light = c.manual_light;
        next = c
            .hold_until
            .filter(|t| *t != 0)
            .and_then(|t| Local.timestamp_opt(t, 0).single());
    }
    Plan {
        light,
        next,
        scheduled_next,
        today,
        overridden,
        polar,
    }
}
pub fn tomorrow(now: DateTime<Local>) -> DateTime<Local> {
    now.date_naive()
        .checked_add_days(Days::new(1))
        .and_then(|d| clock(d, 0))
        .unwrap_or(now + Duration::hours(24))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn at(h: u32, m: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 6, 15, h, m, 0).unwrap()
    }
    #[test]
    fn manual_and_indefinite_hold() {
        let mut c = Config {
            mode: Mode::Manual,
            manual_light: false,
            ..Default::default()
        };
        let p = plan(&c, at(12, 0), true);
        assert!(!p.light && p.next.is_none());
        c.mode = Mode::Clock;
        c.hold_until = Some(0);
        let held = plan(&c, at(12, 0), true);
        assert!(held.overridden && !held.light && held.next.is_none());
        c.hold_until = None;
        assert!(plan(&c, at(12, 0), true).light);
    }
    #[test]
    fn same_day_schedule_boundaries() {
        let c = Config {
            mode: Mode::Clock,
            day_time: 420,
            night_time: 1140,
            ..Default::default()
        };
        assert!(!plan(&c, at(6, 59), true).light);
        assert!(plan(&c, at(7, 0), false).light);
        assert!(!plan(&c, at(19, 0), true).light);
    }
    #[test]
    fn crossing_midnight() {
        let mut c = Config {
            mode: Mode::Clock,
            day_time: 1320,
            night_time: 360,
            ..Default::default()
        };
        assert!(plan(&c, at(0, 10), false).light);
        assert!(!plan(&c, at(6, 0), true).light);
        assert_eq!(plan(&c, at(21, 0), false).next, Some(at(22, 0)));
        c.hold_until = Some(at(21, 45).timestamp());
        c.manual_light = true;
        assert!(plan(&c, at(21, 20), false).light);
        assert!(!plan(&c, at(21, 45), true).light);
    }
    #[test]
    fn polar_and_offsets() {
        let mut c = Config {
            mode: Mode::Solar,
            latitude: 80.,
            longitude: 20.,
            ..Default::default()
        };
        let p = plan(&c, at(12, 0), false);
        assert!(p.polar && p.light);
        c.latitude = -80.;
        assert!(!plan(&c, at(12, 0), true).light);
        c.latitude = 31.23;
        c.longitude = 121.47;
        let p = plan(&c, at(12, 0), false);
        assert!(p.next.is_some());
        c.day_offset = 30;
        assert_eq!(
            plan(&c, at(12, 0), false).today[0],
            p.today[0].map(|t| t + Duration::minutes(30))
        );
    }
    #[test]
    fn follow_only_reads_system() {
        let c = Config {
            mode: Mode::Follow,
            ..Default::default()
        };
        assert!(plan(&c, at(4, 0), true).light);
        assert!(!plan(&c, at(9, 0), false).light);
    }
}
