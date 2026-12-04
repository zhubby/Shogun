# 测试策略

项目使用集成测试为主，放在 `tests/` 目录下。

## 测试套件

| 测试文件 | 覆盖范围 | 命令 |
|----------|----------|------|
| `gameplay.rs` | 游戏规则、AI、存档、命令系统 | `cargo test --test gameplay` |
| `diplomacy.rs` | 外交与军令共用预算、太学筹款、条约包含签约月、续约、到期提醒、估值边界、待发读档与资源容量 | `cargo test --test diplomacy --locked -j 1` |
| `events.rs` | 事件共享预算、六类预储物资、奖励容量、围城交付、默认到期、失城取消、读档单次消耗与终局冻结 | `cargo test --test events --locked -j 1` |
| `stories.rs` | 十三条故事的全部 90 个选项、实际跨月、人物约束、前后篇、府库奖励、失城与离场中止、容量预留、资料库迁移和战役读档 | `cargo test --test stories --locked -j 1` |
| `save_recovery.rs` | 主档/备份恢复、故障写入、清单重建、版本拒绝、坏档可见、删除隔离与独立界面案例 | `cargo test --test save_recovery --locked -j 1` |
| `items.rs` | 物资购置与使用、库存、围城限制、AI、库存读档 | `cargo test --test items` |
| `stock_sales.rs` | 六类物资和八类器具出售、半价守恒、事件预留、售款预算、围城/失城/缺货重检、随身器具保护、AI 和保存恢复 | `cargo test --test stock_sales --locked -j 1` |
| `stock_transport.rs` | 十二类货物同队运输、事件预留、月末重检、双队库位竞争、满库等待、失守回退、人员交接、三阶段读档和 AI | `cargo test --test stock_transport --locked -j 1` |
| `equipment.rs` | 器具购置、换装守恒、能力恢复、战斗、太守收支与伤兵恢复、调任、AI、器具读档 | `cargo test --test equipment -j 1` |
| `officer_study.rs` | 五项研修、成本与行动预留、真实开发收益、上限与器具叠加、月末重检、在途及死亡保留、待发/完成读档、终局和 AI | `cargo test --test officer_study --locked -j 1` |
| `retreat.rs` | 主动撤军、行动预留、兵员与余粮守恒、攻城与友军先占入库、自动退回、失守回退、在途读档、AI 残部撤回与后方增援 | `cargo test --test retreat -j 1` |
| `ai_strategy.rs` | 军职与俸禄、非法人事报告、前线调配、安民、受限征募与增援、太守交接、在野登用、协同出征 | `cargo test --test ai_strategy -j 1` |
| `manpower.rs` | 补员人口守恒、伤兵计入上限、常备编制、旧超额驻军、围城预估 | `cargo test --test manpower -j 1` |
| `facilities.rs` | 零库金拆除、建材回收、共享月末预估、释放槽位、兵员守恒、围城与归属校验、跨槽存档、AI 财政重整 | `cargo test --test facilities -j 1` |
| `personnel.rs` | 地方人才、生育、有效势力继承、在途及在野死亡、编制交接、兵粮守恒、占用释放、后续履历不复活 | `cargo test --test personnel -j 1` |
| `logistics.rs` | 调任、运输守恒、失守撤回、在途存档、AI 后勤 | `cargo test --test logistics` |
| `campaign.rs` | 各势力开局指令、道路连通、两年推进、十年战争、远征增援、持续征兵守城、终局与读档 | `cargo test --test campaign` |
| `conquest.rs` | 完整 70 城正常开局的脚本玩家统一、月末军令与跨年人事、途中读档、终局冻结及最后一月重放（耗时回归，默认忽略） | `cargo test --test conquest -j 1 -- --ignored --nocapture` |
| `history_db.rs` | SQLite 迁移、数据完整性、外键、新局年代边界、幼年与分年登场、日期来源编辑与日期标记序列化 | `cargo test --test history_db` |
| `map_boundaries.rs` | 地图边界资产验证 | `cargo test --test map_boundaries` |
| `installation.rs` | 共用清单暂存、仓库外启动、成品立绘及地形保留、制作资料排除、已有目录保护、包内翻译和缺失字体报错 | `cargo test --test installation --locked -j 1` |
| `readiness.rs` | 逐个检查现有剧本可选开局的首批军令、实际首月结算及完整状态存读档 | `cargo test --test readiness --locked -j 1` |
| `history_builder_cli.rs` | 显式建库路径、已有文件保护、受控覆盖、帮助与参数校验 | `cargo test --test history_builder_cli --locked -j 1` |

## 测试原则

- **行为命名** — 测试名描述行为而非实现，如 `cannot_attack_non_adjacent_city`
- **回归覆盖** — bug 修复必须有回归测试
- **规则变更** — 规则修改必须更新相关测试
- **数据完整性** — 数据库测试检查外键、索引、数量、来源

全图征服回归使用历史目录中的 220 年曹操开局，保留所有城池、开局资源、人员与对手规则 AI。脚本通过公开玩家接口授官、登用、征募、训练、调动和出征。它断言 600 月内统一全部城池，并将月末前、途中和终局存档写入 `target/conquest-saves` 下的版本子目录。

## gameplay 测试覆盖

- 命令验证（每城一令、每武将一行动）
- 战斗结算（兵种克制、城防加成）
- 外交（停战、宣战约束）
- 科技研究（前置条件、完成触发）
- 存档与读档（版本检查、多槽位）
- AI 决策（规则 AI 的基本行为）
- 生命事件（登场、死亡、效忠）

## history_db 测试覆盖

- 基线建库（迁移执行）
- 外键完整性
- 索引存在性
- 来源化人物数量
- 无占位符数据
- 性别/生平/外部 ID/关系检查
- 剧本构建
- 各剧本的中文背景、新局传递与存档往返
- 太守引用
- 生命事件幂等性
- 已故、未出生及未成年人物的开局状态，后期人物成年登场与读档
- 无生年人物改仕不重置年龄，过早自定义履历延后到出生后
- 日期推算标记、未知日期、编辑校验与序列化
- 分阶段出场与早期刘备财政余量、南中在野人才登场幂等和读档
- 从 017 升级保留人工能力编辑，不改变已保存的旧战役班底
- 104 个选择分支均有独立后续、占位符有效，迁移 021 保留数值规则、自订文本、人物与旧待决策存档

安装自检在不创建窗口、不访问用户数据库和存档的条件下，逐个开局构建并提交合法军令，加载中文资源、格式化全部 923 条消息。另验证旧英文偏好自动回到中文、保存规范化为中文、程序未嵌入英文资源及背景不回退英文。自检不替代实际月度结算、图形界面实测或全图通关回归。开发建库工具必须指定输出路径，已有文件只有显式 `--force` 才可替换；测试始终使用临时目录。

运行资源选择的单元测试位于 `core::runtime_asset_manifest::tests`，验证必需资源缺失/为空/类型错误、可选素材回退、路径越界、大小写重复、版本拒绝、源目标重叠、已有输出不覆盖和源文件保留。安装集成测试从无关目录调用真实程序暂存，再检查不含制作原件、全部成品立绘与运行地形保留、暂存报告与自检报告一致；最终发行包另做逐文件 SHA-256 核对和实机抽查。链接拒绝另有 Unix 回归，Windows 本机不计为已运行该项。

小势力十年诊断可运行 `cargo test --test conquest diagnose_small_faction_campaigns -j 1 -- --ignored --nocapture`，生成状态只写入 `target/small-faction-*.json`。该诊断记录胜败，不要求四方均获胜；完整地图通关回归可单独运行 `cargo test --test conquest full_map_player_unifies_against_rule_ai_and_resumes_terminal_save -j 1 -- --ignored --nocapture`，后者要求实际统一并检查最后一月重放。

年代资料手动审查可运行 `cargo test --test history_db diagnose_catalog_chronology -j 1 -- --ignored --nocapture`。报告写入 `target/catalog-chronology-audit.json`，列出各剧本的年代冲突与原始缺失生年；它用于定位资料问题，不替代具名人物的来源核对。

Windows 监视器故障回归位于 `vendor/winit/src/platform_impl/windows/monitor.rs`，使用无效的零句柄稳定验证查询失败，并覆盖保留几何信息、实时信息优先、句柄身份及枚举过滤。根项目测试不自动运行依赖包测试，需另执行：

```powershell
cargo test --manifest-path vendor/winit/Cargo.toml --locked -j 1 --lib platform_impl::windows::monitor::tests
```

Windows 打包流水线在构建前执行这组回归。它不需要更改真实显示器配置；实际显示恢复和游戏存读档仍要在发行版检查。

另有需要 Windows 桌面与图形设备的交换链回归，默认忽略，须单独执行：

```powershell
cargo test --locked -j 1 --lib core::render_lifecycle::tests::minimized_window_releases_targets_and_resumes_presentation -- --ignored --test-threads=1 --nocapture
```

该测试只创建独立的 640×400 测试窗口与相机，不读写玩家资料。它连续两次最小化与恢复，确认窗口实际到达零尺寸、失去相机的旧视图确实出现，并断言这些视图在交换链重建前已释放，恢复后继续绘制。修复前会复现 `ResizeBuffers` 的 `0x887A0001` 和 `Invalid surface`；此测试通过后仍需从最终发行包检查中文菜单、读档及保存。

## CI 检查清单

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
