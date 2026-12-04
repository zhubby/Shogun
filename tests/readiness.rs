use shogun::game::*;

#[test]
fn every_selectable_start_can_queue_a_real_opening_resolve_and_reload() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut audited = Vec::new();
    for scenario in catalog.scenarios().unwrap() {
        for faction in catalog
            .selectable_factions(&scenario.id)
            .unwrap()
            .into_iter()
            .filter(|faction| faction.selectable)
        {
            let mut game = catalog.build_game(&scenario.id, &faction.id).unwrap();
            assert_eq!(game.status, GameStatus::Running);
            let initial_turn = game.turn;
            let decision =
                RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&game, &faction.id));
            assert!(
                !decision.commands.is_empty(),
                "{} / {} has no opening order",
                scenario.id,
                faction.id
            );
            let command_count = decision.commands.len();
            for command in decision.commands {
                queue_player_command(&mut game, command)
                    .unwrap_or_else(|error| panic!("{} / {}: {error}", scenario.id, faction.id));
            }
            let report =
                finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            assert!(
                !report
                    .entries
                    .iter()
                    .any(|entry| entry.message.contains("命令被拒绝")),
                "{} / {}: {:?}",
                scenario.id,
                faction.id,
                report.entries
            );
            assert_eq!(
                game.status,
                GameStatus::Running,
                "{} / {}",
                scenario.id,
                faction.id
            );
            assert_eq!(game.turn, initial_turn + 1);
            assert!(game.pending_commands.is_empty());
            assert!(
                game.cities
                    .values()
                    .all(|city| city.gold >= 0 && city.food >= 0 && city.materials >= 0)
            );
            let temporary = tempfile::tempdir().unwrap();
            let saves = SaveManager::new(temporary.path());
            saves.save_slot("opening", "开局可玩审查", &game).unwrap();
            assert_eq!(
                saves.load_slot("opening").unwrap(),
                game,
                "{} / {} reload changed the campaign",
                scenario.id,
                faction.id
            );
            audited.push(serde_json::json!({
                "scenario": scenario.id, "faction": faction.id, "commands_executed": command_count,
                "cities": game.cities_for_faction(&faction.id).len(), "turn": game.turn,
                "save_roundtrip": true,
            }));
        }
    }
    let report = serde_json::json!({"starts_checked": audited.len(), "starts": audited});
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/readiness-starts.json");
    std::fs::write(path, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
}
