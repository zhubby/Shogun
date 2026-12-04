use crate::game::*;
use bevy_egui::egui;
use std::collections::{BTreeMap, BTreeSet};

use super::actions::open_city;
use super::i18n::{Translator, args};
use super::map_terrain::city_icon_uv;
use super::state::GameUiState;
use super::style::{draw_strategy_map_background, war_gold, war_text};
use super::{MAP_MAX_ZOOM, MAP_MIN_ZOOM};

pub(super) fn map_panel(ui: &mut egui::Ui, ui_state: &mut GameUiState, t: &Translator) {
    if ui_state.game.is_none() {
        ui.centered_and_justified(|ui| {
            ui.label(t.text("message-game-not-started"));
        });
        return;
    }
    let desired = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click_and_drag());
    let mut response = response.on_hover_cursor(egui::CursorIcon::Grab);
    let painter = ui.painter_at(rect);
    if ui_state.map_terrain_texture.is_some() {
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(27, 43, 47));
    } else {
        draw_strategy_map_background(&painter, rect);
    }

    let Some(bounds) = ui_state.game.as_ref().and_then(map_bounds) else {
        return;
    };
    let boundary_map_bounds = cached_boundary_map_bounds(ui_state);
    let mut limits = map_pan_limits_for_state(ui_state, bounds, rect, boundary_map_bounds);
    clamp_map_pan(ui_state, limits);

    let scroll_delta = ui.input(|input| input.raw_scroll_delta.y);
    if response.hovered() && scroll_delta.abs() > f32::EPSILON {
        let zoom_factor = (1.0 + scroll_delta * 0.0015).clamp(0.8, 1.25);
        zoom_map(
            ui_state,
            zoom_factor,
            response.hover_pos(),
            Some(rect.center()),
        );
        limits = map_pan_limits_for_state(ui_state, bounds, rect, boundary_map_bounds);
        clamp_map_pan(ui_state, limits);
    }

    if response.dragged_by(egui::PointerButton::Primary) {
        ui_state.map_pan += response.drag_delta();
        clamp_map_pan(ui_state, limits);
        ui.output_mut(|output| output.cursor_icon = egui::CursorIcon::Grabbing);
    }

    let Some(game) = &ui_state.game else {
        return;
    };

    draw_map_terrain(&painter, bounds, rect, ui_state);

    let transform = MapTransform::from_ui_state(ui_state);
    let territories = ui_state
        .map_boundaries_enabled
        .then_some(&ui_state.map_boundary_view_cache.territories);
    let pick = |pointer| {
        city_at_position(game, bounds, rect, pointer, ui_state).or_else(|| {
            territories?
                .cell_at(screen_to_map(pointer, bounds, rect, transform))
                .map(|cell| cell.city_id.clone())
        })
    };
    let hovered_city = (!response.dragged())
        .then(|| response.hover_pos().and_then(pick))
        .flatten();
    let picked_city = (response.clicked() || response.secondary_clicked())
        .then(|| response.interact_pointer_pos().and_then(pick))
        .flatten();
    let selected_city = picked_city.as_ref().or(ui_state.selected_city_id.as_ref());
    if let Some(territories) = territories {
        draw_city_territories(
            &painter,
            game,
            territories,
            bounds,
            rect,
            TerritoryView {
                transform,
                hovered: hovered_city.as_deref(),
                selected: selected_city.map(String::as_str),
            },
        );
    }
    if hovered_city.is_some() {
        response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }

    for road in &game.roads {
        let Some(from) = game.cities.get(&road.from) else {
            continue;
        };
        let Some(to) = game.cities.get(&road.to) else {
            continue;
        };
        let a = map_to_screen(from.position, bounds, rect, ui_state);
        let b = map_to_screen(to.position, bounds, rect, ui_state);
        let selected = selected_city
            .map(String::as_str)
            .is_some_and(|city_id| road.from.as_str() == city_id || road.to.as_str() == city_id);
        draw_map_road(&painter, game, road, a, b, selected, t);
    }

    draw_expedition_movements(&painter, game, bounds, rect, ui_state, t);

    // Draw the active markers last so their labels stay readable in dense areas.
    let is_active =
        |city: &City| selected_city == Some(&city.id) || hovered_city.as_ref() == Some(&city.id);
    for city in game
        .cities
        .values()
        .filter(|city| !is_active(city))
        .chain(game.cities.values().filter(|city| is_active(city)))
    {
        let pos = map_to_screen(city.position, bounds, rect, ui_state);
        let color = city_faction_color(game, city);
        draw_city_marker(
            &painter,
            pos,
            city,
            CityMarkerStyle {
                color,
                selected: selected_city == Some(&city.id),
                hovered: hovered_city.as_ref() == Some(&city.id),
                texture: ui_state.map_city_texture,
                map_zoom: ui_state.map_zoom,
            },
            t,
        );
    }

    draw_siege_overlays(&painter, game, bounds, rect, ui_state, t);

    if let Some(city) = hovered_city.as_ref().and_then(|id| game.cities.get(id)) {
        let faction_name = game
            .factions
            .get(&city.faction_id)
            .map(|faction| faction.name.as_str())
            .unwrap_or_default();
        response = response.on_hover_text_at_pointer(t.text_args(
            "map-city-territory-tooltip",
            &args([
                ("city", city.name.clone()),
                ("faction", faction_name.to_owned()),
                ("level", city.level.to_string()),
                ("troops", compact_troops(city.troops.total(), t)),
            ]),
        ));
    }
    if let Some(city_id) = picked_city.clone() {
        ui_state.selected_city_id = Some(city_id);
    }

    let context_city_id = picked_city
        .clone()
        .or_else(|| ui_state.selected_city_id.clone());
    response.context_menu(|ui| {
        if let Some(city_id) = context_city_id.clone()
            && ui.button(t.text("open-command-tent")).clicked()
        {
            open_city(ui_state, city_id);
            ui.close();
        }
    });
}

fn draw_map_terrain(
    painter: &egui::Painter,
    bounds: MapBounds,
    rect: egui::Rect,
    ui_state: &GameUiState,
) {
    let Some(texture_id) = ui_state.map_terrain_texture else {
        return;
    };

    painter.image(
        texture_id,
        map_terrain_screen_rect(bounds, rect, MapTransform::from_ui_state(ui_state)),
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE,
    );
}

fn map_terrain_screen_rect(
    bounds: MapBounds,
    rect: egui::Rect,
    transform: MapTransform,
) -> egui::Rect {
    // The atlas is north-up in game coordinates. Project its world corners using
    // the same city bounds, padding, zoom and pan rather than fitting the panel.
    let north_west = map_to_screen_with_transform(
        MapPosition {
            x: -1200.0,
            y: 600.0,
        },
        bounds,
        rect,
        transform,
    );
    let south_east = map_to_screen_with_transform(
        MapPosition {
            x: 600.0,
            y: -1200.0,
        },
        bounds,
        rect,
        transform,
    );
    egui::Rect::from_min_max(north_west, south_east)
}

fn cached_boundary_map_bounds(ui_state: &mut GameUiState) -> Option<MapBounds> {
    if !ui_state.map_boundaries_enabled {
        return None;
    }

    let game = ui_state.game.as_ref()?;
    let cache = &mut ui_state.map_boundary_view_cache;
    cache.update(game, ui_state.map_boundaries.as_ref());
    cache.bounds
}

fn draw_expedition_movements(
    painter: &egui::Painter,
    game: &GameState,
    bounds: MapBounds,
    rect: egui::Rect,
    ui_state: &GameUiState,
    t: &Translator,
) {
    for (index, movement) in active_expedition_movements(game).enumerate() {
        let Some(source) = game.cities.get(&movement.source_city_id) else {
            continue;
        };
        let Some(target) = game.cities.get(&movement.target_city_id) else {
            continue;
        };
        let Some(progress) = expedition_movement_line_progress(movement, game.turn) else {
            continue;
        };
        let Some(faction) = game.factions.get(&movement.issuer_faction_id) else {
            continue;
        };

        let start = map_to_screen(source.position, bounds, rect, ui_state);
        let end = map_to_screen(target.position, bounds, rect, ui_state);
        draw_expedition_marker(
            painter,
            start,
            end,
            progress,
            index,
            faction_color(faction),
            if movement.kind == ArmyMovementKind::Retreat {
                t.text_args(
                    "map-retreat-troops",
                    &args([("troops", compact_troops(movement.troops.total(), t))]),
                )
            } else {
                compact_troops(movement.troops.total(), t)
            },
        );
    }
}

fn draw_expedition_marker(
    painter: &egui::Painter,
    start: egui::Pos2,
    end: egui::Pos2,
    progress: f32,
    index: usize,
    faction_color: egui::Color32,
    troops: String,
) {
    let delta = end - start;
    let length = delta.length();
    if length <= f32::EPSILON {
        return;
    }

    let direction = delta / length;
    let normal = egui::vec2(-direction.y, direction.x);
    let lane_offset = match index % 3 {
        0 => 0.0,
        1 => 13.0,
        _ => -13.0,
    };
    let marker_pos = start + delta * progress + normal * lane_offset;
    let marker_bounds = egui::Rect::from_center_size(marker_pos, egui::vec2(72.0, 66.0));
    if !marker_bounds.intersects(painter.clip_rect()) {
        return;
    }

    let shadow = egui::Color32::from_rgba_unmultiplied(0, 0, 0, 128);
    let ring = egui::Color32::from_rgba_unmultiplied(242, 208, 142, 230);
    let label_fill = egui::Color32::from_rgba_unmultiplied(18, 15, 11, 236);
    let fill = faction_color.gamma_multiply(0.78);
    let icon_pos = marker_pos - normal * 0.5;

    painter.circle_filled(marker_pos + egui::vec2(1.8, 2.2), 16.5, shadow);
    painter.circle_filled(
        marker_pos,
        16.0,
        egui::Color32::from_rgba_unmultiplied(20, 17, 13, 238),
    );
    painter.circle_filled(marker_pos, 12.2, fill);
    painter.circle_stroke(marker_pos, 16.0, egui::Stroke::new(1.7_f32, ring));

    painter.text(
        icon_pos,
        egui::Align2::CENTER_CENTER,
        egui_phosphor::regular::FLAG_BANNER,
        egui::FontId::proportional(18.5),
        egui::Color32::WHITE,
    );

    let label_center = marker_pos - normal * 25.0;
    let label_width = (troops.chars().count() as f32 * 8.0 + 20.0).clamp(44.0, 76.0);
    let label_rect = egui::Rect::from_center_size(label_center, egui::vec2(label_width, 21.0));
    painter.rect(
        label_rect.translate(egui::vec2(1.4, 1.8)),
        4.0,
        shadow,
        egui::Stroke::NONE,
        egui::StrokeKind::Outside,
    );
    painter.rect(
        label_rect,
        4.0,
        label_fill,
        egui::Stroke::new(1.0_f32, ring.gamma_multiply(0.9)),
        egui::StrokeKind::Outside,
    );
    painter.text(
        label_rect.center(),
        egui::Align2::CENTER_CENTER,
        troops,
        egui::FontId::proportional(12.5),
        war_text(),
    );
}

fn draw_siege_overlays(
    painter: &egui::Painter,
    game: &GameState,
    bounds: MapBounds,
    rect: egui::Rect,
    ui_state: &GameUiState,
    t: &Translator,
) {
    for siege in siege_summaries(game) {
        let Some(city) = game.cities.get(&siege.target_city_id) else {
            continue;
        };
        let pos = map_to_screen(city.position, bounds, rect, ui_state);
        draw_siege_badge(painter, pos, city, &siege, ui_state.map_zoom, t);
    }
}

fn draw_siege_badge(
    painter: &egui::Painter,
    pos: egui::Pos2,
    city: &City,
    siege: &SiegeSummary,
    map_zoom: f32,
    t: &Translator,
) {
    let scale = map_zoom.sqrt().clamp(0.85, 1.35);
    let marker_scale = scale * city_marker_rank_scale(city);
    let center = pos + egui::vec2(0.0, -5.0 * scale);
    let ring_radius = siege_ring_radius(marker_scale);

    let warning = egui::Color32::from_rgb(219, 87, 58);
    let badge_text = t.text_args(
        "map-siege-badge",
        &args([
            ("count", siege.attacker_count().to_string()),
            ("troops", compact_troops(siege.total_troops, t)),
        ]),
    );
    let badge_width = (badge_text.chars().count() as f32 * 8.5 + 22.0).clamp(64.0, 124.0) * scale;
    let badge_height = 23.0 * scale;
    let badge_rect = egui::Rect::from_center_size(
        center + egui::vec2(0.0, -(ring_radius + badge_height * 0.5)),
        egui::vec2(badge_width, badge_height),
    );
    let ring_bounds = egui::Rect::from_center_size(
        center,
        egui::vec2(
            (ring_radius + 4.0 * scale) * 2.0,
            (ring_radius + 4.0 * scale) * 2.0,
        ),
    );
    if !ring_bounds
        .union(badge_rect)
        .intersects(painter.clip_rect())
    {
        return;
    }

    painter.circle_stroke(
        center,
        ring_radius,
        egui::Stroke::new(
            4.5 * scale,
            egui::Color32::from_rgba_unmultiplied(74, 9, 6, 132),
        ),
    );
    painter.circle_stroke(center, ring_radius, egui::Stroke::new(2.0 * scale, warning));

    painter.rect(
        badge_rect.translate(egui::vec2(1.6 * scale, 2.0 * scale)),
        4.0 * scale,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 128),
        egui::Stroke::NONE,
        egui::StrokeKind::Outside,
    );
    painter.rect(
        badge_rect,
        4.0 * scale,
        egui::Color32::from_rgba_unmultiplied(54, 18, 13, 238),
        egui::Stroke::new(1.0 * scale, warning),
        egui::StrokeKind::Outside,
    );
    painter.text(
        badge_rect.center(),
        egui::Align2::CENTER_CENTER,
        badge_text,
        egui::FontId::proportional(12.0 * scale),
        egui::Color32::from_rgb(255, 223, 183),
    );
}

fn city_marker_icon_outer_radius(marker_scale: f32) -> f32 {
    24.0 * marker_scale
}

fn siege_ring_radius(marker_scale: f32) -> f32 {
    city_marker_icon_outer_radius(marker_scale) + 2.5 * marker_scale
}

fn active_expedition_movements(game: &GameState) -> impl Iterator<Item = &ArmyMovement> {
    game.army_movements
        .iter()
        .filter(|movement| {
            matches!(
                movement.kind,
                ArmyMovementKind::Expedition | ArmyMovementKind::Retreat
            )
        })
        .filter(|movement| movement.siege_started_turn.is_none())
}

fn besieging_expedition_movements(game: &GameState) -> impl Iterator<Item = &ArmyMovement> {
    game.army_movements
        .iter()
        .filter(|movement| movement.kind == ArmyMovementKind::Expedition)
        .filter(|movement| movement.siege_started_turn.is_some())
}

fn siege_summaries(game: &GameState) -> Vec<SiegeSummary> {
    let mut summaries: BTreeMap<&str, SiegeSummary> = BTreeMap::new();
    for movement in besieging_expedition_movements(game) {
        let summary = summaries
            .entry(&movement.target_city_id)
            .or_insert_with(|| SiegeSummary {
                target_city_id: movement.target_city_id.clone(),
                attacker_faction_ids: BTreeSet::new(),
                total_troops: 0,
            });
        summary
            .attacker_faction_ids
            .insert(movement.issuer_faction_id.clone());
        summary.total_troops = summary.total_troops.saturating_add(movement.troops.total());
    }
    summaries.into_values().collect()
}

fn expedition_movement_line_progress(movement: &ArmyMovement, current_turn: u32) -> Option<f32> {
    if !matches!(
        movement.kind,
        ArmyMovementKind::Expedition | ArmyMovementKind::Retreat
    ) || movement.siege_started_turn.is_some()
    {
        return None;
    }

    let total = movement
        .arrival_turn
        .saturating_sub(movement.departure_turn);
    if total == 0 {
        return Some(0.5);
    }

    let elapsed = current_turn
        .saturating_sub(movement.departure_turn)
        .min(total);
    let waypoint = elapsed.max(1);
    Some((waypoint as f32 / (total + 1) as f32).clamp(0.08, 0.92))
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SiegeSummary {
    target_city_id: CityId,
    attacker_faction_ids: BTreeSet<FactionId>,
    total_troops: u32,
}

impl SiegeSummary {
    fn attacker_count(&self) -> usize {
        self.attacker_faction_ids.len()
    }
}

fn draw_map_road(
    painter: &egui::Painter,
    game: &GameState,
    road: &Road,
    a: egui::Pos2,
    b: egui::Pos2,
    selected: bool,
    t: &Translator,
) {
    let bounds = egui::Rect::from_two_pos(a, b).expand(if selected { 10.0 } else { 7.0 });
    if !bounds.intersects(painter.clip_rect()) {
        return;
    }

    let shadow_width = if selected { 10.0 } else { 7.0_f32 };
    let road_width = if selected { 4.2 } else { 3.0_f32 };
    let road_color = if selected {
        egui::Color32::from_rgba_unmultiplied(216, 177, 95, 225)
    } else {
        egui::Color32::from_rgba_unmultiplied(166, 135, 83, 170)
    };
    painter.line_segment(
        [a, b],
        egui::Stroke::new(
            shadow_width,
            egui::Color32::from_rgba_unmultiplied(10, 12, 10, 108),
        ),
    );
    painter.line_segment([a, b], egui::Stroke::new(road_width, road_color));

    if selected {
        draw_road_distance_label(painter, game, road, a, b, t);
    }
}

fn draw_road_distance_label(
    painter: &egui::Painter,
    game: &GameState,
    road: &Road,
    a: egui::Pos2,
    b: egui::Pos2,
    t: &Translator,
) {
    let Some(distance_li) = game.road_distance_li(&road.from, &road.to) else {
        return;
    };
    let Some(travel_months) = game.travel_months_between(&road.from, &road.to) else {
        return;
    };
    let text = t.text_args(
        "map-road-distance",
        &args([
            ("distance", distance_li.to_string()),
            ("months", travel_months.to_string()),
        ]),
    );
    let width = (text.chars().count() as f32 * 8.5 + 18.0).max(74.0);
    let label_pos = a + (b - a) * 0.5;
    let rect =
        egui::Rect::from_center_size(label_pos + egui::vec2(0.0, -12.0), egui::vec2(width, 22.0));
    painter.rect(
        rect,
        4.0,
        egui::Color32::from_rgba_unmultiplied(18, 16, 12, 224),
        egui::Stroke::new(
            1.0_f32,
            egui::Color32::from_rgba_unmultiplied(216, 177, 95, 190),
        ),
        egui::StrokeKind::Outside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(12.0),
        war_gold(),
    );
}

struct TerritoryView<'a> {
    transform: MapTransform,
    hovered: Option<&'a str>,
    selected: Option<&'a str>,
}

fn draw_city_territories(
    painter: &egui::Painter,
    game: &GameState,
    territories: &CityTerritoryMap,
    bounds: MapBounds,
    rect: egui::Rect,
    view: TerritoryView<'_>,
) {
    let project = |point| map_to_screen_with_transform(point, bounds, rect, view.transform);
    let mut mesh = egui::Mesh::default();
    let mut emphasis = Vec::new();
    for cell in &territories.cells {
        let Some(city) = game.cities.get(&cell.city_id) else {
            continue;
        };
        let points: Vec<_> = cell.points.iter().copied().map(project).collect();
        let selected = view.selected == Some(city.id.as_str());
        let hovered = view.hovered == Some(city.id.as_str());
        let color = city_faction_color(game, city);
        let alpha = if selected || hovered { 151 } else { 94 };
        let fill = egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
        let first = mesh.vertices.len() as u32;
        for &point in &points {
            mesh.colored_vertex(point, fill);
        }
        for &[a, b, c] in &cell.triangles {
            mesh.add_triangle(first + a as u32, first + b as u32, first + c as u32);
        }
        if selected || hovered {
            emphasis.push((points, selected, hovered));
        }
    }
    painter.add(egui::Shape::mesh(mesh));

    for edge in &territories.edges {
        let Some(city) = game.cities.get(&edge.city_id) else {
            continue;
        };
        let outer = edge.neighbor_city_id.is_none();
        let frontier = edge
            .neighbor_city_id
            .as_ref()
            .and_then(|id| game.cities.get(id))
            .is_some_and(|other| other.faction_id != city.faction_id);
        let width: f32 = if frontier {
            2.05
        } else if outer {
            1.5
        } else {
            1.05
        };
        let points: Vec<_> = edge.points.iter().copied().map(project).collect();
        let outline = egui::Color32::from_rgba_unmultiplied(24, 25, 22, 180);
        let trim =
            egui::Color32::from_rgba_unmultiplied(234, 211, 156, if frontier { 196 } else { 93 });
        painter.add(egui::Shape::line(
            points.clone(),
            egui::Stroke::new(width + 0.8, outline),
        ));
        painter.add(egui::Shape::line(points, egui::Stroke::new(width, trim)));
    }

    for (points, selected, hovered) in emphasis {
        let glow = if hovered {
            egui::Color32::from_rgb(255, 241, 193)
        } else {
            war_gold()
        };
        painter.add(egui::Shape::closed_line(
            points.clone(),
            egui::Stroke::new(5.0_f32, glow.gamma_multiply(0.27)),
        ));
        painter.add(egui::Shape::closed_line(
            points,
            egui::Stroke::new(if selected { 2.4_f32 } else { 1.9 }, glow),
        ));
    }
}

#[derive(Default)]
pub(super) struct MapBoundaryViewCache {
    year: Option<i32>,
    city_positions: Vec<(CityId, MapPosition)>,
    territories: CityTerritoryMap,
    bounds: Option<MapBounds>,
}

impl MapBoundaryViewCache {
    fn update(&mut self, game: &GameState, catalog: Option<&MapBoundaryCatalog>) {
        if self.year == Some(game.year)
            && self.city_positions.len() == game.cities.len()
            && self.city_positions.iter().zip(&game.cities).all(
                |((id, position), (current_id, city))| {
                    id == current_id && *position == city.position
                },
            )
        {
            return;
        }
        self.city_positions = game
            .cities
            .iter()
            .map(|(id, city)| (id.clone(), city.position))
            .collect();
        self.territories = CityTerritoryMap::build(&game.cities, catalog, game.year);
        self.bounds = map_bounds_for_positions(
            self.territories
                .cells
                .iter()
                .flat_map(|cell| cell.points.iter().copied()),
        );
        self.year = Some(game.year);
    }
}

fn city_faction_color(game: &GameState, city: &City) -> egui::Color32 {
    game.factions
        .get(&city.faction_id)
        .map_or(egui::Color32::from_rgb(145, 136, 115), faction_color)
}

struct CityMarkerStyle {
    color: egui::Color32,
    selected: bool,
    hovered: bool,
    texture: Option<egui::TextureId>,
    map_zoom: f32,
}

struct CityMarkerLayout {
    scale: f32,
    plaque: egui::Rect,
    icon: egui::Rect,
    name: egui::Rect,
    troops: egui::Rect,
}

impl CityMarkerLayout {
    fn new(position: egui::Pos2, city: &City, zoom: f32) -> Self {
        let scale = zoom.sqrt().clamp(0.85, 1.35);
        let marker_scale = scale * city_marker_rank_scale(city);
        let center = position - egui::vec2(0.0, 5.0 * scale);
        let plaque = egui::Rect::from_center_size(center, egui::vec2(44.0, 34.0) * marker_scale);
        let icon = egui::Rect::from_center_size(
            center - egui::vec2(0.0, 2.7 * marker_scale),
            egui::Vec2::splat(38.0 * marker_scale),
        );
        let label_center = egui::pos2(position.x, plaque.bottom() + 8.5 * scale);
        let label_width = (city.name.chars().count() as f32 * 13.0 + 10.0).max(39.0);
        let name =
            egui::Rect::from_center_size(label_center, egui::vec2(label_width, 17.0) * scale);
        let troops = egui::Rect::from_center_size(
            label_center + egui::vec2(0.0, 17.0 * scale),
            egui::vec2(46.0, 15.0) * scale,
        );
        Self {
            scale,
            plaque,
            icon,
            name,
            troops,
        }
    }
}

fn draw_city_marker(
    painter: &egui::Painter,
    pos: egui::Pos2,
    city: &City,
    style: CityMarkerStyle,
    t: &Translator,
) {
    let layout = CityMarkerLayout::new(pos, city, style.map_zoom);
    if !layout
        .plaque
        .union(layout.troops)
        .union(layout.name)
        .intersects(painter.clip_rect())
    {
        return;
    }
    let scale = layout.scale;
    let active = style.selected || style.hovered;
    let edge = if style.selected {
        war_gold()
    } else if style.hovered {
        egui::Color32::from_rgb(255, 241, 193)
    } else {
        style.color
    };
    let plaque = layout.plaque;
    painter.rect_filled(
        plaque.translate(egui::vec2(1.2, 2.2)),
        6.0,
        egui::Color32::from_black_alpha(140),
    );
    painter.rect(
        plaque,
        6.0,
        egui::Color32::from_rgba_unmultiplied(19, 26, 25, 239),
        egui::Stroke::new(if active { 1.8_f32 } else { 1.15 }, edge),
        egui::StrokeKind::Inside,
    );
    if let Some(texture) = style.texture {
        painter.image(
            texture,
            layout.icon,
            city_icon_uv(city.level),
            egui::Color32::WHITE,
        );
    } else {
        painter.text(
            plaque.center(),
            egui::Align2::CENTER_CENTER,
            egui_phosphor::regular::CASTLE_TURRET,
            egui::FontId::proportional(plaque.height() * 0.73),
            war_gold(),
        );
    }

    // Keep city names directly below their marker, and reserve a second row
    // for garrison numbers when focused or zoomed in.
    painter.rect_filled(
        layout.name,
        3.0,
        egui::Color32::from_rgba_unmultiplied(16, 22, 22, 220),
    );
    painter.text(
        layout.name.center(),
        egui::Align2::CENTER_CENTER,
        &city.name,
        egui::FontId::proportional(12.5 * scale),
        if active { war_gold() } else { war_text() },
    );
    if active || style.map_zoom >= 1.55 {
        let troops = compact_troops(city.troops.total(), t);
        let rect = layout.troops;
        painter.rect_filled(
            rect,
            3.0,
            egui::Color32::from_rgba_unmultiplied(16, 22, 22, 223),
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            troops,
            egui::FontId::proportional(11.0 * scale),
            war_text(),
        );
    }
}

pub(super) fn city_marker_rank_scale(city: &City) -> f32 {
    match city.profile.as_ref().map(|profile| &profile.scale) {
        Some(CityScale::ImperialCapital) => 1.18,
        Some(CityScale::RegionalCapital) => 1.1,
        Some(CityScale::Commandery) => 1.02,
        Some(CityScale::County) => 0.94,
        None => (0.94 + f32::from(city.level) * 0.02).clamp(0.96, 1.14),
    }
}

pub(super) fn compact_troops(troops: u32, t: &Translator) -> String {
    if troops >= 10_000 {
        t.text_args(
            "map-troops-ten-thousand",
            &args([("value", format!("{:.1}", troops as f32 / 10_000.0))]),
        )
    } else {
        troops.to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MapBounds {
    min_x: f32,
    max_x: f32,
    min_y: f32,
    max_y: f32,
}

#[derive(Clone, Copy)]
pub(super) struct MapTransform {
    zoom: f32,
    pan: egui::Vec2,
}

impl MapTransform {
    fn from_ui_state(ui_state: &GameUiState) -> Self {
        Self {
            zoom: ui_state.map_zoom,
            pan: ui_state.map_pan,
        }
    }
}

pub(super) fn map_bounds(game: &GameState) -> Option<MapBounds> {
    map_bounds_for_positions(game.cities.values().map(|city| city.position))
}

pub(super) fn map_bounds_for_positions(
    positions: impl IntoIterator<Item = MapPosition>,
) -> Option<MapBounds> {
    let mut positions = positions.into_iter();
    let first = positions.next()?;
    let mut bounds = MapBounds {
        min_x: first.x,
        max_x: first.x,
        min_y: first.y,
        max_y: first.y,
    };
    for position in positions {
        bounds.min_x = bounds.min_x.min(position.x);
        bounds.max_x = bounds.max_x.max(position.x);
        bounds.min_y = bounds.min_y.min(position.y);
        bounds.max_y = bounds.max_y.max(position.y);
    }
    Some(bounds)
}

pub(super) fn map_to_screen(
    position: MapPosition,
    bounds: MapBounds,
    rect: egui::Rect,
    ui_state: &GameUiState,
) -> egui::Pos2 {
    map_to_screen_with_transform(
        position,
        bounds,
        rect,
        MapTransform::from_ui_state(ui_state),
    )
}

pub(super) fn map_to_screen_with_transform(
    position: MapPosition,
    bounds: MapBounds,
    rect: egui::Rect,
    transform: MapTransform,
) -> egui::Pos2 {
    let padding = map_padding(rect);
    let width = (bounds.max_x - bounds.min_x).max(1.0);
    let height = (bounds.max_y - bounds.min_y).max(1.0);
    let x = (position.x - bounds.min_x) / width;
    let y = (position.y - bounds.min_y) / height;
    let base = egui::pos2(
        rect.left() + padding + x * (rect.width() - padding * 2.0).max(1.0),
        rect.bottom() - padding - y * (rect.height() - padding * 2.0).max(1.0),
    );
    rect.center() + (base - rect.center()) * transform.zoom + transform.pan
}

fn screen_to_map(
    pointer: egui::Pos2,
    bounds: MapBounds,
    rect: egui::Rect,
    transform: MapTransform,
) -> MapPosition {
    let base = rect.center() + (pointer - rect.center() - transform.pan) / transform.zoom;
    let padding = map_padding(rect);
    let x = (base.x - rect.left() - padding) / (rect.width() - padding * 2.0).max(1.0);
    let y = (rect.bottom() - padding - base.y) / (rect.height() - padding * 2.0).max(1.0);
    MapPosition {
        x: bounds.min_x + x * (bounds.max_x - bounds.min_x).max(1.0),
        y: bounds.min_y + y * (bounds.max_y - bounds.min_y).max(1.0),
    }
}

pub(super) fn map_content_screen_bounds(
    game: &GameState,
    boundary_map_bounds: Option<MapBounds>,
    bounds: MapBounds,
    rect: egui::Rect,
    zoom: f32,
) -> egui::Rect {
    let transform = MapTransform {
        zoom,
        pan: egui::Vec2::ZERO,
    };
    let mut screen_bounds = None;

    if let Some(boundary_map_bounds) = boundary_map_bounds {
        extend_screen_bounds_map_bounds(
            &mut screen_bounds,
            boundary_map_bounds,
            bounds,
            rect,
            transform,
        );
    }

    for city in game.cities.values() {
        let position = map_to_screen_with_transform(city.position, bounds, rect, transform);
        extend_screen_bounds_rect(
            &mut screen_bounds,
            city_marker_screen_bounds(position, city, zoom),
        );
    }

    screen_bounds.unwrap_or(rect)
}

pub(super) fn extend_screen_bounds_map_bounds(
    screen_bounds: &mut Option<egui::Rect>,
    map_bounds: MapBounds,
    reference_bounds: MapBounds,
    rect: egui::Rect,
    transform: MapTransform,
) {
    for point in [
        MapPosition {
            x: map_bounds.min_x,
            y: map_bounds.min_y,
        },
        MapPosition {
            x: map_bounds.min_x,
            y: map_bounds.max_y,
        },
        MapPosition {
            x: map_bounds.max_x,
            y: map_bounds.min_y,
        },
        MapPosition {
            x: map_bounds.max_x,
            y: map_bounds.max_y,
        },
    ] {
        extend_screen_bounds(
            screen_bounds,
            map_to_screen_with_transform(point, reference_bounds, rect, transform),
        );
    }
}

pub(super) fn extend_screen_bounds(bounds: &mut Option<egui::Rect>, point: egui::Pos2) {
    if let Some(bounds) = bounds {
        bounds.min.x = bounds.min.x.min(point.x);
        bounds.min.y = bounds.min.y.min(point.y);
        bounds.max.x = bounds.max.x.max(point.x);
        bounds.max.y = bounds.max.y.max(point.y);
    } else {
        *bounds = Some(egui::Rect::from_min_max(point, point));
    }
}

pub(super) fn extend_screen_bounds_rect(bounds: &mut Option<egui::Rect>, rect: egui::Rect) {
    extend_screen_bounds(bounds, rect.min);
    extend_screen_bounds(bounds, rect.max);
}

pub(super) fn city_marker_screen_bounds(
    position: egui::Pos2,
    city: &City,
    zoom: f32,
) -> egui::Rect {
    let layout = CityMarkerLayout::new(position, city, zoom);
    layout
        .plaque
        .union(layout.icon)
        .union(layout.name)
        .union(layout.troops)
}

pub(super) fn city_at_position(
    game: &GameState,
    bounds: MapBounds,
    rect: egui::Rect,
    pointer_pos: egui::Pos2,
    ui_state: &GameUiState,
) -> Option<CityId> {
    game.cities
        .values()
        .filter_map(|city| {
            let pos = map_to_screen(city.position, bounds, rect, ui_state);
            let layout = CityMarkerLayout::new(pos, city, ui_state.map_zoom);
            (layout.plaque.contains(pointer_pos) || layout.name.contains(pointer_pos))
                .then_some((layout.plaque.center().distance_sq(pointer_pos), &city.id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, city_id)| city_id.clone())
}

pub(super) fn zoom_map(
    ui_state: &mut GameUiState,
    factor: f32,
    anchor: Option<egui::Pos2>,
    center: Option<egui::Pos2>,
) {
    let old_zoom = ui_state.map_zoom;
    let new_zoom = (old_zoom * factor).clamp(MAP_MIN_ZOOM, MAP_MAX_ZOOM);
    if (new_zoom - old_zoom).abs() <= f32::EPSILON {
        return;
    }

    ui_state.map_zoom = new_zoom;
    if let (Some(anchor), Some(center)) = (anchor, center) {
        let content_from_center = (anchor - center - ui_state.map_pan) / old_zoom;
        ui_state.map_pan = anchor - center - content_from_center * new_zoom;
    } else if new_zoom <= 1.0 {
        ui_state.map_pan = egui::Vec2::ZERO;
    }
}

pub(super) fn clamp_map_pan(ui_state: &mut GameUiState, limits: MapPanLimits) {
    ui_state.map_pan.x = ui_state.map_pan.x.clamp(limits.min.x, limits.max.x);
    ui_state.map_pan.y = ui_state.map_pan.y.clamp(limits.min.y, limits.max.y);
}

pub(super) fn map_pan_limits_for_state(
    ui_state: &GameUiState,
    bounds: MapBounds,
    rect: egui::Rect,
    boundary_map_bounds: Option<MapBounds>,
) -> MapPanLimits {
    let content_bounds = ui_state.game.as_ref().map_or(rect, |game| {
        map_content_screen_bounds(game, boundary_map_bounds, bounds, rect, ui_state.map_zoom)
    });
    map_pan_limits(content_bounds, rect)
}

#[derive(Clone, Copy)]
pub(super) struct MapPanLimits {
    min: egui::Vec2,
    max: egui::Vec2,
}

pub(super) fn map_pan_limits(content: egui::Rect, viewport: egui::Rect) -> MapPanLimits {
    let safe_viewport = map_pan_safe_viewport(viewport);
    let (min_x, max_x) = pan_axis_limits(
        content.min.x,
        content.max.x,
        safe_viewport.min.x,
        safe_viewport.max.x,
    );
    let (min_y, max_y) = pan_axis_limits(
        content.min.y,
        content.max.y,
        safe_viewport.min.y,
        safe_viewport.max.y,
    );
    MapPanLimits {
        min: egui::vec2(min_x, min_y),
        max: egui::vec2(max_x, max_y),
    }
}

pub(super) fn pan_axis_limits(
    content_min: f32,
    content_max: f32,
    viewport_min: f32,
    viewport_max: f32,
) -> (f32, f32) {
    let align_start = viewport_min - content_min;
    let align_end = viewport_max - content_max;
    if content_max - content_min > viewport_max - viewport_min {
        (align_end, align_start)
    } else {
        (align_start, align_end)
    }
}

pub(super) fn map_pan_safe_viewport(viewport: egui::Rect) -> egui::Rect {
    let max_inset = (viewport.width().min(viewport.height()) * 0.5 - 1.0).max(0.0);
    let inset = map_pan_safe_inset(viewport).min(max_inset);
    egui::Rect::from_min_max(
        viewport.min + egui::vec2(inset, inset),
        viewport.max - egui::vec2(inset, inset),
    )
}

pub(super) fn map_pan_safe_inset(viewport: egui::Rect) -> f32 {
    (viewport.width().min(viewport.height()) * 0.07).clamp(48.0, 86.0)
}

pub(super) fn map_padding(rect: egui::Rect) -> f32 {
    (rect.width().min(rect.height()) * 0.09).clamp(72.0, 118.0)
}

pub(super) fn reset_map_view(ui_state: &mut GameUiState) {
    ui_state.map_zoom = 1.0;
    ui_state.map_pan = egui::Vec2::ZERO;
}

pub(super) fn faction_color(faction: &Faction) -> egui::Color32 {
    egui::Color32::from_rgb(
        (faction.color[0].clamp(0.0, 1.0) * 255.0) as u8,
        (faction.color[1].clamp(0.0, 1.0) * 255.0) as u8,
        (faction.color[2].clamp(0.0, 1.0) * 255.0) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map_rect() -> egui::Rect {
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 820.0))
    }

    #[test]
    fn terrain_pixels_follow_city_projection_at_all_zoom_levels() {
        let bounds = MapBounds {
            min_x: -1030.0,
            max_x: 445.0,
            min_y: -1040.0,
            max_y: 455.0,
        };
        let city_positions = [
            MapPosition {
                x: -410.0,
                y: -95.0,
            },
            MapPosition {
                x: -505.0,
                y: -520.0,
            },
            MapPosition {
                x: 310.0,
                y: -435.0,
            },
            MapPosition {
                x: 105.0,
                y: -1040.0,
            },
        ];

        for zoom in [MAP_MIN_ZOOM, 1.0, MAP_MAX_ZOOM] {
            let transform = MapTransform {
                zoom,
                pan: egui::vec2(137.0, -83.0),
            };
            let terrain_rect = map_terrain_screen_rect(bounds, map_rect(), transform);
            for city in city_positions {
                let uv = egui::vec2((city.x + 1200.0) / 1800.0, (600.0 - city.y) / 1800.0);
                let terrain_position = terrain_rect.min + terrain_rect.size() * uv;
                let city_position =
                    map_to_screen_with_transform(city, bounds, map_rect(), transform);
                assert!(terrain_position.distance(city_position) < 0.001);
                let picked_position = screen_to_map(city_position, bounds, map_rect(), transform);
                assert_close(picked_position.x, city.x);
                assert_close(picked_position.y, city.y);
            }
        }
    }

    #[test]
    fn pan_limits_allow_dragging_at_default_zoom() {
        let rect = map_rect();
        let padding = map_padding(rect);
        let content = egui::Rect::from_min_max(
            egui::pos2(rect.left() + padding, rect.top() + padding),
            egui::pos2(rect.right() - padding, rect.bottom() - padding),
        );
        let limits = map_pan_limits(content, rect);

        assert!(limits.min.x < 0.0);
        assert!(limits.max.x > 0.0);
        assert!(limits.min.y < 0.0);
        assert!(limits.max.y > 0.0);
    }

    #[test]
    fn pan_limits_reach_edges_of_wide_content() {
        let rect = map_rect();
        let inset = map_pan_safe_inset(rect);
        let content = egui::Rect::from_min_max(
            egui::pos2(rect.left() - 420.0, rect.top() - 160.0),
            egui::pos2(rect.right() + 310.0, rect.bottom() + 280.0),
        );
        let limits = map_pan_limits(content, rect);

        assert_close(limits.min.x, -310.0 - inset);
        assert_close(limits.max.x, 420.0 + inset);
        assert_close(limits.min.y, -280.0 - inset);
        assert_close(limits.max.y, 160.0 + inset);
    }

    #[test]
    fn pan_limits_keep_narrow_content_inside_safe_edges() {
        let rect = map_rect();
        let inset = map_pan_safe_inset(rect);
        let content = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 120.0, rect.top() + 80.0),
            egui::pos2(rect.right() - 90.0, rect.bottom() - 110.0),
        );
        let limits = map_pan_limits(content, rect);

        assert_close(limits.min.x, -120.0 + inset);
        assert_close(limits.max.x, 90.0 - inset);
        assert_close(limits.min.y, -80.0 + inset);
        assert_close(limits.max.y, 110.0 - inset);
    }

    #[test]
    fn pan_limits_allow_extra_drag_past_viewport_edges() {
        let rect = map_rect();
        let inset = map_pan_safe_inset(rect);
        let content = egui::Rect::from_min_max(rect.min, rect.max);
        let limits = map_pan_limits(content, rect);

        assert_close(limits.min.x, -inset);
        assert_close(limits.max.x, inset);
        assert_close(limits.min.y, -inset);
        assert_close(limits.max.y, inset);
    }

    #[test]
    fn active_expedition_progress_stays_inside_road_line() {
        let movement = test_movement(ArmyMovementKind::Expedition, 10, 14, None);

        let progress = expedition_movement_line_progress(&movement, 12).unwrap();

        assert!((0.0..=1.0).contains(&progress));
        assert!((progress - 0.4).abs() < 0.001);
    }

    #[test]
    fn retreating_army_has_a_visible_return_path_and_does_not_besiege_its_destination() {
        let movement = test_movement(ArmyMovementKind::Retreat, 10, 12, None);
        assert!(expedition_movement_line_progress(&movement, 11).is_some());
        let game = test_game_with_movements(vec![movement]);
        assert_eq!(active_expedition_movements(&game).count(), 1);
        assert!(siege_summaries(&game).is_empty());
    }

    #[test]
    fn two_month_expedition_first_visible_point_uses_first_third() {
        let movement = test_movement(ArmyMovementKind::Expedition, 10, 12, None);

        let progress = expedition_movement_line_progress(&movement, 11).unwrap();

        assert!((progress - (1.0 / 3.0)).abs() < 0.001);
    }

    #[test]
    fn arrived_expedition_without_siege_still_stays_between_cities() {
        let movement = test_movement(ArmyMovementKind::Expedition, 10, 12, None);

        let progress = expedition_movement_line_progress(&movement, 13).unwrap();

        assert!((progress - (2.0 / 3.0)).abs() < 0.001);
    }

    #[test]
    fn siege_ring_radius_hugs_city_marker_icon_outer_radius() {
        let marker_scale = 1.0;

        let city_outer = city_marker_icon_outer_radius(marker_scale);
        let siege_radius = siege_ring_radius(marker_scale);

        assert_eq!(city_outer, 24.0);
        assert_eq!(siege_radius, 26.5);
        assert!(siege_radius > city_outer);
        assert!(siege_radius < 30.0);
    }

    #[test]
    fn expedition_with_siege_started_is_grouped_as_siege() {
        let mut game = test_game_with_movements(vec![
            test_movement(ArmyMovementKind::Expedition, 10, 12, Some(12)),
            test_movement(ArmyMovementKind::Expedition, 10, 13, Some(13)),
        ]);
        game.army_movements[1].issuer_faction_id = "sun_quan".to_string();
        game.army_movements[1].troops = TroopPool::new(0, 400, 0);

        let active_count = active_expedition_movements(&game).count();
        let summaries = siege_summaries(&game);

        assert_eq!(active_count, 0);
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].target_city_id, "target");
        assert_eq!(summaries[0].attacker_count(), 2);
        assert_eq!(summaries[0].total_troops, 1400);
    }

    #[test]
    fn transfer_movement_is_not_map_expedition_overlay() {
        let game = test_game_with_movements(vec![test_movement(
            ArmyMovementKind::Transfer,
            10,
            12,
            None,
        )]);

        assert_eq!(active_expedition_movements(&game).count(), 0);
        assert!(siege_summaries(&game).is_empty());
        assert_eq!(
            expedition_movement_line_progress(&game.army_movements[0], 11),
            None
        );
    }

    fn test_game_with_movements(army_movements: Vec<ArmyMovement>) -> GameState {
        let mut factions = BTreeMap::new();
        factions.insert(
            "liu_bei".to_string(),
            Faction {
                id: "liu_bei".to_string(),
                name: "刘备".to_string(),
                ruler_id: "liu_bei".to_string(),
                heir_id: None,
                color: [0.2, 0.6, 0.3],
                selectable: true,
                controlled_by: Controller::Player,
            },
        );
        factions.insert(
            "sun_quan".to_string(),
            Faction {
                id: "sun_quan".to_string(),
                name: "孙权".to_string(),
                ruler_id: "sun_quan".to_string(),
                heir_id: None,
                color: [0.7, 0.35, 0.2],
                selectable: true,
                controlled_by: Controller::RuleAi,
            },
        );

        let mut cities = BTreeMap::new();
        cities.insert("source".to_string(), test_city("source", "沛郡"));
        cities.insert("target".to_string(), test_city("target", "颍川郡"));

        GameState {
            version: SAVE_VERSION,
            scenario_id: "test".to_string(),
            scenario_name: "test".to_string(),
            scenario_era_name: String::new(),
            scenario_briefing: ScenarioBriefing::default(),
            year: 200,
            month: 1,
            turn: 12,
            player_faction_id: "liu_bei".to_string(),
            factions,
            cities,
            city_items: BTreeMap::new(),
            city_equipment: BTreeMap::new(),
            officers: BTreeMap::new(),
            officer_tag_definitions: Vec::new(),
            roads: vec![Road {
                from: "source".to_string(),
                to: "target".to_string(),
            }],
            diplomacy: BTreeMap::new(),
            pending_diplomacy: Vec::new(),
            pending_commands: Vec::new(),
            army_movements,
            technologies: BTreeMap::new(),
            technology_catalog: TechnologyCatalog::default(),
            events: Vec::new(),
            next_event_sequence: 0,
            dynamic_event_cooldowns: BTreeMap::new(),
            marriages: Vec::new(),
            family_relationships: Vec::new(),
            next_generated_officer_sequence: 0,
            last_lifecycle_year: None,
            officer_recruitments: Vec::new(),
            next_officer_recruitment_sequence: 0,
            applied_event_ids: BTreeSet::new(),
            reports: Vec::new(),
            status: GameStatus::Running,
        }
    }

    fn test_movement(
        kind: ArmyMovementKind,
        departure_turn: u32,
        arrival_turn: u32,
        siege_started_turn: Option<u32>,
    ) -> ArmyMovement {
        ArmyMovement {
            kind,
            cargo: ResourceBundle::default(),
            stock: Default::default(),
            stock_delivery_waiting: false,
            issuer_faction_id: "liu_bei".to_string(),
            source_city_id: "source".to_string(),
            target_city_id: "target".to_string(),
            commander_id: "zhang_fei".to_string(),
            officer_ids: vec!["zhang_fei".to_string()],
            troops: TroopPool::new(1000, 0, 0),
            food_supply: 100,
            wounded_troops: TroopPool::default(),
            assignments: Vec::new(),
            siege_started_turn,
            training: 50,
            distance_li: 500,
            departure_turn,
            arrival_turn,
        }
    }

    fn test_city(id: &str, commandery: &str) -> City {
        City {
            id: id.to_string(),
            name: id.to_string(),
            faction_id: "cao_cao".to_string(),
            position: MapPosition { x: 0.0, y: 0.0 },
            level: 1,
            population: 1,
            gold: 0,
            food: 0,
            materials: 0,
            troops: TroopPool::default(),
            wounded_troops: TroopPool::default(),
            training: 0,
            agriculture: 0,
            commerce: 0,
            defense: 0,
            order: 0,
            facilities: Vec::new(),
            governor_id: None,
            profile: Some(CityProfile {
                id: id.to_string(),
                name: id.to_string(),
                province: "豫州".to_string(),
                commandery: commandery.to_string(),
                position: MapPosition { x: 0.0, y: 0.0 },
                scale: CityScale::Commandery,
                strategic_rank: 1,
                agriculture_base: 1,
                commerce_base: 1,
                defense_base: 1,
                population_min: 1,
                population_max: 1,
                confidence: SourceConfidence::Medium,
                notes: String::new(),
            }),
        }
    }

    fn assert_close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.001,
            "expected {actual} to be close to {expected}"
        );
    }
}
