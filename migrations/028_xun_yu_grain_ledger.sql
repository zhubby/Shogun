-- The year is attested. The month and map-city pairing are campaign placements.
UPDATE officer_life_events
SET event_year = 191,
    city_id = 'puyang',
    notes = '《三国志》卷十记初平二年荀彧离袁绍投奔驻东郡的曹操。具体月份缺载，游戏定于正月，以濮阳表示东郡驻地。'
WHERE id = 'start_xun_yu'
  AND officer_id = 'xun_yu'
  AND event_year = 181 AND event_month = 1
  AND event_kind = 'Appear' AND faction_id = 'cao_cao' AND city_id = 'xuchang'
  AND notes = '根据第一版历史目录生成的初始登场事件';

-- Later openings represent his central duties after the court moved to Xu.
INSERT INTO scenario_officer_postings (scenario_id, officer_id, faction_id, source_city_id, city_id)
SELECT source.scenario_id, 'xun_yu', 'cao_cao', source.city_id, destination.city_id
FROM scenario_city_states source
JOIN scenario_city_states destination
  ON destination.scenario_id = source.scenario_id AND destination.faction_id = source.faction_id
WHERE source.scenario_id IN ('ad200', 'ad208')
  AND source.city_id = 'puyang' AND destination.city_id = 'xuchang'
  AND source.faction_id = 'cao_cao'
ON CONFLICT (scenario_id, officer_id) DO NOTHING;

UPDATE officers
SET biography = '荀彧字文若，颍川颍阴人。189 年举孝廉，任守宫令。后率宗族避乱至冀州，受袁绍礼遇，191 年转投曹操，任司马。194 年曹操征陶谦，荀彧留守鄄城，与程昱等保住兖州三城。次年劝曹操先定兖州、收麦储粮。196 年劝迎汉献帝，迁都许县后任侍中、守尚书令。官渡相持时，曹操粮少有意退兵，荀彧致书劝其坚守。他曾荐举荀攸、钟繇等人。212 年反对曹操进爵国公、加九锡，同年卒于寿春。'
WHERE id = 'xun_yu'
  AND biography = '荀彧字文若，颍川颍阴人。离开袁绍后辅佐曹操，建议迎奉汉献帝，也荐举多位人才。曹操驻军攻战时，他长期参与许都政务。因反对进封魏公，晚年离开中枢，死于寿春。';

-- Fictional campaign episode inspired by Xun Yu's administration at Xu.
INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('xun_yu_grain_ledger', '荀彧·一廪两簿', 'xun_yu');

INSERT INTO dynamic_event_templates
(id, event_kind, polarity, severity, event_scope, target_scope, base_weight, target_cooldown_turns, deadline_turns, enabled, title, summary, detail) VALUES
('xun_yu_grain_ledger', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '一廪两簿', '{city}两封领粮文书送到同一座仓', '{city}仓门外，里正来领种粮，流民也在等口粮。两份文书指的是同一批粟，仓吏怕发错，一袋也没敢动。{officer}叫他把实际还有多少粟写在两册首页，又问里正耕地可曾备好、队里可有断炊的人。仓中新粮只能先支一项，余下一项要另作安排。此为本局虚构见闻。'),
('xun_yu_seed_accounts', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '田畔验种', '{city}里正送回了各里借种的记录', '一个月后，里正带来借种册。几户人合用耕牛，先下种的那垄已经出苗。也有两户领了粟，地却还没备好。{officer}请老农把各户的田况写清，说下次发种须先去地里看一回。老农愿把择种、留种和轮用耕牛的办法都留下来。此为本局虚构见闻。'),
('xun_yu_relief_register', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '廪前点户', '{city}赈济时补记了漏领口粮的人户', '两个月过去，最初在仓门等粮的人已领过口粮。复查时，差役发现有几户托邻人代领，簿里却只记了来排队的人。{officer}请各里当面补记，又问起自己来不了的伤病者。医工来看了几次，愿教仓吏识认常用的外伤药料。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter) VALUES
('xun_yu_grain_ledger', 'xun_yu_grain_ledger', 1),
('xun_yu_seed_accounts', 'xun_yu_grain_ledger', 2),
('xun_yu_relief_register', 'xun_yu_grain_ledger', 2);

INSERT INTO dynamic_event_choices
(template_id, choice_id, label, description, is_default, sort_order, outcome_text) VALUES
('xun_yu_grain_ledger', 'seed', '先给备好田的农户发种', '粮 −100，农业 +3。一个月后验看借种册。', 0, 1, '{city}拨了 100 粮给已备田的人户，照借种册签收，农业改善 3。等口粮的人由各里先查断炊情况，仓吏约好下月同里正查看下种的田。'),
('xun_yu_grain_ledger', 'relief', '先按人户发给口粮', '粮 −130，治安 +4。两个月后复查赈济册。', 0, 2, '{city}发出 130 粮，让断炊的人家按户领取，治安改善 4。里正收回本次领种文书，仓吏约两个月后核对受领名单。'),
('xun_yu_grain_ledger', 'recount', '点清存粮，当面改簿', '治安 +1，免费结束故事。', 1, 3, '{officer}叫来两方，当面点仓，划去重复登记的一笔。新册各留一份，两方照现有库存另排先后，治安改善 1。'),
('xun_yu_seed_accounts', 'archive', '誊下田间经验，收入府库', '建材 −90，农事抄本 1 件入库。入库受库容与围城限制。', 0, 1, '{city}拨出 90 建材制简。老农把借种册中收录的择种、留种与借牛办法讲给书吏，一件农事抄本收入府库。'),
('xun_yu_seed_accounts', 'lend', '再拨一批补种粮', '粮 −180，农业 +8。', 0, 2, '{city}拨粮 180，给已经整地、尚缺种粮的农户补种。老农带人按田分种，农业改善 8，借种册也核清了。'),
('xun_yu_seed_accounts', 'return', '把核过的借种册交还各里', '农业 +2，免费结束故事。', 1, 3, '里正拿回核过的借种册，往后按田况核发。老农的留种办法由各里照着试行，农业改善 2。'),
('xun_yu_relief_register', 'medicine', '向医工采买伤药入库', '金 −100，伤药 1 份入库。入库受库容与围城限制。', 0, 1, '{city}付给医工 100 金，采买一份伤药收入府库。差役把伤病人户另记一页，各里留存核对后的受领册。'),
('xun_yu_relief_register', 'deliver', '由各里送粮到户', '粮 −180，治安 +8。', 0, 2, '{city}拨出 180 粮，由差役照补记的名单分送。先前无法到仓的人户也领到了口粮，治安改善 8。'),
('xun_yu_relief_register', 'post', '贴出核过的领粮名单', '治安 +2，免费结束故事。', 1, 3, '仓吏把可查验的受领名单贴在仓门，漏报者可以托邻人递话。复查结束，治安改善 2。');

INSERT INTO dynamic_event_choice_requirements
(template_id, choice_id, requirement_kind, amount, sort_order) VALUES
('xun_yu_grain_ledger', 'seed', 'CityFood', 100, 1),
('xun_yu_grain_ledger', 'relief', 'CityFood', 130, 1),
('xun_yu_seed_accounts', 'archive', 'CityMaterials', 90, 1),
('xun_yu_seed_accounts', 'lend', 'CityFood', 180, 1),
('xun_yu_relief_register', 'medicine', 'CityGold', 100, 1),
('xun_yu_relief_register', 'deliver', 'CityFood', 180, 1);

INSERT INTO dynamic_event_choice_effects
(template_id, choice_id, effect_kind, amount, sort_order) VALUES
('xun_yu_grain_ledger', 'seed', 'CityFood', -100, 1),
('xun_yu_grain_ledger', 'seed', 'CityAgriculture', 3, 2),
('xun_yu_grain_ledger', 'relief', 'CityFood', -130, 1),
('xun_yu_grain_ledger', 'relief', 'CityOrder', 4, 2),
('xun_yu_grain_ledger', 'recount', 'CityOrder', 1, 1),
('xun_yu_seed_accounts', 'archive', 'CityMaterials', -90, 1),
('xun_yu_seed_accounts', 'lend', 'CityFood', -180, 1),
('xun_yu_seed_accounts', 'lend', 'CityAgriculture', 8, 2),
('xun_yu_seed_accounts', 'return', 'CityAgriculture', 2, 1),
('xun_yu_relief_register', 'medicine', 'CityGold', -100, 1),
('xun_yu_relief_register', 'deliver', 'CityFood', -180, 1),
('xun_yu_relief_register', 'deliver', 'CityOrder', 8, 2),
('xun_yu_relief_register', 'post', 'CityOrder', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns) VALUES
('xun_yu_grain_ledger', 'seed', 'xun_yu_seed_accounts', 1),
('xun_yu_grain_ledger', 'relief', 'xun_yu_relief_register', 2);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('xun_yu_seed_accounts', 'archive', 'farming-manual', 1);

INSERT INTO dynamic_event_choice_items
(template_id, choice_id, item_id, required_count, change_amount)
VALUES ('xun_yu_relief_register', 'medicine', 'medicine', 0, 1);
