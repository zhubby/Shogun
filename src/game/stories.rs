//! Narrative graphs use the event archive as their saved source of truth.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use super::{DynamicEventTemplate, EventResolution, GameEvent, GameState, GameStatus, OfficerId};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryLink {
    pub template_id: String,
    pub delay_turns: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryChapter {
    pub story_id: String,
    pub title: String,
    pub chapter: u8,
    pub subject_officer_id: Option<OfficerId>,
    pub next: BTreeMap<String, StoryLink>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryRecord {
    pub chapter: StoryChapter,
    pub previous_event_id: Option<String>,
    pub interruption: Option<String>,
    pub interrupted_turn: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoryProgress {
    Pending,
    Waiting { due_turn: u32 },
    Continued { event_id: String },
    Finished,
    Interrupted { reason: String },
}

pub fn story_progress(state: &GameState, event: &GameEvent) -> Option<StoryProgress> {
    let story = event.story.as_ref()?;
    if let Some(child) = state.events.iter().find(|candidate| {
        candidate
            .story
            .as_ref()
            .and_then(|s| s.previous_event_id.as_deref())
            == Some(&event.id)
    }) {
        return Some(StoryProgress::Continued {
            event_id: child.id.clone(),
        });
    }
    if let Some(reason) = &story.interruption {
        return Some(StoryProgress::Interrupted {
            reason: reason.clone(),
        });
    }
    match &event.resolution {
        EventResolution::PendingDecision { .. } if state.status == GameStatus::Running => {
            Some(StoryProgress::Pending)
        }
        EventResolution::PendingDecision { .. } => Some(StoryProgress::Interrupted {
            reason: "战役已经结束，后续不再推进".into(),
        }),
        EventResolution::Cancelled { reason, .. } => Some(StoryProgress::Interrupted {
            reason: reason.clone(),
        }),
        _ => match selected_story_link(event) {
            Some((_, due_turn)) if state.status == GameStatus::Running => {
                Some(StoryProgress::Waiting { due_turn })
            }
            Some(_) => Some(StoryProgress::Interrupted {
                reason: "战役已经结束，后续不再推进".into(),
            }),
            None => Some(StoryProgress::Finished),
        },
    }
}

pub(super) fn selected_story_link(event: &GameEvent) -> Option<(&StoryLink, u32)> {
    let (choice_id, turn) = match &event.resolution {
        EventResolution::Resolved {
            choice_id: Some(id),
            turn,
            ..
        }
        | EventResolution::Expired {
            choice_id: id,
            turn,
            ..
        } => (id, *turn),
        _ => return None,
    };
    let link = event.story.as_ref()?.chapter.next.get(choice_id)?;
    Some((link, turn.saturating_add(link.delay_turns)))
}

pub(super) fn story_context_error(state: &GameState, event: &GameEvent) -> Option<String> {
    let story = event.story.as_ref()?;
    if let Some(reason) = &story.interruption {
        return Some(reason.clone());
    }
    let (Some(faction), Some(city_id)) = (event.faction_id.as_deref(), event.city_id.as_deref())
    else {
        return Some("故事缺少所属势力或城池，后续中止".into());
    };
    if state
        .cities
        .get(city_id)
        .is_none_or(|city| city.faction_id != faction)
    {
        return Some("故事所在城池已经易主或不存在，后续中止".into());
    }
    if let Some(id) = &story.chapter.subject_officer_id
        && state.officers.get(id).is_none_or(|officer| {
            !officer.is_active()
                || !officer.is_adult_at(state.year)
                || officer.faction_id != faction
                || officer.city_id.as_deref() != Some(city_id)
        })
    {
        return Some("相关武将已离场、改仕或离开本城，故事中止".into());
    }
    None
}

/// Reject missing exits, loops, cross-story jumps and unreachable chapters.
pub fn validate_story_catalog(templates: &[DynamicEventTemplate]) -> Result<(), String> {
    let by_id: BTreeMap<_, _> = templates.iter().map(|t| (t.id.as_str(), t)).collect();
    let mut roots = BTreeMap::new();
    let mut chapters = BTreeMap::<&str, BTreeSet<&str>>::new();
    for template in templates {
        let Some(story) = &template.story else {
            continue;
        };
        if story.chapter == 0
            || story.title.trim().is_empty()
            || story.story_id.trim().is_empty()
            || template.scope != super::GameEventScope::Player
            || template.target_scope != super::DynamicEventTargetScope::PlayerCity
            || template.choices.is_empty()
            || template.choices.iter().filter(|c| c.is_default).count() != 1
        {
            return Err(format!("故事章节无效：{}", template.id));
        }
        chapters
            .entry(&story.story_id)
            .or_default()
            .insert(&template.id);
        if story.chapter == 1
            && roots
                .insert(story.story_id.as_str(), template.id.as_str())
                .is_some()
        {
            return Err(format!("故事有多个开篇：{}", story.story_id));
        }
        let default = template.choices.iter().find(|c| c.is_default);
        if default.is_some_and(|choice| {
            choice.requirements != Default::default()
                || choice.effects.city_gold < 0
                || choice.effects.city_food < 0
                || choice.effects.city_materials < 0
                || choice.effects.city_items.values().any(|delta| *delta != 0)
                || !choice.effects.city_equipment.is_empty()
                || choice.effects.dynamic.iter().any(|effect| {
                    matches!(
                        effect.kind,
                        super::DynamicEventEffectKind::CityGold
                            | super::DynamicEventEffectKind::CityFood
                            | super::DynamicEventEffectKind::CityMaterials
                    ) && effect.amount < 0
                })
        }) {
            return Err(format!(
                "故事默认选项必须无需付款或库存空间：{}",
                template.id
            ));
        }
        for (choice_id, link) in &story.next {
            let next = by_id
                .get(link.template_id.as_str())
                .and_then(|t| t.story.as_ref());
            if !template.choices.iter().any(|c| &c.id == choice_id)
                || link.delay_turns == 0
                || link.delay_turns > 12
                || next.is_none_or(|next| {
                    next.story_id != story.story_id
                        || next.chapter <= story.chapter
                        || next.subject_officer_id != story.subject_officer_id
                })
            {
                return Err(format!("故事分支无效：{} / {choice_id}", template.id));
            }
        }
    }
    for (story_id, expected) in chapters {
        let root = roots
            .get(story_id)
            .ok_or_else(|| format!("故事缺少开篇：{story_id}"))?;
        let mut visited = BTreeSet::new();
        let mut pending = vec![*root];
        while let Some(id) = pending.pop() {
            if !visited.insert(id) {
                continue;
            }
            if let Some(story) = by_id.get(id).and_then(|t| t.story.as_ref()) {
                pending.extend(story.next.values().map(|link| link.template_id.as_str()));
            }
        }
        if visited != expected {
            return Err(format!("故事存在不可达章节：{story_id}"));
        }
    }
    Ok(())
}
