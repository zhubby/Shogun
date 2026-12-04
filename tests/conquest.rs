use shogun::game::*;
use std::collections::{BTreeMap, BTreeSet};

// A scripted player uses only the public player interfaces. It does not change
// scenario ownership, resources, officers, dates or opponent controllers.
fn neighbors<'a>(game: &'a GameState, city: &City) -> Vec<&'a City> {
    game.roads
        .iter()
        .filter_map(|road| {
            let id = if road.from == city.id {
                &road.to
            } else if road.to == city.id {
                &road.from
            } else {
                return None;
            };
            game.cities.get(id)
        })
        .collect()
}

fn fronts(game: &GameState) -> Vec<&City> {
    game.cities_for_faction(&game.player_faction_id)
        .into_iter()
        .filter(|city| {
            neighbors(game, city)
                .iter()
                .any(|target| target.faction_id != game.player_faction_id)
        })
        .collect()
}

fn available<'a>(game: &'a GameState, city: &City) -> Vec<&'a Officer> {
    let busy = game.pending_officer_ids();
    game.officers_in_city(&city.id)
        .into_iter()
        .filter(|officer| {
            officer.faction_id == game.player_faction_id
                && officer.is_active()
                && !busy.contains(officer.id.as_str())
        })
        .collect()
}

fn order(game: &GameState, city: &City, officer: &Officer, kind: CommandKind) -> Command {
    Command {
        issuer_faction_id: game.player_faction_id.clone(),
        city_id: city.id.clone(),
        officer_id: Some(officer.id.clone()),
        kind,
    }
}

fn player_month(game: &mut GameState) {
    expansion_month(game, &[]);
}

fn expansion_month(game: &mut GameState, peaceful_neighbors: &[&str]) {
    plan_expansion_month(game, peaceful_neighbors, false);
}

fn plan_expansion_month(
    game: &mut GameState,
    peaceful_neighbors: &[&str],
    use_defense_reserve: bool,
) {
    let response =
        RuleBasedAiProvider.decide(AiDecisionRequest::from_state(game, &game.player_faction_id));
    for appointment in response.official_appointments {
        let faction = game.player_faction_id.clone();
        appoint_official_post(
            game,
            &faction,
            &appointment.officer_id,
            &appointment.office_id,
        )
        .unwrap();
    }
    for recruitment in response.officer_recruitments {
        let faction = game.player_faction_id.clone();
        start_officer_recruitment(
            game,
            &faction,
            &recruitment.city_id,
            &recruitment.recruiter_officer_id,
            &recruitment.target_officer_id,
        )
        .unwrap();
    }
    let mut projected_staff: BTreeMap<String, usize> = fronts(game)
        .iter()
        .map(|city| {
            (
                city.id.clone(),
                game.officers_in_city(&city.id)
                    .iter()
                    .filter(|officer| {
                        officer.faction_id == game.player_faction_id && officer.is_active()
                    })
                    .count(),
            )
        })
        .collect();
    let mut projected_troops: BTreeMap<String, u32> = fronts(game)
        .iter()
        .map(|city| (city.id.clone(), city.troops.total()))
        .collect();
    for movement in &game.army_movements {
        if movement.kind == ArmyMovementKind::Transfer
            && movement.issuer_faction_id == game.player_faction_id
        {
            *projected_staff
                .entry(movement.target_city_id.clone())
                .or_default() += movement.officer_ids.len();
            *projected_troops
                .entry(movement.target_city_id.clone())
                .or_default() += movement.troops.total();
        }
    }
    let city_ids: Vec<_> = game
        .cities_for_faction(&game.player_faction_id)
        .iter()
        .map(|city| city.id.clone())
        .collect();
    for city_id in city_ids {
        let city = game.cities[&city_id].clone();
        let mut officers = available(game, &city);
        if officers.is_empty()
            || game
                .pending_commands
                .iter()
                .any(|command| command.city_id == city.id)
        {
            continue;
        }
        officers.sort_by_key(|officer| {
            (
                std::cmp::Reverse(command_capacity_for_officer(officer)),
                std::cmp::Reverse(officer.effective_stats().leadership),
                &officer.id,
            )
        });
        let leader = officers[0];
        let civil = *officers
            .iter()
            .max_by_key(|officer| officer.effective_stats().politics)
            .unwrap();
        let mut candidates = Vec::new();
        let mut enemies: Vec<_> = neighbors(game, &city)
            .into_iter()
            .filter(|target| target.faction_id != game.player_faction_id)
            .collect();
        enemies.sort_by_key(|target| target.troops.total() + u32::from(target.defense) * 8);
        if !enemies.is_empty() {
            if city.training >= 55 && city.troops.total() >= 8_000 {
                let mut pool = city.troops;
                let mut budget = pool.total().saturating_sub((pool.total() / 5).max(2_000));
                let mut assignments = Vec::new();
                for officer in officers.iter().take(3) {
                    let kind = TroopKind::ALL
                        .into_iter()
                        .max_by_key(|kind| pool.get(*kind))
                        .unwrap();
                    let amount = pool
                        .get(kind)
                        .min(command_capacity_for_officer(officer))
                        .min(budget);
                    if amount == 0 {
                        continue;
                    }
                    assignments.push(if assignments.is_empty() {
                        ExpeditionAssignment::commander(officer.id.clone(), kind, amount)
                    } else {
                        ExpeditionAssignment::deputy(officer.id.clone(), kind, amount)
                    });
                    pool.set(kind, pool.get(kind) - amount);
                    budget -= amount;
                }
                let total = assignments
                    .iter()
                    .map(|assignment| assignment.troops)
                    .sum::<u32>();
                if total >= 6_000 {
                    for target in enemies {
                        if peaceful_neighbors.contains(&target.faction_id.as_str()) {
                            continue;
                        }
                        let distance = map_distance_li(city.position, target.position);
                        let food_supply =
                            expedition_monthly_supply_for_troops(TroopPool::new(total, 0, 0))
                                * (travel_months_for_faction(
                                    game,
                                    &game.player_faction_id,
                                    distance,
                                ) + 48);
                        candidates.push(order(
                            game,
                            &city,
                            leader,
                            CommandKind::Expedition {
                                target_city_id: target.id.clone(),
                                assignments: assignments.clone(),
                                food_supply,
                            },
                        ));
                    }
                }
            }
            if city.order < 45 {
                candidates.push(order(
                    game,
                    &city,
                    civil,
                    CommandKind::Develop {
                        focus: DevelopmentFocus::Order,
                    },
                ));
            }
            if city.training < 65 && !city.troops.is_empty() {
                candidates.push(order(game, &city, leader, CommandKind::Train));
            }
            if city.troops.total() < 40_000 {
                for amount in [5_000, 4_000, 3_000, 2_000, 1_000] {
                    candidates.push(order(
                        game,
                        &city,
                        civil,
                        CommandKind::Recruit {
                            kind: TroopKind::Infantry,
                            amount,
                        },
                    ));
                }
            }
        } else if officers.len() >= 2 {
            let mut targets = fronts(game);
            targets.sort_by_key(|target| {
                (
                    projected_staff.get(&target.id).copied().unwrap_or(0) >= 9,
                    map_distance_li(city.position, target.position),
                    &target.id,
                )
            });
            for target in targets {
                let count = projected_staff.get(&target.id).copied().unwrap_or(0);
                let deficit = 9usize.saturating_sub(count);
                let couriers: Vec<_> = officers
                    .iter()
                    .copied()
                    .filter(|officer| officer.id != civil.id)
                    .take(deficit.clamp(1, 3))
                    .collect();
                let Some(commander) = couriers.first() else {
                    continue;
                };
                let desired = 40_000u32
                    .saturating_sub(projected_troops.get(&target.id).copied().unwrap_or(0));
                let troops = city
                    .troops
                    .loss_pool(city.troops.total().saturating_sub(1_500).min(desired));
                let resources = ResourceBundle {
                    gold: (5_000 - target.gold).max(0).min((city.gold - 500).max(0)),
                    food: (20_000 - target.food)
                        .max(0)
                        .min((city.food - 1_500).max(0)),
                    materials: (500 - target.materials)
                        .max(0)
                        .min((city.materials - 200).max(0)),
                };
                if deficit == 0 && troops.is_empty() && resources.is_empty() {
                    continue;
                }
                candidates.push(order(
                    game,
                    &city,
                    commander,
                    CommandKind::Transfer {
                        target_city_id: target.id.clone(),
                        troops,
                        officer_ids: couriers
                            .iter()
                            .skip(1)
                            .map(|officer| officer.id.clone())
                            .collect(),
                        resources,
                        stock: StockCargo::default(),
                    },
                ));
            }
        }
        candidates.extend(
            response
                .commands
                .iter()
                .filter(|command| {
                    command.city_id == city.id
                        && !matches!(&command.kind, CommandKind::Expedition { target_city_id, .. }
                            if peaceful_neighbors.contains(&game.cities[target_city_id].faction_id.as_str()))
                })
                .cloned(),
        );
        let reserve = use_defense_reserve
            .then(|| city_defense_reserve(game, &city.id))
            .flatten();
        for mut candidate in candidates {
            if let Some(reserve) = reserve
                && let CommandKind::Expedition { assignments, .. } = &mut candidate.kind
            {
                reserve.limit_expedition(city.troops, assignments);
                assignments.retain(|assignment| assignment.troops > 0);
                if assignments.first().is_none_or(|assignment| {
                    Some(&assignment.officer_id) != candidate.officer_id.as_ref()
                }) {
                    continue;
                }
            }
            if validate_command_for_state(game, &candidate).is_err() {
                continue;
            }
            let transfer = if let CommandKind::Transfer {
                target_city_id,
                officer_ids,
                troops,
                ..
            } = &candidate.kind
            {
                Some((
                    target_city_id.clone(),
                    officer_ids.len() + 1,
                    troops.total(),
                ))
            } else {
                None
            };
            if queue_player_command(game, candidate).is_ok() {
                if let Some((target, staff, troops)) = transfer {
                    *projected_staff.entry(target.clone()).or_default() += staff;
                    *projected_troops.entry(target).or_default() += troops;
                }
                break;
            }
        }
    }
}

#[test]
fn jiangxia_can_fund_its_roster_through_two_years_of_investment() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let game = build_up_jiangxia(&catalog, &saves);
    assert!(
        game.relation("liu_bei", "sun_quan")
            .is_some_and(|relation| relation.has_active_truce(game.turn))
    );
}

fn build_up_jiangxia(catalog: &SqliteHistoricalCatalog, saves: &SaveManager) -> GameState {
    let mut game = catalog.build_game("ad208", "liu_bei").unwrap();
    let opening_truce_end = game
        .relation("liu_bei", "sun_quan")
        .unwrap()
        .truce_until_turn
        .unwrap();
    let opening_commerce = game.cities["jiangxia"].commerce;
    for month in 1..=24 {
        let gold_before_turn = game.cities["jiangxia"].gold;
        negotiate_border_treaties_and_trade(&mut game, None);
        if month >= 19 {
            assert!(
                game.pending_diplomacy
                    .iter()
                    .all(|order| order.offer.is_empty() && order.request.is_empty()),
                "month {month} depends on a transfer of resources"
            );
        }
        let action = match month {
            1 => {
                let event_id = game.events[0].id.clone();
                assert_eq!(
                    game.events[0].template_id.as_deref(),
                    Some("jiangxia_wharf")
                );
                resolve_event_decision(&mut game, &event_id, "sell").unwrap();
                Some((
                    "zhuge_liang",
                    CommandKind::Develop {
                        focus: DevelopmentFocus::Commerce,
                    },
                ))
            }
            2 => {
                let accounts = game
                    .events
                    .iter()
                    .find(|event| event.template_id.as_deref() == Some("jiangxia_wharf_accounts"))
                    .unwrap()
                    .id
                    .clone();
                resolve_event_decision(&mut game, &accounts, "ledger").unwrap();
                Some((
                    "liu_bei",
                    CommandKind::AppointGovernor {
                        target_officer_id: "zhuge_liang".into(),
                    },
                ))
            }
            3 => Some((
                "zhuge_liang",
                CommandKind::Outfit {
                    equipment: EquipmentKind::AdministrativeLedger,
                    action: EquipmentAction::Equip,
                },
            )),
            4 => Some((
                "zhuge_liang",
                CommandKind::BuildFacility {
                    kind: FacilityKind::Market,
                },
            )),
            5 => Some((
                "zhuge_liang",
                CommandKind::BuildFacility {
                    kind: FacilityKind::TradeDepot,
                },
            )),
            6..=17 => Some((
                "zhuge_liang",
                CommandKind::Develop {
                    focus: DevelopmentFocus::Commerce,
                },
            )),
            18 => Some((
                "liu_bei",
                CommandKind::Develop {
                    focus: DevelopmentFocus::Order,
                },
            )),
            _ => None,
        };
        if let Some((officer, kind)) = action {
            let command = order(
                &game,
                &game.cities["jiangxia"],
                &game.officers[officer],
                kind,
            );
            queue_player_command(&mut game, command)
                .unwrap_or_else(|error| panic!("month {month}: {error}"));
        }
        if month == 6 {
            start_research(&mut game, "liu_bei", "household_registers").unwrap();
        }
        finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, catalog);
        let city = &game.cities["jiangxia"];
        let projection = city_monthly_projection(&game, city);
        assert_eq!(game.status, GameStatus::Running, "month {month}");
        assert_eq!(city.faction_id, "liu_bei", "month {month}");
        println!(
            "month {month}: gold={} food={} order={} garrison={} monthly gold={} salary={}",
            city.gold,
            city.food,
            city.order,
            city.troops.total(),
            projection.net_gold,
            projection.officer_salary
        );
        assert!(city.gold >= 80, "month {month}: treasury {}", city.gold);
        if month >= 19 {
            assert!(projection.net_gold > 0, "month {month}: {projection:?}");
            assert!(
                city.gold > gold_before_turn,
                "month {month}: treasury did not grow"
            );
        }
        if game.turn == opening_truce_end {
            assert!(
                game.relation("liu_bei", "sun_quan")
                    .and_then(|relation| relation.truce_until_turn)
                    .is_some_and(|until| until > opening_truce_end)
            );
            saves.save_slot("jiangxia", "江夏首年", &game).unwrap();
            let restored = saves.load_slot("jiangxia").unwrap();
            assert_eq!(restored, game);
            game = restored;
        }
    }
    let city = &game.cities["jiangxia"];
    assert!(city.food > 0 && city.troops.total() > 0 && city.order >= 60);
    assert!(city.commerce > opening_commerce);
    assert_eq!(game.cities_for_faction("liu_bei").len(), 1);
    game
}

#[test]
fn jiangxia_can_take_and_hold_jiangling_against_rule_ai() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    build_up_jiangling(&catalog, &saves);
}

fn build_up_jiangling(catalog: &SqliteHistoricalCatalog, saves: &SaveManager) -> GameState {
    let mut game = build_up_jiangxia(catalog, saves);
    start_research(&mut game, "liu_bei", "scout_roads").unwrap();
    appoint_official_post(&mut game, "liu_bei", "guan_yu", "da_jiangjun").unwrap();
    let mut captured_month = None;
    let mut resumed_march = false;
    let mut resumed_reinforcements = false;
    for month in 25..=120 {
        assert_eq!(game.status, GameStatus::Running, "month {month}");
        let city = &game.cities["jiangxia"];
        assert_eq!(city.faction_id, "liu_bei", "month {month}");
        let target = &game.cities["jiangling"];
        let target_faction = target.faction_id.clone();
        if captured_month.is_some() {
            assert_eq!(target_faction, "liu_bei", "month {month}");
            if !secure_jiangling_truce(&mut game) {
                maintain_truce(&mut game, "cao_cao");
            }
            if month == 71 {
                let commerce = order(
                    &game,
                    &game.cities["jiangxia"],
                    &game.officers["zhuge_liang"],
                    CommandKind::Develop {
                        focus: DevelopmentFocus::Commerce,
                    },
                );
                queue_player_command(&mut game, commerce).unwrap();
            }
            reinforce_border_city(&mut game, "jiangxia", "jiangling", 16_000, 5_000);
            consolidate_defending_city(&mut game, true, Some("jiangling"));
        } else {
            let attacking = game.army_movements.iter().any(|army| {
                army.issuer_faction_id == "liu_bei" && army.target_city_id == "jiangling"
            });
            let besieged = game.army_movements.iter().any(|army| {
                army.target_city_id == "jiangling" && army.siege_started_turn.is_some()
            });
            let march = march_forecast_for_faction(&game, "liu_bei", "jiangxia", "jiangling", true)
                .unwrap();
            let competition = competing_expedition_before_arrival(
                &game,
                "liu_bei",
                "jiangling",
                march.arrival_turn,
            );
            let active_truce = game
                .relation("liu_bei", &target_faction)
                .is_some_and(|relation| relation.has_active_truce(game.turn));
            if target_faction != "sun_quan"
                && target.troops.total() <= 8_000
                && city.troops.infantry >= 6_000
                && city.troops.archers >= 1_200
                && march.travel_months == 1
                && !attacking
                && !besieged
                && !active_truce
                && competition.is_none()
            {
                let attack = order(
                    &game,
                    city,
                    &game.officers["guan_yu"],
                    CommandKind::Expedition {
                        target_city_id: "jiangling".into(),
                        assignments: vec![
                            ExpeditionAssignment::commander(
                                "guan_yu".into(),
                                TroopKind::Infantry,
                                (city.troops.infantry - 2_200).min(10_000),
                            ),
                            ExpeditionAssignment::deputy(
                                "zhang_fei".into(),
                                TroopKind::Infantry,
                                1_000,
                            ),
                            ExpeditionAssignment::deputy(
                                "zhao_yun".into(),
                                TroopKind::Archers,
                                city.troops.archers.min(3_300),
                            ),
                        ],
                        food_supply: 900,
                    },
                );
                if queue_player_command(&mut game, attack).is_ok() {
                    println!("month {month}: 关羽自江夏出兵，携 900 粮");
                }
            } else if attacking && city.troops.infantry >= 4_000 && city.food >= 1_600 {
                let reinforcements = order(
                    &game,
                    city,
                    &game.officers["liu_bei"],
                    CommandKind::Expedition {
                        target_city_id: "jiangling".into(),
                        assignments: vec![ExpeditionAssignment::commander(
                            "liu_bei".into(),
                            TroopKind::Infantry,
                            2_000,
                        )],
                        food_supply: 400,
                    },
                );
                let _ = queue_player_command(&mut game, reinforcements);
            }
            let excluded = (target_faction != "sun_quan").then_some(target_faction.as_str());
            negotiate_border_treaties_and_trade(&mut game, excluded);

            if game.pending_commands.is_empty() && game.cities["jiangxia"].troops.infantry < 19_000
            {
                for amount in [4_000, 2_000, 1_000] {
                    let recruit = order(
                        &game,
                        &game.cities["jiangxia"],
                        &game.officers["zhuge_liang"],
                        CommandKind::Recruit {
                            kind: TroopKind::Infantry,
                            amount,
                        },
                    );
                    if available_city_resources(&game, "jiangxia").unwrap().gold
                        >= recruit_cost(amount).gold + 250
                    {
                        if queue_player_command(&mut game, recruit).is_ok() {
                            break;
                        }
                    }
                }
            }
        }
        let report = finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, catalog);
        if game.status != GameStatus::Running
            || month >= 54 && captured_month.is_none() && month % 6 == 0
            || captured_month.is_some() && game.cities["jiangling"].faction_id != "liu_bei"
        {
            println!(
                "month {month}: Jiangxia={:?}, Jiangling={:?}/{}",
                game.cities["jiangxia"].troops,
                game.cities["jiangling"].troops,
                game.cities["jiangling"].faction_id
            );
            for entry in report.entries.iter().filter(|entry| {
                entry.message.contains("江陵")
                    || entry.message.contains("江夏")
                    || entry.message.contains("刘备")
            }) {
                println!("month {month}: {}", entry.message);
            }
        }
        if !resumed_march
            && game.army_movements.iter().any(|army| {
                army.kind == ArmyMovementKind::Expedition
                    && army.commander_id == "guan_yu"
                    && army.target_city_id == "jiangling"
                    && army.siege_started_turn.is_none()
            })
        {
            saves.save_slot("march", "关羽出征江陵", &game).unwrap();
            let restored = saves.load_slot("march").unwrap();
            assert_eq!(restored, game);
            game = restored;
            resumed_march = true;
        }
        if game.cities["jiangling"].faction_id == "liu_bei" && captured_month.is_none() {
            captured_month = Some(month);
            assert!(
                report
                    .entries
                    .iter()
                    .any(|entry| entry.message.contains("攻下 江陵"))
            );
            saves.save_slot("jiangling", "江陵入城", &game).unwrap();
            let restored = saves.load_slot("jiangling").unwrap();
            assert_eq!(restored, game);
            game = restored;
        }
        if !resumed_reinforcements
            && game.army_movements.iter().any(|army| {
                army.kind == ArmyMovementKind::Transfer
                    && army.source_city_id == "jiangxia"
                    && army.target_city_id == "jiangling"
                    && !army.troops.is_empty()
            })
        {
            saves
                .save_slot("reinforcements", "江夏援军", &game)
                .unwrap();
            let restored = saves.load_slot("reinforcements").unwrap();
            assert_eq!(restored, game);
            game = restored;
            resumed_reinforcements = true;
        }
        if captured_month.is_some() {
            for city_id in ["jiangxia", "jiangling"] {
                let city = &game.cities[city_id];
                let projection = city_monthly_projection(&game, city);
                assert_eq!(city.faction_id, "liu_bei", "month {month}: {city_id}");
                assert!(
                    city.food > 0 && !city.troops.is_empty(),
                    "month {month}: {city_id}"
                );
                println!(
                    "month {month} {city_id}: gold={} food={} troops={} order={} net_gold={} net_food={}",
                    city.gold,
                    city.food,
                    city.troops.total(),
                    city.order,
                    projection.net_gold,
                    projection.net_food
                );
            }
            if month >= 72 && captured_month.is_some_and(|captured| month >= captured + 12) {
                break;
            }
        }
    }
    assert_eq!(game.status, GameStatus::Running);
    assert!(resumed_march);
    assert!(resumed_reinforcements);
    assert!(captured_month.is_some_and(|month| game.turn >= month + 12));
    let cities = game.cities_for_faction("liu_bei");
    assert_eq!(cities.len(), 2);
    assert!(cities.iter().all(|city| city.gold > 0 && city.order >= 60));
    assert!(
        cities
            .iter()
            .map(|city| city_monthly_projection(&game, city).net_gold)
            .sum::<i32>()
            > 0
    );
    game
}

fn secure_jiangling_truce(game: &mut GameState) -> bool {
    let Some(relation) = game.relation("liu_bei", "cao_cao") else {
        return false;
    };
    let (kind, grain) = if relation.has_active_truce(game.turn) && relation.score < -20 {
        (DiplomacyActionKind::ImproveRelations, 0)
    } else if !relation.has_active_truce(game.turn) && relation.score < -40 {
        let grain = i32::from(-40 - relation.score) * 200;
        if game.cities["jiangling"].food < grain + 3_000 {
            return false;
        }
        (DiplomacyActionKind::Truce, grain)
    } else {
        return false;
    };
    let order = DiplomacyOrder {
        issuer_faction_id: "liu_bei".into(),
        target_faction_id: "cao_cao".into(),
        kind,
        source_city_id: "jiangling".into(),
        receive_city_id: "jiangling".into(),
        offer: ResourceBundle {
            food: grain,
            ..Default::default()
        },
        request: ResourceBundle::default(),
        submitted_turn: game.turn,
    };
    queue_player_diplomacy(game, order).is_ok()
}

#[test]
fn liu_bei_can_reinforce_jiangling_and_expand_through_yongan() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    build_up_western_front(&catalog, &saves);
}

const LIU_BEI_WESTERN_CITIES: [&str; 5] =
    ["jiangxia", "jiangling", "yongan", "jiangzhou", "fuling"];

fn build_up_western_front(catalog: &SqliteHistoricalCatalog, saves: &SaveManager) -> GameState {
    let mut game = build_up_jiangling(catalog, saves);
    let mut previous_cities = 2;
    for month in 73..=123 {
        let peaceful_neighbors: &[&str] = if game.cities["jiangzhou"].faction_id == "liu_zhang" {
            &["sun_quan", "cao_cao"]
        } else {
            &["sun_quan"]
        };
        for faction in peaceful_neighbors {
            maintain_truce(&mut game, faction);
        }
        reinforce_border_city(&mut game, "jiangxia", "jiangling", 14_000, 5_000);
        reinforce_border_city(&mut game, "jiangling", "yongan", 24_000, 10_000);
        expansion_month(&mut game, peaceful_neighbors);
        finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, catalog);
        assert_eq!(game.status, GameStatus::Running, "month {month}");
        for city in ["jiangxia", "jiangling"] {
            assert_eq!(
                game.cities[city].faction_id, "liu_bei",
                "month {month}: {city}"
            );
        }
        let cities = game.cities_for_faction("liu_bei");
        if cities.len() != previous_cities || month % 12 == 0 {
            println!(
                "month {month}: cities={:?} gold={} troops={}",
                cities
                    .iter()
                    .map(|city| city.id.as_str())
                    .collect::<Vec<_>>(),
                cities.iter().map(|c| c.gold).sum::<i32>(),
                cities.iter().map(|c| c.troops.total()).sum::<u32>(),
            );
        }
        previous_cities = cities.len();
        if month == 120 {
            saves.save_slot("western_front", "荆州西线", &game).unwrap();
            let restored = saves.load_slot("western_front").unwrap();
            assert_eq!(restored, game);
            game = restored;
        }
    }
    for city_id in LIU_BEI_WESTERN_CITIES {
        let city = &game.cities[city_id];
        assert_eq!(city.faction_id, "liu_bei", "{city_id}");
        assert!(city.food > 0 && !city.troops.is_empty(), "{city_id}");
    }
    game
}

#[test]
fn liu_bei_can_keep_five_cities_with_truces_and_grain_sales() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    consolidate_liu_bei_five_cities(&catalog, &saves);
}

fn consolidate_liu_bei_five_cities(
    catalog: &SqliteHistoricalCatalog,
    saves: &SaveManager,
) -> GameState {
    let mut game = build_up_western_front(catalog, saves);
    let peaceful_neighbors = ["sun_quan", "cao_cao", "liu_zhang", "ma_teng"];
    let mut sale_months = 0;
    for month in 124..=180 {
        for faction in peaceful_neighbors {
            maintain_truce(&mut game, faction);
        }
        reinforce_border_city(&mut game, "jiangxia", "jiangling", 15_000, 6_000);
        reinforce_border_city(&mut game, "jiangzhou", "yongan", 9_000, 6_000);
        let mut city_ids = LIU_BEI_WESTERN_CITIES;
        city_ids.sort_unstable();
        for id in city_ids {
            let city = &game.cities[id];
            let net_gold = city_monthly_projection(&game, city).net_gold;
            if net_gold >= 0 || city.gold >= 450 || city.food < 4_000 {
                continue;
            }
            let Some(officer) = available(&game, city).into_iter().next() else {
                continue;
            };
            let sale = order(&game, city, officer, CommandKind::SellGrain { lots: 10 });
            let _ = queue_player_command(&mut game, sale);
        }
        expansion_month(&mut game, &peaceful_neighbors);
        let report = finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, catalog);
        if report
            .entries
            .iter()
            .any(|entry| entry.message.contains("出售余粮"))
        {
            sale_months += 1;
        }
        assert_eq!(game.status, GameStatus::Running, "month {month}");
        for id in LIU_BEI_WESTERN_CITIES {
            let city = &game.cities[id];
            assert_eq!(city.faction_id, "liu_bei", "month {month}: {id}");
            assert!(
                city.food > 0 && !city.troops.is_empty(),
                "month {month}: {id}"
            );
            if month % 12 == 0 {
                println!(
                    "month {month} {id}: troops={} gold={} food={} net_gold={}",
                    city.troops.total(),
                    city.gold,
                    city.food,
                    city_monthly_projection(&game, city).net_gold
                );
            }
        }
        if month == 144 {
            saves.save_slot("consolidation", "五城休整", &game).unwrap();
            let restored = saves.load_slot("consolidation").unwrap();
            assert_eq!(restored, game);
            game = restored;
        }
    }
    assert!(sale_months >= 12);
    assert!(
        LIU_BEI_WESTERN_CITIES
            .iter()
            .all(|id| game.cities[*id].gold > 0)
    );
    game
}

#[test]
#[ignore = "full-map conquest regression plays a long campaign"]
fn jiangxia_liu_bei_can_unify_and_replay_the_final_month() {
    assert_liu_bei_unification(ConquestStrategy::Baseline);
}

#[test]
#[ignore = "full-map conquest regression plays a long campaign"]
fn jiangxia_liu_bei_can_unify_with_defense_reserve_and_replay_the_final_month() {
    assert_liu_bei_unification(ConquestStrategy::DefenseReserve);
}

#[test]
#[ignore = "long campaign diagnosis compares strategies for defending new captures"]
fn diagnose_liu_bei_reinforcing_new_captures() {
    assert_liu_bei_unification(ConquestStrategy::ReinforceCaptures);
}

#[test]
#[ignore = "long campaign diagnosis restricts reinforcements to staffed rear cities"]
fn diagnose_liu_bei_reinforcing_new_captures_from_the_rear() {
    assert_liu_bei_unification(ConquestStrategy::ReinforceFromRear);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConquestStrategy {
    Baseline,
    DefenseReserve,
    ReinforceCaptures,
    ReinforceFromRear,
}

fn assert_liu_bei_unification(strategy: ConquestStrategy) {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let mut game = consolidate_liu_bei_five_cities(&catalog, &saves);
    let original_city_count = game.cities.len();
    let enemy = game.cities["chengdu"].faction_id.clone();
    println!("chengdu held by {enemy}");
    let peaceful_factions: Vec<_> = ["sun_quan", "cao_cao", "liu_zhang", "ma_teng"]
        .into_iter()
        .filter(|faction| *faction != enemy)
        .collect();
    let mut previous_count = 5;
    let mut owners: BTreeMap<_, _> = game
        .cities
        .iter()
        .map(|(id, city)| (id.clone(), city.faction_id.clone()))
        .collect();
    let mut victory_checked = false;
    let mut surrender_checked = false;
    let mut capture_reinforcements = 0;
    const MAX_MONTHS: u32 = 2400;
    for month in 181..=MAX_MONTHS {
        let protected = if month <= 290 {
            peaceful_factions.as_slice()
        } else {
            &[]
        };
        for faction in protected {
            maintain_truce(&mut game, faction);
        }
        reinforce_border_city(&mut game, "jiangxia", "jiangling", 25_000, 10_000);
        reinforce_border_city(&mut game, "yongan", "jiangzhou", 18_000, 4_000);
        let surrender = queue_available_surrender(&mut game);
        let mut avoid = protected.to_vec();
        avoid.extend(surrender.as_deref());
        if month > 290 {
            match strategy {
                ConquestStrategy::ReinforceCaptures => {
                    capture_reinforcements += reinforce_new_captures(&mut game, false);
                }
                ConquestStrategy::ReinforceFromRear => {
                    capture_reinforcements += reinforce_new_captures(&mut game, true);
                }
                _ => {}
            }
        }
        plan_expansion_month(
            &mut game,
            &avoid,
            strategy == ConquestStrategy::DefenseReserve && month > 290,
        );
        let expeditions = game
            .pending_commands
            .iter()
            .filter(|command| matches!(command.kind, CommandKind::Expedition { .. }))
            .count();
        let transfers = game
            .pending_commands
            .iter()
            .filter(|command| matches!(command.kind, CommandKind::Transfer { .. }))
            .count();
        let previous_sequence = game.next_event_sequence;
        let before_settlement = (previous_count + 5 >= original_city_count || surrender.is_some())
            .then(|| game.clone());
        let report = finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
        let first_new_event = game
            .events
            .partition_point(|event| event.sequence <= previous_sequence);
        for event in &game.events[first_new_event..] {
            if event.kind == GameEventKind::CityCaptured {
                let city = event.city_id.as_deref().unwrap();
                let owner = event.faction_id.as_deref().unwrap();
                let old_owner = owners.get_mut(city).unwrap();
                println!("capture,{month},{city},{old_owner},{owner}");
                owner.clone_into(old_owner);
            }
        }
        for city in game.cities.values() {
            let owner = owners.get_mut(&city.id).unwrap();
            if *owner != city.faction_id {
                println!("handover,{month},{},{owner},{}", city.id, city.faction_id);
                owner.clone_from(&city.faction_id);
            }
        }
        if let Some(target) = surrender {
            assert!(!game.faction_alive(&target));
            assert!(
                report
                    .entries
                    .iter()
                    .any(|entry| entry.message.contains("接受 刘备军 的劝降"))
            );
            println!("month {month}: {target} accepted surrender");
            surrender_checked = true;
        }
        let cities = game.cities_for_faction("liu_bei");
        println!(
            "campaign,{month},{},{expeditions},{transfers}",
            cities.len()
        );
        if month % 12 == 0 || cities.len() != previous_count || game.status != GameStatus::Running {
            println!(
                "month {month}: {} cities, Chengdu={}, status={:?}",
                cities.len(),
                game.cities["chengdu"].faction_id,
                game.status
            );
            for entry in report.entries.iter().filter(|entry| {
                entry.message.contains("攻下 成都") || entry.message.contains("攻下 江陵")
            }) {
                println!("{}", entry.message);
            }
        }
        previous_count = cities.len();
        if month <= 216 {
            assert_eq!(
                game.cities["jiangling"].faction_id, "liu_bei",
                "month {month}"
            );
        }
        if month == 192 || month == 650 {
            assert_eq!(
                game.cities["chengdu"].faction_id, "liu_bei",
                "month {month}"
            );
            saves
                .save_slot("western_campaign", "成都战役", &game)
                .unwrap();
            let restored = saves.load_slot("western_campaign").unwrap();
            assert_eq!(restored, game);
            game = restored;
        }
        if matches!(game.status, GameStatus::Victory { .. }) {
            assert_eq!(game.cities.len(), original_city_count);
            assert_eq!(previous_count, original_city_count);
            let before_settlement = before_settlement.unwrap();
            saves
                .save_slot("before_victory", "统一前夜", &before_settlement)
                .unwrap();
            let mut replay = saves.load_slot("before_victory").unwrap();
            assert_eq!(replay, before_settlement);
            finish_turn_with_ai_with_history(&mut replay, &RuleBasedAiProvider, &catalog);
            assert_eq!(replay, game);

            saves.save_slot("victory", "刘备统一", &game).unwrap();
            let mut restored = saves.load_slot("victory").unwrap();
            finish_turn_with_ai_with_history(&mut restored, &RuleBasedAiProvider, &catalog);
            assert_eq!(restored, game);
            victory_checked = true;
            break;
        }
        assert_eq!(game.status, GameStatus::Running, "month {month}");
    }
    if matches!(
        strategy,
        ConquestStrategy::Baseline | ConquestStrategy::DefenseReserve
    ) {
        assert!(
            victory_checked,
            "unification did not finish within {MAX_MONTHS} months: held {previous_count} of {original_city_count} cities"
        );
        assert!(
            surrender_checked,
            "campaign did not accept a surrender proposal"
        );
    } else {
        assert!(capture_reinforcements > 0);
        println!("capture reinforcements: {capture_reinforcements}, unified: {victory_checked}");
    }
}

fn reinforce_new_captures(game: &mut GameState, rear_only: bool) -> usize {
    let Some(report) = game.reports.last() else {
        return 0;
    };
    let targets: BTreeSet<_> = game
        .events
        .iter()
        .rev()
        .take_while(|event| event.turn >= report.turn)
        .filter(|event| {
            event.turn == report.turn
                && event.kind == GameEventKind::CityCaptured
                && event.faction_id.as_deref() == Some(game.player_faction_id.as_str())
        })
        .filter_map(|event| event.city_id.as_deref())
        .filter_map(|id| game.cities.get(id))
        .filter(|city| city.faction_id == game.player_faction_id)
        .map(|city| city.id.clone())
        .collect();

    let mut orders = 0;
    for target_id in targets {
        let target = &game.cities[&target_id];
        let Some(option) =
            city_garrison_options(game, &target_id, target.standing_garrison_limit())
                .into_iter()
                .find(|option| {
                    option.march.travel_months <= 2
                        && (!rear_only
                            || (!option.source_borders_other_faction
                                && option.remaining_officers > 0
                                && option.troops.total() >= 800))
                })
        else {
            continue;
        };
        let troops = if rear_only {
            option.troops.loss_pool(4_000)
        } else {
            option.troops
        };
        let command = Command {
            issuer_faction_id: game.player_faction_id.clone(),
            city_id: option.source_city_id.clone(),
            officer_id: Some(option.officer_id),
            kind: CommandKind::Transfer {
                target_city_id: target_id.clone(),
                troops,
                officer_ids: Vec::new(),
                resources: ResourceBundle::default(),
                stock: StockCargo::default(),
            },
        };
        queue_player_command(game, command).unwrap();
        println!(
            "garrison,{},{},{},{},{}",
            game.turn,
            target_id,
            option.source_city_id,
            troops.total(),
            option.march.arrival_turn
        );
        orders += 1;
    }
    orders
}

fn queue_available_surrender(game: &mut GameState) -> Option<String> {
    let player = &game.player_faction_id;
    let cities = game.cities_for_faction(player);
    if cities.len() * 4 < game.cities.len() * 3 {
        return None;
    }
    let source = cities.first()?.id.clone();
    let proposal = game
        .factions
        .keys()
        .filter(|id| *id != player)
        .map(|target| DiplomacyOrder {
            issuer_faction_id: player.clone(),
            target_faction_id: target.clone(),
            kind: DiplomacyActionKind::DemandSurrender,
            source_city_id: source.clone(),
            receive_city_id: source.clone(),
            offer: ResourceBundle::default(),
            request: ResourceBundle::default(),
            submitted_turn: game.turn,
        })
        .find(|order| validate_diplomacy_order(game, order).is_ok())?;
    let target = proposal.target_faction_id.clone();
    queue_player_diplomacy(game, proposal).unwrap();
    Some(target)
}

fn maintain_truce(game: &mut GameState, faction: &str) {
    let Some(relation) = game.relation("liu_bei", faction) else {
        return;
    };
    if !game.faction_alive(faction)
        || relation
            .truce_until_turn
            .is_some_and(|until| until >= game.turn + 2)
    {
        return;
    }
    let Some(city_id) = game
        .cities_for_faction("liu_bei")
        .first()
        .map(|city| city.id.clone())
    else {
        return;
    };
    let order = DiplomacyOrder {
        issuer_faction_id: "liu_bei".into(),
        target_faction_id: faction.into(),
        kind: match relation.score {
            -20.. => DiplomacyActionKind::RequestPeace,
            -40..=-21 => DiplomacyActionKind::Truce,
            _ => DiplomacyActionKind::ImproveRelations,
        },
        source_city_id: city_id.clone(),
        receive_city_id: city_id,
        offer: ResourceBundle::default(),
        request: ResourceBundle::default(),
        submitted_turn: game.turn,
    };
    queue_player_diplomacy(game, order).unwrap();
}

fn reinforce_border_city(
    game: &mut GameState,
    source_id: &str,
    target_id: &str,
    desired: u32,
    reserve: u32,
) {
    let source = &game.cities[source_id];
    let target = &game.cities[target_id];
    if source.faction_id != "liu_bei" || target.faction_id != "liu_bei" {
        return;
    }
    let incoming = game
        .army_movements
        .iter()
        .filter(|army| {
            army.issuer_faction_id == "liu_bei"
                && army.kind == ArmyMovementKind::Transfer
                && army.target_city_id == target_id
        })
        .map(|army| army.troops.total())
        .sum::<u32>();
    let amount = desired
        .saturating_sub(target.troops.total() + incoming)
        .min(source.troops.total().saturating_sub(reserve));
    if amount < 2_000 {
        return;
    }
    let Some(courier) = available(game, source).into_iter().find(|officer| {
        officer.id != "liu_bei" && source.governor_id.as_ref() != Some(&officer.id)
    }) else {
        return;
    };
    let command = order(
        game,
        source,
        courier,
        CommandKind::Transfer {
            target_city_id: target.id.clone(),
            troops: source.troops.loss_pool(amount),
            officer_ids: vec![],
            resources: ResourceBundle {
                gold: (source.gold - 500).clamp(0, 500),
                ..Default::default()
            },
            stock: StockCargo::default(),
        },
    );
    if validate_command_for_state(game, &command).is_ok() {
        queue_player_command(game, command).unwrap();
    }
}

#[test]
fn hanzhong_can_finance_and_defend_its_first_year_in_both_start_dates() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for scenario in ["ad200", "ad208"] {
        let mut game = catalog.build_game(scenario, "zhang_lu").unwrap();
        for month in 1..=12 {
            consolidate_with_diplomacy(&mut game, true);
            finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            assert_eq!(
                game.status,
                GameStatus::Running,
                "{scenario}, month {month}"
            );
            assert_eq!(
                game.cities["hanzhong"].faction_id, "zhang_lu",
                "{scenario}, month {month}"
            );
        }
        let city = &game.cities["hanzhong"];
        println!(
            "{scenario}: gold={} food={} order={} garrison={}",
            city.gold,
            city.food,
            city.order,
            city.troops.total()
        );
        assert!(
            city.gold > 0 && city.food > 0 && city.troops.total() > 0,
            "{scenario}"
        );

        let temp = tempfile::tempdir().unwrap();
        let saves = SaveManager::new(temp.path());
        saves.save_slot("hanzhong", "汉中首年", &game).unwrap();
        assert_eq!(saves.load_slot("hanzhong").unwrap(), game, "{scenario}");
    }
}

#[test]
fn liaodong_can_hold_xiangping_for_a_year_in_all_four_starts() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for scenario in ["ad190", "ad200", "ad208", "ad220"] {
        let mut game = catalog.build_game(scenario, "liaodong").unwrap();
        for month in 1..=12 {
            consolidate_with_diplomacy(&mut game, true);
            finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            assert_eq!(
                game.status,
                GameStatus::Running,
                "{scenario}, month {month}"
            );
            assert_eq!(
                game.cities["xiangping"].faction_id, "liaodong",
                "{scenario}, month {month}"
            );
        }
        let city = &game.cities["xiangping"];
        println!(
            "{scenario}: Liaodong gold={} food={} army={}",
            city.gold,
            city.food,
            city.troops.total()
        );
        assert!(
            city.gold > 0 && city.food > 0 && city.troops.total() > 0,
            "{scenario}"
        );
        let temp = tempfile::tempdir().unwrap();
        let saves = SaveManager::new(temp.path());
        saves.save_slot("xiangping", "襄平首年", &game).unwrap();
        assert_eq!(saves.load_slot("xiangping").unwrap(), game, "{scenario}");
    }
}

#[test]
#[ignore = "full-map conquest regression takes about a minute; saves stay under target"]
fn full_map_player_unifies_against_rule_ai_and_resumes_terminal_save() {
    assert_full_map_conquest("ad220", "target/conquest-saves");
}

#[test]
#[ignore = "full-map conquest regression takes about a minute; saves stay under target"]
fn wuzhang_can_reach_unification_and_replay_its_final_month() {
    assert_full_map_conquest("ad234", "target/wuzhang-conquest-saves");
}

fn assert_full_map_conquest(scenario: &str, save_dir: &str) {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game(scenario, "cao_cao").unwrap();
    let saves = SaveManager::new(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(save_dir)
            .join(format!("v{SAVE_VERSION}")),
    );
    let original_city_count = game.cities.len();
    let mut previous_city_count = game.cities_for_faction("cao_cao").len();
    for month in 0..600 {
        if game.status != GameStatus::Running {
            break;
        }
        player_month(&mut game);
        saves
            .save_slot("before_month", "统一诊断：月末前", &game)
            .unwrap();
        let report = finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
        let city_count = game.cities_for_faction("cao_cao").len();
        if month % 12 == 0
            || city_count != previous_city_count
            || game.status != GameStatus::Running
        {
            println!(
                "month={} year={} cities={}/{} armies={} active={} rejected={} status={:?}",
                month + 1,
                game.year,
                city_count,
                original_city_count,
                game.army_movements.len(),
                game.officers
                    .values()
                    .filter(|officer| officer.is_active() && officer.faction_id == "cao_cao")
                    .count(),
                report
                    .entries
                    .iter()
                    .filter(|entry| entry.message.contains("命令被拒绝"))
                    .count(),
                game.status
            );
        }
        previous_city_count = city_count;
        assert_eq!(game.cities.len(), original_city_count);
        if month % 24 == 23 {
            saves.save_slot("resume", "统一诊断：中途", &game).unwrap();
            game = saves.load_slot("resume").unwrap();
        }
    }
    saves.save_slot("result", "统一诊断：结果", &game).unwrap();
    assert!(matches!(game.status, GameStatus::Victory { .. }));
    assert_eq!(
        game.cities_for_faction("cao_cao").len(),
        original_city_count
    );
    let mut loaded = saves.load_slot("result").unwrap();
    assert_eq!(loaded, game);
    finish_turn_with_ai_with_history(&mut loaded, &RuleBasedAiProvider, &catalog);
    assert_eq!(
        loaded, game,
        "settlement must not mutate a finished campaign"
    );
    let mut final_month = saves.load_slot("before_month").unwrap();
    assert_eq!(final_month.status, GameStatus::Running);
    assert!(final_month.cities_for_faction("cao_cao").len() < original_city_count);
    finish_turn_with_ai_with_history(&mut final_month, &RuleBasedAiProvider, &catalog);
    assert_eq!(
        final_month, game,
        "the final month must replay after loading"
    );
    println!(
        "final year={} month={} turn={} status={:?}",
        game.year, game.month, game.turn, game.status
    );
}

#[test]
#[ignore = "small-faction strategy diagnosis; generated states stay under target"]
fn diagnose_small_faction_campaigns() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for (scenario, faction) in [
        ("ad180", "shi_xie"),
        ("ad180", "ma_teng"),
        ("ad200", "ma_teng"),
        ("ad200", "liu_bei"),
    ] {
        let mut game = catalog.build_game(scenario, faction).unwrap();
        let mut previous_count = game.cities_for_faction(faction).len();
        let mut orders = BTreeMap::new();
        println!("start {scenario}/{faction}: cities={previous_count}");
        for city in game.cities_for_faction(faction) {
            let projection = city_monthly_projection(&game, city);
            println!(
                "  {} officers={} troops={} gold={} food={} training={} order={} salary={} net_gold={}",
                city.id,
                available(&game, city).len(),
                city.troops.total(),
                city.gold,
                city.food,
                city.training,
                city.order,
                projection.officer_salary,
                projection.net_gold
            );
        }
        let opening_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "target/small-faction-{scenario}-{faction}-opening.json"
        ));
        serde_json::to_writer(std::fs::File::create(opening_path).unwrap(), &game).unwrap();
        for month in 0..120 {
            if game.status != GameStatus::Running {
                break;
            }
            player_month(&mut game);
            for command in &game.pending_commands {
                *orders.entry(command.summary()).or_insert(0u32) += 1;
            }
            let report =
                finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            let count = game.cities_for_faction(faction).len();
            if month < 12 || month % 12 == 11 || count != previous_count {
                println!(
                    "{scenario}/{faction} month={} cities={} active={} armies={} rejected={} status={:?}",
                    month + 1,
                    count,
                    game.officers
                        .values()
                        .filter(|o| o.is_active() && o.faction_id == faction)
                        .count(),
                    game.army_movements
                        .iter()
                        .filter(|a| a.issuer_faction_id == faction)
                        .count(),
                    report
                        .entries
                        .iter()
                        .filter(|e| e.message.contains("命令被拒绝"))
                        .count(),
                    game.status
                );
            }
            previous_count = count;
            if month == 11 {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                    "target/small-faction-{scenario}-{faction}-year1.json"
                ));
                serde_json::to_writer(std::fs::File::create(path).unwrap(), &game).unwrap();
            }
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "target/small-faction-{scenario}-{faction}-result.json"
        ));
        serde_json::to_writer(std::fs::File::create(path).unwrap(), &game).unwrap();
        let mut frequent_orders: Vec<_> = orders.into_iter().collect();
        frequent_orders.sort_by_key(|(name, count)| (std::cmp::Reverse(*count), name.clone()));
        frequent_orders.truncate(10);
        println!("{scenario}/{faction} frequent_orders={frequent_orders:?}");
    }
}

fn negotiate_border_treaties_and_trade(game: &mut GameState, excluded_faction: Option<&str>) {
    let faction = game.player_faction_id.clone();
    let border_factions: std::collections::BTreeSet<_> = fronts(game)
        .iter()
        .flat_map(|city| neighbors(game, city))
        .filter(|city| {
            city.faction_id != faction && Some(city.faction_id.as_str()) != excluded_faction
        })
        .map(|city| city.faction_id.clone())
        .collect();
    for target in border_factions {
        if game.relation(&faction, &target).is_some_and(|relation| {
            relation
                .truce_until_turn
                .is_some_and(|until| until >= game.turn + 2)
        }) {
            continue;
        }
        let score = game
            .relation(&faction, &target)
            .map_or(0, |r| i32::from(r.score));
        let (kind, threshold) = if score >= -20 {
            (DiplomacyActionKind::RequestPeace, -20)
        } else {
            (DiplomacyActionKind::Truce, -40)
        };
        let required = (threshold - score).max(0) * 100;
        let Some(city) = game
            .cities_for_faction(&faction)
            .into_iter()
            .max_by_key(|city| city.materials)
        else {
            continue;
        };
        let order = DiplomacyOrder {
            issuer_faction_id: faction.clone(),
            target_faction_id: target,
            kind,
            source_city_id: city.id.clone(),
            receive_city_id: city.id.clone(),
            offer: ResourceBundle {
                materials: required.div_euclid(2) + required.rem_euclid(2),
                ..Default::default()
            },
            request: ResourceBundle::default(),
            submitted_turn: game.turn,
        };
        if diplomacy_order_would_succeed(game, &order) == Ok(true)
            && validate_diplomacy_order(game, &order).is_ok()
        {
            queue_player_diplomacy(game, order).unwrap();
        }
    }
    if excluded_faction != Some("sun_quan")
        && game.faction_alive("sun_quan")
        && !game
            .pending_diplomacy
            .iter()
            .any(|o| o.target_faction_id == "sun_quan")
    {
        let city_ids: Vec<_> = game
            .cities_for_faction(&faction)
            .iter()
            .map(|city| city.id.clone())
            .collect();
        for id in city_ids {
            let city = &game.cities[&id];
            let spare_food = (city.food - 1200).clamp(0, 800);
            if city.gold >= 700 || spare_food < 200 {
                continue;
            }
            let order = DiplomacyOrder {
                issuer_faction_id: faction.clone(),
                target_faction_id: "sun_quan".to_string(),
                kind: DiplomacyActionKind::ResourceExchange,
                source_city_id: id.clone(),
                receive_city_id: id,
                offer: ResourceBundle {
                    food: spare_food,
                    ..Default::default()
                },
                request: ResourceBundle {
                    gold: spare_food / 2,
                    ..Default::default()
                },
                submitted_turn: game.turn,
            };
            if diplomacy_order_would_succeed(game, &order) == Ok(true)
                && validate_diplomacy_order(game, &order).is_ok()
            {
                queue_player_diplomacy(game, order).unwrap();
                break;
            }
        }
    }
}

fn consolidate_with_diplomacy(game: &mut GameState, markets_first: bool) {
    consolidate_defending_city(game, markets_first, None);
}

fn consolidate_defending_city(game: &mut GameState, markets_first: bool, hold_city: Option<&str>) {
    negotiate_border_treaties_and_trade(game, None);
    let faction = game.player_faction_id.clone();
    // The planning copy uses the domain's spendable inventory. The actual
    // campaign is changed only by public queue/settlement interfaces.
    let mut planning = game.clone();
    for city in planning.cities.values_mut() {
        let resources = available_city_resources(game, &city.id).unwrap();
        city.gold = resources.gold;
        city.food = resources.food;
        city.materials = resources.materials;
    }
    planning.pending_diplomacy.clear();
    let response = RuleBasedAiProvider.decide(AiDecisionRequest::from_state(&planning, &faction));
    for city in planning.cities_for_faction(&faction) {
        let mut officers = available(&planning, city);
        officers.sort_by_key(|officer| std::cmp::Reverse(officer.effective_stats().politics));
        let Some(officer) = officers.first() else {
            continue;
        };
        let mut candidates = Vec::new();
        if markets_first
            && city.order >= 55
            && city_monthly_projection(&planning, city).net_gold < 0
        {
            candidates.push(order(
                &planning,
                city,
                officer,
                CommandKind::BuildFacility {
                    kind: FacilityKind::Market,
                },
            ));
            candidates.push(order(
                &planning,
                city,
                officer,
                CommandKind::Develop {
                    focus: DevelopmentFocus::Commerce,
                },
            ));
        }
        candidates.extend(
            response
                .commands
                .iter()
                .filter(|command| {
                    command.city_id == city.id
                        && !(hold_city == Some(city.id.as_str())
                            && matches!(
                                command.kind,
                                CommandKind::Expedition { .. } | CommandKind::Transfer { .. }
                            ))
                })
                .cloned(),
        );
        for candidate in candidates {
            if validate_command_for_state(&planning, &candidate).is_ok()
                && queue_player_command(game, candidate).is_ok()
            {
                break;
            }
        }
    }
}

#[test]
#[ignore = "compares normal small-realm diplomacy and economic strategies"]
fn diagnose_liu_bei_consolidation_routes() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    for markets_first in [false, true] {
        let policy = if markets_first { "markets" } else { "rule-ai" };
        let mut game = catalog.build_game("ad200", "liu_bei").unwrap();
        for month in 0..120 {
            if game.status != GameStatus::Running {
                break;
            }
            consolidate_with_diplomacy(&mut game, markets_first);
            finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
            if month < 12 || month % 12 == 11 {
                let cities = game.cities_for_faction("liu_bei");
                println!(
                    "{policy} month={} cities={} gold={} net_gold={} order={:?} status={:?}",
                    month + 1,
                    cities.len(),
                    cities.iter().map(|city| city.gold).sum::<i32>(),
                    cities
                        .iter()
                        .map(|city| city_monthly_projection(&game, city).net_gold)
                        .sum::<i32>(),
                    cities
                        .iter()
                        .map(|city| (city.id.as_str(), city.order))
                        .collect::<Vec<_>>(),
                    game.status
                );
            }
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("target/consolidation-{policy}-result.json"));
        serde_json::to_writer(std::fs::File::create(path).unwrap(), &game).unwrap();
    }
}

#[test]
fn liu_bei_can_stabilize_two_cities_with_real_treaties_trade_and_restructuring() {
    let catalog = SqliteHistoricalCatalog::in_memory_from_seed().unwrap();
    let mut game = catalog.build_game("ad200", "liu_bei").unwrap();
    let temp = tempfile::tempdir().unwrap();
    let saves = SaveManager::new(temp.path());
    let mut consecutive_stable_months = 0;
    for month in 0..48 {
        assert_eq!(game.status, GameStatus::Running);
        consolidate_with_diplomacy(&mut game, true);
        finish_turn_with_ai_with_history(&mut game, &RuleBasedAiProvider, &catalog);
        if month == 11 || month == 35 {
            saves.save_slot("consolidation", "经营一年", &game).unwrap();
            game = saves.load_slot("consolidation").unwrap();
        }
        let cities = game.cities_for_faction("liu_bei");
        assert_eq!(cities.len(), 2, "month {}", month + 1);
        if month == 23 {
            assert!(cities.iter().all(|city| city.gold > 0 && city.order >= 50));
        }
        if cities.iter().all(|city| {
            city.gold > 0 && city.order >= 50 && city_monthly_projection(&game, city).net_gold >= 0
        }) {
            consecutive_stable_months += 1;
        } else {
            consecutive_stable_months = 0;
        }
    }
    assert_eq!(game.status, GameStatus::Running);
    let cities = game.cities_for_faction("liu_bei");
    assert_eq!(cities.len(), 2);
    assert!(cities.iter().all(|city| city.order >= 50));
    for city in cities {
        let net_gold = city_monthly_projection(&game, city).net_gold;
        assert!(
            city.gold > 0 && net_gold >= 0,
            "{}: gold {}, monthly balance {net_gold}",
            city.id,
            city.gold
        );
        assert!(city.has_facility(FacilityKind::Market), "{}", city.id);
    }
    assert!(!game.cities["pingyuan"].has_facility(FacilityKind::Barracks));
    assert!(
        consecutive_stable_months >= 3,
        "only {consecutive_stable_months} stable months"
    );
}
