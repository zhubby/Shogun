use serde::{Deserialize, Serialize};

/// Ordinary supplies used by the strategy rules, rather than unique historical relics.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ItemKind {
    Medicine,
    DrillManual,
    GrainVoucher,
    ToolCrate,
    ReliefSupplies,
    SilkGift,
}

impl ItemKind {
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.id() == id)
    }

    pub const ALL: [Self; 6] = [
        Self::Medicine,
        Self::DrillManual,
        Self::GrainVoucher,
        Self::ToolCrate,
        Self::ReliefSupplies,
        Self::SilkGift,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Medicine => "medicine",
            Self::DrillManual => "drill-manual",
            Self::GrainVoucher => "grain-voucher",
            Self::ToolCrate => "tool-crate",
            Self::ReliefSupplies => "relief-supplies",
            Self::SilkGift => "silk-gift",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Medicine => "伤药",
            Self::DrillManual => "练兵简册",
            Self::GrainVoucher => "粮券",
            Self::ToolCrate => "工料箱",
            Self::ReliefSupplies => "赈济物资",
            Self::SilkGift => "绢帛",
        }
    }

    pub const fn price(self) -> i32 {
        match self {
            Self::Medicine => 180,
            Self::DrillManual => 120,
            Self::GrainVoucher => 220,
            Self::ToolCrate => 160,
            Self::ReliefSupplies => 140,
            Self::SilkGift => 100,
        }
    }

    pub const fn effect_amount(self) -> u32 {
        match self {
            Self::Medicine => 500,
            Self::DrillManual => 18,
            Self::GrainVoucher => 800,
            Self::ToolCrate => 240,
            Self::ReliefSupplies => 18,
            Self::SilkGift => 12,
        }
    }

    pub const fn sale_price(self) -> i32 {
        self.price() / 2
    }
}

pub const ITEM_STACK_LIMIT: u32 = 9;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ItemAction {
    Purchase,
    Use,
    Sell,
}

impl ItemAction {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Purchase => "购置",
            Self::Use => "使用",
            Self::Sell => "出售",
        }
    }
}
