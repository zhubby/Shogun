use super::city::City;
use super::ids::CityId;
use super::map_boundary::{MapBoundaryCatalog, MapBoundaryLevel};
use super::model::MapPosition;
use std::collections::BTreeMap;

// Mainland silhouette traced against the terrain canvas in world coordinates.
// These points constrain the game's approximation of the coast.
const EAST_COAST: &[(f64, f64)] = &[
    (-1200.0, 0.0),
    (-1160.0, 42.0),
    (-1120.0, 88.0),
    (-1080.0, 155.0),
    (-1040.0, 175.0),
    (-1000.0, 238.0),
    (-960.0, 294.0),
    (-920.0, 353.0),
    (-875.0, 375.0),
    (-825.0, 403.0),
    (-780.0, 434.0),
    (-735.0, 440.0),
    (-680.0, 479.0),
    (-625.0, 499.0),
    (-570.0, 507.0),
    (-515.0, 539.0),
    (-492.0, 520.0),
    (-465.0, 437.0),
    (-435.0, 372.0),
    (-400.0, 477.0),
    (-375.0, 509.0),
    (-347.0, 457.0),
    (-320.0, 401.0),
    (-280.0, 379.0),
    (-240.0, 359.0),
    (-200.0, 355.0),
    (-156.0, 331.0),
    (-117.0, 293.0),
    (-82.0, 263.0),
    (-49.0, 269.0),
    (-8.0, 298.0),
    (23.0, 341.0),
    (62.0, 368.0),
    (92.0, 446.0),
    (116.0, 485.0),
    (141.0, 460.0),
    (176.0, 406.0),
    (192.0, 346.0),
    (214.0, 263.0),
    (242.0, 220.0),
    (270.0, 219.0),
    (315.0, 157.0),
    (355.0, 124.0),
    (385.0, 302.0),
    (408.0, 346.0),
    (430.0, 442.0),
    (454.0, 485.0),
    (475.0, 531.0),
    (515.0, 575.0),
    (600.0, 600.0),
];

const COAST_X: f64 = 480.0;
const HINGE_X: f64 = -300.0;
const VERTEX_SCALE: f64 = 1024.0;

#[derive(Default)]
pub(crate) struct CityTerritoryMap {
    pub cells: Vec<CityTerritory>,
    pub edges: Vec<CityTerritoryEdge>,
}

pub(crate) struct CityTerritory {
    pub city_id: CityId,
    pub points: Vec<MapPosition>,
    pub triangles: Vec<[usize; 3]>,
}

pub(crate) struct CityTerritoryEdge {
    pub points: Vec<MapPosition>,
    pub city_id: CityId,
    pub neighbor_city_id: Option<CityId>,
}

impl CityTerritoryMap {
    pub fn build(
        cities: &BTreeMap<CityId, City>,
        catalog: Option<&MapBoundaryCatalog>,
        year: i32,
    ) -> Self {
        let sites: Vec<_> = cities
            .iter()
            .filter(|(_, city)| city.position.x.is_finite() && city.position.y.is_finite())
            .map(|(id, city)| (id, city.position))
            .collect();
        Self::from_sites(&sites, catalog, year)
    }

    pub fn cell_at(&self, location: MapPosition) -> Option<&CityTerritory> {
        self.cells
            .iter()
            .find(|cell| polygon_contains(&cell.points, location))
    }

    fn from_sites(
        sites: &[(&CityId, MapPosition)],
        catalog: Option<&MapBoundaryCatalog>,
        year: i32,
    ) -> Self {
        if sites.is_empty() {
            return Self::default();
        }

        let seeds: Vec<_> = sites
            .iter()
            .map(|(_, point)| to_partition(*point))
            .collect();
        let envelope = partition_envelope(&seeds, catalog, year);
        let mut map = Self::default();
        let mut edge_indices = BTreeMap::<_, usize>::new();

        for (index, &(id, _)) in sites.iter().enumerate() {
            let polygon = partition_cell(&envelope, &seeds, index);
            let mut vertices: Vec<_> = polygon.into_iter().map(vertex_key).collect();
            vertices.dedup();
            if vertices.len() > 1 && vertices.first() == vertices.last() {
                vertices.pop();
            }
            if vertices.len() < 3 {
                continue;
            }

            let mut points = Vec::new();
            for (&from, &to) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
                let edge_key = if from < to { (from, to) } else { (to, from) };
                let edge_index = match edge_indices.get(&edge_key) {
                    Some(&edge_index) => {
                        map.edges[edge_index].neighbor_city_id = Some(id.clone());
                        edge_index
                    }
                    None => {
                        let edge_index = map.edges.len();
                        edge_indices.insert(edge_key, edge_index);
                        map.edges.push(CityTerritoryEdge {
                            points: edge_world_points(edge_key),
                            city_id: id.clone(),
                            neighbor_city_id: None,
                        });
                        edge_index
                    }
                };
                let edge_points = &map.edges[edge_index].points;
                if from < to {
                    points.extend(edge_points[..edge_points.len() - 1].iter().copied());
                } else {
                    points.extend(edge_points[1..].iter().rev().copied());
                }
            }

            let triangles = triangulate(&points);
            debug_assert_eq!(triangles.len(), points.len() - 2, "{id}");
            map.cells.push(CityTerritory {
                city_id: id.clone(),
                points,
                triangles,
            });
        }
        map
    }
}

type Point = [f64; 2];
type VertexKey = (i64, i64);

fn coast_x(y: f64) -> f64 {
    let index = EAST_COAST
        .partition_point(|&(north, _)| north <= y)
        .clamp(1, EAST_COAST.len() - 1);
    let (south, west) = EAST_COAST[index - 1];
    let (north, east) = EAST_COAST[index];
    west + (east - west) * ((y - south) / (north - south)).clamp(0.0, 1.0)
}

fn hinge_at(y: f64) -> f64 {
    HINGE_X + 22.0 * (y / 61.0).sin() + 10.0 * (y / 32.0).sin() + 7.0 * (y / 19.0).sin()
}

fn north_shift(x: f64) -> f64 {
    20.0 * (x / 58.0).sin() + 13.0 * (x / 32.0).sin() + 6.0 * (x / 17.0).sin()
}

// Straight lines in partition space become curved in world space. The
// monotonic transform also sends the eastern coast to a straight clip line.
fn to_partition(point: MapPosition) -> Point {
    let (x, y) = (f64::from(point.x), f64::from(point.y));
    let hinge = hinge_at(y);
    let x = if x <= hinge {
        x - hinge + HINGE_X
    } else {
        HINGE_X + (COAST_X - HINGE_X) * (x - hinge) / (coast_x(y) - hinge)
    };
    [x, y + north_shift(x)]
}

fn to_world([x, y]: Point) -> MapPosition {
    let y = y - north_shift(x);
    let hinge = hinge_at(y);
    let x = if x <= HINGE_X {
        x - HINGE_X + hinge
    } else {
        hinge + (coast_x(y) - hinge) * (x - HINGE_X) / (COAST_X - HINGE_X)
    };
    MapPosition {
        x: x as f32,
        y: y as f32,
    }
}

fn partition_envelope(
    seeds: &[Point],
    catalog: Option<&MapBoundaryCatalog>,
    year: i32,
) -> Vec<Point> {
    let mut envelope = Vec::new();
    if let Some(catalog) = catalog {
        envelope.extend(
            catalog
                .boundaries_for_year(year)
                .filter(|boundary| boundary.level == MapBoundaryLevel::Province)
                .flat_map(|boundary| boundary.points.iter().copied())
                .map(to_partition),
        );
    }

    // Give every city a margin, including when loading a save whose map
    // positions are absent from the boundary asset.
    for &[x, y] in seeds {
        for (dx, dy) in [(-34.0, 0.0), (34.0, 0.0), (0.0, -34.0), (0.0, 34.0)] {
            envelope.push([x + dx, y + dy]);
        }
    }
    let east = seeds
        .iter()
        .fold(COAST_X, |east, point| east.max(point[0] + 10.0));
    for point in &mut envelope {
        point[0] = point[0].min(east);
    }
    convex_hull(envelope)
}

fn convex_hull(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    points.dedup();
    fn half_hull(points: impl Iterator<Item = Point>) -> Vec<Point> {
        let mut hull = Vec::new();
        for point in points {
            while hull.len() >= 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], point) <= 0.0
            {
                hull.pop();
            }
            hull.push(point);
        }
        hull.pop();
        hull
    }
    let mut hull = half_hull(points.iter().copied());
    hull.extend(half_hull(points.iter().rev().copied()));
    hull
}

fn partition_cell(envelope: &[Point], seeds: &[Point], index: usize) -> Vec<Point> {
    let mut polygon = envelope.to_vec();
    let seed = seeds[index];
    for (other_index, &other) in seeds.iter().enumerate() {
        if index == other_index {
            continue;
        }
        if seed == other {
            if index > other_index {
                return Vec::new();
            }
            continue;
        }
        let midpoint = [(seed[0] + other[0]) * 0.5, (seed[1] + other[1]) * 0.5];
        let normal = [seed[0] - other[0], seed[1] - other[1]];
        let side = |point: Point| {
            (point[0] - midpoint[0]) * normal[0] + (point[1] - midpoint[1]) * normal[1]
        };
        let mut clipped = Vec::new();
        for (&from, &to) in polygon.iter().zip(polygon.iter().cycle().skip(1)) {
            let from_side = side(from);
            let to_side = side(to);
            if from_side >= 0.0 {
                clipped.push(from);
            }
            if (from_side < 0.0) != (to_side < 0.0) {
                let t = from_side / (from_side - to_side);
                clipped.push(interpolate(from, to, t));
            }
        }
        polygon = clipped;
    }
    polygon
}

fn vertex_key([x, y]: Point) -> VertexKey {
    (
        (x * VERTEX_SCALE).round() as i64,
        (y * VERTEX_SCALE).round() as i64,
    )
}

fn edge_world_points((from, to): (VertexKey, VertexKey)) -> Vec<MapPosition> {
    let as_point = |(x, y): VertexKey| [x as f64 / VERTEX_SCALE, y as f64 / VERTEX_SCALE];
    let from = as_point(from);
    let to = as_point(to);
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    let segments = (length / 10.0).ceil().max(1.0) as usize;
    (0..=segments)
        .map(|step| to_world(interpolate(from, to, step as f64 / segments as f64)))
        .collect()
}

fn interpolate(from: Point, to: Point, t: f64) -> Point {
    [
        from[0] + (to[0] - from[0]) * t,
        from[1] + (to[1] - from[1]) * t,
    ]
}

fn cross(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn world_point(point: MapPosition) -> Point {
    [f64::from(point.x), f64::from(point.y)]
}

fn polygon_contains(points: &[MapPosition], location: MapPosition) -> bool {
    let mut inside = false;
    for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
        if (a.y > location.y) != (b.y > location.y)
            && location.x < a.x + (b.x - a.x) * (location.y - a.y) / (b.y - a.y)
        {
            inside = !inside;
        }
    }
    inside
}

fn triangulate(points: &[MapPosition]) -> Vec<[usize; 3]> {
    let points: Vec<_> = points.iter().copied().map(world_point).collect();
    let mut remaining: Vec<_> = (0..points.len()).collect();
    let mut triangles = Vec::with_capacity(points.len() - 2);
    // A warped cell can be concave. Cut off ears whose interior is clear,
    // so the fill and the hit-test use the same outline.
    while remaining.len() > 3 {
        let count = remaining.len();
        let ear = (0..count).find_map(|index| {
            let a = remaining[(index + count - 1) % count];
            let b = remaining[index];
            let c = remaining[(index + 1) % count];
            if cross(points[a], points[b], points[c]) <= 0.0 {
                return None;
            }
            let blocked = remaining.iter().copied().any(|p| {
                p != a
                    && p != b
                    && p != c
                    && cross(points[a], points[b], points[p]) >= 0.0
                    && cross(points[b], points[c], points[p]) >= 0.0
                    && cross(points[c], points[a], points[p]) >= 0.0
            });
            (!blocked).then_some((index, [a, b, c]))
        });
        let Some((index, triangle)) = ear else {
            break;
        };
        triangles.push(triangle);
        remaining.remove(index);
    }
    if let [a, b, c] = remaining.as_slice() {
        triangles.push([*a, *b, *c]);
    }
    triangles
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game_map_sites() -> Vec<(CityId, MapPosition)> {
        #[derive(serde::Deserialize)]
        struct Anchors {
            anchors: Vec<Anchor>,
        }

        #[derive(serde::Deserialize)]
        struct Anchor {
            id: CityId,
            x: f32,
            y: f32,
        }

        let anchors: Anchors = serde_json::from_str(include_str!(
            "../../assets/maps/reference/city-anchors.json"
        ))
        .unwrap();
        let mut sites: Vec<_> = anchors
            .anchors
            .into_iter()
            .map(|anchor| {
                (
                    anchor.id,
                    MapPosition {
                        x: anchor.x,
                        y: anchor.y,
                    },
                )
            })
            .collect();
        sites.sort_by(|(a, _), (b, _)| a.cmp(b));
        sites
    }

    #[test]
    fn every_city_is_inside_its_own_territory_with_or_without_the_catalog() {
        let sites = game_map_sites();
        let sites: Vec<_> = sites.iter().map(|(id, position)| (id, *position)).collect();
        let catalog = MapBoundaryCatalog::from_json_str(include_str!(
            "../../assets/data/map_boundaries.json"
        ))
        .unwrap();
        assert_eq!(sites.len(), 70);

        for (catalog, year) in [(Some(&catalog), 190), (Some(&catalog), 281), (None, 190)] {
            let map = CityTerritoryMap::from_sites(&sites, catalog, year);
            assert_eq!(map.cells.len(), sites.len());
            for &(id, point) in &sites {
                assert_eq!(&map.cell_at(point).unwrap().city_id, id);
            }
            assert!(
                map.cell_at(MapPosition {
                    x: 540.0,
                    y: -310.0
                })
                .is_none()
            );
            assert!(map.cell_at(MapPosition { x: 410.0, y: 205.0 }).is_none());
        }
    }

    #[test]
    fn neighboring_city_territories_use_matching_edge_vertices() {
        let sites = game_map_sites();
        let sites: Vec<_> = sites.iter().map(|(id, position)| (id, *position)).collect();
        let catalog = MapBoundaryCatalog::from_json_str(include_str!(
            "../../assets/data/map_boundaries.json"
        ))
        .unwrap();
        let map = CityTerritoryMap::from_sites(&sites, Some(&catalog), 190);
        let mut shared_edges = 0;
        for edge in &map.edges {
            let owners: Vec<_> = map
                .cells
                .iter()
                .filter(|cell| edge_belongs_to_polygon(&edge.points, &cell.points))
                .map(|cell| &cell.city_id)
                .collect();
            assert!(owners.contains(&&edge.city_id));
            if let Some(neighbor_id) = &edge.neighbor_city_id {
                shared_edges += 1;
                assert_eq!(owners.len(), 2);
                assert!(owners.contains(&neighbor_id));
            } else {
                assert_eq!(owners.len(), 1);
            }
        }
        assert!(shared_edges > 150);
        for cell in &map.cells {
            assert_eq!(cell.triangles.len(), cell.points.len() - 2);
            let triangle_area = cell
                .triangles
                .iter()
                .map(|&[a, b, c]| {
                    cross(
                        world_point(cell.points[a]),
                        world_point(cell.points[b]),
                        world_point(cell.points[c]),
                    )
                })
                .sum::<f64>();
            let polygon_area = cell
                .points
                .iter()
                .zip(cell.points.iter().cycle().skip(1))
                .map(|(&a, &b)| cross([0.0, 0.0], world_point(a), world_point(b)))
                .sum::<f64>();
            assert!((triangle_area - polygon_area).abs() < 0.001);
        }
    }

    fn edge_belongs_to_polygon(edge: &[MapPosition], polygon: &[MapPosition]) -> bool {
        polygon.iter().enumerate().any(|(start, point)| {
            (point == &edge[0]
                && edge
                    .iter()
                    .enumerate()
                    .all(|(i, point)| point == &polygon[(start + i) % polygon.len()]))
                || (point == &edge[edge.len() - 1]
                    && edge
                        .iter()
                        .rev()
                        .enumerate()
                        .all(|(i, point)| point == &polygon[(start + i) % polygon.len()]))
        })
    }
}
