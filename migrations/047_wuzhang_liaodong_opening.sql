INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('wuzhang_liaodong_crossing', '襄平整备', 'gongsun_yuan');

INSERT INTO dynamic_event_templates
    (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
     target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('wuzhang_liaodong_crossing', 'Economy', 'Positive', 'Important', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '襄平整备', '{city}的市吏与守军各递了一份修缮文书',
  '《三国志·公孙度传》载，233 年，孙权遣张弥、许晏等渡海，欲封公孙渊为燕王。公孙渊杀了来使，将首级送交曹魏。到了本局，{city}郡府收到两份文书。市吏请拨金整修市棚和公秤，以便本地商贩照常交易。守军请拨木料补修城门，免得春泥阻住车辆进出。也可先派人察看两处。郡府的筹备及其分支均为本局虚构见闻。'),
 ('wuzhang_liaodong_market_books', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '市籍复核', '{city}市吏交来开市后的账目',
  '市棚修好后，卖盐、卖马料的人陆续回来。一名车夫拿着两张字样相同的收帖进府，市吏查出是两处摊口重复收了费。书吏请将各摊的税额和收帖样式编入政务簿，供太守日后复核。此为本局虚构见闻。'),
 ('wuzhang_liaodong_gate_inspection', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '城门验修', '{city}守军请验收新修的城门',
  '工匠换下受潮的旧木，试过门闩，又推了两车粮过门槛。门扇开合无碍，但两架运料车的轮子已经磨损。工匠愿把余下的备件配成一箱，交郡府入库备修。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('wuzhang_liaodong_crossing', 'wuzhang_liaodong_crossing', 1),
       ('wuzhang_liaodong_market_books', 'wuzhang_liaodong_crossing', 2),
       ('wuzhang_liaodong_gate_inspection', 'wuzhang_liaodong_crossing', 2);

INSERT INTO scenario_story_openings (scenario_id, faction_id, city_id, template_id)
VALUES ('ad234', 'liaodong', 'xiangping', 'wuzhang_liaodong_crossing');

INSERT INTO dynamic_event_choices
    (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('wuzhang_liaodong_crossing', 'market', '修市棚，校准公秤',
  '金 −100，商业 +12。一个月后复核市籍。', 0, 1,
  '{city}拨 100 金整修市棚并校准公秤，商业提高 12。市吏下月送来开市后的账目。'),
 ('wuzhang_liaodong_crossing', 'gate', '换门闩，修整门道',
  '建材 −140，城防 +10。两个月后验收城门。', 0, 2,
  '{city}拨 140 建材更换城门朽木和门闩，城防提高 10。守军约两个月后请郡府验修。'),
 ('wuzhang_liaodong_crossing', 'survey', '先查访集市和城门',
  '治安 +1，本次故事结束。', 1, 3,
  '郡府派吏员查访两处，登记急修之处并张贴出入时辰。{city}治安提高 1。'),
 ('wuzhang_liaodong_market_books', 'ledger', '将摊税与收帖编成政务簿',
  '建材 −90，政务簿 1 件入库。须有库容且未被围城。', 0, 1,
  '{city}拨 90 建材制简，将摊税、收帖和复核办法编成政务簿，收入府库。'),
 ('wuzhang_liaodong_market_books', 'support', '给进城贩货的车队备口粮',
  '粮 −120，商业 +4，治安 +6。', 0, 2,
  '市吏领 120 粮供应来往车队，商贩得以按期进城。商业提高 4，治安提高 6。'),
 ('wuzhang_liaodong_market_books', 'post', '在集市张贴现行税额',
  '商业 +2，本次故事结束。', 1, 3,
  '市吏把税额与收帖样式挂在市棚外，往来车夫可以据此核对，商业提高 2。'),
 ('wuzhang_liaodong_gate_inspection', 'tools', '买下余料和备件',
  '金 −75，工料箱 1 件入库。须有库容且未被围城。', 0, 1,
  '{city}拨 75 金向工匠采买常用备件，将一箱工料收入府库。'),
 ('wuzhang_liaodong_gate_inspection', 'brace', '加固门轴和门闩底座',
  '建材 −120，城防 +8。', 0, 2,
  '工匠领 120 建材加固门轴和门闩底座，守军复验后接管城门，城防提高 8。'),
 ('wuzhang_liaodong_gate_inspection', 'record', '把磨损处列入巡查簿',
  '城防 +2，本次故事结束。', 1, 3,
  '守军把门槛、销钉等易磨损之处记入巡查簿，城防提高 2。');

INSERT INTO dynamic_event_choice_requirements
    (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES
 ('wuzhang_liaodong_crossing', 'market', 'CityGold', 100, 1),
 ('wuzhang_liaodong_crossing', 'gate', 'CityMaterials', 140, 1),
 ('wuzhang_liaodong_market_books', 'ledger', 'CityMaterials', 90, 1),
 ('wuzhang_liaodong_market_books', 'support', 'CityFood', 120, 1),
 ('wuzhang_liaodong_gate_inspection', 'tools', 'CityGold', 75, 1),
 ('wuzhang_liaodong_gate_inspection', 'brace', 'CityMaterials', 120, 1);

INSERT INTO dynamic_event_choice_effects
    (template_id, choice_id, effect_kind, amount, sort_order)
VALUES
 ('wuzhang_liaodong_crossing', 'market', 'CityGold', -100, 1),
 ('wuzhang_liaodong_crossing', 'market', 'CityCommerce', 12, 2),
 ('wuzhang_liaodong_crossing', 'gate', 'CityMaterials', -140, 1),
 ('wuzhang_liaodong_crossing', 'gate', 'CityDefense', 10, 2),
 ('wuzhang_liaodong_crossing', 'survey', 'CityOrder', 1, 1),
 ('wuzhang_liaodong_market_books', 'ledger', 'CityMaterials', -90, 1),
 ('wuzhang_liaodong_market_books', 'support', 'CityFood', -120, 1),
 ('wuzhang_liaodong_market_books', 'support', 'CityCommerce', 4, 2),
 ('wuzhang_liaodong_market_books', 'support', 'CityOrder', 6, 3),
 ('wuzhang_liaodong_market_books', 'post', 'CityCommerce', 2, 1),
 ('wuzhang_liaodong_gate_inspection', 'tools', 'CityGold', -75, 1),
 ('wuzhang_liaodong_gate_inspection', 'brace', 'CityMaterials', -120, 1),
 ('wuzhang_liaodong_gate_inspection', 'brace', 'CityDefense', 8, 2),
 ('wuzhang_liaodong_gate_inspection', 'record', 'CityDefense', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('wuzhang_liaodong_crossing', 'market', 'wuzhang_liaodong_market_books', 1),
       ('wuzhang_liaodong_crossing', 'gate', 'wuzhang_liaodong_gate_inspection', 2);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('wuzhang_liaodong_market_books', 'ledger', 'administrative-ledger', 1);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('wuzhang_liaodong_gate_inspection', 'tools', 'tool-crate', 0, 1);
