INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('wuzhang_wei_beiyuan', '北原设守', 'guo_huai');

INSERT INTO dynamic_event_templates
    (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
     target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('wuzhang_wei_beiyuan', 'Military', 'Positive', 'Important', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '北原设守', '{city}守军请先备粮或整修营垒',
  '郭淮向{city}军府递来两份文书。军需吏请从仓中拨粮，趁运粮时演练各哨交接。营吏请备木料，整修通往陇右的道旁营垒。《三国志·郭淮传》记载，234 年诸葛亮出斜谷，郭淮担心蜀军渡渭登原、截断陇道，劝司马懿先据北原，随后奉命进驻。天水是本局安排的关陇守备驻地，军府筹备及其分支均为本局虚构见闻。'),
 ('wuzhang_wei_grain_roll', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '守粮交簿', '{city}各哨交回运粮与换防记录',
  '夜哨卸粮时错领了木牌，接哨的军士核对封签，才找回该交给此哨的粮车。各哨已将更换口令和核对封签的次序记在木牍上，军府可将这份记录编成练兵简册。此为本局虚构见闻。'),
 ('wuzhang_wei_stockade_inspection', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '陇道验垒', '{city}营吏验过道旁修缮的营垒',
  '营吏顺着新挖的排水沟走了一遍，发现雨水会积在西侧木门前。工匠已在草图上标明这处低地和各段木栅的尺寸。军府可把验工草图誊成守城图册，方便日后整修或换将交接。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('wuzhang_wei_beiyuan', 'wuzhang_wei_beiyuan', 1),
       ('wuzhang_wei_grain_roll', 'wuzhang_wei_beiyuan', 2),
       ('wuzhang_wei_stockade_inspection', 'wuzhang_wei_beiyuan', 2);

INSERT INTO scenario_story_openings (scenario_id, faction_id, city_id, template_id)
VALUES ('ad234', 'cao_cao', 'tianshui', 'wuzhang_wei_beiyuan');

UPDATE scenario_city_states
SET governor_id = 'guo_huai'
WHERE scenario_id = 'ad234' AND city_id = 'tianshui' AND faction_id = 'cao_cao'
  AND governor_id IS NULL;

INSERT INTO dynamic_event_choices
    (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('wuzhang_wei_beiyuan', 'grain', '拨出守粮，演练各哨交接',
  '粮 −180，训练 +6。一个月后收取各哨记录。', 0, 1,
  '{city}拨 180 粮送往各哨。军士借运粮时练习交接，训练提高 6，各哨下月交回记录。'),
 ('wuzhang_wei_beiyuan', 'stockade', '拨木料，整修道旁营垒',
  '建材 −180，城防 +8。两个月后验工。', 0, 2,
  '{city}拨 180 建材修整木栅与营墙，城防提高 8，营吏约两个月后回报验工结果。'),
 ('wuzhang_wei_beiyuan', 'survey', '先查访沿路烽哨',
  '治安 +1，本次故事结束。', 1, 3,
  '军府派人查访烽哨、核定沿道巡守的时间，治安提高 1。'),
 ('wuzhang_wei_grain_roll', 'manual', '将换哨记录编成练兵简册',
  '金 −90，练兵简册 1 件入库。须有库容且未被围城。', 0, 1,
  '军府拨 90 金制简誊录。书吏交回一件练兵简册，收入{city}府库，可发给守军习练。'),
 ('wuzhang_wei_grain_roll', 'drill', '依封签和口令再练一次',
  '粮 −150，训练 +8。', 0, 2,
  '各哨领 150 粮作口粮，重新演练收粮、查签与换哨，训练提高 8。'),
 ('wuzhang_wei_grain_roll', 'file', '把交接次序抄给各哨',
  '训练 +2，本次故事结束。', 1, 3,
  '书吏把核过的交接次序抄给各哨，训练提高 2。'),
 ('wuzhang_wei_stockade_inspection', 'plans', '誊绘守城图册',
  '金 −110，守城图册 1 件入库。须有库容且未被围城。', 0, 1,
  '{city}拨 110 金誊绘各段营垒、沟渠与木门的位置，将一件守城图册收入府库。'),
 ('wuzhang_wei_stockade_inspection', 'drain', '加深西门外排水沟',
  '建材 −140，城防 +10。', 0, 2,
  '工匠领 140 建材加深排水沟并加固沟岸，城防提高 10。'),
 ('wuzhang_wei_stockade_inspection', 'mark', '标出每处需巡查的位置',
  '城防 +2，本次故事结束。', 1, 3,
  '营吏把排水沟和木门添进雨后巡查簿，城防提高 2。');

INSERT INTO dynamic_event_choice_requirements
    (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES
 ('wuzhang_wei_beiyuan', 'grain', 'CityFood', 180, 1),
 ('wuzhang_wei_beiyuan', 'stockade', 'CityMaterials', 180, 1),
 ('wuzhang_wei_grain_roll', 'manual', 'CityGold', 90, 1),
 ('wuzhang_wei_grain_roll', 'drill', 'CityFood', 150, 1),
 ('wuzhang_wei_stockade_inspection', 'plans', 'CityGold', 110, 1),
 ('wuzhang_wei_stockade_inspection', 'drain', 'CityMaterials', 140, 1);

INSERT INTO dynamic_event_choice_effects
    (template_id, choice_id, effect_kind, amount, sort_order)
VALUES
 ('wuzhang_wei_beiyuan', 'grain', 'CityFood', -180, 1),
 ('wuzhang_wei_beiyuan', 'grain', 'CityTraining', 6, 2),
 ('wuzhang_wei_beiyuan', 'stockade', 'CityMaterials', -180, 1),
 ('wuzhang_wei_beiyuan', 'stockade', 'CityDefense', 8, 2),
 ('wuzhang_wei_beiyuan', 'survey', 'CityOrder', 1, 1),
 ('wuzhang_wei_grain_roll', 'manual', 'CityGold', -90, 1),
 ('wuzhang_wei_grain_roll', 'drill', 'CityFood', -150, 1),
 ('wuzhang_wei_grain_roll', 'drill', 'CityTraining', 8, 2),
 ('wuzhang_wei_grain_roll', 'file', 'CityTraining', 2, 1),
 ('wuzhang_wei_stockade_inspection', 'plans', 'CityGold', -110, 1),
 ('wuzhang_wei_stockade_inspection', 'drain', 'CityMaterials', -140, 1),
 ('wuzhang_wei_stockade_inspection', 'drain', 'CityDefense', 10, 2),
 ('wuzhang_wei_stockade_inspection', 'mark', 'CityDefense', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('wuzhang_wei_beiyuan', 'grain', 'wuzhang_wei_grain_roll', 1),
       ('wuzhang_wei_beiyuan', 'stockade', 'wuzhang_wei_stockade_inspection', 2);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('wuzhang_wei_grain_roll', 'manual', 'drill-manual', 0, 1);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('wuzhang_wei_stockade_inspection', 'plans', 'defense-plans', 1);
