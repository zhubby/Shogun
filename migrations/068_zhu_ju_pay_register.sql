INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('zhu_ju_pay_register', '朱据·军饷对簿', 'zhu_ju');

INSERT INTO dynamic_event_templates
 (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
  target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('zhu_ju_pay_register', 'Military', 'Positive', 'Important', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '军饷对簿', '{city}有一营的领饷账目对不上',
  '库簿记着钱已付讫，营中几伍却说尚未领到。{officer}请军府决定逐伍核对回执，还是先拨口粮维持操练，再清点未领的人数。《三国志·朱据传》载朱据部曲的钱被冒领，朱据一度受冤。此处账目与处理办法为本局虚构。'),
 ('zhu_ju_verified_receipts', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '回执勘合', '{city}查明同一笔领饷被登了两次',
  '两份回执的印记相同，库吏核定了实领数。{officer}请军府决定将这次核账的办法编入政务簿，或先用手边的副册核下一批军饷。此为本局虚构见闻。'),
 ('zhu_ju_drill_returns', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '合练交册', '{city}交回先前欠饷各伍的操练记录',
  '各伍领粮后按原期参加合练，伍长也把补发册送回军府。{officer}请军府决定是否将点名、交接和合练规程誊成简册，供新入营的军士使用。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('zhu_ju_pay_register', 'zhu_ju_pay_register', 1),
       ('zhu_ju_verified_receipts', 'zhu_ju_pay_register', 2),
       ('zhu_ju_drill_returns', 'zhu_ju_pay_register', 2);

INSERT INTO dynamic_event_choices
 (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('zhu_ju_pay_register', 'audit', '召库吏核对各伍回执',
  '金 −80，治安 +3。一个月后查验回执。', 0, 1,
  '{city}拨出 80 金，召库吏与伍长面核每笔回执。军府公布核验次序，治安提高 3。'),
 ('zhu_ju_pay_register', 'rations', '先拨口粮稳住操练',
  '粮 −160，训练 +5。两个月后交回操练册。', 0, 2,
  '军府给当值各伍拨粮 160。口粮备齐后各伍按原期合练，训练提高 5。'),
 ('zhu_ju_pay_register', 'seal', '封存回执，逐项记疑',
  '治安 +1，本次故事结束。', 1, 3,
  '{officer}让库吏封存有争议的回执，将已查实的领饷记录照常发还各营。治安提高 1。'),
 ('zhu_ju_verified_receipts', 'ledger', '编成政务簿，留给库吏',
  '建材 −90，政务簿 1 件入库。须有库容且未被围城。', 0, 1,
  '{city}拨出 90 建材制简，将查验印记和回执的办法编成政务簿入库。'),
 ('zhu_ju_verified_receipts', 'share', '用副册核验下次发饷',
  '治安 +2，本次故事结束。', 1, 2,
  '库吏分存已核过的副册，下次发饷按副册销账。治安提高 2。'),
 ('zhu_ju_drill_returns', 'manual', '誊写新兵合练简册',
  '金 −75，练兵简册 1 份入库。须有库容且未被围城。', 0, 1,
  '{city}支出 75 金请书吏誊写点名、交接和合练规程，收入一份练兵简册。'),
 ('zhu_ju_drill_returns', 'debrief', '向各伍传阅合练记录',
  '训练 +2，本次故事结束。', 1, 2,
  '{officer}将合练的遗漏记在营门簿上，伍长照册讲解，训练提高 2。');

INSERT INTO dynamic_event_choice_requirements
 (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES
 ('zhu_ju_pay_register', 'audit', 'CityGold', 80, 1),
 ('zhu_ju_pay_register', 'rations', 'CityFood', 160, 1),
 ('zhu_ju_verified_receipts', 'ledger', 'CityMaterials', 90, 1),
 ('zhu_ju_drill_returns', 'manual', 'CityGold', 75, 1);

INSERT INTO dynamic_event_choice_effects
 (template_id, choice_id, effect_kind, amount, sort_order)
VALUES
 ('zhu_ju_pay_register', 'audit', 'CityGold', -80, 1),
 ('zhu_ju_pay_register', 'audit', 'CityOrder', 3, 2),
 ('zhu_ju_pay_register', 'rations', 'CityFood', -160, 1),
 ('zhu_ju_pay_register', 'rations', 'CityTraining', 5, 2),
 ('zhu_ju_pay_register', 'seal', 'CityOrder', 1, 1),
 ('zhu_ju_verified_receipts', 'ledger', 'CityMaterials', -90, 1),
 ('zhu_ju_verified_receipts', 'share', 'CityOrder', 2, 1),
 ('zhu_ju_drill_returns', 'manual', 'CityGold', -75, 1),
 ('zhu_ju_drill_returns', 'debrief', 'CityTraining', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('zhu_ju_pay_register', 'audit', 'zhu_ju_verified_receipts', 1),
       ('zhu_ju_pay_register', 'rations', 'zhu_ju_drill_returns', 2);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('zhu_ju_verified_receipts', 'ledger', 'administrative-ledger', 1);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('zhu_ju_drill_returns', 'manual', 'drill-manual', 0, 1);
