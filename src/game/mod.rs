pub mod ai;
pub mod city;
mod city_territory;
pub mod commands;
pub mod equipment;
pub mod events;
pub mod history_db;
pub mod ids;
pub mod incidents;
pub mod items;
pub mod management;
pub mod map_boundary;
pub mod model;
pub mod officer;
pub mod personnel;
pub mod save;
pub mod stock;
pub mod stories;
pub mod study;
pub mod technology;

pub use ai::*;
pub use city::*;
pub(crate) use city_territory::CityTerritoryMap;
pub use commands::*;
pub use equipment::*;
pub use events::*;
pub use history_db::*;
pub use ids::*;
pub use incidents::*;
pub use items::*;
pub use management::*;
pub use map_boundary::*;
pub use model::*;
pub use officer::*;
pub use personnel::*;
pub use save::*;
pub use stock::*;
pub use stories::*;
pub use study::*;
pub use technology::*;

pub(crate) fn profile_data_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("SHOGUN_PROFILE_DIR")
        .filter(|path| !path.is_empty())
        .map(std::path::PathBuf::from)
}
