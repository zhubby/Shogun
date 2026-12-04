CREATE TEMP TABLE youzhou_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO youzhou_review VALUES
('gongsun_zan',
 '公孙瓒字伯珪，辽西令支人，曾与刘备同受学于卢植。汉末领兵于幽州，击败并杀刘虞，继与袁绍争衡。易京被攻破后自杀。',
 '公孙瓒字伯珪，辽西令支人。早年在涿郡受学于卢植，后任辽东属国长史等职。汉末领兵于幽州，先与袁绍交战，又与幽州牧刘虞决裂。193 年击败刘虞并将其杀害。后来退守易京，199 年袁绍攻破易京时自杀。',
 '《公孙瓒传》载其早年官历、两次交战及易京结局。《后汉书·孝献帝纪》记易京陷落于 199 年三月。'),
('ctk_5218_865e',
 '刘虞字伯安，东海郯人。治理幽州时招抚乌桓，重视地方生计。董卓掌政后，一些州郡曾推举他称帝，他拒绝。后来与公孙瓒决裂，起兵失利被杀。',
 '刘虞字伯安，东海郯人，汉宗室。早年任幽州刺史、甘陵相，后任幽州牧，招抚乌桓并安置流民。袁绍等推举他称帝，他拒绝。193 年他起兵讨公孙瓒，兵败退往居庸，被擒后遭杀害。',
 '《后汉书·刘虞传》记刘虞在幽州任事、拒绝称帝及 193 年冬的战事。游戏以蓟代表幽州牧的治所。'),
('gongsun_du',
 '公孙度字升济，辽东襄平人。经徐荣推荐为辽东太守，打击当地豪强，对外出兵，并在汉末分置数郡、建立独立军政。死后由子公孙康继掌。',
 '公孙度字升济，辽东襄平人，早年在玄菟为郡吏。经同郡徐荣推荐任辽东太守。到任后打击当地豪强，对高句丽、乌桓用兵，设置辽西、中辽等郡，自领辽东侯、平州牧。204 年去世，子公孙康继任。',
 '《公孙度传》载徐荣荐举、辽东自立及父子相继。游戏以 190 年开局呈现其已据辽东的阶段。'),
('gongsun_kang',
 '公孙康是公孙度之子，继掌辽东。袁尚、袁熙败走辽东时，他杀死两人，并将首级送曹操，获拜左将军、封襄平侯。',
 '公孙康是公孙度之子，204 年接掌辽东。曹操击破乌桓后，袁尚、袁熙逃来投奔。公孙康担心两人夺取辽东，将他们杀死并把首级送交曹操，获拜左将军，封襄平侯。公孙康死后，辽东部众拥立其弟公孙恭。',
 '《公孙度传》载相继及封爵，《武帝纪》载 207 年送袁氏兄弟首级。具体卒年缺载，220 年剧本按公孙恭接任后的局势开局。'),
('gongsun_gong',
 '公孙恭是公孙度之子、公孙康之弟。公孙康死后，其子年少，由公孙恭接掌辽东，魏文帝授车骑将军。太和二年，被侄子公孙渊夺位幽禁。',
 '公孙恭是公孙度之子、公孙康之弟。公孙度死后，他受封永宁乡侯。公孙康死时，其子尚年少，辽东部众拥公孙恭为太守。魏文帝授他车骑将军。228 年侄子公孙渊夺位并将他幽禁，238 年司马懿平辽东后放出公孙恭。',
 '《公孙度传》记任命、夺位和获释。游戏从 204 年安排公孙恭在辽东登场，接任的确切年月缺载。'),
('gongsun_yuan',
 '公孙渊是公孙康之子，夺公孙恭之权后据辽东。他一度与孙权通使，又杀吴使转向魏。后自立为燕王，景初二年襄平被司马懿攻破，出逃时被杀。',
 '公孙渊是公孙康之子。228 年夺取叔父公孙恭的权位，魏明帝暂授他辽东太守。他后来向孙权通使，又杀孙权派来的使者，将其首级送魏。与魏决裂后自立为燕王。238 年司马懿围攻襄平，公孙渊与儿子公孙修突围时被杀。',
 '《公孙度传》载夺位、吴使和辽东败亡。游戏按 228 年夺位时安排登场，月份取近似，生年缺载。'),
('tian_kai',
 '田楷是公孙瓒部属，被公孙瓒任为青州刺史，与袁绍一方争夺青州。曹操攻陶谦时，他与刘备曾率军往救，后来与袁军交战败亡。',
 '田楷是公孙瓒部将，被任为青州刺史，与袁绍军在青州交战。刘备曾与他同屯齐地。曹操攻徐州时，陶谦向田楷求援，田楷与刘备同往。田楷后来在与袁绍军交战时战死。',
 '《公孙瓒传》载署任青州，《先主传》载援陶谦。《后汉书·公孙瓒传》记其战死，确切年月缺载。'),
('yan_gang',
 '严纲是公孙瓒部将。公孙瓒安排他领冀州方面兵马，在界桥交战中，他率军对阵袁绍将领麴义，兵败被斩。',
 '严纲是公孙瓒部将，曾被署为冀州刺史。在界桥与袁绍交战时，严纲所部败于麴义。袁绍本传记严纲被斩，公孙瓒本传记他被生擒。',
 '《袁绍传》和《公孙瓒传》对严纲在界桥战中的结局记载有异。游戏以约 192 年记该战及严纲离场。'),
('tian_yu',
 '田豫字国让，渔阳雍奴人。年轻时曾从刘备，后事公孙瓒、曹操。魏朝担任护乌丸校尉等，经营北边，也曾率军在成山一带截击吴军。',
 '田豫字国让，渔阳雍奴人。刘备投奔公孙瓒时，年轻的田豫曾投其麾下，后因母老离开。他又为公孙瓒守东州，劝退来攻的王门。公孙瓒败后任鲜于辅长史，劝鲜于辅归曹，后来也受曹操任用。入魏后任护乌丸校尉等职，经营北边。',
 '《田豫传》记其先从刘备、再历公孙瓒与鲜于辅。各阶段的确切任职月份缺载，游戏以平原、右北平和颍川近似部署。'),
('qian_zhao',
 '牵招字子经，安平观津人。早年事袁绍、袁尚，后归曹操。入魏后治雁门，与北地胡部交涉、整治边塞军备，并安排当地防守。',
 '牵招字子经，安平观津人，少年从乐隐受学。袁绍任他为督军从事，兼领乌桓突骑。袁绍死后，他随袁尚，204 年奉命在上党运粮。袁尚兵败后，牵招归曹操。入魏后任雁门太守，整治边防并与塞外诸部交涉。',
 '《牵招传》记袁绍征辟与 204 年邺城战事。游戏以 191 年排初次任职，以 204 年秋排归曹，具体月份为近似值。'),
('yuan_shang',
 '袁尚字显甫，袁绍之子。袁绍死后由审配等拥立，与袁谭交兵，削弱河北袁氏。曹操攻邺后，他与袁熙辗转投奔辽东，遭公孙康杀害。',
 '袁尚字显甫，袁绍之子。袁绍死后，审配、逢纪拥立袁尚，与袁谭争位。204 年曹操围邺，袁尚回救失利，先退中山，后投奔兄长袁熙。两人再投乌桓，207 年乌桓兵败后逃往辽东，被公孙康杀死。',
 '《袁绍传》载继承争斗与兄弟出奔。《武帝纪》将两人的遇害系于 207 年曹操从柳城还师之后。');

UPDATE officers AS officer
SET biography = review.biography
FROM youzhou_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_035', source.external_id,
       source.source_url, source.confidence, review.source_note
FROM youzhou_review AS review
JOIN officer_external_ids AS source ON source.officer_id = review.officer_id
WHERE source.source = 'biography_review_024'
ON CONFLICT DO NOTHING;

INSERT INTO factions (id, name, default_ruler_id, color_r, color_g, color_b)
VALUES ('liaodong', '辽东公孙氏', 'gongsun_du', 0.42, 0.65, 0.66)
ON CONFLICT DO NOTHING;

WITH starts(scenario_id, previous_faction, ruler) AS (VALUES
 ('ad190', 'gongsun_zan', 'gongsun_du'),
 ('ad200', 'han_court', 'gongsun_du'),
 ('ad208', 'cao_cao', 'gongsun_kang'),
 ('ad220', 'cao_cao', 'gongsun_gong')
)
INSERT INTO scenario_faction_states (scenario_id, faction_id, exists_in_scenario, selectable, ruler_id)
SELECT starts.scenario_id, 'liaodong', 1, 1, starts.ruler
FROM starts
JOIN scenario_city_states AS city ON city.scenario_id = starts.scenario_id
  AND city.city_id = 'xiangping' AND city.faction_id = starts.previous_faction
  AND city.governor_id IS NULL
ON CONFLICT DO NOTHING;

WITH ownership(scenario_id, previous_faction) AS (VALUES
 ('ad190', 'gongsun_zan'), ('ad200', 'han_court'), ('ad208', 'cao_cao'), ('ad220', 'cao_cao')
)
UPDATE scenario_city_states AS city
SET faction_id = state.faction_id, governor_id = state.ruler_id
FROM ownership
JOIN scenario_faction_states AS state ON state.scenario_id = ownership.scenario_id
  AND state.faction_id = 'liaodong'
WHERE city.scenario_id = ownership.scenario_id AND city.city_id = 'xiangping'
  AND city.faction_id = ownership.previous_faction AND city.governor_id IS NULL;

UPDATE scenario_city_states
SET faction_id = 'han_court', governor_id = 'ctk_5218_865e'
WHERE scenario_id = 'ad190' AND city_id = 'ji' AND faction_id = 'gongsun_zan'
  AND governor_id IS NULL;

UPDATE scenarios
SET background_zh = background_zh || CASE id
    WHEN 'ad190' THEN ' 刘虞坐镇蓟，公孙瓒驻右北平，公孙度可在襄平独立开局。'
    WHEN 'ad200' THEN ' 公孙度据守襄平，可选辽东公孙氏开局。'
    WHEN 'ad208' THEN ' 公孙康在辽东继任，可从襄平经营一城。'
    WHEN 'ad220' THEN ' 辽东公孙氏仍据襄平，本剧本取公孙恭接任后的形势。'
END
WHERE id IN ('ad190', 'ad200', 'ad208', 'ad220');

INSERT INTO scenario_diplomacy (scenario_id, faction_a, faction_b, score, truce_until_turn)
VALUES ('ad190', 'gongsun_zan', 'liaodong', 10, NULL),
       ('ad200', 'han_court', 'liaodong', 15, NULL),
       ('ad208', 'cao_cao', 'liaodong', 25, NULL),
       ('ad220', 'cao_cao', 'liaodong', 20, NULL)
ON CONFLICT DO NOTHING;

WITH placements(id, old_faction, year, month, faction, city, notes) AS (VALUES
 ('ctk_start_ctk_5218_865e', NULL, 190, 1, 'han_court', 'ji', '刘虞任幽州牧，游戏安置于蓟。'),
 ('expansion_003_start_gongsun_du', 'gongsun_zan', 190, 1, 'liaodong', 'xiangping', '公孙度在汉末任辽东太守。游戏自 190 年起安排辽东独立。'),
 ('expansion_003_start_gongsun_kang', 'gongsun_zan', 190, 1, 'liaodong', 'xiangping', '《公孙度传》载公孙康在公孙度任太守前已在襄平。游戏将他安排在 190 年的辽东开局。'),
 ('expansion_003_start_gongsun_gong', 'gongsun_zan', 204, 1, 'liaodong', 'xiangping', '《公孙度传》记公孙康继任后分封公孙恭。游戏排在 204 年，月份为近似。'),
 ('expansion_003_start_gongsun_yuan', 'gongsun_zan', 228, 1, 'liaodong', 'xiangping', '公孙渊于太和二年夺位，游戏取该年正月安排登场。'),
 ('expansion_003_start_tian_kai', 'gongsun_zan', 190, 1, 'gongsun_zan', 'liaoxi', '田楷曾为公孙瓒部将。190 年开局部署在辽西，后来出任青州刺史。'),
 ('expansion_003_start_yan_gang', 'gongsun_zan', 190, 1, 'gongsun_zan', 'youbeiping', '以公孙瓒在幽州领兵时的阶段安排登场，确切入仕年月缺载。'),
 ('expansion_003_start_tian_yu', 'cao_cao', 191, 1, 'liu_bei', 'pingyuan', '《田豫传》记他年轻时投刘备。游戏以 191 年与平原近似部署。'),
 ('expansion_003_start_qian_zhao', 'cao_cao', 191, 7, 'yuan_shao', 'ye', '袁绍领冀州后任牵招为督军从事。游戏取袁绍接冀州的阶段近似安排。')
)
UPDATE officer_life_events AS event
SET event_year = placements.year, event_month = placements.month,
    faction_id = placements.faction, city_id = placements.city, notes = placements.notes
FROM placements
WHERE event.id = placements.id AND event.event_year = 190 AND event.event_month = 1
  AND event.event_kind = 'Appear' AND event.faction_id IS placements.old_faction
  AND event.notes IN ('expansion_003 扩充人物初始登场事件',
                      'Characters_of_the_Three_Kingdoms 导入人物初始登场事件');

UPDATE officer_life_events
SET city_id = 'youbeiping', notes = '公孙瓒在幽州早期从军的阶段配置，登场日期为游戏排期。'
WHERE id = 'start_gongsun_zan' AND city_id = 'ji'
  AND notes = '根据第一版历史目录生成的初始登场事件';

UPDATE officer_life_events
SET city_id = 'youbeiping', notes = '《赵云传》记赵云原属公孙瓒。游戏以 191 年正月和右北平代表投奔阶段。'
WHERE id = 'review_031_zhao_yun_gongsun' AND officer_id = 'zhao_yun'
  AND event_year = 191 AND event_month = 1 AND faction_id = 'gongsun_zan' AND city_id = 'ji'
  AND notes = '《赵云传》记赵云原属公孙瓒。191 年正月与蓟为剧本近似。';

UPDATE officer_life_events
SET notes = '180 年早期剧本的开局配置。公孙氏独立经营辽东的阶段从 190 年剧本起表现。'
WHERE id IN ('ad180_gongsun_du_xiangping', 'ad180_gongsun_kang_xiangping')
  AND notes = '太平道将兴剧本初始归属';

DELETE FROM officer_life_events
WHERE id = 'ad180_gongsun_gong_liaoxi' AND officer_id = 'gongsun_gong'
  AND event_year = 180 AND event_month = 1 AND faction_id = 'gongsun_zan'
  AND event_kind = 'ServeFaction' AND city_id = 'liaoxi' AND notes = '太平道将兴剧本初始归属';

UPDATE officer_life_events
SET event_month = 3, notes = '《后汉书·孝献帝纪》系公孙瓒败亡于 199 年三月。'
WHERE id = 'death_gongsun_zan' AND event_year = 199 AND event_month = 12
  AND notes = '根据人物死亡年生成的离场事件';

UPDATE officer_life_events
SET notes = '《后汉书·刘虞传》系其败亡于 193 年冬，游戏以十二月为近似。'
WHERE id = 'chronology_016_death_ctk_5218_865e' AND event_year = 193 AND event_month = 12
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

UPDATE officers
SET death_year = 192, death_year_estimated = 1
WHERE id = 'yan_gang' AND death_year IS NULL;

-- Preserve the 180 opening deployments without presenting them as historical service relationships.
DELETE FROM officer_relationships
WHERE source_officer_id IN ('gongsun_du', 'gongsun_kang', 'gongsun_gong', 'gongsun_yuan')
  AND target_officer_id = 'gongsun_zan' AND relationship_kind = 'RulerSubject'
  AND source = 'manual_curated';

INSERT INTO officers
    (id, name, courtesy_name, native_place, death_year, gender,
     leadership, strength, intelligence, politics, charm, confidence, biography, notes)
VALUES
 ('liu_yi_liaodong', '柳毅', NULL, NULL, NULL, 'Male', 66, 65, 49, 53, 54, 'High',
  '柳毅是公孙度信任的部属。190 年前后，公孙度见中原各地动荡，与柳毅、阳仪等商议据守辽东。史书未详载柳毅后来担任的职务。',
  '见《三国志·公孙度传》。姓名和任事见载，籍贯、生卒及后续任职缺载。游戏将其作为辽东早期将领配置。'),
 ('yang_yi_liaodong', '阳仪', NULL, NULL, NULL, 'Male', 46, 34, 67, 74, 55, 'High',
  '阳仪是公孙度近吏。汉末中原动荡，公孙度曾向阳仪、柳毅等谈及据守辽东、自谋军政的想法。史书未详载阳仪后来的任职。',
  '见《三国志·公孙度传》。籍贯与生卒缺载。游戏将其作为辽东早期文官配置。'),
 ('guan_jing', '关靖', '士起', '太原', 199, 'Male', 56, 41, 69, 70, 56, 'High',
  '关靖字士起，太原人，任公孙瓒长史。袁绍进逼易京时，关靖劝公孙瓒留守，担心主将离城后守军瓦解。公孙瓒败亡后，关靖纵马冲向袁绍军阵，战死。',
  '事见《三国志·公孙瓒传》及裴注引《英雄记》，也见《后汉书·公孙瓒传》。生年缺载。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
VALUES
 ('liu_yi_liaodong', 'service_chronology_035', '《三国志》卷八，公孙度传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/008.htm',
  'High', '本传称柳毅为公孙度亲吏，记载他参与辽东起事前的商议。'),
 ('yang_yi_liaodong', 'service_chronology_035', '《三国志》卷八，公孙度传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/008.htm',
  'High', '本传称阳仪为公孙度亲吏，其后任职缺载。'),
 ('guan_jing', 'service_chronology_035', '《三国志》卷八，公孙瓒传及裴注',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/008.htm',
  'High', '本传记关靖劝守及易京陷落后的结局。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('liu_yi_liaodong', 'role:general'), ('liu_yi_liaodong', 'basis:history'),
       ('yang_yi_liaodong', 'role:official'), ('yang_yi_liaodong', 'basis:history'),
       ('guan_jing', 'role:official'), ('guan_jing', 'basis:history')
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
    (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('liu_yi_liaodong', 'gongsun_du', 'RulerSubject', 'High', '为公孙度部属。', 'service_chronology_035'),
 ('yang_yi_liaodong', 'gongsun_du', 'RulerSubject', 'High', '为公孙度近吏。', 'service_chronology_035'),
 ('guan_jing', 'gongsun_zan', 'RulerSubject', 'High', '为公孙瓒长史。', 'service_chronology_035')
ON CONFLICT DO NOTHING;

WITH stages(id, officer_id, year, month, kind, faction_id, city_id, notes) AS (VALUES
 ('review_035_guan_jing_service', 'guan_jing', 190, 1, 'Appear', 'gongsun_zan', 'youbeiping', '关靖任公孙瓒长史。确切入仕年月缺载，游戏安排在右北平开局。'),
 ('review_035_liu_yi_service', 'liu_yi_liaodong', 190, 1, 'Appear', 'liaodong', 'xiangping', '本传记柳毅在初平元年与公孙度商议辽东局势。开局取正月。'),
 ('review_035_yang_yi_service', 'yang_yi_liaodong', 190, 1, 'Appear', 'liaodong', 'xiangping', '本传记阳仪在初平元年与公孙度商议辽东局势。开局取正月。'),
 ('review_035_yan_gang_death', 'yan_gang', 192, 12, 'Die', NULL, NULL, '严纲在界桥一役败于麴义，正史有被斩与被俘的异文，月份为游戏排期。'),
 ('review_035_tian_yu_gongsun', 'tian_yu', 194, 1, 'ServeFaction', 'gongsun_zan', 'youbeiping', '田豫因母老离开刘备，后为公孙瓒守东州。游戏用右北平近似部署，起任年月未详。'),
 ('review_035_guan_jing_death', 'guan_jing', 199, 3, 'Die', NULL, NULL, '关靖在易京陷落后战死，随易京战事安排。'),
 ('review_035_tian_yu_xianyu', 'tian_yu', 199, 4, 'ServeFaction', 'wild', 'youbeiping', '公孙瓒败亡后田豫为鲜于辅长史，游戏用右北平在野表示当时的地方归属。'),
 ('review_035_qian_zhao_cao', 'qian_zhao', 204, 9, 'ServeFaction', 'cao_cao', 'ye', '《牵招传》载牵招在袁尚败走后归曹，游戏以该年秋季为近似。'),
 ('review_035_gongsun_du_death', 'gongsun_du', 204, 12, 'Die', NULL, NULL, '《公孙度传》记卒于建安九年，月份缺载。'),
 ('review_035_tian_yu_cao', 'tian_yu', 208, 6, 'ServeFaction', 'cao_cao', 'yingchuan', '田豫受曹操辟为丞相军谋掾，后来任县令。游戏按曹操出任丞相的阶段排期。'),
 ('review_035_gongsun_kang_leaves', 'gongsun_kang', 220, 1, 'BecomeUnavailable', NULL, NULL, '公孙康卒年缺载。公孙恭继任后受魏文帝任命，游戏用 220 年正月作为两阶段的分界。'),
 ('review_035_gongsun_yuan_death', 'gongsun_yuan', 238, 8, 'Die', NULL, NULL, '司马懿平辽东时公孙渊突围失败，卒于景初二年八月。')
)
INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction_id, city_id, notes
FROM stages
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS old
    WHERE old.officer_id = stages.officer_id AND old.event_kind = stages.kind
      AND (old.event_year, old.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

DROP TABLE youzhou_review;
