use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::equipment::EquipmentKind;
use super::items::ItemKind;

/// Depot goods carried by a transfer, separate from money, grain and materials.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StockCargo {
    pub items: BTreeMap<ItemKind, u32>,
    pub equipment: BTreeMap<EquipmentKind, u32>,
}

impl StockCargo {
    pub fn is_empty(&self) -> bool {
        self.items
            .values()
            .chain(self.equipment.values())
            .all(|&count| count == 0)
    }

    pub fn item_count(&self, item: ItemKind) -> u32 {
        self.items.get(&item).copied().unwrap_or(0)
    }

    pub fn equipment_count(&self, equipment: EquipmentKind) -> u32 {
        self.equipment.get(&equipment).copied().unwrap_or(0)
    }

    pub fn summary(&self) -> String {
        self.items
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(item, count)| format!("{}{count}份", item.name()))
            .chain(
                self.equipment
                    .iter()
                    .filter(|(_, count)| **count > 0)
                    .map(|(equipment, count)| format!("{}{count}件", equipment.name())),
            )
            .collect::<Vec<_>>()
            .join("、")
    }
}
