INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('wuzhang_wu_river', '沔口备舟', NULL);

INSERT INTO dynamic_event_templates
    (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
     target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('wuzhang_wu_river', 'Military', 'Positive', 'Important', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '沔口备舟', '{city}请先整舟师或修固渡口',
  '春水未涨，{city}收到两份文书。水军请拨金清点船具，让新旧船队一起操练。津吏则请拨建材加固系船桩和靠岸的木道。军府可选一项先办，也可先勘验渡头。《三国志·吴主传》记载，234 年五月，孙权遣陆逊、诸葛瑾等屯江夏、沔口，另亲自率军围合肥新城。这里的准备和分支是本局虚构见闻。'),
 ('wuzhang_wu_fleet', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '舟师交册', '{city}水军交回合练记录',
  '船队合练结束，几艘新船的号令和靠泊安排已记在册上。书吏提出将交接办法和各队总结誊成抄本，交给以后轮换的将领。军府也可以再练一次交接，或把现有册子直接交还各营。此为本局虚构见闻。'),
 ('wuzhang_wu_wharf', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '渡头验工', '{city}津吏验看修缮后的渡口',
  '工匠带津吏验过修好的木道和系船桩。余下的常用备件可以装箱收入府库，给后来修缮时使用。也可把余料当场用在渡头，或只记下今后的检修日期。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('wuzhang_wu_river', 'wuzhang_wu_river', 1),
       ('wuzhang_wu_fleet', 'wuzhang_wu_river', 2),
       ('wuzhang_wu_wharf', 'wuzhang_wu_river', 2);

INSERT INTO scenario_story_openings (scenario_id, faction_id, city_id, template_id)
VALUES ('ad234', 'sun_quan', 'jiangxia', 'wuzhang_wu_river');

INSERT INTO scenario_officer_postings (scenario_id, officer_id, faction_id, source_city_id, city_id)
VALUES ('ad234', 'zhuge_jin', 'sun_quan', 'jianye', 'jiangxia'),
       ('ad234', 'pan_zhang', 'sun_quan', 'wu', 'jiangxia');

UPDATE scenario_city_states
SET governor_id = 'zhuge_jin'
WHERE scenario_id = 'ad234' AND city_id = 'jiangxia' AND faction_id = 'sun_quan'
  AND governor_id IS NULL;

INSERT INTO dynamic_event_choices
    (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('wuzhang_wu_river', 'fleet', '点验船具，召集舟师合练',
  '金 −150，训练 +6。一个月后核对合练记录。', 0, 1,
  '{city}拨 150 金清点船具，各队完成第一次合练，训练提高 6。各营约好下月交回记录。'),
 ('wuzhang_wu_river', 'wharf', '修整木道与系船桩',
  '建材 −160，城防 +8。两个月后验工。', 0, 2,
  '{city}支出 160 建材，修整渡头的木道和系船桩，城防提高 8。津吏约两个月后验工。'),
 ('wuzhang_wu_river', 'inspect', '先勘验渡头',
  '治安 +1，本次故事结束。', 1, 3,
  '津吏点验渡头，将松动的系船桩记入检修册。商旅按核过的泊位渡江，治安提高 1。'),
 ('wuzhang_wu_fleet', 'copy', '誊写兵法抄本',
  '建材 −120，兵法抄本 1 件入库。须有库容且未被围城。', 0, 1,
  '军府拨 120 建材制简，书吏将各队合练的经验誊成一份兵法抄本，收入{city}府库。'),
 ('wuzhang_wu_fleet', 'drill', '再练一轮交接',
  '粮 −160，训练 +8。', 0, 2,
  '舟师领 160 粮作口粮，依会练记录重新练过队伍交接，训练提高 8。'),
 ('wuzhang_wu_fleet', 'return', '把记录交还各营',
  '训练 +2，本次故事结束。', 1, 3,
  '书吏将核过的记录交还各营，轮换的军士照册查验，训练提高 2。'),
 ('wuzhang_wu_wharf', 'tools', '采买一箱备件入库',
  '金 −90，工料箱 1 件入库。须有库容且未被围城。', 0, 1,
  '{city}拨 90 金向工匠采买备件，将一件工料箱收入府库。'),
 ('wuzhang_wu_wharf', 'repair', '接着加固岸边木道',
  '建材 −140，城防 +10。', 0, 2,
  '工匠领 140 建材继续加固岸边的木道，城防提高 10。'),
 ('wuzhang_wu_wharf', 'record', '定下检修日期',
  '城防 +2，本次故事结束。', 1, 3,
  '津吏按损耗程度对渡头各处排定检修日期，城防提高 2。');

INSERT INTO dynamic_event_choice_requirements
    (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES
 ('wuzhang_wu_river', 'fleet', 'CityGold', 150, 1),
 ('wuzhang_wu_river', 'wharf', 'CityMaterials', 160, 1),
 ('wuzhang_wu_fleet', 'copy', 'CityMaterials', 120, 1),
 ('wuzhang_wu_fleet', 'drill', 'CityFood', 160, 1),
 ('wuzhang_wu_wharf', 'tools', 'CityGold', 90, 1),
 ('wuzhang_wu_wharf', 'repair', 'CityMaterials', 140, 1);

INSERT INTO dynamic_event_choice_effects
    (template_id, choice_id, effect_kind, amount, sort_order)
VALUES
 ('wuzhang_wu_river', 'fleet', 'CityGold', -150, 1),
 ('wuzhang_wu_river', 'fleet', 'CityTraining', 6, 2),
 ('wuzhang_wu_river', 'wharf', 'CityMaterials', -160, 1),
 ('wuzhang_wu_river', 'wharf', 'CityDefense', 8, 2),
 ('wuzhang_wu_river', 'inspect', 'CityOrder', 1, 1),
 ('wuzhang_wu_fleet', 'copy', 'CityMaterials', -120, 1),
 ('wuzhang_wu_fleet', 'drill', 'CityFood', -160, 1),
 ('wuzhang_wu_fleet', 'drill', 'CityTraining', 8, 2),
 ('wuzhang_wu_fleet', 'return', 'CityTraining', 2, 1),
 ('wuzhang_wu_wharf', 'tools', 'CityGold', -90, 1),
 ('wuzhang_wu_wharf', 'repair', 'CityMaterials', -140, 1),
 ('wuzhang_wu_wharf', 'repair', 'CityDefense', 10, 2),
 ('wuzhang_wu_wharf', 'record', 'CityDefense', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('wuzhang_wu_river', 'fleet', 'wuzhang_wu_fleet', 1),
       ('wuzhang_wu_river', 'wharf', 'wuzhang_wu_wharf', 2);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('wuzhang_wu_fleet', 'copy', 'strategy-notes', 1);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('wuzhang_wu_wharf', 'tools', 'tool-crate', 0, 1);
