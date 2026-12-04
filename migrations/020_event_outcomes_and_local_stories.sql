-- Additive narrative snapshots. Choice outcomes describe fictional campaign
-- incidents and are copied into saves when an event is created and resolved.
ALTER TABLE dynamic_event_choices ADD COLUMN outcome_text TEXT NOT NULL DEFAULT '';

UPDATE dynamic_event_choices SET outcome_text = CASE template_id || ':' || choice_id
    WHEN 'supply_cooperative:tools' THEN '{city}的商队将工料交入府库，{governor}逐箱验收。匠人领到的是预订工料，后续抢修仍须由你另作安排。'
    WHEN 'supply_cooperative:relief' THEN '赈济物资在{city}封存备急，{governor}把领用名册交给仓吏。尚未发生赈济，也没有预先消耗这份储备。'
    WHEN 'supply_cooperative:pass' THEN '{governor}婉谢了商队。{city}保留现钱，商人也带走了尚未成交的货物。'
    WHEN 'veteran_school:copy' THEN '书贾将老兵口述抄成练兵简册，交入{city}府库。{governor}叮嘱妥为收存；将来分授操练时才消耗简册。'
    WHEN 'veteran_school:reward' THEN '老兵领帛后亲授驻军。{city}军士依次演练，值日吏记下了训练与治安的改善；此次传习没有增加兵员。'
    WHEN 'veteran_school:listen' THEN '老兵在{city}营中讲述守夜与行军的经验。军士记住了几条要领，训练略有改善，府库并未付出酬金。'
    WHEN 'famine:reserve_grain' THEN '{city}仓吏兑付粮券，将储粮纳入可支用粮额。{governor}按户登记，饥民知道后续赈济有了着落。'
    WHEN 'epidemic:reserve_medicine' THEN '{city}医吏分发储药，仍有百姓未能救回。{governor}公布药粮去向，街坊因救治安排稍得安定。'
    WHEN 'flood:reserve_tools' THEN '{city}匠人携工料连夜堵口。农田仍有损失，决口却没有继续扩大，{governor}向受灾乡里说明了修复结果。'
    WHEN 'bandits:reserve_relief' THEN '赈济物资送到{city}受扰乡里。{governor}先安置流离百姓，村落渐定；这次处置没有凭空增加驻军。'
    WHEN 'youth_drill:reserve_manual' THEN '{city}将练兵简册分授各队，军士依章操演。训练与治安改善，原有兵员人数不变。'
    WHEN 'officer_feud:reserve_silk' THEN '{governor}在{city}营中赐帛释怨，重新说明诸部功次。争执暂息，各队回营合练。'
    ELSE outcome_text END;

INSERT INTO dynamic_event_templates
(id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
 target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
('winter_clothing', 'Military', 'Negative', 'Info', 'Player', 'PlayerCity',
 7, 36, 2, 1, '军属缝衣', '{city} 军属商议冬衣',
 '岁寒将至，{governor}收到军属递来的名册：有人愿连夜缝补军衣，也有人因家中缺粮无法赴工。可以出资配帛供给营中，先以储备赈济军属，或由各户互助，暂缓一部分操练。此为本局虚构地方见闻，不对应特定史实。'),
('public_accounts', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity',
 7, 24, 2, 1, '府前核账', '{city} 商户请核公账',
 '{city}商户对市租与仓储记账提出疑问。{governor}召集书吏，既可拨钱核对旧簿、整顿流程，也可先开议听取意见，或维持旧例。账册如何处理，商户与城中百姓都会留意。此为本局虚构地方见闻，不把随机结果写作历史人物的真实政绩。');

INSERT INTO dynamic_event_conditions
(template_id, condition_kind, min_value, max_value, sort_order)
VALUES
('winter_clothing', 'MonthRange', 11, 12, 1),
('winter_clothing', 'CityTroopsAtLeast', 3000, NULL, 2),
('winter_clothing', 'CityPopulationAtLeast', 50000, NULL, 3),
('public_accounts', 'CityCommerceAtLeast', 120, NULL, 1),
('public_accounts', 'CityOrderAtMost', NULL, 75, 2),
('public_accounts', 'CityPopulationAtLeast', 50000, NULL, 3);

INSERT INTO dynamic_event_choices
(template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
('winter_clothing', 'cloth', '出资配帛', '消耗本城可用金 120、绢帛 1 份，训练 +4、治安 +5；立即生效，不增加兵员。', 0, 1,
 '{city}军属领到布帛与工钱，分队缝补冬衣。{governor}核过名册，将成衣发给营中；军士得以照常操练，军属也有了交代。'),
('winter_clothing', 'relief', '先济军属', '消耗本城赈济物资 1 份，治安 +8；立即生效，训练与兵员不变。', 0, 2,
 '{city}先把赈济物资分给家计艰难的军属。{governor}没有另增训练安排，街坊却因家中得助而渐渐安定。'),
('winter_clothing', 'mutual', '分户互助', '不花府库资源，治安 +1、训练 -2；暂缓部分操练以腾出缝补时间，到期默认执行。', 1, 3,
 '{city}各户互借针线、轮流缝补，府库保留了钱粮。{governor}准许营中减训几日，暂以训练进度换取家计安稳。'),
('public_accounts', 'audit', '拨钱核账', '消耗本城可用金 80，商业 +4、治安 +6；立即生效。', 0, 1,
 '{governor}让书吏当众核对{city}旧簿，厘清租额与仓单。商户照新流程登记，商业与治安都有改善；这笔核账经费已经支出。'),
('public_accounts', 'hearing', '先听众议', '不花府库资源，治安 +2、商业 -1；暂缓部分市务，先收集商户意见。', 0, 2,
 '{city}商户依次陈述，书吏逐条记下疑问。{governor}尚未拨钱全面核账，市务稍缓，但百姓知道自己的意见已经入册。'),
('public_accounts', 'custom', '暂循旧例', '不花资源，城池数值不变；到期默认执行。', 1, 3,
 '{governor}决定让{city}暂按旧例办理。商户带走各自凭据，府库未支出经费，核账之议也没有带来数值改善。');

INSERT INTO dynamic_event_choice_requirements
(template_id, choice_id, requirement_kind, amount, sort_order)
VALUES ('winter_clothing', 'cloth', 'CityGold', 120, 1),
       ('public_accounts', 'audit', 'CityGold', 80, 1);
INSERT INTO dynamic_event_choice_items
(template_id, choice_id, item_id, required_count, change_amount)
VALUES ('winter_clothing', 'cloth', 'silk-gift', 1, -1),
       ('winter_clothing', 'relief', 'relief-supplies', 1, -1);
INSERT INTO dynamic_event_choice_effects
(template_id, choice_id, effect_kind, amount, sort_order)
VALUES
('winter_clothing', 'cloth', 'CityGold', -120, 1),
('winter_clothing', 'cloth', 'CityTraining', 4, 2),
('winter_clothing', 'cloth', 'CityOrder', 5, 3),
('winter_clothing', 'relief', 'CityOrder', 8, 1),
('winter_clothing', 'mutual', 'CityOrder', 1, 1),
('winter_clothing', 'mutual', 'CityTraining', -2, 2),
('public_accounts', 'audit', 'CityGold', -80, 1),
('public_accounts', 'audit', 'CityCommerce', 4, 2),
('public_accounts', 'audit', 'CityOrder', 6, 3),
('public_accounts', 'hearing', 'CityOrder', 2, 1),
('public_accounts', 'hearing', 'CityCommerce', -1, 2),
('public_accounts', 'custom', 'CityGold', 0, 1);
