-- Additive event inventory rules. These are fictional local incidents, not
-- claims that a named historical governor personally took these actions.
CREATE TABLE dynamic_event_choice_items (
    template_id TEXT NOT NULL,
    choice_id TEXT NOT NULL,
    item_id TEXT NOT NULL CHECK (item_id IN (
        'medicine', 'drill-manual', 'grain-voucher', 'tool-crate',
        'relief-supplies', 'silk-gift'
    )),
    required_count INTEGER NOT NULL DEFAULT 0 CHECK (required_count BETWEEN 0 AND 9),
    change_amount INTEGER NOT NULL CHECK (change_amount BETWEEN -9 AND 9),
    PRIMARY KEY (template_id, choice_id, item_id),
    FOREIGN KEY (template_id, choice_id)
        REFERENCES dynamic_event_choices(template_id, choice_id) ON DELETE CASCADE
);

INSERT INTO dynamic_event_choices
(template_id, choice_id, label, description, is_default, sort_order)
VALUES
('famine', 'reserve_grain', '兑付储粮', '消耗本城粮券 1 份，粮食 +800，治安 +4；立即生效，不另占城市军令。', 0, 3),
('epidemic', 'reserve_medicine', '分发储药', '消耗本城伤药 1 份与 40 粮，人口 -300，治安 +5；立即生效。', 0, 3),
('flood', 'reserve_tools', '动用工料抢修', '消耗本城工料箱 1 份，农业 -2，治安 +3；立即生效。', 0, 3),
('bandits', 'reserve_relief', '赈济受扰乡里', '消耗本城赈济物资 1 份，治安 +10；立即生效。', 0, 3),
('youth_drill', 'reserve_manual', '分授练兵简册', '消耗本城练兵简册 1 份，训练 +12，治安 +2；不增加兵员，立即生效。', 0, 3),
('officer_feud', 'reserve_silk', '赐帛释怨', '消耗本城绢帛 1 份，训练 +4，治安 +3；立即生效。', 0, 3),
('bandits', 'ignore', '收缩巡防', '不花资源，治安 -12，商业 -5，人口 -150；到期默认执行。', 1, 4),
('veterans_return', 'home', '慰问返乡', '不花资源，人口 +100，治安 +1；到期默认执行。', 1, 3);

-- A mandatory default must remain executable in a bankrupt city.
UPDATE dynamic_event_choices SET is_default = 0
WHERE template_id = 'bandits' AND choice_id = 'appease';
UPDATE dynamic_event_choices SET is_default = 0
WHERE template_id = 'veterans_return' AND choice_id = 'pension';

INSERT INTO dynamic_event_choice_items
(template_id, choice_id, item_id, required_count, change_amount)
VALUES
('famine', 'reserve_grain', 'grain-voucher', 1, -1),
('epidemic', 'reserve_medicine', 'medicine', 1, -1),
('flood', 'reserve_tools', 'tool-crate', 1, -1),
('bandits', 'reserve_relief', 'relief-supplies', 1, -1),
('youth_drill', 'reserve_manual', 'drill-manual', 1, -1),
('officer_feud', 'reserve_silk', 'silk-gift', 1, -1);

INSERT INTO dynamic_event_choice_requirements
(template_id, choice_id, requirement_kind, amount, sort_order)
VALUES ('epidemic', 'reserve_medicine', 'CityFood', 40, 1);

INSERT INTO dynamic_event_choice_effects
(template_id, choice_id, effect_kind, amount, sort_order)
VALUES
('famine', 'reserve_grain', 'CityFood', 800, 1),
('famine', 'reserve_grain', 'CityOrder', 4, 2),
('epidemic', 'reserve_medicine', 'CityFood', -40, 1),
('epidemic', 'reserve_medicine', 'CityPopulation', -300, 2),
('epidemic', 'reserve_medicine', 'CityOrder', 5, 3),
('flood', 'reserve_tools', 'CityAgriculture', -2, 1),
('flood', 'reserve_tools', 'CityOrder', 3, 2),
('bandits', 'reserve_relief', 'CityOrder', 10, 1),
('youth_drill', 'reserve_manual', 'CityTraining', 12, 1),
('youth_drill', 'reserve_manual', 'CityOrder', 2, 2),
('officer_feud', 'reserve_silk', 'CityTraining', 4, 1),
('officer_feud', 'reserve_silk', 'CityOrder', 3, 2),
('bandits', 'ignore', 'CityOrder', -12, 1),
('bandits', 'ignore', 'CityCommerce', -5, 2),
('bandits', 'ignore', 'CityPopulation', -150, 3),
('veterans_return', 'home', 'CityPopulation', 100, 1),
('veterans_return', 'home', 'CityOrder', 1, 2);

INSERT INTO dynamic_event_templates
(id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
 target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
('supply_cooperative', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity',
 8, 24, 2, 1, '商队合筹', '{city} 商队邀约合筹',
 '{governor}收到本城商队的合筹邀约：预订一批工料或赈济物资，商路通畅时送入府库，留作急用。也可谢绝邀约，保留现钱。此为本局地方见闻，不对应特定史实。'),
('veteran_school', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity',
 8, 24, 2, 1, '老兵传习', '{city} 老兵愿传授军中经验',
 '几名退伍老兵向{governor}请示，愿请书贾将行伍经验抄录送来，或接受绢帛酬谢，向驻军当面讲授。抄录成册便于日后使用，当面讲授则立即改善训练。此为本局地方见闻，不指定真实历史人物的经历。');

INSERT INTO dynamic_event_conditions
(template_id, condition_kind, min_value, max_value, sort_order)
VALUES
('supply_cooperative', 'CityCommerceAtLeast', 150, NULL, 1),
('supply_cooperative', 'CityOrderAtLeast', 50, NULL, 2),
('veteran_school', 'CityTroopsAtLeast', 1200, NULL, 1),
('veteran_school', 'CityTrainingAtMost', NULL, 75, 2),
('veteran_school', 'CityOrderAtLeast', 55, NULL, 3);

INSERT INTO dynamic_event_choices
(template_id, choice_id, label, description, is_default, sort_order)
VALUES
('supply_cooperative', 'tools', '订造工料', '支付本城可用库金 120，工料箱 +1；立即入库，须有库存余量且未被围城。', 0, 1),
('supply_cooperative', 'relief', '预备赈济', '支付本城可用库金 120，赈济物资 +1；立即入库，须有库存余量且未被围城。', 0, 2),
('supply_cooperative', 'pass', '暂不订货', '不支付资源，也不获得物资；到期默认执行。', 1, 3),
('veteran_school', 'copy', '出资抄录', '支付本城可用库金 100，练兵简册 +1；立即入库，须有库存余量且未被围城。', 0, 1),
('veteran_school', 'reward', '赐帛传习', '消耗本城绢帛 1 份，训练 +8、治安 +3；立即生效，不增加兵员。', 0, 2),
('veteran_school', 'listen', '随营讲述', '不花资源，训练 +2；到期默认执行。', 1, 3);

INSERT INTO dynamic_event_choice_requirements
(template_id, choice_id, requirement_kind, amount, sort_order)
VALUES
('supply_cooperative', 'tools', 'CityGold', 120, 1),
('supply_cooperative', 'relief', 'CityGold', 120, 1),
('veteran_school', 'copy', 'CityGold', 100, 1);

INSERT INTO dynamic_event_choice_items
(template_id, choice_id, item_id, required_count, change_amount)
VALUES
('supply_cooperative', 'tools', 'tool-crate', 0, 1),
('supply_cooperative', 'relief', 'relief-supplies', 0, 1),
('veteran_school', 'copy', 'drill-manual', 0, 1),
('veteran_school', 'reward', 'silk-gift', 1, -1);

INSERT INTO dynamic_event_choice_effects
(template_id, choice_id, effect_kind, amount, sort_order)
VALUES
('supply_cooperative', 'tools', 'CityGold', -120, 1),
('supply_cooperative', 'relief', 'CityGold', -120, 1),
('supply_cooperative', 'pass', 'CityGold', 0, 1),
('veteran_school', 'copy', 'CityGold', -100, 1),
('veteran_school', 'reward', 'CityTraining', 8, 1),
('veteran_school', 'reward', 'CityOrder', 3, 2),
('veteran_school', 'listen', 'CityTraining', 2, 1);
