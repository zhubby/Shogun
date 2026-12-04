WITH profiles(id, old_biography, biography, old_notes, notes) AS (VALUES
 ('ctk_5f20_2b5ae',
  '张𫖮是袁尚部将。建安九年，袁尚由平原回救邺城，在曹操军追击下失利。张𫖮和马延等临阵投降，袁尚军随即溃散。',
  '张𫖮是袁尚部将。204 年，袁尚正在进攻平原，得知曹操围攻邺城，便率军回援。他在滏水一带受阻，夜间撤至祁山。曹操追兵逼近，张𫖮与马延等临阵归降，袁尚军溃散，袁尚退往中山。',
  '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。原文姓名或排作張顗，后续事迹未详。',
  '《武帝纪》记张𫖮与马延临阵归降，《袁绍传》以马延等概称。𫖮为顗的简化字。字号、籍贯、生卒年月及归降后的经历缺载。160 年为游戏估值，202 年邺城登场为剧本安排。'),
 ('ctk_5f20_5357_31',
  '张南是袁熙部将。袁氏兄弟退奔乌桓时，他与焦触逐袁熙、袁尚，转向曹操，受封列侯。',
  '张南是袁熙部将。205 年正月，曹操在南皮击败袁谭。同月，张南和焦触起兵攻袁熙、袁尚，袁氏兄弟逃往乌桓。焦触号称幽州刺史，率州内郡县转附曹操。《武帝纪》记焦触等人率所据县归降，受封列侯。',
  '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。与蜀汉张南分列。赤壁被周泰所杀是演义情节。',
  '字号、籍贯和生卒年月缺载。160 年为游戏估值。剧本以中山安置袁熙部属，以蓟城代表归曹后的幽州驻地。赤壁被周泰所杀见《三国演义》。'),
 ('ctk_5f20_5357_32',
  '张南字文进，早年与冯习一道从荆州追随刘备入蜀。刘备东征时担任前部督，夷陵战败后遇害。',
  '张南字文进，从荆州随刘备入蜀。刘备东征孙权，在夷陵一带分屯各军，以冯习为大督，张南领前部。222 年，陆逊先火攻蜀军一营，继而调动各部同时进攻。张南在猇亭战败时与冯习等一同战死。',
  '史料依据为《三国志》卷四十五，蜀书十五　邓张宗杨传第十五。用兵与战死亦见《陆逊传》，与袁氏部将张南分列。',
  '籍贯和生年缺载，160 年为游戏估值。初随刘备的时间缺载，游戏取入蜀阶段，在江州登记登场，并按《先主传》所记猇亭战事排定离场。'),
 ('ctk_5f20_8457',
  '张著是赵云部下。汉中之战中，赵云出营接应未归的部队，遇曹军追击。张著受伤，赵云回马将他接回。',
  '张著是赵云部将。219 年，曹操运粮至汉中北山，黄忠领兵取粮，超过约定时间仍未回来。赵云率少数骑兵出营接应，与曹军前锋交战。张著受伤后，赵云策马折返接应他。曹军追到营前，赵云敞开营门、偃旗息鼓，曹军疑有伏兵而退。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。事见《赵云传》裴注引《赵云别传》。',
  '事迹见《赵云传》裴注引《赵云别传》，书中作张着。字号、籍贯、生卒年缺载。160 年为游戏估值，219 年七月在汉中登场是战役收尾阶段的剧本安排。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profiles.old_biography THEN profiles.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profiles.old_notes THEN profiles.notes ELSE officers.notes END
FROM profiles
WHERE officers.id = profiles.id;

WITH sources(officer_id, book, chapter, title, confidence, note) AS (VALUES
 ('ctk_5f20_2b5ae', 'sanguozhi', '001', '《三国志》卷一，武帝纪', 'High', '载建安九年七月，袁尚救邺受挫，马延、张𫖮等临阵归降。'),
 ('ctk_5f20_2b5ae', 'sanguozhi', '006', '《三国志》卷六，袁绍传', 'High', '载袁尚在滏水附近失利，马延等临阵投降，袁尚走中山。'),
 ('ctk_5f20_5357_31', 'sanguozhi', '001', '《三国志》卷一，武帝纪', 'High', '载建安十年正月焦触、张南攻袁熙、袁尚，焦触等降曹，封为列侯。'),
 ('ctk_5f20_5357_31', 'sanguozhi', '006', '《三国志》卷六，袁绍传', 'High', '载袁熙、袁尚为焦触和张南所攻，奔乌丸，焦触率郡县转向曹操。'),
 ('ctk_5f20_5357_31', 'houhanshu', '074b', '《后汉书》卷七十四下，袁绍传附袁谭', 'High', '载焦触、张南攻袁熙、袁尚，袁氏兄弟出奔辽西乌桓。'),
 ('ctk_5f20_5357_32', 'sanguozhi', '045', '《三国志》卷四十五，杨戏传', 'High', '《季汉辅臣赞》附记张南字文进，自荆州随刘备入蜀，征吴时与冯习俱死。'),
 ('ctk_5f20_5357_32', 'sanguozhi', '032', '《三国志》卷三十二，先主传', 'High', '载章武二年六月陆逊在猇亭大破蜀军，冯习、张南等战死。'),
 ('ctk_5f20_5357_32', 'sanguozhi', '058', '《三国志》卷五十八，陆逊传', 'High', '载张南为前部，吴军在夷陵连破蜀营，张南、冯习等被杀。'),
 ('ctk_5f20_8457', 'sanguozhi', '036', '《三国志》卷三十六，赵云传', 'Medium', '裴注引《赵云别传》，载曹操与刘备争夺汉中时赵云接应负伤的部将张着。'),
 ('ctk_5f20_8457', 'sanguozhi', '001', '《三国志》卷一，武帝纪', 'High', '载建安二十四年曹操亲争汉中，同年五月引军还长安。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_102', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
           ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102'
       END || '/OEBPS/Text/' || chapter || '.htm',
       confidence, note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH entries(officer_id, year, month, faction_id, city_id, note) AS (VALUES
 ('ctk_5f20_2b5ae', 202, 5, 'yuan_shao', 'ye',
  '张𫖮见于袁尚救邺之战。游戏在 202 年袁氏交接阶段安排他在邺城登场。'),
 ('ctk_5f20_5357_31', 202, 5, 'yuan_shao', 'zhongshan',
  '史载张南为袁熙部将。早年官历缺载，游戏于袁氏交接阶段以中山安排登场。'),
 ('ctk_5f20_5357_32', 211, 12, 'liu_bei', 'jiangzhou',
  '《季汉辅臣赞》附记张南自荆州随刘备入蜀。游戏取 211 年岁末，江州代表入蜀阶段。'),
 ('ctk_5f20_8457', 219, 7, 'liu_bei', 'hanzhong',
  '《赵云别传》载张著随赵云参与 219 年汉中之战。游戏在曹军撤出汉中后安排登场。')
)
UPDATE officer_life_events
SET event_year = entries.year, event_month = entries.month,
    faction_id = entries.faction_id, city_id = entries.city_id, notes = entries.note
FROM entries
WHERE officer_life_events.id = 'ctk_start_' || entries.officer_id
  AND officer_life_events.officer_id = entries.officer_id
  AND (event_year, event_month, event_kind, loyalty, notes) =
      (190, 1, 'Appear', 76, 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件')
  AND officer_life_events.faction_id IS NULL AND officer_life_events.city_id IS NULL
  AND requires_defeated_faction_id IS NULL;

UPDATE officer_life_events
SET event_month = 6, notes = '《先主传》记章武二年六月陆逊在猇亭击败刘备，张南等战死。'
WHERE (id, officer_id, event_year, event_month, event_kind, notes) =
      ('chronology_016_death_ctk_5f20_5357_32', 'ctk_5f20_5357_32', 222, 12, 'Die',
       '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。')
  AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_102_zhang_yi_cao', 'ctk_5f20_2b5ae', 204, 7, 'ServeFaction', 'cao_cao', 'ye',
  '《武帝纪》记张𫖮在救邺之战归曹。剧本以邺城代表交战地区。'),
 ('review_102_zhang_nan_hebei_cao', 'ctk_5f20_5357_31', 205, 1, 'ServeFaction', 'cao_cao', 'ji',
  '《武帝纪》载建安十年正月张南与焦触攻袁熙、袁尚，随即向曹操归降。游戏以蓟城代表幽州。'),
 ('review_102_zhang_nan_shu_yongan', 'ctk_5f20_5357_32', 221, 7, 'MoveToCity', 'liu_bei', 'yongan',
  '刘备于章武元年七月起兵伐吴，张南随后领前部。游戏以永安代表东征方向。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('ctk_5f20_2b5ae', 'yuan_shang', 'RulerSubject', 'High', '曾随袁尚回救邺城，在曹军追击时归降。', 'service_chronology_102'),
 ('ctk_5f20_2b5ae', 'cao_cao', 'RulerSubject', 'High', '建安九年与马延等临阵归曹。', 'service_chronology_102'),
 ('ctk_5f20_5357_31', 'cao_cao', 'RulerSubject', 'High', '与焦触攻逐袁氏兄弟后，随幽州郡县归曹。', 'service_chronology_102'),
 ('ctk_5f20_5357_32', 'liu_bei', 'RulerSubject', 'High', '从荆州随刘备入蜀，东征吴军时领前部。', 'service_chronology_102'),
 ('ctk_5f20_8457', 'zhao_yun', 'RulerSubject', 'Medium', '《赵云别传》载赵云曾在汉中战事中接应负伤的张著。', 'service_chronology_102')
ON CONFLICT DO NOTHING;
