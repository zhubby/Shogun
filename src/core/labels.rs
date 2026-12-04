use crate::game::*;

use super::i18n::{Translator, args};

pub(super) fn officer_age_label(officer: &Officer, year: i32, t: &Translator) -> String {
    if officer.birth_year == 0 {
        return t.text("unknown");
    }
    let age = officer.age_at(year).to_string();
    if officer.age_is_estimated() {
        t.text_args("officer-estimated-date", &args([("value", age)]))
    } else {
        age
    }
}

pub(super) fn army_movement_status_label(
    game: &GameState,
    movement: &ArmyMovement,
    t: &Translator,
) -> String {
    if movement.kind == ArmyMovementKind::Transfer && movement.stock_delivery_waiting {
        return t.text("army-stock-waiting");
    }
    if movement.kind == ArmyMovementKind::Expedition
        && movement
            .siege_started_turn
            .is_some_and(|turn| turn <= game.turn)
    {
        return t.text("army-stage-siege");
    }
    if movement.arrival_turn <= game.turn {
        return t.text("army-arrives-this-month");
    }
    let Some((year, month)) = campaign_date_at_turn(game, movement.arrival_turn) else {
        return t.text("travel-unknown");
    };
    t.text_args(
        "army-arrival-date",
        &args([
            ("year", year.to_string()),
            ("month", month.to_string()),
            (
                "months",
                movement.arrival_turn.saturating_sub(game.turn).to_string(),
            ),
        ]),
    )
}

pub(super) fn transfer_command_label(t: &Translator, command: &Command) -> String {
    let CommandKind::Transfer {
        troops,
        resources,
        stock,
        ..
    } = &command.kind
    else {
        return command.summary();
    };
    if !stock.is_empty() {
        return t.text_args(
            "transfer-stock-summary",
            &args([("goods", stock.summary())]),
        );
    }
    if !resources.is_empty() {
        return t.text_args(
            "transfer-resource-summary",
            &super::i18n::args([
                ("gold", resources.gold.to_string()),
                ("food", resources.food.to_string()),
                ("materials", resources.materials.to_string()),
            ]),
        );
    }
    if troops.is_empty() {
        let mut officers = std::collections::BTreeSet::new();
        command.collect_officer_ids(&mut officers);
        return t.text_args(
            "transfer-officer-count",
            &super::i18n::args([("count", officers.len().to_string())]),
        );
    }
    t.text_args(
        "command-title-transfer",
        &super::i18n::args([("troops", troops.total().to_string())]),
    )
}

pub(super) fn item_label(t: &Translator, item: ItemKind) -> String {
    t.text(&format!("item-{}", item.id()))
}

pub(super) fn equipment_label(t: &Translator, equipment: EquipmentKind) -> String {
    t.text(&format!("equipment-{}", equipment.id()))
}

pub(super) fn equipment_action_label(t: &Translator, action: EquipmentAction) -> String {
    t.text(match action {
        EquipmentAction::Purchase => "item-action-purchase",
        EquipmentAction::Equip => "equipment-action-equip",
        EquipmentAction::Unequip => "equipment-action-unequip",
        EquipmentAction::Sell => "item-action-sell",
    })
}

pub(super) fn outfit_label(
    t: &Translator,
    equipment: EquipmentKind,
    action: EquipmentAction,
) -> String {
    t.text_args(
        "command-title-provision",
        &super::i18n::args([
            ("action", equipment_action_label(t, action)),
            ("item", equipment_label(t, equipment)),
        ]),
    )
}

pub(super) fn equipment_effect_text(t: &Translator, equipment: EquipmentKind) -> String {
    let bonus = equipment.stat_bonus();
    t.text_args(
        &format!("equipment-{}-effect", equipment.id()),
        &super::i18n::args([
            (
                "stat",
                bonus
                    .leadership
                    .max(bonus.strength)
                    .max(bonus.intelligence)
                    .max(bonus.politics)
                    .max(bonus.charm)
                    .to_string(),
            ),
            ("capacity", equipment.command_capacity_bonus().to_string()),
            ("battle", equipment.battle_percent().to_string()),
            ("siege", equipment.siege_percent().to_string()),
            ("gold", equipment.governor_gold().to_string()),
            ("food", equipment.governor_food().to_string()),
            ("defense", equipment.governor_defense_percent().to_string()),
            ("recruitment", equipment.recruitment_bonus().to_string()),
            ("recovery", equipment.wounded_recovery().to_string()),
        ]),
    )
}

pub(super) fn item_action_label(t: &Translator, action: ItemAction) -> String {
    t.text(match action {
        ItemAction::Purchase => "item-action-purchase",
        ItemAction::Use => "item-action-use",
        ItemAction::Sell => "item-action-sell",
    })
}

pub(super) fn provision_label(t: &Translator, item: ItemKind, action: ItemAction) -> String {
    t.text_args(
        "command-title-provision",
        &super::i18n::args([
            ("action", item_action_label(t, action)),
            ("item", item_label(t, item)),
        ]),
    )
}

pub(super) fn development_focus_label(t: &Translator, focus: &DevelopmentFocus) -> String {
    match focus {
        DevelopmentFocus::Agriculture => t.text("development-focus-agriculture"),
        DevelopmentFocus::Commerce => t.text("development-focus-commerce"),
        DevelopmentFocus::Defense => t.text("development-focus-defense"),
        DevelopmentFocus::Order => t.text("development-focus-order"),
    }
}

pub(super) fn diplomacy_action_label(t: &Translator, action: DiplomacyActionKind) -> String {
    match action {
        DiplomacyActionKind::ImproveRelations => t.text("diplomacy-action-improve-relations"),
        DiplomacyActionKind::RequestPeace => t.text("diplomacy-action-request-peace"),
        DiplomacyActionKind::Truce => t.text("diplomacy-action-truce"),
        DiplomacyActionKind::DeclareWar => t.text("diplomacy-action-declare-war"),
        DiplomacyActionKind::PassageRight => t.text("diplomacy-action-passage-right"),
        DiplomacyActionKind::ResourceExchange => t.text("diplomacy-action-resource-exchange"),
        DiplomacyActionKind::DemandSurrender => t.text("diplomacy-action-surrender"),
    }
}

pub(super) fn facility_kind_label(t: &Translator, kind: FacilityKind) -> String {
    match kind {
        FacilityKind::Farmland => t.text("facility-farmland"),
        FacilityKind::Irrigation => t.text("facility-irrigation"),
        FacilityKind::Market => t.text("facility-market"),
        FacilityKind::TradeDepot => t.text("facility-trade-depot"),
        FacilityKind::Workshop => t.text("facility-workshop"),
        FacilityKind::Quarry => t.text("facility-quarry"),
        FacilityKind::Barracks => t.text("facility-barracks"),
        FacilityKind::DrillGround => t.text("facility-drill-ground"),
        FacilityKind::Walls => t.text("facility-walls"),
        FacilityKind::Administration => t.text("facility-administration"),
        FacilityKind::Granary => t.text("facility-granary"),
        FacilityKind::RelayStation => t.text("facility-relay-station"),
        FacilityKind::Medical => t.text("facility-medical"),
    }
}

pub(super) fn troop_kind_label(t: &Translator, kind: TroopKind) -> String {
    match kind {
        TroopKind::Infantry => t.text("troop-infantry"),
        TroopKind::Cavalry => t.text("troop-cavalry"),
        TroopKind::Archers => t.text("troop-archers"),
    }
}

pub(super) fn technology_branch_label(t: &Translator, branch: TechnologyBranch) -> String {
    match branch {
        TechnologyBranch::Military => t.text("technology-branch-military"),
        TechnologyBranch::Domestic => t.text("technology-branch-domestic"),
    }
}

pub(super) fn confidence_label(t: &Translator, confidence: &SourceConfidence) -> String {
    match confidence {
        SourceConfidence::High => t.text("confidence-high"),
        SourceConfidence::Medium => t.text("confidence-medium"),
        SourceConfidence::Low => t.text("confidence-low"),
    }
}

pub(super) fn officer_gender_label(t: &Translator, gender: &OfficerGender) -> String {
    match gender {
        OfficerGender::Male => t.text("gender-male"),
        OfficerGender::Female => t.text("gender-female"),
    }
}

pub(super) fn officer_relationship_label(t: &Translator, kind: &OfficerRelationshipKind) -> String {
    match kind {
        OfficerRelationshipKind::RulerSubject => t.text("relationship-ruler-subject"),
        OfficerRelationshipKind::ParentChild => t.text("relationship-parent-child"),
        OfficerRelationshipKind::AdoptiveParentChild => {
            t.text("relationship-adoptive-parent-child")
        }
        OfficerRelationshipKind::Spouse => t.text("relationship-spouse"),
        OfficerRelationshipKind::Sibling => t.text("relationship-sibling"),
        OfficerRelationshipKind::SwornSibling => t.text("relationship-sworn-sibling"),
        OfficerRelationshipKind::Enemy => t.text("relationship-enemy"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::i18n::{Translator, UiLanguage};

    #[test]
    fn recorded_and_estimated_ages_are_distinct_in_chinese() {
        let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
        let game = catalog.build_game("ad180", "yellow_turban").unwrap();
        let estimated = &game.officers["bo_cai"];
        let mut recorded = estimated.clone();
        recorded.profile.as_mut().unwrap().birth_year_estimated = false;
        let zh = Translator::new(UiLanguage::SimplifiedChinese);
        assert_eq!(officer_age_label(estimated, 180, &zh), "约28");
        assert_eq!(officer_age_label(&recorded, 180, &zh), "28");
        let mut unknown = estimated.clone();
        unknown.birth_year = 0;
        assert_eq!(officer_age_label(&unknown, 180, &zh), zh.text("unknown"));
    }

    #[test]
    fn enum_labels_resolve_in_chinese() {
        let zh = Translator::new(UiLanguage::SimplifiedChinese);

        assert_eq!(
            development_focus_label(&zh, &DevelopmentFocus::Agriculture),
            "农业"
        );
        assert_eq!(troop_kind_label(&zh, TroopKind::Cavalry), "骑兵");
        assert_eq!(
            diplomacy_action_label(&zh, DiplomacyActionKind::PassageRight),
            "借道"
        );
        assert_eq!(confidence_label(&zh, &SourceConfidence::High), "高");
    }

    #[test]
    fn army_status_distinguishes_marching_due_arrivals_and_sieges_in_chinese() {
        let mut game = SqliteHistoricalCatalog::in_memory_from_seed()
            .unwrap()
            .build_game("ad200", "liu_bei")
            .unwrap();
        game.year = 200;
        game.month = 11;
        game.turn = 10;
        let mut army = ArmyMovement {
            kind: ArmyMovementKind::Expedition,
            issuer_faction_id: "liu_bei".into(),
            source_city_id: "pingyuan".into(),
            target_city_id: "xuchang".into(),
            commander_id: "liu_bei".into(),
            officer_ids: vec!["liu_bei".into()],
            troops: TroopPool::new(1000, 0, 0),
            cargo: ResourceBundle::default(),
            stock: Default::default(),
            stock_delivery_waiting: false,
            food_supply: 20,
            wounded_troops: TroopPool::default(),
            assignments: Vec::new(),
            siege_started_turn: None,
            training: 50,
            distance_li: 1600,
            departure_turn: 9,
            arrival_turn: 13,
        };
        for language in UiLanguage::available() {
            let t = Translator::new(*language);
            army.arrival_turn = 13;
            army.siege_started_turn = None;
            let label = army_movement_status_label(&game, &army, &t);
            assert!(label.contains("201"));
            assert!(!label.contains("army-"));
            army.arrival_turn = game.turn;
            assert_eq!(
                army_movement_status_label(&game, &army, &t),
                t.text("army-arrives-this-month")
            );
            army.siege_started_turn = Some(8);
            assert_eq!(
                army_movement_status_label(&game, &army, &t),
                t.text("army-stage-siege")
            );
        }
    }

    #[test]
    fn equipment_labels_and_numeric_effects_resolve_in_chinese() {
        for &language in UiLanguage::available() {
            let t = Translator::new(language);
            for equipment in EquipmentKind::ALL {
                let label = equipment_label(&t, equipment);
                assert!(!label.is_empty());
                assert!(!label.starts_with("equipment-"));
                let effect = equipment_effect_text(&t, equipment);
                assert!(!effect.starts_with("equipment-"));
                assert!(!effect.contains('$'));
                assert!(!effect.contains('{'));
                assert!(!effect.contains('\u{fffd}'));
                for action in [
                    EquipmentAction::Purchase,
                    EquipmentAction::Equip,
                    EquipmentAction::Unequip,
                    EquipmentAction::Sell,
                ] {
                    assert!(outfit_label(&t, equipment, action).contains(&label));
                }
            }
        }
    }
}
