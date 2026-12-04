# AI 接口设计

`AiDecisionRequest.sortie_offers` 提供由当前完整领域状态生成的迎击候选与 `SortieForecast`，包含主将、目标部队、兵种、兵力、耗粮和双方伤亡。该字段有 serde 默认值，旧请求仍可反序列化。规则 AI 仅使用可行动武将的候选，在击退目标或敌损至少为己损 1.5 倍、且预计自身损失不超过全城可战兵四分之一时出击。执行时仍由统一军令校验处理目标变化、停战与资源变化。

AI 系统通过 trait 抽象，支持规则 AI、mock 测试和未来可能的 LLM AI 实现。

## AiProvider trait

```rust
pub trait AiProvider {
    fn decide(&self, request: AiDecisionRequest) -> AiDecisionResponse;
}
```

## 请求/响应

```rust
pub struct AiDecisionRequest {
    pub turn: u32,
    pub year: i32,
    pub month: u8,
    pub faction_id: FactionId,
    pub cities: Vec<City>,
    pub officers: Vec<Officer>,
    pub roads: Vec<Road>,
    pub army_movements: Vec<ArmyMovement>,
    pub diplomacy: Vec<DiplomaticRelation>,
    pub city_monthly_projections: BTreeMap<CityId, CityMonthlyProjection>,
    pub city_items: BTreeMap<CityId, BTreeMap<ItemKind, u32>>,
    pub city_equipment: BTreeMap<CityId, BTreeMap<EquipmentKind, u32>>,
    pub ruler_id: Option<OfficerId>,
    pub busy_officer_ids: BTreeSet<OfficerId>,
    pub recruitment_target_ids: BTreeSet<OfficerId>,
    pub sortie_offers: Vec<AiSortieOffer>,
}

pub struct AiDecisionResponse {
    pub commands: Vec<Command>,
    pub diagnostics: Vec<String>,
    pub official_appointments: Vec<AiOfficialAppointment>,
    pub officer_recruitments: Vec<AiOfficerRecruitment>,
}

pub struct AiOfficialAppointment {
    pub officer_id: OfficerId,
    pub office_id: OfficialPostId,
}

pub struct AiOfficerRecruitment {
    pub city_id: CityId,
    pub recruiter_officer_id: OfficerId,
    pub target_officer_id: OfficerId,
}
```

## 设计决策

| 决策 | 理由 |
|------|------|
| 请求/响应模式 | AI 不直接操纵 GameState，返回军令与任官意向，由领域接口验证执行 |
| 完整状态快照 | AI 收到所有城池/武将数据，不受"战争迷雾"限制 |
| 诊断字段 | AI 可以返回决策理由，便于调试 |
| 命令仍需验证 | AI 返回的命令要通过与玩家相同的 `validate_command()` |
| `AiDecisionRequest::from_state()` | 从 GameState 提取 AI 需要的数据切片 |

`official_appointments` 缺省为空，旧 JSON 响应可继续读取。任官与玩家现有的臣僚任命使用同一个 `appoint_official_post` 接口，不额外消耗城市军令；俸禄、官阶统兵上限、唯一官职和忠诚变化均遵守既有规则。只能任命该 AI 势力的在任武将，非法任官会写入返回战报和已保存的月度战报，不静默忽略。

任官在城市军令结算前处理。规则 AI 的当月军令仍按收到请求时的实际官阶编制，下月才根据新官阶扩大编制；这避免单独检查决策军令时依赖尚未执行的任官。

`officer_recruitments` 也缺省为空，经与玩家相同的 `start_officer_recruitment` 验证后启动。寻访者会被占用，不能再执行本月军令；重复目标、敌将、非在野目标等非法请求会在返回及保存的月度战报中明确报告。请求中的 `recruitment_target_ids` 防止重复发起已有任务。

`city_monthly_projections` 保存本势力各城的实际月度预估，包含设施、官职、俸禄、科技、器具和围城效果，由 `from_state` 调用同一领域经济函数取得。旧 JSON 缺少此字段时默认为空，沿用原有经济选择；该快照只用于规划，不直接改变资源。

## MockAiProvider

测试用的 mock 实现，接受预定义的 JSON 响应：

```rust
pub struct MockAiProvider {
    pub scripted: BTreeMap<FactionId, String>,  // faction → JSON
}
```

## 调用时机

1. 每月结算开始 → `begin_ai_research()` — AI 选择研究目标
2. `finish_turn()` → 为每个 AI 势力调用 `decide()` → 收集命令
3. AI 命令与玩家命令一起交给 `resolve_command_batch()`

<!-- TODO: 补充 AI 可见性设计（是否应该模拟信息不对称） -->
