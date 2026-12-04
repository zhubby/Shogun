CREATE TEMP TABLE wu_civil_official_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    old_notes TEXT NOT NULL,
    biography TEXT NOT NULL,
    notes TEXT NOT NULL
);

INSERT INTO wu_civil_official_review VALUES
 ('gu_tan',
  '顾谭字子默，顾雍之孙。早年与诸葛恪等同为吴太子孙登僚友，顾雍死后曾任太常。二宫之争中，他因党争被流放交州，在流放地去世。',
  '史料依据为《三国志》卷五十二，吴书七　张顾诸葛步传第七。按本传年龄与流放年代推算生卒。',
  '顾谭字子默，吴郡吴县人，顾邵之子、顾雍之孙。年轻时与诸葛恪等侍奉太子孙登，后来先后担任左节度和选曹尚书。顾雍去世数月后，顾谭任太常，主持尚书事务。太子孙和与鲁王孙霸争位时，顾谭上疏请明确储君与藩王的礼制。全琮父子借芍陂论功旧案指控顾承、张休与典军陈恂串通，顾谭也受到牵连。三人被流放交州。顾谭在流放中著《新言》二十篇，后来卒于交趾。',
  '本传载流放第二年卒、年四十二，约 205 年生、246 年卒。游戏以约 223 年在江夏代表早年在武昌东宫任事，以约 244 年建业代表任太常阶段。流放的确切年月缺载，采用约 245 年。'),
 ('ctk_5f20_6e29_32',
  '张温字惠恕，吴郡吴人。孙权任命他为辅义中郎将，遣使蜀汉修好。返吴后参与选举人事，因暨艳案获罪免官，数年后去世。',
  '史料依据为《三国志》卷五十七，吴书十二　虞陆张骆陆吾朱传第十二。与汉太尉张温分列；具体生卒据本传年龄和年代近似。',
  '张温字惠恕，吴郡吴县人，父张允曾为孙权东曹掾。孙权召见张温，任为议郎、选曹尚书，后迁太子太傅。224 年夏，他以辅义中郎将出使蜀汉，奉书通好。返吴后受命赴豫章督办兵员，未能完成。选曹尚书暨艳大幅调整官员品秩，引发争议。张温因荐举暨艳并与他往来而获罪，被斥归本郡。骆统上疏申辩，孙权终未采纳。约六年后，张温病卒。',
  '与汉太尉张温同名。193 年生据黄武三年出使时年三十二推算，卒年约 230 年。应召之年月缺载，游戏取约 223 年，以江夏代表武昌。赴豫章和斥归本郡的确切月份缺载。'),
 ('lu_kai',
  '陆凯字敬风，吴郡吴人，陆氏宗族成员。先后从军、任地方职，孙皓朝任左丞相。他多次进谏，涉及宫室役使和迁都武昌后的负担。',
  '史料依据为《三国志》卷六十一，吴书十六　潘濬陆凯传第十六。本传记建衡元年卒。',
  '陆凯字敬风，吴郡吴县人，是陆逊的族子。黄武初年先后任永兴、诸暨县长，后领兵任建武都尉。242 年与聂友征珠崖、儋耳，250 年与戴烈援西陵。255 年领兵赴零陵，随后任巴丘督，又督武昌右部。孙皓即位后，陆凯任镇西大将军、督巴丘、领荆州牧，266 年八月升左丞相。他反对出兵袭取弋阳，多次上疏请求减轻迁都后的漕运、徭役和宫室开支。269 年十一月病卒，临终仍劝孙皓慎用近臣，举荐陆抗等人。',
  '本传载卒时年七十二，约 198 年生。《孙皓传》载建衡元年十一月卒。游戏以约 222 年会稽代表任永兴、诸暨县长，以南海代表岭南沿海军务，以江陵代表西陵军务，以长沙代表巴丘，以江夏代表武昌。');

UPDATE officers AS officer
SET biography = review.biography,
    notes = CASE WHEN officer.notes = review.old_notes THEN review.notes ELSE officer.notes END
FROM wu_civil_official_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

UPDATE officers
SET birth_year = 198, birth_year_estimated = 1
WHERE id = 'lu_kai' AND birth_year IS NULL AND birth_year_estimated = 0
  AND death_year = 269;

INSERT INTO officers (
    id, name, courtesy_name, native_place, gender,
    leadership, strength, intelligence, politics, charm, confidence, biography, notes
) VALUES (
    'gu_cheng', '顾承', '子直', '吴郡吴县', 'Male',
    73, 62, 68, 63, 64, 'High',
    '顾承字子直，吴郡吴县人，是顾邵之子、顾谭之弟。嘉禾年间与舅父陆瑁同受征召，任骑都尉，领羽林兵。后任吴郡西部都尉，随诸葛恪征山越。241 年芍陂交战中，他与张休率兵抵住魏军。战后任奋威将军，出任京下督。数年后，全琮父子借芍陂论功旧案弹劾张休和顾承。顾承与顾谭、张休同被流放交州，后来去世，年三十七。',
    '生卒年月缺载。初次受征的年份以陆瑁在嘉禾元年受征推定，同征月份和流放月份采用游戏排期。能力数值为游戏设定。'
)
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('gu_cheng', 'role:general'), ('gu_cheng', 'affiliation:eastern_wu'), ('gu_cheng', 'basis:history'),
 ('ctk_5f20_6e29_32', 'basis:history'), ('ctk_5f20_6e29_32', 'role:diplomat'),
 ('lu_kai', 'role:general'), ('lu_kai', 'role:administrator')
ON CONFLICT DO NOTHING;

WITH reviewed_sources(officer_id, page, title, notes) AS (VALUES
 ('gu_tan', '052', '《三国志》卷五十二，顾谭传', '载授职、二宫之争及芍陂论功旧案，流放交州后卒于交趾。'),
 ('gu_tan', '059', '《三国志》卷五十九，孙登传、孙和传', '载孙登东宫僚友名单及顾谭支持将太子和鲁王的礼遇分开。'),
 ('gu_cheng', '052', '《三国志》卷五十二，顾承传、顾谭传', '载顾承与舅父陆瑁同受征召、芍陂战功与流放。'),
 ('gu_cheng', '057', '《三国志》卷五十七，陆瑁传', '嘉禾元年陆瑁受征，可辅助推定顾承的初次任事。'),
 ('ctk_5f20_6e29_32', '057', '《三国志》卷五十七，张温传', '载张温应召、入蜀、督兵豫章和斥归本郡，也载骆统代其申辩。'),
 ('ctk_5f20_6e29_32', '047', '《三国志》卷四十七，吴主传', '黄武三年夏遣张温聘蜀。'),
 ('lu_kai', '061', '《三国志》卷六十一，陆凯传', '载任永兴、诸暨长，领兵、掌巴丘与武昌军务，迁左丞相和上疏纳谏。'),
 ('lu_kai', '047', '《三国志》卷四十七，吴主传', '赤乌五年秋七月遣聂友、陆凯赴珠崖、儋耳，赤乌十三年十二月遣戴烈、陆凯赴西陵。'),
 ('lu_kai', '048', '《三国志》卷四十八，孙皓传', '宝鼎元年八月任左丞相，建衡元年十一月卒。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_062', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || page || '.htm',
       'High', notes
FROM reviewed_sources
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('gu_tan', 'gu_cheng', 'Sibling', 'High', '顾谭与顾承皆为顾邵之子。', 'service_chronology_062'),
 ('gu_cheng', 'gu_tan', 'Sibling', 'High', '顾承为顾谭之弟。', 'service_chronology_062'),
 ('gu_tan', 'sun_deng', 'RulerSubject', 'High', '顾谭为太子孙登的四友之一。', 'service_chronology_062'),
 ('gu_cheng', 'sun_quan', 'RulerSubject', 'High', '孙权征顾承入朝，任为骑都尉。', 'service_chronology_062'),
 ('ctk_5f20_6e29_32', 'sun_quan', 'RulerSubject', 'High', '孙权召用张温，命他以辅义中郎将出使蜀汉。', 'service_chronology_062'),
 ('lu_kai', 'sun_hao', 'RulerSubject', 'High', '孙皓任陆凯为左丞相，陆凯多次上疏进谏。', 'service_chronology_062')
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET event_year = 223, city_id = 'jiangxia',
    notes = '顾谭早年在孙登东宫任职，游戏取约 223 年，以江夏代表武昌。'
WHERE id = 'expansion_003_start_gu_tan' AND event_kind = 'Appear'
  AND (event_year, event_month) = (190, 1) AND faction_id = 'sun_quan' AND city_id = 'jianye'
  AND notes = 'expansion_003 扩充人物初始登场事件';

UPDATE officer_life_events
SET event_year = 223, faction_id = 'sun_quan', city_id = 'jiangxia',
    notes = '张温受孙权征召后任议郎、选曹尚书等职。游戏取约 223 年，以江夏代表武昌。'
WHERE id = 'ctk_start_ctk_5f20_6e29_32' AND event_kind = 'Appear'
  AND (event_year, event_month) = (211, 1) AND faction_id IS NULL AND city_id IS NULL
  AND notes = 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件';

UPDATE officer_life_events
SET event_year = 222, city_id = 'kuaiji',
    notes = '黄武初年先后任永兴、诸暨长，游戏以约 222 年会稽作为起点。'
WHERE id = 'expansion_003_start_lu_kai' AND event_kind = 'Appear'
  AND (event_year, event_month) = (190, 1) AND faction_id = 'sun_quan' AND city_id = 'jianye'
  AND notes = 'expansion_003 扩充人物初始登场事件';

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad200', 'ad208', 'ad220') AND officer_id = 'lu_kai'
  AND faction_id = 'sun_quan' AND source_city_id = 'jianye' AND city_id = 'wu';

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
VALUES
 ('review_062_gu_tan_taichang', 'gu_tan', 244, 4, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '顾雍逝世数月后，顾谭拜太常，主持尚书事务。四月为游戏排期。'),
 ('review_062_gu_tan_exile', 'gu_tan', 245, 12, 'BecomeUnavailable', NULL, NULL, NULL,
  '因芍陂论功事受牵连，与顾承、张休被徙交州。游戏取约 245 年末。'),
 ('review_062_gu_tan_death', 'gu_tan', 246, 12, 'Die', NULL, NULL, NULL,
  '流放第二年卒于交趾，游戏取约 246 年末。'),
 ('review_062_gu_cheng_recruited', 'gu_cheng', 232, 6, 'Appear', 'sun_quan', 'jianye', 79,
  '嘉禾年间与陆瑁同受征召，任骑都尉领羽林兵。游戏据陆瑁传取约 232 年。'),
 ('review_062_gu_cheng_wujun', 'gu_cheng', 234, 8, 'MoveToCity', 'sun_quan', 'wu', NULL,
  '以吴郡西部都尉参与诸葛恪征山越。游戏参照诸葛恪出任丹阳太守的时间排期。'),
 ('review_062_gu_cheng_capital', 'gu_cheng', 241, 5, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '芍陂之战后任奋威将军，出领京下督。以建业代表京口一带，月份为游戏排期。'),
 ('review_062_gu_cheng_exile', 'gu_cheng', 245, 12, 'BecomeUnavailable', NULL, NULL, NULL,
  '与顾谭、张休同被徙交州。游戏取约 245 年末。'),
 ('review_062_zhang_wen_yuzhang', 'ctk_5f20_6e29_32', 224, 8, 'MoveToCity', 'sun_quan', 'yuzhang', NULL,
  '黄武三年夏出使蜀汉，返吴后赴豫章督办兵员。游戏取夏后八月赴任。'),
 ('review_062_zhang_wen_dismissed', 'ctk_5f20_6e29_32', 224, 12, 'BecomeUnavailable', NULL, NULL, NULL,
  '因暨艳案获罪，被斥归本郡。月份缺载，游戏取当年年末。'),
 ('review_062_lu_kai_south', 'lu_kai', 242, 7, 'MoveToCity', 'sun_quan', 'nanhai', NULL,
  '赤乌五年七月与聂友赴珠崖、儋耳，以南海代表岭南沿海驻地。'),
 ('review_062_lu_kai_xiling', 'lu_kai', 250, 12, 'MoveToCity', 'sun_quan', 'jiangling', NULL,
  '赤乌十三年十二月与戴烈赴西陵抵御王基。以江陵代表西陵一带军务。'),
 ('review_062_lu_kai_lingling', 'lu_kai', 255, 1, 'MoveToCity', 'sun_quan', 'lingling', NULL,
  '五凤二年赴零陵讨陈毖，月份为游戏排期。'),
 ('review_062_lu_kai_baqiu', 'lu_kai', 264, 7, 'MoveToCity', 'sun_quan', 'changsha', NULL,
  '孙皓即位后为镇西大将军、都督巴丘，以长沙代表巴丘，按即位月排期。'),
 ('review_062_lu_kai_chancellor', 'lu_kai', 266, 8, 'MoveToCity', 'sun_quan', 'jiangxia', NULL,
  '宝鼎元年八月拜左丞相，时朝廷在武昌，以江夏代表。'),
 ('review_062_lu_kai_jianye', 'lu_kai', 266, 12, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '宝鼎元年十二月，孙皓还都建业。游戏同步安排陆凯还朝。'),
 ('review_062_lu_kai_death', 'lu_kai', 269, 11, 'Die', NULL, NULL, NULL,
  '《孙皓传》载建衡元年十一月陆凯卒。')
ON CONFLICT DO NOTHING;

DROP TABLE wu_civil_official_review;
