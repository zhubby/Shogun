UPDATE officers
SET biography = '蔡邕字伯喈，陈留圉人，少从胡广受学，通经史、天文与音律。175 年，他与杨赐、马日磾等奏请校订经文，亲书校定文字，供工匠刻石立于洛阳太学门外，后称熹平石经。178 年，他因应诏直言及朝臣构陷获罪，流徙五原。次年获赦后，又因得罪五原太守王智而避居吴地。189 年董卓强令他入幕，随后任侍中。190 年任左中郎将，随汉献帝迁都长安。192 年董卓被诛，蔡邕在王允面前叹息，被交廷尉治罪。他请求以黥刑、刖刑代死，以便续修汉史。王允未许，蔡邕死于狱中。蔡琰是他的女儿。顾雍曾从他学琴书，王粲也曾受他赏识。',
    notes = '生年据初平三年卒、享年六十一折算。五原获赦后在吴会一带避难，180 年开局以吴城代表流寓地。董卓征召取 189 年秋，确切月份缺载。初平三年四月董卓死，六月王允被杀，蔡邕的卒月游戏约取五月。能力数值为游戏设定。'
WHERE id = 'cai_yong'
  AND biography = '蔡邕字伯喈，陈留圉人。通经史音律，参与校订经文并刊刻熹平石经。董卓执政后征召他，官至左中郎将。董卓死后，王允将他下狱，蔡邕死于狱中。'
  AND notes = '史料依据为《后汉书》卷六十下，列传第五十下。生年据卒年与本传年龄推算。';

UPDATE officers
SET biography = '蔡琰是陈留郡人，蔡邕之女，字文姬，另有昭姬之称。她通音律，擅文辞，初嫁河东卫仲道，夫亡后归家。汉献帝兴平年间，她在战乱中被掳，在南匈奴居十二年并生二子。曹操以金璧赎她归汉，后来她嫁给屯田都尉董祀。董祀获罪当死，蔡琰亲见曹操陈情，曹操下令追回处刑文书。父亲旧藏散失后，她凭记忆写录四百余篇典籍。《后汉书》载其感伤乱离所作的两首《悲愤诗》。',
    notes = '生卒缺载。189 年冬的陈留登场是玩法安排。被掳发生于兴平年间，游戏约取 195 年末，依在南匈奴十二年推置 207 年末回到许昌。许昌代表归汉后的活动地点。能力数值为游戏设定。'
WHERE id = 'cai_yan'
  AND biography = '蔡琰是蔡邕之女，通音律与文辞。初嫁卫仲道，夫亡归家，汉末乱中被掳，在南匈奴居十二年并生二子。曹操以金璧赎回，后嫁董祀，并为董祀求免死罪。'
  AND notes = '史料依据为《后汉书》卷八十四，列女传第七十四。本传作字文姬，另有昭姬之称。';

UPDATE officers
SET biography = '王粲字仲宣，山阳高平人。汉献帝迁都后，他到了长安，得到蔡邕赏识。十七岁时，王粲谢绝司徒府征辟和黄门侍郎任命，赴荆州依附刘表。208 年刘表去世，王粲劝刘琮归降曹操。曹操辟他为丞相掾，赐爵关内侯，后迁军谋祭酒。曹操受封魏公后，王粲任侍中，与卫觊掌典章制度。216 年随曹操征孙权，次年春在途中病逝。其传世作品有《登楼赋》《七哀诗》等。',
    notes = '生年据建安二十二年卒、享年四十一折算。赴荆州约在 193 年，确切月份缺载，游戏取岁末襄阳。转仕对应建安十三年九月刘琮降曹，战役以荆州势力失城为条件，许昌为曹氏部署地点。卒月缺载，游戏取 217 年春末。能力数值为游戏设定。'
WHERE id = 'wang_can'
  AND biography = '王粲字仲宣，山阳高平人，汉末避乱到荆州。刘表死后劝刘琮归曹，入魏国任侍中，参与典章议定。文章以《登楼赋》《七哀诗》等流传。'
  AND notes = '史料依据为《三国志》卷二十一，魏书二十一　王卫二刘傅传第二十一。本传记建安二十二年卒，出生据享年折算。';

UPDATE officers
SET biography = '祢衡字正平，平原般人。兴平年间避乱荆州，建安初到许下，与孔融、杨修交好，孔融曾上疏举荐他。曹操召他为鼓史，他击《渔阳参挝》，后来被送往刘表处。刘表起初礼遇祢衡，请他撰改章奏。祢衡得罪刘表后被送往江夏太守黄祖处，为黄祖撰写文书，又在黄祖长子黄射的宴席上写下《鹦鹉赋》。后因席间言语触怒黄祖而被杀，年二十六。',
    notes = '本传记建安初到许下、遇害时年二十六，生卒纪年缺载。游戏约取 173 年生、198 年卒，据此安排约 196 年在许昌登场，197 年到襄阳，次年到江夏。史载往来次序，月份取游戏排期。能力数值为游戏设定。',
    birth_year = 173,
    birth_year_estimated = 1,
    death_year = 198,
    death_year_estimated = 1
WHERE id = 'mi_heng'
  AND biography = '祢衡字正平，平原般人。善文辩而性刚，孔融曾荐于曹操。他先后到刘表、黄祖处，因触怒黄祖被杀，留下《鹦鹉赋》。'
  AND notes = '史料依据为《后汉书》卷八十下，文苑列传第七十下。本传记遇害时年二十六，确切纪年不详。'
  AND birth_year IS NULL AND death_year IS NULL;

WITH stats(officer_id, leadership, strength, intelligence, politics, charm) AS (VALUES
 ('cai_yong', 33, 24, 91, 82, 80),
 ('cai_yan', 24, 18, 87, 69, 82),
 ('wang_can', 37, 25, 88, 78, 71),
 ('mi_heng', 28, 24, 87, 62, 52)
)
UPDATE officers
SET (leadership, strength, intelligence, politics, charm) =
    (stats.leadership, stats.strength, stats.intelligence, stats.politics, stats.charm)
FROM stats
WHERE officers.id = stats.officer_id AND (
    (officers.id = 'cai_yan' AND (officers.leadership, officers.strength, officers.intelligence, officers.politics, officers.charm) = (24, 18, 62, 66, 78))
    OR (officers.id <> 'cai_yan' AND (officers.leadership, officers.strength, officers.intelligence, officers.politics, officers.charm) = (48, 32, 72, 76, 68))
);

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('cai_yong', 'role:scholar'), ('cai_yong', 'affiliation:dong_zhuo'),
 ('cai_yan', 'role:poet'), ('cai_yan', 'role:scholar'),
 ('wang_can', 'role:poet'), ('wang_can', 'affiliation:liu_biao'),
 ('mi_heng', 'role:poet'), ('mi_heng', 'affiliation:liu_biao'), ('mi_heng', 'region:jingzhou')
ON CONFLICT DO NOTHING;

DELETE FROM officer_tags
WHERE (officer_id, tag_id) IN (('mi_heng', 'role:official'), ('mi_heng', 'affiliation:han_court'));

WITH sources(officer_id, book, chapter, title, confidence, notes) AS (VALUES
 ('cai_yong', 'houhanshu', '060b', '《后汉书》卷六十下，蔡邕传', 'High', '载胡广授业、亲书石经、流徙、归吴、董卓征召和狱死。'),
 ('cai_yong', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', 'High', '载初平元年二月迁都、三月献帝入长安，初平三年四月董卓被诛、六月王允被杀。'),
 ('cai_yong', 'sanguozhi', '052', '《三国志》卷五十二，顾雍传注引《吴录》', 'High', '蔡邕自朔方归后避怨于吴，顾雍从其学琴书。'),
 ('cai_yong', 'sanguozhi', '021', '《三国志》卷二十一，王粲传', 'High', '献帝迁都长安后，蔡邕见王粲而赏识其才。'),
 ('cai_yan', 'houhanshu', '084', '《后汉书》卷八十四，董祀妻蔡琰传', 'High', '载蔡琰家世、婚姻、居南匈奴十二年、赎归、救董祀、默记遗书与《悲愤诗》。本传作文姬，注引《列女后传》作昭姬。'),
 ('wang_can', 'sanguozhi', '021', '《三国志》卷二十一，王粲传及卫觊传', 'High', '载王粲辞辟、投刘表、劝刘琮降曹、任侍中掌制度和建安二十二年春卒。'),
 ('wang_can', 'sanguozhi', '001', '《三国志》卷一，武帝纪', 'High', '建安十三年八月刘表卒，九月刘琮降曹。建安二十二年三月曹操自濡须方向还军。'),
 ('mi_heng', 'houhanshu', '080b', '《后汉书》卷八十下，祢衡传', 'High', '载兴平间避难、建安初来许、孔融荐举、任鼓史、往荆州和江夏、作赋及遇害。'),
 ('mi_heng', 'sanguozhi', '012', '《三国志》卷十二，孔融传注引《续汉书》', 'Medium', '孔融狱案引文提及祢衡与孔融往来。传记以《后汉书》为主。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_072', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
           ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102'
       END || '/OEBPS/Text/' || chapter || '.htm',
       confidence, notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

DELETE FROM officer_relationships
WHERE (source_officer_id, target_officer_id, relationship_kind, source, notes) =
      ('mi_heng', 'han_xian_di', 'RulerSubject', 'manual_curated',
       '祢衡为汉末名士，以才气和狂狷著称，因触怒权贵辗转至荆州，终被黄祖杀害。');

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('cai_yong', 'ctk_5218_5b8f', 'RulerSubject', 'High', '汉灵帝朝任议郎，参与校书及奏定经文。', 'service_chronology_072'),
 ('cai_yong', 'dong_zhuo', 'RulerSubject', 'High', '董卓任司空时征辟蔡邕，先署祭酒。', 'service_chronology_072'),
 ('wang_can', 'liu_biao', 'RulerSubject', 'High', '王粲辞汉廷任命，赴荆州依刘表。', 'service_chronology_072'),
 ('mi_heng', 'liu_biao', 'RulerSubject', 'High', '刘表曾以宾礼相待，命祢衡修订章奏。', 'service_chronology_072'),
 ('mi_heng', 'huang_zu', 'RulerSubject', 'High', '祢衡入黄祖幕府撰写文书。', 'service_chronology_072')
ON CONFLICT DO NOTHING;

DELETE FROM scenario_officer_postings
WHERE (scenario_id, officer_id, faction_id, source_city_id, city_id) =
      ('ad180', 'cai_yong', 'han_court', 'luoyang', 'chenliu');

DELETE FROM officer_life_events
WHERE (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) IN (
 ('ad180_cai_yong_luoyang', 'cai_yong', 180, 1, 'ServeFaction', 'han_court', 'luoyang', 78, '太平道将兴剧本灵帝朝初始归属'),
 ('expansion_003_start_cai_yong', 'cai_yong', 190, 1, 'Appear', 'han_court', 'luoyang', 76, 'expansion_003 扩充人物初始登场事件'),
 ('expansion_003_start_cai_yan', 'cai_yan', 190, 1, 'Appear', 'han_court', 'luoyang', 76, 'expansion_003 扩充人物初始登场事件'),
 ('expansion_003_start_wang_can', 'wang_can', 190, 1, 'Appear', 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件'),
 ('expansion_003_start_mi_heng', 'mi_heng', 190, 1, 'Appear', 'han_court', 'luoyang', 76, 'expansion_003 扩充人物初始登场事件')
)
AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes, requires_defeated_faction_id)
VALUES
 ('review_072_cai_yong_wu', 'cai_yong', 180, 1, 'Appear', 'wild', 'wu', 75,
  '蔡邕自五原获赦后避居吴会。开局以吴城代表流寓地。', NULL),
 ('review_072_cai_yong_dong_zhuo', 'cai_yong', 189, 9, 'ServeFaction', 'dong_zhuo', 'luoyang', 74,
  '董卓任司空时征辟蔡邕，月份约取 189 年秋。', NULL),
 ('review_072_cai_yong_changan', 'cai_yong', 190, 3, 'MoveToCity', 'dong_zhuo', 'changan', NULL,
  '蔡邕任左中郎将，随献帝迁都长安。献帝三月入长安。', NULL),
 ('review_072_cai_yong_death', 'cai_yong', 192, 5, 'Die', NULL, NULL, NULL,
  '董卓被诛后，王允将蔡邕下狱，蔡邕于初平三年死于狱中。游戏约取五月。', NULL),
 ('review_072_cai_yan_chenliu', 'cai_yan', 189, 12, 'Appear', 'wild', 'chenliu', 75,
  '蔡琰是陈留郡人。游戏在讨董开局前安排她以在野身份登场。', NULL),
 ('review_072_cai_yan_captured', 'cai_yan', 195, 12, 'BecomeUnavailable', NULL, NULL, NULL,
  '蔡琰兴平年间被掳，此后在南匈奴居十二年。游戏约取 195 年末。', NULL),
 ('review_072_cai_yan_return', 'cai_yan', 207, 12, 'Appear', 'wild', 'xuchang', 75,
  '曹操遣使以金璧赎回蔡琰。游戏约取 207 年末，以许昌代表归汉后的活动地点。', NULL),
 ('review_072_wang_can_changan', 'wang_can', 190, 3, 'Appear', 'wild', 'changan', 75,
  '王粲于汉献帝西迁后徙居长安。游戏从献帝入长安的月份排期。', NULL),
 ('review_072_wang_can_liu_biao', 'wang_can', 193, 12, 'ServeFaction', 'liu_biao', 'xiangyang', 75,
  '王粲十七岁辞汉廷任命，赴荆州依刘表。游戏约取 193 年末襄阳。', NULL),
 ('review_072_wang_can_cao_cao', 'wang_can', 208, 9, 'ServeFaction', 'cao_cao', 'xuchang', 82,
  '刘琮降曹后，曹操任王粲为丞相掾。游戏待刘表势力失去全部城池后执行。', 'liu_biao'),
 ('review_072_wang_can_death', 'wang_can', 217, 3, 'Die', NULL, NULL, NULL,
  '王粲在随曹操征孙权途中病卒，本传载建安二十二年春，游戏取三月。', NULL),
 ('review_072_mi_heng_xuchang', 'mi_heng', 196, 9, 'Appear', 'wild', 'xuchang', 75,
  '祢衡建安初来游许下。游戏取献帝迁许后的九月。', NULL),
 ('review_072_mi_heng_liu_biao', 'mi_heng', 197, 12, 'ServeFaction', 'liu_biao', 'xiangyang', 72,
  '曹操将祢衡送往刘表处。游戏约取 197 年末襄阳。', NULL),
 ('review_072_mi_heng_jiangxia', 'mi_heng', 198, 3, 'MoveToCity', 'liu_biao', 'jiangxia', NULL,
  '祢衡离襄阳后，为江夏太守黄祖撰写文书。游戏约取 198 年春。', NULL),
 ('review_072_mi_heng_death', 'mi_heng', 198, 12, 'Die', NULL, NULL, NULL,
  '祢衡在江夏遇害，享年二十六，确切纪年缺载。游戏约取 198 年末。', NULL)
ON CONFLICT DO NOTHING;
