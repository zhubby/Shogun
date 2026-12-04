# Summary

[简介](./introduction.md)

# 设计总览

- [架构概览](./architecture/overview.md)
- [分层设计](./architecture/layering.md)
- [模块地图](./architecture/module-map.md)

# 领域模型 (game)

- [核心状态：GameState](./domain/game-state.md)
- [命令系统](./domain/command-system.md)
- [城池与设施](./domain/cities.md)
- [武将与官职](./domain/officers.md)
- [府库物资](./domain/items.md)
- [事件与地方见闻](./domain/events.md)
- [调任与运输](./domain/logistics.md)
- [科技树](./domain/technology.md)
- [外交系统](./domain/diplomacy.md)
- [战斗与行军](./domain/combat.md)

# 数据层

- [历史资料库](./data/history-db.md)
- [剧本与场景](./data/scenarios.md)
- [存档系统](./data/save-system.md)
- [地图边界](./data/map-boundaries.md)

# UI 与引擎层 (core)

- [Bevy 集成](./core/bevy-integration.md)
- [屏幕流程](./core/screen-flow.md)
- [HUD 与面板](./core/hud-panels.md)
- [剧本与开局指引](./core/campaign-guide.md)
- [中文文本](./core/i18n.md)
- [设置与音频](./core/settings-audio.md)

# AI 系统

- [AI 接口设计](./ai/ai-interface.md)
- [规则 AI](./ai/rule-based-ai.md)

# 构建与发布

- [开发环境](./build/dev-setup.md)
- [测试策略](./build/testing.md)
- [可玩流程验证](./build/playability.md)
- [跨平台打包](./build/packaging.md)
