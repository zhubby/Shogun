INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('yingchuan_recommendations', '乡评初议', 'chen_qun');

INSERT INTO dynamic_event_templates
 (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
  target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('yingchuan_recommendations', 'PublicOrder', 'Positive', 'Important', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '乡评初议', '{city}收到两封评语相左的荐书',
  '两封荐书说的是同一个人。一封说他治过乡里积欠，另一封说他只替亲族理过账。{officer}请郡府问明旧事。若先派吏员访查，可以尽早查清郡内荐书。若先开放空驿、供给口粮，远道来陈述的人也能赶上议事。《三国志·陈群传》记载，曹丕即魏王位后，陈群制定九品官人法。颍川的荐书争议为本局虚构见闻。'),
 ('yingchuan_recommendations_review', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '荐书复核', '{city}吏员带回两次访查的笔录',
  '吏员从两乡带回旧册。积欠当年确已清理，曾经参与的人却比荐书记的多。{officer}请在复核簿上补齐姓名。郡府可出资备一枚礼贤佩玉，交给往后出门访贤的人佩戴，也可先公示校订后的名册。此为本局虚构见闻。'),
 ('yingchuan_recommendations_lodging', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '驿舍留储', '{city}驿舍接待过远乡来客，开始清点余粮',
  '两个月里，远乡的来客先后住进驿舍。议事结束后，驿吏清点剩下的粮袋，请再配些干粮和冬衣收入府库。来日城中有乡里受困，可以从这份储备拨给。也可以只留下接待与查验旅人的章程。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('yingchuan_recommendations', 'yingchuan_recommendations', 1),
       ('yingchuan_recommendations_review', 'yingchuan_recommendations', 2),
       ('yingchuan_recommendations_lodging', 'yingchuan_recommendations', 2);

INSERT INTO scenario_story_openings (scenario_id, faction_id, city_id, template_id)
VALUES ('ad220', 'cao_cao', 'yingchuan', 'yingchuan_recommendations');

INSERT INTO dynamic_event_choices
 (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('yingchuan_recommendations', 'investigate', '拨费访查乡里',
  '金 −90，治安 +4。一个月后复核荐书。', 0, 1,
  '{city}拨 90 金供吏员往返两乡，郡府当众记录荐书中的争议，治安提高 4。下个月将复核访查结果。'),
 ('yingchuan_recommendations', 'open_lodging', '开放驿舍，拨粮接待来客',
  '粮 −240，商业 +6。两个月后清点驿舍储备。', 0, 2,
  '{city}拨 240 粮供驿舍接待来客。城门外的食肆重新开张，商业提高 6。驿吏约两个月后清点余粮。'),
 ('yingchuan_recommendations', 'file', '记下争议，按原定次序议事',
  '保留现有库存，本次故事结束。', 1, 3,
  '郡吏将两封荐书并存于案，原定的议事照常举行。'),
 ('yingchuan_recommendations_review', 'jade', '请玉工制备礼贤佩玉',
  '金 −130，礼贤佩玉 1 件入库。装备后可提高延揽进度。须有库容且未被围城。', 0, 1,
  '{city}拨 130 金请玉工制备礼贤佩玉，验收后收入府库。可下军令将其交给负责延揽的武将装备。'),
 ('yingchuan_recommendations_review', 'publish', '公示复核名册',
  '治安 +3，本次故事结束。', 1, 2,
  '郡吏补齐姓名，在郡府门前宣读核过的名册。此前未获署名的人可以当场验看，治安提高 3。'),
 ('yingchuan_recommendations_lodging', 'store', '添置物资留作赈济',
  '金 −85，赈济物资 1 份入库。可发府库军令赈济，提高治安。须有库容且未被围城。', 0, 1,
  '{city}用 85 金购置干粮和冬衣，合为一份赈济物资收入府库，待城中有需要时发放。'),
 ('yingchuan_recommendations_lodging', 'record', '抄录驿舍接待章程',
  '治安 +2，本次故事结束。', 1, 2,
  '驿吏把接待章程抄给守门和守驿的人，旅人进城投宿有了准则，治安提高 2。');

INSERT INTO dynamic_event_choice_requirements
 (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES ('yingchuan_recommendations', 'investigate', 'CityGold', 90, 1),
       ('yingchuan_recommendations', 'open_lodging', 'CityFood', 240, 1),
       ('yingchuan_recommendations_review', 'jade', 'CityGold', 130, 1),
       ('yingchuan_recommendations_lodging', 'store', 'CityGold', 85, 1);

INSERT INTO dynamic_event_choice_effects
 (template_id, choice_id, effect_kind, amount, sort_order)
VALUES ('yingchuan_recommendations', 'investigate', 'CityGold', -90, 1),
       ('yingchuan_recommendations', 'investigate', 'CityOrder', 4, 2),
       ('yingchuan_recommendations', 'open_lodging', 'CityFood', -240, 1),
       ('yingchuan_recommendations', 'open_lodging', 'CityCommerce', 6, 2),
       ('yingchuan_recommendations_review', 'jade', 'CityGold', -130, 1),
       ('yingchuan_recommendations_review', 'publish', 'CityOrder', 3, 1),
       ('yingchuan_recommendations_lodging', 'store', 'CityGold', -85, 1),
       ('yingchuan_recommendations_lodging', 'record', 'CityOrder', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('yingchuan_recommendations', 'investigate', 'yingchuan_recommendations_review', 1),
       ('yingchuan_recommendations', 'open_lodging', 'yingchuan_recommendations_lodging', 2);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('yingchuan_recommendations_review', 'jade', 'envoy-jade', 1);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('yingchuan_recommendations_lodging', 'store', 'relief-supplies', 0, 1);
