# 战斗与行军

## 兵种系统

游戏有三种兵种，形成石头剪刀布的克制关系：

```
步兵 (Infantry) → 克制 → 骑兵 (Cavalry)
骑兵 (Cavalry)  → 克制 → 弓兵 (Archers)
弓兵 (Archers)  → 克制 → 步兵 (Infantry)
```

## TroopPool

```rust
pub struct TroopPool {
    pub infantry: u32,
    pub cavalry: u32,
    pub archers: u32,
}
```

兵力按种类管理，支持按比例损耗（`loss_pool`）、按比率增援（`add_total_preserving_ratio`）等操作。

## 行军系统

### 距离计算

```rust
pub const MAP_COORDINATE_LI: f32 = 4.0;      // 坐标单位 → 里
pub const MARCH_LI_PER_MONTH: u32 = 500;     // 每月行军速度
pub const MAX_TRAVEL_MONTHS: u32 = 3;        // 最大行军月数
```

两城间的行军月数 = `distance_li / 500`，上限 3 个月。

### ArmyMovement

行军中的部队用 `ArmyMovement` 表示：

```rust
pub struct ArmyMovement {
    pub kind: ArmyMovementKind,    // Transfer（调动）或 Expedition（出征）
    pub source_city_id: CityId,
    pub target_city_id: CityId,
    pub commander_id: OfficerId,
    pub troops: TroopPool,
    pub distance_li: u32,
    pub departure_turn: u32,
    pub arrival_turn: u32,
}
```

- **调动（Transfer）** — 在友城间移动武将和兵力，无战斗；可用于向己方被围城市驰援
- **出征（Expedition）** — 进攻敌方城池，到达后触发战斗；被围城市不能主动出征

`Expedition.siege_started_turn` 表示部队已经进入围城阶段。同一座城同一时间只能由一个势力围城；同一围城方可以继续派出征队加入围城，其他势力到达时会撤回友城。

### 远征编制

出征支持三将编制：

```rust
pub struct ExpeditionAssignment {
    pub officer_id: OfficerId,
    pub role: ExpeditionRole,    // Commander（主将）或 Deputy（副将）
    pub troop_kind: TroopKind,   // 统率兵种
    pub troops: u32,
}
```

一名主将 + 最多两名副将，各自统率一个兵种的部队。

出征预览使用实际的单轮围攻公式，显示双方预计减员和预计剩余守军。可以切换主副将与兵种比较结果。推算以本城训练、目标当前驻军和城防，以及双方此时的器具、科技为依据。行军期间发生增援、城池易主或停战时，以抵达当月的军情结算。

## 战斗结算

### 出城迎击

被围城市可由一名驻城武将率一种兵出城迎击，目标必须是已经抵达并开始围攻本城的敌军。兵力受驻军数量与主将统兵上限约束，占本城当月军令和主将行动，月末消耗 `10 + ceil(迎击兵力 / 100)` 粮。停战后或目标已撤军时，军令重新校验并拒绝，拒绝不扣粮。

`sortie_forecast` 是界面、AI 与实际结算共用的单次野战预览。双方采用远征编制的武将、训练、兵种与器具战力；迎击方应用攻击科技，围城军应用防御科技。城防、太守防御及攻城专用加成不参与。双方基础损失分别由对手参战人数 × 40% × 对手战力占比计算，限制为自身参战兵力，并应用各自损失减免科技。相同兵力与战力时各损失 20%；少量兵力造成的敌损不会超过其参战人数。

伤兵按各自科技归入本方，幸存迎击兵与主将留城。目标部队被击溃时，沿用自动败退规则，将敌方伤兵、武将、器具及余粮物资送回其友城；其他围城部队不会随之消失。存活敌军仍参与本月正常攻城，因此预览只表示迎击本身，不预测后续攻城或增援。

战斗在行军到达时触发（`resolve_due_army_movements`）。攻防双方的攻击力受以下因素影响：

- 武将统率/武力
- 兵种克制
- 科技加成（攻击/防御百分比）
- 城防加成（守方）
- 训练度

攻守分数合计为 `S`，攻方分数为 `A`，守方分数为 `D`。每月基础损失（向下取整、至少一兵，并限制为现有兵力）为：

```text
守军损失 = min(守军兵力, max(守军兵力, 攻军兵力) × 22% × A / S)
攻军损失 = 攻军兵力 × 18% × D / S
```

科技可继续减免攻方损失或提高伤兵比例。守军损失以双方较大的部队规模计算，令优势部队可以击溃少量守军，避免每月持续征兵造成永远无法攻下的比例损失平衡。太守、训练、城防、兵种和科技仍影响攻守分数。

攻方无可战兵或粮草不足支付下月消耗时撤回友城；守军耗尽则城池易主。攻方武将、可战兵与伤兵入城，未耗用的随军粮草与物资入库，主将成为太守，原守将及伤兵撤往其他己方城池。失去最后一城或完成统一会记录终局，后续无法继续结算月份。
