# 存档系统

存档系统（`src/game/save.rs`）负责将 `GameState` 序列化到磁盘，支持多槽位和版本管理。

## SaveManager

```rust
pub struct SaveManager {
    base_dir: PathBuf,
}
```

默认存档目录为系统用户数据目录下的 `saves-v15`。Windows 上对应 `%LOCALAPPDATA%\Shogun\data\saves-v15`。测试和工具可以用 `SaveManager::new()` 指定目录。

## 存档流程

```
save_slot(slot_id, display_name, &game_state)
  ├─ validate_slot_id()         检查 ID 合法性
  ├─ 创建 slots 目录
  ├─ 序列化 GameState 为 JSON
  ├─ 同目录临时文件完整写入并 sync_all
  ├─ 将上一份有效主档同步写入 {slot_id}.json.bak
  ├─ rename 临时文件替换 slots/{slot_id}.json
  └─ 原子更新派生清单 manifest.json；清单失败单独提示
```

## 自动存档

自动存档使用同一套 JSON envelope 和 `SaveSlotMeta`，但固定写入 `autosave/latest.json`：

```
save_autosave(&game_state)
  ├─ 创建 autosave 目录
  ├─ 序列化 GameState 为 JSON
  ├─ 保留上一份有效档为 autosave/latest.json.bak
  └─ 同目录临时写入、同步并替换 autosave/latest.json
```

自动存档使用独立槽位。读档界面通过 `autosave_entry()` 显示自动档状态，用 `load_autosave_with_recovery()` 加载。

## 写入与恢复

手动档和自动档都保留上一份有效备份。新文件先在同目录完整写入并同步，备份也单独同步，再以 rename 替换主档，避免直接截断原文件。已损坏的主档不会覆盖已有好备份；不同版本的主档拒绝被当前构建覆盖。写入错误清理本次临时文件并返回明确错误。文件同步与备份减少中断损失，不等于保证所有硬件断电情形都能保留最新一次保存。

`load_slot_with_recovery()` 和 `load_autosave_with_recovery()` 优先读取主档，主档丢失或损坏时尝试同版本备份。界面显示实际读取的年月、回合和恢复原因。主档版本不同会直接报错，玩家可以手动选择同版本备份。读取失败时文件和当前战局会保留。

`list_entries()` 联合派生清单与实际槽位文件查找存档，清单丢失、损坏或陈旧时仍能发现主档、仅存备份及无法解析的文件；后者显示槽位 ID 和错误。临时文件不参与发现，手动删除会移除主档与备份，陈旧清单不能复活已删槽位。清单更新失败发生在主档已经提交之后时，保存返回成功并附带独立警告。

读取手动槽位后，保存面板跟随该槽位及名称。读档失败时仍可向先前选定的槽位保存。

武将本局的五项研修累计值保存在 `Officer.study_bonus`。读档后，待发研修军令在月末执行一次。已完成的成果随调任、器具换装和人物离场保留。

## 元数据

每个存档槽位有一个 `SaveSlotMeta`：

```rust
pub struct SaveSlotMeta {
    pub slot_id: String,
    pub display_name: String,
    pub scenario_id: String,
    pub scenario_name: String,
    pub scenario_era_name: String,
    pub player_faction_id: String,
    pub turn: u32,
    pub year: i32,
    pub month: u8,
    pub saved_at_unix: u64,
}
```

元数据独立于完整存档存储，使得 `list_slots()` 可以快速列出所有存档而不需要反序列化完整的 `GameState`。

## 版本管理

```rust
pub const SAVE_VERSION: u32 = 15;
```

`SaveManager` 先检查文件的版本号，再读取元数据和战役状态。手动档、自动档及备份均要求第 15 版。战役会记录开局已发生和月度推进中已处理的登场、转仕事件。

读档时从现有资料库读取静态科技目录。本机资料库缺失或不可用时，程序在内存中构建 SQLite 目录以恢复科技规则。

外交预算预留从已有待发军令和外交条款实时计算，不新增存档字段，也不提前扣除库存。读档后恢复相同可用余额，月末只执行一次交付。条约截止回合继续为包含式，已有截止值保留；新签或续签时按包含签约月的期限计算。末月提醒随事件记录保存，下一月失效清理后不重复通知。

待处理事件保存触发时的选项和库存条件。库存只在选项成功结算时改变一次。默认项到期时无法执行，事件会注明原因并取消。

调动军令和行军队伍以物资和器具编号分别保存数量。队伍同时记录是否在等待交付。待发库存预留由军令推导，在途及满库等待时整批货物继续随队保存。

## 设计决策

| 决策 | 理由 |
|------|------|
| JSON 格式 | 人类可读、调试友好、serde 直接支持 |
| 多槽位 | 策略游戏通常需要并行多局 |
| manifest 分离 | 快速列表，不需要加载完整存档 |
| 自动存档独立于 manifest | 自动档只保留最新一份，不挤占玩家手动槽位 |
| Unix 时间戳 | 排序简单，无时区问题 |
