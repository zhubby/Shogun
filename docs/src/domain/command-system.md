# 命令系统

命令系统是游戏玩法的核心机制。玩家和 AI 通过提交 `Command` 来控制势力行动，系统在每个回合结束时统一验证和执行。

## Command 结构

```rust
pub struct Command {
    pub issuer_faction_id: FactionId,    // 发起势力
    pub city_id: CityId,                  // 执行城池
    pub officer_id: Option<OfficerId>,    // 序列化允许缺省值，实际军令必须选择武将
    pub kind: CommandKind,                // 命令类型
}
```

## 命令类型（CommandKind）

| 类型 | 说明 | 消耗 |
|------|------|------|
| `Develop { focus }` | 开发城池（农业/商业/防御/治安） | 城池命令 + 武将行动 + 80 金 |
| `UpgradeCityCore` | 升级城镇核心（最高 10 级） | 武将行动 + 资源 |
| `BuildFacility { kind }` | 建设设施（13 种，最高 5 级） | 城池命令 + 武将行动 + 资源 |
| `DemolishFacility { kind }` | 拆除整座设施、释放槽位并回收累计建材的一半，已有兵员保留 | 城池命令 + 武将行动；围城中不可用，不返还金粮 |
| `Recruit { kind, amount }` | 征兵（步/骑/弓） | 城池命令 + 武将行动 + 金粮人口 |
| `Train` | 训练部队 | 城池命令 + 武将行动 + 40 金 |
| `Sortie { target_commander_id, kind, amount }` | 一名本城主将率一种兵迎击已经围城的敌军，幸存者留城 | 城池命令 + 主将行动 + `10 + ceil(amount / 100)` 粮 |
| `Provision { item, action }` | 购置、使用或出售府库物资 | 城池命令 + 武将行动，购置支付金钱，出售月末回收半价 |
| `Outfit { equipment, action }` | 购置、装备、卸下或出售武将器具 | 城池命令 + 武将行动；出售只取府库库存，月末回收半价 |
| `AppointGovernor { target }` | 任命太守 | 城池命令 |
| `Transfer { target_city_id, troops, officer_ids, resources, stock }` | 调任、增援、运输资源及府库物资/器具到己方城池 | 出发城命令 + 全部随行武将行动，货物随队在途；满库时人员先入城、府库货物等待交付 |
| `Expedition { target, assignments }` | 出征敌城 | 城池命令 |
| `RecallExpedition` | 召回执行主将正在指挥的围城部队，`city_id` 为接应城 | 接应城命令 + 部队武将行动，不需要当地武将 |
| `ResupplyExpedition { target_commander_id, food }` | 从有直达道路的城池给己方围城部队补粮，月末部队耗粮前交付 | 派粮城命令 + 驻城武将行动 + 派粮量 |

## 命令不变量

系统维护两个关键约束：

1. **每城一令** — 一个城池每月只能提交一条命令
2. **每武将一行动** — 一个武将每月只能参与一条命令

外交提案通过 `pending_diplomacy` 提交，由势力级流程处理。它可以和同城军令同时安排，并与军令共用城池预算。

军令和外交共用城市资源预算。`available_city_resources` 从实体库存中扣除待发军令的金粮建材成本，以及所有待发外交提案的给出资源；提交先后顺序不影响资源检查。预留不提前扣库存，撤回后立即释放，预计收到的外交资源不提前计入预算。太学立项通过 `faction_available_gold` 筹款，只使用各城尚未承诺的金钱。月末仍按实际局面重新验证并扣款。

武将研修同样通过 `queue_player_command` 提交，每次预留 120 金、一城军令与执行武将行动；月末提高所选能力 1，失败不扣费、不成长。基础与研修合计上限 95，每项研修最多 +10，器具另算；完整规则见[武将与官职](officers.md#本局研修)。

`diplomacy_forecast` 提供接受分、行动门槛、达到门槛还需的净价值和预计截止回合。停战为 6 个月，求和及借道为 12 个月，均包含签约月；截止回合仍受保护，续签保留已有更长的期限。进入最后保护月和首个失效月时分别记录提醒，过期条款随后清除。旧城池停战命令采用相同期限规则。

这些约束通过 `CommandReservations` 在验证阶段检查：

撤军与其他军令共享这两个约束。它只在执行地点上有区别：主将必须在己方围城部队中，不能要求主将同时驻在接应城。

```rust
struct CommandReservations {
    city_ids: BTreeSet<CityId>,       // 已预订的城池
    officer_ids: BTreeSet<OfficerId>, // 已预订的武将
}
```

## 命令生命周期

```
玩家/AI 提交
    │
    ▼
queue_player_command()          ◀── 玩家路径
  ├─ 检查游戏未结束
  ├─ 检查是玩家势力
  ├─ 验证已有预订
  ├─ validate_command()
  └─ push 到 pending_commands

    ──── 或 ────

resolve_command_batch()         ◀── 回合结算
  ├─ begin_ai_research()
  ├─ resolve_diplomacy_orders() 外交提案
  ├─ 遍历命令：
  │   ├─ validate_command() → Ok → apply_command()
  │   └─ validate_command() → Err → 记录警告
  ├─ resolve_due_army_movements()  行军到达
  ├─ apply_monthly_income()        月度收入
  ├─ advance_research_and_report() 科技推进
  ├─ clear pending_commands
  ├─ refresh_status()              胜败检查
  ├─ advance_month()               时间推进
  ├─ update_diplomatic_treaties()  条约末月提醒、到期清理
  ├─ apply_due_life_events()       生命事件
  └─ append_turn_summary()
```

## 玩家 vs AI 的命令路径

- **玩家**通过 `queue_player_command()` 逐条提交，立即验证约束。如果违反（如城池已有命令），返回 `CommandError`。
- **AI**通过 `AiProvider::decide()` 一次性生成一批命令，在 `finish_turn()` 中与玩家命令一起交给 `resolve_command_batch()`。AI 命令也要通过 `validate_command()`，无效的会被拒绝而不是静默执行。

## 验证规则示例

- 开发：城池必须有可用武将
- 征兵：城池必须有武将、足够金钱、不超人口上限
- 调动/出征：目标必须有可通行路线、目标不是己方（出征）或必须是己方（调动）
- 调动：可以向己方被围城市驰援，只要存在己方道路或有效借道组成的可通行路线
- 出征：被围城市不能主动出征；已被其他势力围攻的目标不能再被第三方出征，同一围城方可以继续增援
- 出征：目标势力不能处于有效停战，除非本月已有对该势力的待处理宣战提案
- 外交：通过独立 `DiplomacyOrder` 验证，目标势力必须存在且存活，资源条款必须可支付
