INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('wang_ping_pass_rotation', '王平·山口换防', 'wang_ping');

INSERT INTO dynamic_event_templates
    (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
     target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('wang_ping_pass_rotation', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '山口换防', '{city}的守军请定换防办法',
  '{city}外的两个山口共用一支接防队。上一班人撤下来时，接防队却在另一条路上等候，直到天黑才交接完毕。{officer}建议先给各哨拨口粮合练换防，或修通受雨水冲坏的岗道。《三国志·王平传》载王平守汉中时主张先据兴势。这里的换防经过为本局虚构。'),
 ('wang_ping_watch_muster', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '验点接防', '{city}两哨按新排次序换防',
  '各哨照新排的次序交接，山口在天黑前便换完了守军。其中一哨带的是面旧旗，远处的军士分不清它是接防旗还是平日的营旗。{officer}建议另制一面军旗，往后调队时专作集结用。此为本局虚构见闻。'),
 ('wang_ping_pass_works', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '踏查岗道', '{city}守军试走修好的岗道',
  '新铺的石阶排开了路上的积水，两哨都能按时替换。木匠在工棚里还攒了一箱斧楔、销钉和短木。{officer}请军府决定是否将它们收入府库，留作下一次修缮的备件。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('wang_ping_pass_rotation', 'wang_ping_pass_rotation', 1),
       ('wang_ping_watch_muster', 'wang_ping_pass_rotation', 2),
       ('wang_ping_pass_works', 'wang_ping_pass_rotation', 2);

INSERT INTO dynamic_event_choices
    (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('wang_ping_pass_rotation', 'muster', '拨粮合练换防',
  '粮 −160，训练 +6。一个月后验点接防。', 0, 1,
  '{city}拨粮 160，供两哨军士错时赴山口合练，训练提高 6。{officer}约定下月验点接防。'),
 ('wang_ping_pass_rotation', 'works', '拨料修通岗道',
  '建材 −160，城防 +8。两个月后踏查岗道。', 0, 2,
  '{city}拨出 160 建材，修补冲坏的路面，增设石阶和护栏，城防提高 8。守军约定两个月后踏查。'),
 ('wang_ping_pass_rotation', 'inspect', '先核对各哨换防时辰',
  '治安 +1，本次故事结束。', 1, 3,
  '{officer}派人核对各哨时辰，令领班军士当面交接。夜间巡守照点接续，治安提高 1。'),
 ('wang_ping_watch_muster', 'banner', '制一面接防用的军旗',
  '建材 −100，军旗 1 件入库。须有库容且未被围城。', 0, 1,
  '军府拨 100 建材制旗。{officer}令各哨认过旗样，书吏将一面军旗收入{city}府库。'),
 ('wang_ping_watch_muster', 'drill', '再练一次黄昏接防',
  '粮 −120，训练 +7。', 0, 2,
  '接防队领了 120 粮，在黄昏重新练过集合和交接，训练提高 7。'),
 ('wang_ping_watch_muster', 'record', '将换防次序交各哨轮用',
  '训练 +2，本次故事结束。', 1, 3,
  '{officer}请军士照这次验点的次序交接。各哨领回排班条，训练提高 2。'),
 ('wang_ping_pass_works', 'tools', '买下备件收入府库',
  '金 −70，工料箱 1 件入库。须有库容且未被围城。', 0, 1,
  '{city}付给木匠 70 金，将装好备件的一箱工料收入府库。'),
 ('wang_ping_pass_works', 'brace', '把余料用来加固阶边护栏',
  '建材 −120，城防 +8。', 0, 2,
  '军府拨 120 建材，工匠用余料加固石阶边的护栏，城防提高 8。'),
 ('wang_ping_pass_works', 'log', '把巡查日期记入簿册',
  '城防 +2，本次故事结束。', 1, 3,
  '守军将石阶和护栏的检修日期记入巡查簿，城防提高 2。');

INSERT INTO dynamic_event_choice_requirements
    (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES
 ('wang_ping_pass_rotation', 'muster', 'CityFood', 160, 1),
 ('wang_ping_pass_rotation', 'works', 'CityMaterials', 160, 1),
 ('wang_ping_watch_muster', 'banner', 'CityMaterials', 100, 1),
 ('wang_ping_watch_muster', 'drill', 'CityFood', 120, 1),
 ('wang_ping_pass_works', 'tools', 'CityGold', 70, 1),
 ('wang_ping_pass_works', 'brace', 'CityMaterials', 120, 1);

INSERT INTO dynamic_event_choice_effects
    (template_id, choice_id, effect_kind, amount, sort_order)
VALUES
 ('wang_ping_pass_rotation', 'muster', 'CityFood', -160, 1),
 ('wang_ping_pass_rotation', 'muster', 'CityTraining', 6, 2),
 ('wang_ping_pass_rotation', 'works', 'CityMaterials', -160, 1),
 ('wang_ping_pass_rotation', 'works', 'CityDefense', 8, 2),
 ('wang_ping_pass_rotation', 'inspect', 'CityOrder', 1, 1),
 ('wang_ping_watch_muster', 'banner', 'CityMaterials', -100, 1),
 ('wang_ping_watch_muster', 'drill', 'CityFood', -120, 1),
 ('wang_ping_watch_muster', 'drill', 'CityTraining', 7, 2),
 ('wang_ping_watch_muster', 'record', 'CityTraining', 2, 1),
 ('wang_ping_pass_works', 'tools', 'CityGold', -70, 1),
 ('wang_ping_pass_works', 'brace', 'CityMaterials', -120, 1),
 ('wang_ping_pass_works', 'brace', 'CityDefense', 8, 2),
 ('wang_ping_pass_works', 'log', 'CityDefense', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('wang_ping_pass_rotation', 'muster', 'wang_ping_watch_muster', 1),
       ('wang_ping_pass_rotation', 'works', 'wang_ping_pass_works', 2);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('wang_ping_watch_muster', 'banner', 'command-banner', 1);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('wang_ping_pass_works', 'tools', 'tool-crate', 0, 1);
