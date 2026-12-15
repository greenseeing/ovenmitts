//! UTC timestamps in the fixed layouts written to logs, reports and disc catalogs.

use time::format_description::StaticFormatDescription;
use time::macros::format_description;

pub use time::UtcDateTime;

pub fn now() -> UtcDateTime {
    UtcDateTime::now()
}

/// `2026-08-05 14:00:00 UTC`
pub fn labeled(t: UtcDateTime) -> String {
    format!("{} UTC", plain(t))
}

/// `2026-08-05 14:00:00`
pub fn plain(t: UtcDateTime) -> String {
    render(
        t,
        format_description!("[year]-[month]-[day] [hour]:[minute]:[second]"),
    )
}

/// `20260805T140000Z`
pub fn compact(t: UtcDateTime) -> String {
    render(
        t,
        format_description!("[year][month][day]T[hour][minute][second]Z"),
    )
}

/// `20260805`
pub fn day(t: UtcDateTime) -> String {
    render(t, format_description!("[year][month][day]"))
}

fn render(t: UtcDateTime, layout: StaticFormatDescription) -> String {
    t.format(layout)
        .expect("layout uses only date and time components a UtcDateTime has")
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::utc_datetime;

    #[test]
    fn layouts_are_zero_padded() {
        let t = utc_datetime!(2026-08-05 04:03:09);
        assert_eq!(labeled(t), "2026-08-05 04:03:09 UTC");
        assert_eq!(plain(t), "2026-08-05 04:03:09");
        assert_eq!(compact(t), "20260805T040309Z");
        assert_eq!(day(t), "20260805");
    }

    #[test]
    fn hours_are_24h() {
        let t = utc_datetime!(2026-12-31 23:59:59);
        assert_eq!(labeled(t), "2026-12-31 23:59:59 UTC");
        assert_eq!(compact(t), "20261231T235959Z");
    }
}
