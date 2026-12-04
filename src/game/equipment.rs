use serde::{Deserialize, Serialize};

use super::officer::OfficerStats;

pub const EQUIPMENT_STOCK_LIMIT: u32 = 9;

/// Common implements, rather than claims about unique historical artifacts.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum EquipmentKind {
    CommandBanner,
    FineSword,
    StrategyNotes,
    AdministrativeLedger,
    EnvoyJade,
    HealerKit,
    FarmingManual,
    DefensePlans,
}

impl EquipmentKind {
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|equipment| equipment.id() == id)
    }
    pub const ALL: [Self; 8] = [
        Self::CommandBanner,
        Self::FineSword,
        Self::StrategyNotes,
        Self::AdministrativeLedger,
        Self::EnvoyJade,
        Self::HealerKit,
        Self::FarmingManual,
        Self::DefensePlans,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::CommandBanner => "command-banner",
            Self::FineSword => "fine-sword",
            Self::StrategyNotes => "strategy-notes",
            Self::AdministrativeLedger => "administrative-ledger",
            Self::EnvoyJade => "envoy-jade",
            Self::HealerKit => "healer-kit",
            Self::FarmingManual => "farming-manual",
            Self::DefensePlans => "defense-plans",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::CommandBanner => "军旗",
            Self::FineSword => "精制佩剑",
            Self::StrategyNotes => "兵法抄本",
            Self::AdministrativeLedger => "政务簿",
            Self::EnvoyJade => "礼贤佩玉",
            Self::HealerKit => "医药囊",
            Self::FarmingManual => "农事抄本",
            Self::DefensePlans => "守城图册",
        }
    }

    pub const fn price(self) -> i32 {
        match self {
            Self::CommandBanner => 360,
            Self::FineSword => 300,
            Self::StrategyNotes => 380,
            Self::AdministrativeLedger => 320,
            Self::EnvoyJade => 280,
            Self::HealerKit => 260,
            Self::FarmingManual => 360,
            Self::DefensePlans => 340,
        }
    }

    pub fn stat_bonus(self) -> OfficerStats {
        let mut bonus = OfficerStats::default();
        match self {
            Self::CommandBanner => bonus.leadership = 6,
            Self::FineSword => bonus.strength = 8,
            Self::StrategyNotes => bonus.intelligence = 8,
            Self::AdministrativeLedger => bonus.politics = 8,
            Self::EnvoyJade => bonus.charm = 8,
            Self::HealerKit => bonus.intelligence = 3,
            Self::FarmingManual => bonus.politics = 5,
            Self::DefensePlans => bonus.intelligence = 5,
        }
        bonus
    }

    pub const fn sale_price(self) -> i32 {
        self.price() / 2
    }

    pub const fn command_capacity_bonus(self) -> u32 {
        if matches!(self, Self::CommandBanner) {
            600
        } else {
            0
        }
    }

    pub const fn battle_percent(self) -> i32 {
        if matches!(self, Self::FineSword) {
            8
        } else {
            0
        }
    }

    pub const fn siege_percent(self) -> i32 {
        if matches!(self, Self::StrategyNotes) {
            4
        } else {
            0
        }
    }

    pub const fn recruitment_bonus(self) -> u8 {
        if matches!(self, Self::EnvoyJade) {
            6
        } else {
            0
        }
    }

    pub const fn governor_gold(self) -> i32 {
        if matches!(self, Self::AdministrativeLedger) {
            16
        } else {
            0
        }
    }

    pub const fn governor_food(self) -> i32 {
        if matches!(self, Self::FarmingManual) {
            80
        } else {
            0
        }
    }

    pub const fn governor_defense_percent(self) -> i32 {
        if matches!(self, Self::DefensePlans) {
            12
        } else {
            0
        }
    }

    pub const fn wounded_recovery(self) -> i32 {
        if matches!(self, Self::HealerKit) {
            80
        } else {
            0
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum EquipmentAction {
    Purchase,
    Equip,
    Unequip,
    Sell,
}

impl EquipmentAction {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Purchase => "购置",
            Self::Equip => "装备",
            Self::Unequip => "卸下",
            Self::Sell => "出售",
        }
    }
}
