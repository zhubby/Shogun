use serde::{Deserialize, Serialize};

use super::commands::CommandError;
use super::officer::{Officer, OfficerStats};

pub const OFFICER_STUDY_GOLD: i32 = 120;
pub const OFFICER_STUDY_LIMIT: u8 = 10;
pub const OFFICER_STUDY_CEILING: u8 = 95;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum StudyFocus {
    Leadership,
    Strength,
    Intelligence,
    Politics,
    Charm,
}

impl StudyFocus {
    pub const ALL: [Self; 5] = [
        Self::Leadership,
        Self::Strength,
        Self::Intelligence,
        Self::Politics,
        Self::Charm,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Leadership => "统率",
            Self::Strength => "武力",
            Self::Intelligence => "智力",
            Self::Politics => "政治",
            Self::Charm => "魅力",
        }
    }

    pub const fn value(self, stats: OfficerStats) -> u8 {
        match self {
            Self::Leadership => stats.leadership,
            Self::Strength => stats.strength,
            Self::Intelligence => stats.intelligence,
            Self::Politics => stats.politics,
            Self::Charm => stats.charm,
        }
    }

    pub(crate) fn set(self, stats: &mut OfficerStats, value: u8) {
        match self {
            Self::Leadership => stats.leadership = value,
            Self::Strength => stats.strength = value,
            Self::Intelligence => stats.intelligence = value,
            Self::Politics => stats.politics = value,
            Self::Charm => stats.charm = value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OfficerStudyForecast {
    pub base: u8,
    pub learned_before: u8,
    pub learned_after: u8,
    pub unassisted_before: u8,
    pub unassisted_after: u8,
    pub effective_before: u8,
    pub effective_after: u8,
}

pub fn officer_study_forecast(
    officer: &Officer,
    focus: StudyFocus,
) -> Result<OfficerStudyForecast, CommandError> {
    let base = focus.value(officer.stats);
    let learned_before = focus.value(officer.study_bonus);
    let unassisted_before = focus.value(officer.unassisted_stats());
    if learned_before >= OFFICER_STUDY_LIMIT || unassisted_before >= OFFICER_STUDY_CEILING {
        return Err(CommandError::Invalid(format!(
            "{}的{}研修已达上限：本局每项最多提升 {}，基础与研修合计最高 {}",
            officer.name,
            focus.label(),
            OFFICER_STUDY_LIMIT,
            OFFICER_STUDY_CEILING
        )));
    }
    let learned_after = learned_before + 1;
    let mut changed = officer.clone();
    focus.set(&mut changed.study_bonus, learned_after);
    Ok(OfficerStudyForecast {
        base,
        learned_before,
        learned_after,
        unassisted_before,
        unassisted_after: focus.value(changed.unassisted_stats()),
        effective_before: focus.value(officer.effective_stats()),
        effective_after: focus.value(changed.effective_stats()),
    })
}

pub(crate) fn learned_stat(base: u8, learned: u8) -> u8 {
    // A historical base already above the study ceiling is never reduced.
    base.max(
        base.saturating_add(learned.min(OFFICER_STUDY_LIMIT))
            .min(OFFICER_STUDY_CEILING),
    )
}
