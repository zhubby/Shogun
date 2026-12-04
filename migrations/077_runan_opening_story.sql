INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('runan_refuge', '汝南安民', 'bo_cai');

INSERT INTO dynamic_event_templates
 (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
  target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('runan_refuge', 'Economy', 'Positive', 'Important', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '汝南安民', '{city}城外聚起了一批求粮借宿的人家',
  '里正说，近村几家愿收留来人，但各户手头的口粮撑不过月底。守军也来报，雨水泡坏了仓门旁的木栅。{officer}请你决定先支粮安顿人家，还是先修仓门，再按户筹粮。《后汉书·皇甫嵩传》记载波才和彭脱参加颍川、汝南一带的黄巾战事。汝南仓门和安置流民的情节为本局虚构。'),
 ('runan_refuge_register', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '借粮上册', '{city}的里正送来各户借粮的名册',
  '领过粮的人家已有落脚处。几户住得远，下次领粮仍要往返多时。里正请从仓中另拨一批粮，备作近村日后就地发放的赈济物资。也可以先留一份副册，供下次核点户口。此为本局虚构见闻。'),
 ('runan_gate_watch', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '仓门换值', '{city}修好仓门，守卒请军府核定换值办法',
  '守卒查看新换的木栅，交来一份各班交割仓钥的草册。军府可以付给书吏工钱，将换值和点验办法编成练兵简册，也可以先按草册试行。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('runan_refuge', 'runan_refuge', 1),
       ('runan_refuge_register', 'runan_refuge', 2),
       ('runan_gate_watch', 'runan_refuge', 2);

INSERT INTO scenario_story_openings (scenario_id, faction_id, city_id, template_id)
VALUES ('ad180', 'yellow_turban', 'runan', 'runan_refuge');

INSERT INTO dynamic_event_choices
 (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('runan_refuge', 'settle', '拨粮安置来户',
  '粮 −180，人口 +240，治安 +4。一个月后核对借粮名册。', 0, 1,
  '{city}拨出 180 粮，由近村分接来户。各村登记 240 名新住民，治安提高 4。'),
 ('runan_refuge', 'repair', '修仓门并整备守卒',
  '建材 −120，城防 +8，训练 +3。两个月后检查换值。', 0, 2,
  '{city}拨出 120 建材换去朽木，守卒趁验修合练。城防提高 8，训练提高 3。'),
 ('runan_refuge', 'count', '先清点来户和存粮',
  '治安 +1，本次故事结束。', 1, 3,
  '里正登记来户的人数与住处，仓吏核对存粮，免去各里重复报领。治安提高 1。'),
 ('runan_refuge_register', 'reserve', '给近村备下赈济物资',
  '粮 −140，赈济物资 1 份入库。须有库容且未被围城。', 0, 1,
  '{city}拨出 140 粮，同现存布衣一并封装，在府库备下一份赈济物资。'),
 ('runan_refuge_register', 'copy', '各里留一份副册',
  '治安 +2，本次故事结束。', 1, 2,
  '里正各领一份借粮册。搬家和分户的人家以后也可就近补记，治安提高 2。'),
 ('runan_gate_watch', 'manual', '将换值草册誊成军中简册',
  '金 −70，练兵简册 1 份入库。须有库容且未被围城。', 0, 1,
  '{city}支出 70 金，请书吏誊写点仓和交割仓钥的办法，收入一份练兵简册。'),
 ('runan_gate_watch', 'practice', '按草册先试行一轮换值',
  '训练 +2，本次故事结束。', 1, 2,
  '各班守卒按草册交割仓钥，漏点的几笔当场补录。训练提高 2。');

INSERT INTO dynamic_event_choice_requirements
 (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES ('runan_refuge', 'settle', 'CityFood', 180, 1),
       ('runan_refuge', 'repair', 'CityMaterials', 120, 1),
       ('runan_refuge_register', 'reserve', 'CityFood', 140, 1),
       ('runan_gate_watch', 'manual', 'CityGold', 70, 1);

INSERT INTO dynamic_event_choice_effects
 (template_id, choice_id, effect_kind, amount, sort_order)
VALUES ('runan_refuge', 'settle', 'CityFood', -180, 1),
       ('runan_refuge', 'settle', 'CityPopulation', 240, 2),
       ('runan_refuge', 'settle', 'CityOrder', 4, 3),
       ('runan_refuge', 'repair', 'CityMaterials', -120, 1),
       ('runan_refuge', 'repair', 'CityDefense', 8, 2),
       ('runan_refuge', 'repair', 'CityTraining', 3, 3),
       ('runan_refuge', 'count', 'CityOrder', 1, 1),
       ('runan_refuge_register', 'reserve', 'CityFood', -140, 1),
       ('runan_refuge_register', 'copy', 'CityOrder', 2, 1),
       ('runan_gate_watch', 'manual', 'CityGold', -70, 1),
       ('runan_gate_watch', 'practice', 'CityTraining', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('runan_refuge', 'settle', 'runan_refuge_register', 1),
       ('runan_refuge', 'repair', 'runan_gate_watch', 2);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('runan_refuge_register', 'reserve', 'relief-supplies', 0, 1),
       ('runan_gate_watch', 'manual', 'drill-manual', 0, 1);
