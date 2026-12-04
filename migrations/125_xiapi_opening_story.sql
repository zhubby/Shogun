INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('xiapi_depot', '下邳备急', 'mi_zhu');

INSERT INTO dynamic_event_templates
 (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
  target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('xiapi_depot', 'Military', 'Positive', 'Important', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '下邳备急', '{officer}请{city}先定这一批物资的用处',
  '{city}的仓吏清点出一批木料，城门的横闩要换，市上修车的匠人也在等料。{officer}把两张请领的簿牒摆在一处。若这批木料先上城，守卒便能早些接手新闩。若先整备运车，粮户还赶得上下次开市。建安元年，吕布袭取下邳，糜竺资助困于广陵海西的刘备，见《三国志》卷三十八《糜竺传》。此处筹备为本局虚构见闻。'),
 ('xiapi_depot_gate', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '城门换防', '{city}试过新闩，{officer}请守卒核对换防时刻',
  '城门修好后，夜间换防仍有一处交接容易漏岗。{officer}请守卒带匠人走一遍门道与城头，再议是否把各处火把和换防的路线绘成图册。图册可交太守按图查防。此为本局虚构见闻。'),
 ('xiapi_depot_wheels', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '市口验车', '{city}的粮车修整完毕，匠户交回余料清单',
  '第一批运车按期开进{city}。匠人把没用完的榫木放在车上，另有几个车轮的铁箍还要添置。{officer}请城中决定是否拨钱将这些工料配齐入库，留给日后修造。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('xiapi_depot', 'xiapi_depot', 1),
       ('xiapi_depot_gate', 'xiapi_depot', 2),
       ('xiapi_depot_wheels', 'xiapi_depot', 2);

INSERT INTO scenario_story_openings (scenario_id, faction_id, city_id, template_id)
VALUES ('ad200', 'liu_bei', 'xiapi', 'xiapi_depot');

INSERT INTO dynamic_event_choices
 (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('xiapi_depot', 'bar_the_gate', '先换城门横闩',
  '建材 −160，城防 +14。一个月后查看城门换防。', 0, 1,
  '{city}拨出 160 建材更换门闩，城防提高 14。下月守卒将试行夜间换防。'),
 ('xiapi_depot', 'repair_carts', '先修粮车',
  '建材 −100，商业 +10。两个月后在市口验车。', 0, 2,
  '{city}拨出 100 建材供匠户修车。粮户恢复运货，商业提高 10。两个月后查验车况及所余工料。'),
 ('xiapi_depot', 'keep_stock', '封仓留料',
  '保留建材，本次故事结束。', 1, 3,
  '{officer}让仓吏封存木料。守卒暂用旧闩，粮车照原先的班次进出。'),
 ('xiapi_depot_gate', 'draw_plans', '绘制守城图册',
  '金 −160，守城图册 1 件入库。由太守装备时可提高守城战力。须有库容且未被围城。', 0, 1,
  '{city}拨 160 金绘制换防路线与城门图样，将守城图册收入府库。'),
 ('xiapi_depot_gate', 'walk_the_route', '让守卒再走一遍',
  '训练 +4，本次故事结束。', 1, 2,
  '夜值的两队守卒走完换防路线，在漏岗处重新定下交接时刻。{city}训练提高 4。'),
 ('xiapi_depot_wheels', 'pack_tools', '配齐工料入库',
  '金 −80，工料箱 1 份入库。可下军令取用 240 建材。须有库容且未被围城。', 0, 1,
  '{city}拨 80 金补齐铁箍和余料，工料箱收入府库，待下令取用。'),
 ('xiapi_depot_wheels', 'keep_the_bay', '保留市口修车棚',
  '商业 +4，本次故事结束。', 1, 2,
  '匠人留下修车棚，让远道入市的粮户也能在此修车。{city}商业提高 4。');

INSERT INTO dynamic_event_choice_requirements
 (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES ('xiapi_depot', 'bar_the_gate', 'CityMaterials', 160, 1),
       ('xiapi_depot', 'repair_carts', 'CityMaterials', 100, 1),
       ('xiapi_depot_gate', 'draw_plans', 'CityGold', 160, 1),
       ('xiapi_depot_wheels', 'pack_tools', 'CityGold', 80, 1);

INSERT INTO dynamic_event_choice_effects
 (template_id, choice_id, effect_kind, amount, sort_order)
VALUES ('xiapi_depot', 'bar_the_gate', 'CityMaterials', -160, 1),
       ('xiapi_depot', 'bar_the_gate', 'CityDefense', 14, 2),
       ('xiapi_depot', 'repair_carts', 'CityMaterials', -100, 1),
       ('xiapi_depot', 'repair_carts', 'CityCommerce', 10, 2),
       ('xiapi_depot_gate', 'draw_plans', 'CityGold', -160, 1),
       ('xiapi_depot_gate', 'walk_the_route', 'CityTraining', 4, 1),
       ('xiapi_depot_wheels', 'pack_tools', 'CityGold', -80, 1),
       ('xiapi_depot_wheels', 'keep_the_bay', 'CityCommerce', 4, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('xiapi_depot', 'bar_the_gate', 'xiapi_depot_gate', 1),
       ('xiapi_depot', 'repair_carts', 'xiapi_depot_wheels', 2);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('xiapi_depot_gate', 'draw_plans', 'defense-plans', 1);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('xiapi_depot_wheels', 'pack_tools', 'tool-crate', 0, 1);
