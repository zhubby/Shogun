INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('puyang_xing_lake_fields', '濮阳兴·塘田试作', 'puyang_xing');

INSERT INTO dynamic_event_templates
 (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
  target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('puyang_xing_lake_fields', 'Economy', 'Positive', 'Important', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '塘田试作', '{city}收到湖田试作呈报',
  '工匠请在{city}郊外试筑短堤，引浅水灌田。种田人担心误了农时，要求先定口粮和轮值。{officer}请军府决定先试种一片，还是先修旧闸、量水位。《三国志·濮阳兴传》载，濮阳兴支持在丹阳开辟湖田，役费沉重，百姓怨苦。这里的地点、方案和结果为本局虚构。'),
 ('puyang_xing_trial_yield', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '试田交簿', '{city}的试田已有水程和用粮记录',
  '试田引进了水，邻近几户也记下了浸田日期。{officer}把用工、口粮和开闸时辰记在一册，请军府决定是否另誊一份农事抄本。此为本局虚构见闻。'),
 ('puyang_xing_gate_inspection', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '验看旧闸', '{city}工匠交回修闸后的测水记录',
  '旧闸试过两次。下游领水时，上游只需添一根水尺便能看清落差。工匠还备了一箱闸板销钉和木楔，{officer}请军府决定是否买下，以备日后换修。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('puyang_xing_lake_fields', 'puyang_xing_lake_fields', 1),
       ('puyang_xing_trial_yield', 'puyang_xing_lake_fields', 2),
       ('puyang_xing_gate_inspection', 'puyang_xing_lake_fields', 2);

INSERT INTO dynamic_event_choices
 (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('puyang_xing_lake_fields', 'trial', '拨粮轮值，先试种一片',
  '粮 −200，农业 +7。一个月后交试田簿。', 0, 1,
  '{city}拨出 200 粮作轮值口粮，错开农忙筑堤引水，农业提高 7。{officer}定于下月收取试田记录。'),
 ('puyang_xing_lake_fields', 'gate', '拨建材修闸，先量水位',
  '建材 −180，农业 +4，治安 +2。两个月后验闸。', 0, 2,
  '{city}拨出 180 建材更换旧闸朽木，田户仍照原班次取水。农业提高 4，治安提高 2。工匠两个月后交验。'),
 ('puyang_xing_lake_fields', 'survey', '只量现有沟塘，暂缓役工',
  '治安 +1，本次故事结束。', 1, 3,
  '{officer}请津吏先画下现有水路，免去当季役工，农户可以按原期耕作。治安提高 1。'),
 ('puyang_xing_trial_yield', 'manual', '将试田簿誊成农事抄本',
  '金 −90，农事抄本 1 件入库。须有库容且未被围城。', 0, 1,
  '军府拨 90 金，将轮值、口粮和引水方法誊成农事抄本，收入{city}府库。'),
 ('puyang_xing_trial_yield', 'share', '将开闸时辰告知沿塘农户',
  '农业 +2，本次故事结束。', 1, 2,
  '{officer}把开闸时辰交各里传阅，沿塘农户可依次取水，农业提高 2。'),
 ('puyang_xing_gate_inspection', 'tools', '采买一箱修闸备件',
  '金 −80，工料箱 1 件入库。须有库容且未被围城。', 0, 1,
  '{city}付给工匠 80 金，将木楔和销钉装箱收入府库，留待下次修闸。'),
 ('puyang_xing_gate_inspection', 'record', '将测水结果抄给各里',
  '治安 +2，本次故事结束。', 1, 2,
  '各里凭水尺记录分配取水先后，遇到水少时也有旧册可查，治安提高 2。');

INSERT INTO dynamic_event_choice_requirements
 (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES
 ('puyang_xing_lake_fields', 'trial', 'CityFood', 200, 1),
 ('puyang_xing_lake_fields', 'gate', 'CityMaterials', 180, 1),
 ('puyang_xing_trial_yield', 'manual', 'CityGold', 90, 1),
 ('puyang_xing_gate_inspection', 'tools', 'CityGold', 80, 1);

INSERT INTO dynamic_event_choice_effects
 (template_id, choice_id, effect_kind, amount, sort_order)
VALUES
 ('puyang_xing_lake_fields', 'trial', 'CityFood', -200, 1),
 ('puyang_xing_lake_fields', 'trial', 'CityAgriculture', 7, 2),
 ('puyang_xing_lake_fields', 'gate', 'CityMaterials', -180, 1),
 ('puyang_xing_lake_fields', 'gate', 'CityAgriculture', 4, 2),
 ('puyang_xing_lake_fields', 'gate', 'CityOrder', 2, 3),
 ('puyang_xing_lake_fields', 'survey', 'CityOrder', 1, 1),
 ('puyang_xing_trial_yield', 'manual', 'CityGold', -90, 1),
 ('puyang_xing_trial_yield', 'share', 'CityAgriculture', 2, 1),
 ('puyang_xing_gate_inspection', 'tools', 'CityGold', -80, 1),
 ('puyang_xing_gate_inspection', 'record', 'CityOrder', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('puyang_xing_lake_fields', 'trial', 'puyang_xing_trial_yield', 1),
       ('puyang_xing_lake_fields', 'gate', 'puyang_xing_gate_inspection', 2);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('puyang_xing_trial_yield', 'manual', 'farming-manual', 1);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('puyang_xing_gate_inspection', 'tools', 'tool-crate', 0, 1);
