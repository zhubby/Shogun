INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('wuzhang_grain_routes', '汉中粮道', NULL);

INSERT INTO dynamic_event_templates
    (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
     target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('wuzhang_grain_routes', 'Economy', 'Positive', 'Important', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '汉中粮道', '{city}送来运粮与备种两份文书',
  '开春前，{city}的仓吏将两份文书送到军府。木工请拨建材整修流马，护粮队可以趁试运时合练。里正请支一批种粮，让仓旁休耕的田先下种。军府可选一项先办，也可先清点仓册。《三国志·诸葛亮传》记此役用流马转运，后在渭滨分兵屯田。以上为据此编写的本局虚构见闻。'),
 ('wuzhang_cart_test', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '试运回簿', '{city}护粮队试运后送回簿册',
  '护粮队在转运途中换过车轴，也记下交割最慢的仓口。承运人愿留下这批车具，军府可以付仓费领取一张粮券，也可以把经验交给下次换防的护粮队。此为本局虚构见闻。'),
 ('wuzhang_field_register', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 1, 0, 2, 1,
  '屯田验册', '{city}仓吏与里正核对下种记录',
  '两个月后，里正带着各田借种的记录回来。最先整地的几户已经出了苗，其他几户仍缺种粮。军府可以继续拨粮，也可将挑种、修畦和轮作的办法写成抄本。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('wuzhang_grain_routes', 'wuzhang_grain_routes', 1),
       ('wuzhang_cart_test', 'wuzhang_grain_routes', 2),
       ('wuzhang_field_register', 'wuzhang_grain_routes', 2);

CREATE TABLE scenario_story_openings (
    scenario_id TEXT NOT NULL,
    faction_id TEXT NOT NULL,
    city_id TEXT NOT NULL,
    template_id TEXT NOT NULL REFERENCES event_story_chapters(template_id),
    PRIMARY KEY (scenario_id, faction_id),
    FOREIGN KEY (scenario_id, faction_id)
        REFERENCES scenario_faction_states(scenario_id, faction_id),
    FOREIGN KEY (scenario_id, city_id, faction_id)
        REFERENCES scenario_city_states(scenario_id, city_id, faction_id)
);

INSERT INTO scenario_story_openings (scenario_id, faction_id, city_id, template_id)
VALUES ('ad234', 'liu_bei', 'hanzhong', 'wuzhang_grain_routes');

INSERT INTO dynamic_event_choices
    (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('wuzhang_grain_routes', 'carts', '修流马，操练护粮队',
  '建材 −180，训练 +5。一个月后核对试运记录。', 0, 1,
  '{city}拨出 180 建材整修车具。护粮队趁试运合练，训练提高 5，约定下月交回试运簿。'),
 ('wuzhang_grain_routes', 'seed', '先拨种粮，恢复仓旁耕地',
  '粮 −200，农业 +8。两个月后查验借种册。', 0, 2,
  '{city}发出 200 粮供整地的农户下种，农业提高 8。里正两个月后带各户借种册来核对。'),
 ('wuzhang_grain_routes', 'recount', '先核仓册，库粮照存',
  '治安 +1，本次故事结束。', 1, 3,
  '仓吏和里正按实际库存核对两份文书。多登的一项已划去，治安提高 1。'),
 ('wuzhang_cart_test', 'voucher', '付仓费，领粮券入库',
  '金 −100，粮券 1 张入库。须有库容且未被围城。', 0, 1,
  '{city}拨 100 金支付存运费用，换得一张粮券收入府库，可用军令兑粮。'),
 ('wuzhang_cart_test', 'train', '照试运簿再练一轮',
  '粮 −150，训练 +8。', 0, 2,
  '护粮队领 150 粮作操练期间口粮，依试运记录重排交割次序，训练提高 8。'),
 ('wuzhang_cart_test', 'report', '抄送试运记录',
  '训练 +2，本次故事结束。', 1, 3,
  '护粮队将车轴规格与交割时间写进交接册，训练提高 2。'),
 ('wuzhang_field_register', 'manual', '誊写农事抄本',
  '建材 −90，农事抄本 1 件入库。须有库容且未被围城。', 0, 1,
  '{city}支出 90 建材制简，书吏将挑种、修畦和轮作办法誊成农事抄本，收入府库。'),
 ('wuzhang_field_register', 'lend', '向晚播农户补种',
  '粮 −250，农业 +12。', 0, 2,
  '仓吏再支 250 粮，各户按里正核过的田亩补种，农业提高 12。'),
 ('wuzhang_field_register', 'archive', '把借种册交还各里',
  '农业 +2，本次故事结束。', 1, 3,
  '里正将核过的册子带回，下一次按实际耕种的田亩发放，农业提高 2。');

INSERT INTO dynamic_event_choice_requirements
    (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES
 ('wuzhang_grain_routes', 'carts', 'CityMaterials', 180, 1),
 ('wuzhang_grain_routes', 'seed', 'CityFood', 200, 1),
 ('wuzhang_cart_test', 'voucher', 'CityGold', 100, 1),
 ('wuzhang_cart_test', 'train', 'CityFood', 150, 1),
 ('wuzhang_field_register', 'manual', 'CityMaterials', 90, 1),
 ('wuzhang_field_register', 'lend', 'CityFood', 250, 1);

INSERT INTO dynamic_event_choice_effects
    (template_id, choice_id, effect_kind, amount, sort_order)
VALUES
 ('wuzhang_grain_routes', 'carts', 'CityMaterials', -180, 1),
 ('wuzhang_grain_routes', 'carts', 'CityTraining', 5, 2),
 ('wuzhang_grain_routes', 'seed', 'CityFood', -200, 1),
 ('wuzhang_grain_routes', 'seed', 'CityAgriculture', 8, 2),
 ('wuzhang_grain_routes', 'recount', 'CityOrder', 1, 1),
 ('wuzhang_cart_test', 'voucher', 'CityGold', -100, 1),
 ('wuzhang_cart_test', 'train', 'CityFood', -150, 1),
 ('wuzhang_cart_test', 'train', 'CityTraining', 8, 2),
 ('wuzhang_cart_test', 'report', 'CityTraining', 2, 1),
 ('wuzhang_field_register', 'manual', 'CityMaterials', -90, 1),
 ('wuzhang_field_register', 'lend', 'CityFood', -250, 1),
 ('wuzhang_field_register', 'lend', 'CityAgriculture', 12, 2),
 ('wuzhang_field_register', 'archive', 'CityAgriculture', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('wuzhang_grain_routes', 'carts', 'wuzhang_cart_test', 1),
       ('wuzhang_grain_routes', 'seed', 'wuzhang_field_register', 2);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('wuzhang_cart_test', 'voucher', 'grain-voucher', 0, 1);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('wuzhang_field_register', 'manual', 'farming-manual', 1);
