// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! What was measured. Every period and every rate is read from biological-rhythms-dataset when a track is
//! composed; the one number that the dataset does not have, how many segments there are, stands here with its
//! source.

use crate::{AlbumError, Result, within};
use biological_rhythms_dataset::{Rhythm, get, heart_rate_at};
use serde::{Deserialize, Serialize};

/// The period of the human segmentation clock.
pub(crate) const HUMAN_CLOCK: &str = "bio:HUMAN-SEGMENTATION-CLOCK-PERIOD";
/// The period of the mouse's.
pub(crate) const MOUSE_CLOCK: &str = "bio:MOUSE-SEGMENTATION-CLOCK-PERIOD";
/// How many segments there are.
pub(crate) const SEGMENTS: &str = "album:SEGMENT-COUNT";
/// The dataset's line between two weekly medians.
pub(crate) const HEART_BETWEEN: &str = "bio:HEART-RATE-AT";
/// The first and the last age for which the dataset has a heart rate: the middles of weeks 6 and 10.
pub(crate) const FIRST_WEEKS: f64 = 6.5;
pub(crate) const LAST_WEEKS: f64 = 10.5;

/// The most segments that were counted in human embryos (Müller and O'Rahilly 1986; O'Rahilly and Müller 2003:
/// 38 or 39, and not 42 to 44, as is often written).
pub const SEGMENT_COUNT: u32 = 39;

/// The sources, by their ids in the manifest, that stand behind a note with this claim. What counts segments stands on a
/// tick of the human clock, so it rests on both.
pub(crate) fn sources_of(claim: &str) -> &'static [&'static str] {
    match claim {
        HUMAN_CLOCK => &["human-clock"],
        SEGMENTS => &["human-clock", "segments"],
        MOUSE_CLOCK => &["mouse-clock"],
        HEART_BETWEEN => &["between"],
        _ => &["medians"],
    }
}

/// The regions of the spine from head to tail and how many segments each has; the last one has what is left. The first two
/// numbers are counts of segments (Müller and O'Rahilly 1986), the next three those of the bones of the grown spine.
pub(crate) const REGIONS: [(&str, u32); 6] = [
    ("the back of the head", 4),
    ("the neck", 8),
    ("the chest", 12),
    ("the loins", 5),
    ("the sacrum", 5),
    ("the tail bone", u32::MAX),
];

/// What the second track is made from: two clocks and a count. Another number here is another piece.
///
/// ```
/// use first_days_album::ClockData;
///
/// let data = ClockData::measured()?;
/// assert_eq!((data.human_period_h, data.mouse_period_h, data.segments), (5.0, [2.0, 3.0], 39));
/// # Ok::<(), first_days_album::AlbumError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClockData {
    /// Hours from one tick of the human segmentation clock to the next, in cells in a dish: 3 to 8.
    pub human_period_h: f64,
    /// The same for the mouse, from the shortest to the longest that was measured: 1 to 8.
    pub mouse_period_h: [f64; 2],
    /// How many segments the clock counts out: 35 to 48.
    pub segments: u32,
}

/// The one value of a record, or its two ends.
fn range(r: &Rhythm) -> [f64; 2] {
    let low = r.value.or(r.min).unwrap_or(f64::NAN);
    [low, r.value.or(r.max).unwrap_or(low)]
}

/// A record of the dataset by its id.
pub(crate) fn record(id: &str) -> Result<&'static Rhythm> {
    get(id).map_err(|e| AlbumError::other("the dataset", e))
}

impl ClockData {
    /// Whether these are the measured values, and not somebody's own.
    pub(crate) fn is_measured(&self) -> bool {
        Self::measured().is_ok_and(|m| m == *self)
    }

    /// The values as they were measured.
    pub fn measured() -> Result<Self> {
        Ok(Self {
            human_period_h: range(record(HUMAN_CLOCK)?)[0],
            mouse_period_h: range(record(MOUSE_CLOCK)?),
            segments: SEGMENT_COUNT,
        })
    }

    /// Reads the data from a JSON object. Every field is needed, and there is no other.
    pub fn from_json(text: &str) -> Result<Self> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| AlbumError::other("data", e))?;
        if !value.is_object() {
            return Err(AlbumError::other("data", "it must be a JSON object"));
        }
        let data: Self = serde_json::from_value(value).map_err(|e| AlbumError::other("data", e))?;
        data.check()?;
        Ok(data)
    }

    /// Whether a piece can be made from it; the error names the number that is wrong.
    pub fn check(&self) -> Result<()> {
        within("human_period_h", self.human_period_h, 3.0, 8.0)?;
        let [short, long] = self.mouse_period_h;
        within("mouse_period_h", short, 1.0, 8.0)?;
        within("mouse_period_h", long, 1.0, 8.0)?;
        if short > long {
            let got = format!("{short} and {long}");
            return Err(AlbumError::new(
                "mouse_period_h",
                "the shortest, then the longest",
                got,
            ));
        }
        within("segments", f64::from(self.segments), 35.0, 48.0)?;
        Ok(())
    }
}

/// The weekly median at a whole week from 6 to 10, with its claim id.
pub(crate) fn heart_in_week(week: u32) -> Result<(f64, String)> {
    let id = format!("bio:HUMAN-EHR-{week}W");
    Ok((range(record(&id)?)[0], id))
}

/// The heart rate at an age in weeks from 6.5 to 10.5, a beat a minute, and the id of what it rests on: in the middle of
/// a week the median itself, elsewhere the dataset's straight line between two of them.
pub(crate) fn heart_at(weeks: f64) -> Result<(f64, String)> {
    let weeks = weeks.clamp(FIRST_WEEKS, LAST_WEEKS);
    if (weeks - 0.5).fract() == 0.0 {
        return heart_in_week((weeks - 0.5) as u32);
    }
    let rate = heart_rate_at(weeks).map_err(|e| AlbumError::other("the dataset", e))?;
    Ok((rate, HEART_BETWEEN.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_medians_are_the_datasets() {
        let medians: Vec<f64> = (6..=10).map(|w| heart_in_week(w).unwrap().0).collect();
        assert_eq!(medians, [117.0, 146.0, 174.0, 176.0, 174.0]);
        assert_eq!(heart_at(7.5).unwrap(), (146.0, "bio:HUMAN-EHR-7W".into()));
        assert_eq!(heart_at(7.0).unwrap(), (131.5, HEART_BETWEEN.into()));
        assert_eq!(heart_at(99.0).unwrap().0, 174.0);
    }

    #[test]
    fn data_that_make_no_piece_are_refused() {
        let good = ClockData::measured().unwrap();
        assert!(good.check().is_ok());
        for bad in [
            ClockData {
                human_period_h: f64::NAN,
                ..good
            },
            ClockData {
                human_period_h: 0.0,
                ..good
            },
            ClockData {
                mouse_period_h: [3.0, 2.0],
                ..good
            },
            ClockData {
                mouse_period_h: [2.0, f64::INFINITY],
                ..good
            },
            ClockData {
                segments: 0,
                ..good
            },
            ClockData {
                segments: u32::MAX,
                ..good
            },
        ] {
            assert!(bad.check().is_err(), "{bad:?}");
        }
        assert!(ClockData::from_json("[5, [2, 3], 39]").is_err());
        let text = r#"{"human_period_h": 5.5, "mouse_period_h": [2, 3], "segments": 38}"#;
        assert_eq!(ClockData::from_json(text).unwrap().segments, 38);
        assert!(ClockData::from_json(&text.replace("38", "38.5")).is_err());
    }
}
