# 历史资料库

历史资料库（`src/game/history_db.rs`）是游戏的静态数据来源，使用 SQLite 存储历史武将、城池、势力、剧本快照和生命事件。

## 设计思路

### 静态数据 vs 动态状态

| 层面 | 存储位置 | 内容 |
|------|----------|------|
| 静态资料 | `database.sqlite` | 城市资料、武将资料、势力、道路、剧本快照、生命事件 |
| 静态规则资料 | `database.sqlite` | 科技目录、前置关系、科技效果数值 |
| 动态局面 | 存档 JSON | 当前城池归属、资源、武将状态、命令、外交、报告 |
| 地图边界 | `map_boundaries.json` | 州郡轮廓（美术资产，不参与规则） |

这种分离使得：
- 历史数据修正不影响已有存档
- 地图美术迭代不触及数据库
- 存档体积小（只保存动态变化）

### 数据库文件位置

运行时数据库默认位于 `ProjectDirs::data_local_dir()/database.sqlite`，不在仓库中追踪。正常启动自动创建并前向迁移。开发时可通过辅助二进制在新路径生成独立目录：

```bash
cargo run --bin build_history_db -- target/history-development.sqlite
```

### 迁移策略

使用 SQLx 迁移（`./migrations/` 目录）：

- 当前基线为 `001_initial_history.sql`，包含表结构、索引和种子数据
- 新增或修正历史资料时，添加新的迁移文件，不修改已发布的迁移
- 游戏启动时自动执行未应用的迁移
- 迁移记录使用 SQLx 的 `_sqlx_migrations` 表

当前武将目录有 474 名人物，按剧本年月分阶段登场。迁移 003 将目录扩充至 420 人，后续迁移补充人物并校订年代。迁移 066 补入何太后与孙和张妃。迁移 069 合并汉灵帝朝郎中张钧的两条人物记录，校定他在 184 年四月去世。女性人物可使用夫人、皇后、太后、大乔、小乔等稳定通称。辅助工具默认保护已有文件，`--force` 用于重建指定的开发资料库，运行库在游戏启动时迁移。

## 武将标签

武将标签是规范化关系数据，不再存储在 `officers.tags` 文本列中：

- `officer_tag_definitions` 定义标签 ID、分类、中英文显示名和排序。
- `officer_tag_aliases` 保存旧标签到规范标签的映射，用于历史数据迁移与资料编辑。
- `officer_tags` 保存武将与规范标签的多对多关系。

标签 ID 使用稳定 ASCII 命名，例如 `role:general`、`affiliation:shu_han`、`source:ctk_import`、`batch:expansion_003`、`basis:history`。性别不是标签，继续由 `officers.gender` 表示。

## HistoricalCatalog trait

```rust
pub trait HistoricalCatalog:
    CityCatalog<Error = HistoryDbError>
    + OfficerCatalog<Error = HistoryDbError>
{
    fn scenarios(&self) -> Result<Vec<HistoricalScenario>, HistoryDbError>;
    fn selectable_factions(&self, scenario_id: &str) -> Result<Vec<Faction>, HistoryDbError>;
    fn build_game(&self, scenario_id: &str, player_faction_id: &str) -> Result<GameState, HistoryDbError>;
    fn technology_catalog(&self) -> Result<TechnologyCatalog, HistoryDbError>;
    fn life_events_until(&self, year: i32, month: u8) -> Result<Vec<LifeEvent>, HistoryDbError>;
}
```

这个 trait 是 game 层对历史数据的唯一接口。`SqliteHistoricalCatalog` 是 SQLite 实现，而测试可以使用 mock 实现。

## 生命事件（LifeEvent）

生命事件驱动武将在时间线上的登场、效忠、移动和死亡：

```rust
pub enum LifeEventKind {
    Appear,            // 武将登场或暂离后返回
    ServeFaction,      // 加入势力
    MoveToCity,        // 移动到城池
    BecomeUnavailable, // 变得不可用
    Die,               // 死亡
}
```

生命事件在每月结算末尾应用（`apply_due_life_events`），已应用的事件 ID 记入 `GameState.applied_event_ids` 防止重复。

战役中的登场履历可加入新人物，也可让暂离名册的人物复出。人物已在任、在野或幼年时，登场履历只登记为已处理，保留其归属、驻地和在途军令。新开剧本按开局年月回放历史履历，生成该剧本的名册和驻地。

战役中的历史调任要求人物已经驻城，起讫城池均由其现属势力控制，且两城均未被围。改仕、在途或执行登用任务等情况会让当期调任跳过，当期照常登记为已处理。成功调任会解除原城太守任命，并将新驻地写入玩家的事件记录。跨势力履历使用归属变更，吴亡等条件达到之后才执行相应的变更。

归附履历可用 `requires_target_city_control` 指定战役条件。到了排期后，事件会继续等待接收势力控制指定城池，触发时用本局的实际年月记入战报。武将已通过其他途径为该势力任事时，履历登记为已处理，保留武将的驻地。黄忠的长沙归附使用此条件。220 年剧本从荆州易手后的名册开局，黄忠已随刘备入蜀并驻梓潼。

## 数据来源与授权

| 来源 | 标记 | 说明 |
|------|------|------|
| CTK 语料 | `characters_of_the_three_kingdoms` / `source:ctk_import` | MIT 许可的人物数据 |
| 人工校订 | `manual_curated` / `source:manual_curated` | 手工验证和补充；`batch:expansion_003` 使用原创短句摘要，不复制外部百科正文 |

不确定的信息通过 `confidence`（High/Medium/Low）和 `notes` 字段标注。

## 必要表

```
cities, factions, officers, officer_external_ids,
officer_tag_definitions, officer_tag_aliases, officer_tags,
officer_relationships, roads, scenarios,
scenario_faction_states, scenario_city_states,
officer_life_events, scenario_diplomacy,
technologies, technology_prerequisites, technology_effects
```
