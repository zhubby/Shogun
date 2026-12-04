INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('chenliu_muster', '陈留合营', 'bao_xin');

INSERT INTO dynamic_event_templates
 (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
  target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('chenliu_muster', 'Military', 'Positive', 'Important', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '陈留合营', '{officer}请郡府定下会兵后第一笔军需的用处',
  '两营前后到了{city}，点名时各认本营的旗，仓吏给粮也得查两本簿。{officer}说，合练得先让各营认清同一套旗号，拨出几日口粮便可试练。若怕仓粮接不上，也可先召粮商核验斗斛，另议续供。史载鲍信响应曹操讨董，见《三国志》卷十二《鲍勋传》裴注引《魏书》。陈留的会兵地点为剧本部署，军需议事为本局虚构见闻。'),
 ('chenliu_muster_banner', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '共认一旗', '{city}两营首次依同一套旗号完成操练',
  '演练散场，两营的旗手留下，将进退、停驻的号令逐条核对。{officer}请郡府置一面军旗收入府库，日后带兵的人领了旗，还能沿用这套号令。若手头金紧，先让两营各抄一份旗号也可。此为本局虚构见闻。'),
 ('chenliu_muster_grain', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '仓前兑粮', '{city}粮商交回照官斗验过的粮样和凭据',
  '粮商用验过的官斗交来济急粮，又把下一批可以供应的数目写在凭据上。{officer}请郡府决定是预付粮款，将粮券收入府库，还是把官斗留在市口，让两营仍按当日成交的粮价采购。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('chenliu_muster', 'chenliu_muster', 1),
       ('chenliu_muster_banner', 'chenliu_muster', 2),
       ('chenliu_muster_grain', 'chenliu_muster', 2);

INSERT INTO scenario_story_openings (scenario_id, faction_id, city_id, template_id)
VALUES ('ad190', 'cao_cao', 'chenliu', 'chenliu_muster');

INSERT INTO dynamic_event_choices
 (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('chenliu_muster', 'drill', '拨粮合练两营',
  '粮 −240，训练 +7。一个月后核对旗号。', 0, 1,
  '{city}拨 240 粮供两营共用。各营旗手先对清旗号，再率部轮番操练，训练提高 7。下月将核对合练用过的旗号。'),
 ('chenliu_muster', 'measure', '请粮商验斗议价',
  '金 −100，商业 +8。两个月后查验供粮凭据。', 0, 2,
  '{city}拨 100 金作验粮和周转之费。粮商开始按同一把官斗收粮，商业提高 8。两个月后将查验续供凭据。'),
 ('chenliu_muster', 'defer', '照旧分营领用',
  '各营沿用原定军需，本次故事结束。', 1, 3,
  '仓吏照原簿给粮，两营各自点名操练。下一笔军需由各营照常呈报。'),
 ('chenliu_muster_banner', 'banner', '置办军旗',
  '金 −160，军旗 1 件入库。装备后可提高统兵上限。须有库容且未被围城。', 0, 1,
  '{city}拨 160 金置办军旗。旗手试过旗样后，仓吏将军旗收入府库，待领军武将装备。'),
 ('chenliu_muster_banner', 'copy', '各营抄录旗号',
  '训练 +3，本次故事结束。', 1, 2,
  '两营旗手各抄一份旗号，归营后带兵重演一遍，训练提高 3。'),
 ('chenliu_muster_grain', 'voucher', '预付粮款，收存粮券',
  '金 −180，粮券 1 张入库。可下军令兑取 800 粮。须有库容且未被围城。', 0, 1,
  '{city}预付 180 金，将一张粮券收入府库。军需紧张时，可下令凭券兑取 800 粮。'),
 ('chenliu_muster_grain', 'keep_measure', '将官斗留在市口',
  '治安 +3，本次故事结束。', 1, 2,
  '粮户交粮前可在市口对照官斗，仓吏也照同一尺度验收。争端渐少，治安提高 3。');

INSERT INTO dynamic_event_choice_requirements
 (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES ('chenliu_muster', 'drill', 'CityFood', 240, 1),
       ('chenliu_muster', 'measure', 'CityGold', 100, 1),
       ('chenliu_muster_banner', 'banner', 'CityGold', 160, 1),
       ('chenliu_muster_grain', 'voucher', 'CityGold', 180, 1);

INSERT INTO dynamic_event_choice_effects
 (template_id, choice_id, effect_kind, amount, sort_order)
VALUES ('chenliu_muster', 'drill', 'CityFood', -240, 1),
       ('chenliu_muster', 'drill', 'CityTraining', 7, 2),
       ('chenliu_muster', 'measure', 'CityGold', -100, 1),
       ('chenliu_muster', 'measure', 'CityCommerce', 8, 2),
       ('chenliu_muster_banner', 'banner', 'CityGold', -160, 1),
       ('chenliu_muster_banner', 'copy', 'CityTraining', 3, 1),
       ('chenliu_muster_grain', 'voucher', 'CityGold', -180, 1),
       ('chenliu_muster_grain', 'keep_measure', 'CityOrder', 3, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('chenliu_muster', 'drill', 'chenliu_muster_banner', 1),
       ('chenliu_muster', 'measure', 'chenliu_muster_grain', 2);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('chenliu_muster_banner', 'banner', 'command-banner', 1);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('chenliu_muster_grain', 'voucher', 'grain-voucher', 0, 1);
