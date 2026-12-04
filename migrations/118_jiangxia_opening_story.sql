INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('jiangxia_wharf', '江夏渡市', 'zhuge_liang');

INSERT INTO dynamic_event_templates
 (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
  target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('jiangxia_wharf', 'Economy', 'Positive', 'Important', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '江夏渡市', '{city}渡头的粮商求购仓粮，守军请先修仓栈',
  '江上粮船泊在渡头，粮商愿用现钱买一批仓粮。守卒说，栈板连日受潮，想趁粮仍在仓里时先把装卸台修好。{officer}把粮仓账目摆上案头，请你决定先筹饷还是先备粮。建安十三年，刘备与刘琦会合，并遣诸葛亮赴江东。渡市筹备为本局虚构见闻。'),
 ('jiangxia_wharf_accounts', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '渡市对簿', '{city}仓吏与粮商交清了首批粮款',
  '粮商拿回交割木牍，仓吏才发现两边记的斗数不同。逐袋重秤后，误记的一笔已经划去。仓吏请把验粮、收钱和签押的办法编入政务簿，供日后太守交接使用。此为本局虚构见闻。'),
 ('jiangxia_wharf_reserve', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '渡头储粮', '{city}仓栈修毕，粮商愿立券备粮',
  '新铺的栈板撑过了第一船货。粮商还缺木料修整船舱，愿收下军府仓里的余料，立下粮券，等军府需要时再从船仓发粮。守卒也可照旧从城仓领粮，只求各仓交割写明白。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('jiangxia_wharf', 'jiangxia_wharf', 1),
       ('jiangxia_wharf_accounts', 'jiangxia_wharf', 2),
       ('jiangxia_wharf_reserve', 'jiangxia_wharf', 2);

INSERT INTO scenario_story_openings (scenario_id, faction_id, city_id, template_id)
VALUES ('ad208', 'liu_bei', 'jiangxia', 'jiangxia_wharf');

INSERT INTO dynamic_event_choices
 (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('jiangxia_wharf', 'sell', '卖出仓粮周转军饷',
  '粮 −600，金 +240。一个月后与粮商对簿。', 0, 1,
  '{city}交出 600 粮，收得 240 金。粮商收好木牍，约下月同仓吏核对收支。'),
 ('jiangxia_wharf', 'repair', '留下仓粮，拨木料修仓栈',
  '建材 −160，城防 +8。两个月后商议备粮。', 0, 2,
  '{city}划拨 160 建材修整仓栈和围栏，城防提高 8。仓吏约两个月后验工，再议水路备粮。'),
 ('jiangxia_wharf', 'hold', '维持原有收支',
  '保留现有库存，本次故事结束。', 1, 3,
  '仓吏记下粮商的报价，守卒照旧看护粮仓，军府本月按原定账目支用。'),
 ('jiangxia_wharf_accounts', 'ledger', '编订政务簿',
  '金 −110，政务簿 1 件入库。交给现任太守装备后，每月库金额外 +16。须有库容且未被围城。', 0, 1,
  '{city}拨 110 金，请书吏把验粮、收钱和交接规程编成政务簿，收入府库。可在内政中任命太守，再以府库军令为其装备。'),
 ('jiangxia_wharf_accounts', 'file', '把交割手续告知粮商',
  '治安 +2，本次故事结束。', 1, 2,
  '仓吏当着往来商户说明每笔粮款的交割手续，交易争执减少，治安提高 2。'),
 ('jiangxia_wharf_reserve', 'voucher', '交付木料，收存粮券',
  '建材 −240，粮券 1 张入库。可通过府库军令兑换 800 粮。须有库容且未被围城。', 0, 1,
  '{city}交付 240 建材，府库收下一张粮券。军府需要用粮时，可下令凭券从船仓支取 800 粮。'),
 ('jiangxia_wharf_reserve', 'file', '重新核对各仓封签',
  '治安 +2，本次故事结束。', 1, 2,
  '守卒为各仓重挂封签，邻里清楚了粮仓移交的手续，治安提高 2。');

INSERT INTO dynamic_event_choice_requirements
 (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES ('jiangxia_wharf', 'sell', 'CityFood', 600, 1),
       ('jiangxia_wharf', 'repair', 'CityMaterials', 160, 1),
       ('jiangxia_wharf_accounts', 'ledger', 'CityGold', 110, 1),
       ('jiangxia_wharf_reserve', 'voucher', 'CityMaterials', 240, 1);

INSERT INTO dynamic_event_choice_effects
 (template_id, choice_id, effect_kind, amount, sort_order)
VALUES ('jiangxia_wharf', 'sell', 'CityFood', -600, 1),
       ('jiangxia_wharf', 'sell', 'CityGold', 240, 2),
       ('jiangxia_wharf', 'repair', 'CityMaterials', -160, 1),
       ('jiangxia_wharf', 'repair', 'CityDefense', 8, 2),
       ('jiangxia_wharf_accounts', 'ledger', 'CityGold', -110, 1),
       ('jiangxia_wharf_accounts', 'file', 'CityOrder', 2, 1),
       ('jiangxia_wharf_reserve', 'voucher', 'CityMaterials', -240, 1),
       ('jiangxia_wharf_reserve', 'file', 'CityOrder', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('jiangxia_wharf', 'sell', 'jiangxia_wharf_accounts', 1),
       ('jiangxia_wharf', 'repair', 'jiangxia_wharf_reserve', 2);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('jiangxia_wharf_reserve', 'voucher', 'grain-voucher', 0, 1);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('jiangxia_wharf_accounts', 'ledger', 'administrative-ledger', 1);
