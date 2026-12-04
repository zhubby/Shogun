use shogun::game::*;

fn game() -> GameState {
    SqliteHistoricalCatalog::in_memory_from_seed()
        .unwrap()
        .build_game("ad200", "liu_bei")
        .unwrap()
}

fn record(game: &mut GameState, resolution: EventResolution) -> String {
    record_game_event(
        game,
        GameEventDraft {
            kind: GameEventKind::Military,
            severity: GameEventSeverity::Important,
            scope: GameEventScope::Player,
            title: "行军见闻".into(),
            summary: "驻军来报".into(),
            detail: "本局记录".into(),
            city_id: Some("pingyuan".into()),
            faction_id: Some("liu_bei".into()),
            officer_id: Some("liu_bei".into()),
            resolution,
        },
    )
}

fn pending(deadline_turn: u32) -> EventResolution {
    EventResolution::PendingDecision {
        deadline_turn,
        default_choice_id: "wait".into(),
        choices: vec![],
    }
}

#[test]
fn pending_decisions_precede_old_notifications_and_use_the_nearest_deadline() {
    let mut game = game();
    record(&mut game, EventResolution::NoneRequired);
    game.turn = 100;
    record(&mut game, pending(105));
    let urgent = record(&mut game, pending(101));
    record(&mut game, EventResolution::NoneRequired);
    assert_eq!(popup_event_id(&game), Some(urgent.as_str()));
}

#[test]
fn ordinary_popups_are_recent_and_newest_first_without_erasing_the_archive() {
    let mut game = game();
    record(&mut game, EventResolution::NoneRequired);
    game.turn = 327;
    assert_eq!(popup_event_id(&game), None);
    record(&mut game, EventResolution::NoneRequired);
    let latest = record(&mut game, EventResolution::NoneRequired);
    assert_eq!(popup_event_id(&game), Some(latest.as_str()));
    assert_eq!(unread_event_count(&game), 3);
    assert_eq!(game.events.len(), 3);
}

#[test]
fn reading_a_record_prevents_it_from_reappearing_as_a_popup() {
    let mut game = game();
    let id = record(&mut game, EventResolution::NoneRequired);
    mark_event_viewed(&mut game, &id).unwrap();
    assert_eq!(popup_event_id(&game), None);
    assert!(game.events[0].viewed);
    assert!(!game.events[0].popup_pending);
}

#[test]
fn batch_acknowledgement_preserves_decisions_and_all_gameplay_state() {
    let mut game = game();
    let first = record(&mut game, EventResolution::NoneRequired);
    let decision = record(&mut game, pending(3));
    let second = record(
        &mut game,
        EventResolution::Resolved {
            choice_id: None,
            label: "旧结果".into(),
            turn: 1,
        },
    );
    let mut expected = game.clone();
    for index in [0, 2] {
        expected.events[index].viewed = true;
        expected.events[index].popup_pending = false;
    }
    let ids = vec![
        first.clone(),
        decision.clone(),
        second,
        first,
        "missing".into(),
    ];
    assert_eq!(acknowledge_event_records(&mut game, &ids), 2);
    assert_eq!(game, expected);
    assert_eq!(popup_event_id(&game), Some(decision.as_str()));
    assert_eq!(acknowledge_event_records(&mut game, &ids), 0);
}

#[test]
fn recent_critical_news_precedes_routine_news_and_future_records_are_not_announced() {
    let mut game = game();
    let critical = record(&mut game, EventResolution::NoneRequired);
    game.events[0].severity = GameEventSeverity::Critical;
    record(&mut game, EventResolution::NoneRequired);
    game.turn += 1;
    record(&mut game, EventResolution::NoneRequired);
    game.turn -= 1;
    assert_eq!(popup_event_id(&game), Some(critical.as_str()));
    dismiss_event_popup(&mut game, &critical).unwrap();
    game.turn += 2;
    assert_eq!(popup_event_id(&game), Some("event-3"));
    game.turn += 1;
    assert_eq!(popup_event_id(&game), None);
}

#[test]
fn event_outcomes_and_read_flags_survive_saves() {
    let mut game = game();
    record(&mut game, pending(5));
    game.events[0].outcome_text = "郡中按原议筹备。".into();
    let id = game.events[0].id.clone();
    mark_event_viewed(&mut game, &id).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    saves.save_slot("journal", "事件记录", &game).unwrap();
    assert_eq!(saves.load_slot("journal").unwrap(), game);
    assert!(matches!(
        game.events[0].resolution,
        EventResolution::PendingDecision { .. }
    ));
}
