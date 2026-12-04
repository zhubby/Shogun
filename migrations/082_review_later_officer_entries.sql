WITH profiles(id, previous_biography, biography, notes) AS (VALUES
 ('sima_wang',
  '司马望字子初，是司马孚之子，出继司马朗。魏朝时领雍凉军务，多次防御蜀汉北伐。入晋后封义阳王，官至太尉。',
  '司马望字子初，河内温县人，司马孚之子，出继伯父司马朗。早年举孝廉，历任平阳太守、洛阳典农中郎将，随司马懿处置王凌举兵一事，获封永安亭侯。曹髦常召他和裴秀、钟会等人谈论文章。司马望后来请求出镇，任征西将军、督雍凉二州诸军。257 年，他与邓艾在长城一带拒守姜维。回朝后历任卫将军、骠骑将军和司徒。晋初封义阳王，升太尉和大司马，曾出兵应对孙吴进犯寿春，271 年去世。',
  '205 年生据泰始七年卒、享年六十七折算。《武帝纪》记卒于六月。游戏以约 251 年五月洛阳表示入仕后的军务阶段，以约 257 年长安表示雍凉督军。晋初军务在游戏中由曹魏一系承接。'),
 ('sima_zhou',
  '司马伷字子将，司马懿之子，先仕魏，入晋后封琅邪王，镇徐州。晋军伐吴时由涂中进兵，孙皓投降时也向他一方送交文书。',
  '司马伷字子将，河内温县人，司马懿与伏夫人之子。曹魏正始初封南安亭侯，后为宁朔将军，监守邺城，历任兖州刺史、征虏将军。晋初封东莞王，曾任尚书右仆射。269 年出镇下邳，都督徐州诸军，后来改封琅邪王。晋军伐吴时，他率部从涂中进军，孙皓派使者向他送交玺绶和请降书。平吴后加督青州诸军，位至大将军，283 年去世。',
  '227 年生据太康四年卒、享年五十七折算。《武帝纪》记卒于五月。驻邺月年缺载，游戏取 245 年成年时登场。晋朝驻防在游戏中由曹魏一系承接。'),
 ('wang_su',
  '王肃字子雍，王朗之子，继承父爵。魏时历任散骑黄门侍郎、太常等职，研治经书并撰礼仪议论。女儿王元姬嫁司马昭。',
  '王肃字子雍，东海郯县人，是王朗之子。王朗在信中记他出生于会稽。十八岁时向宋忠学习《太玄》，后来自己作解。曹丕时任散骑黄门侍郎，曹叡时升散骑常侍。曹真伐蜀遇雨，王肃上疏指出运粮、行军困难，朝廷遂止兵。此后历任广平太守、太常和中领军。王肃注解《尚书》《诗》《论语》及礼经，也撰文讨论宗庙祭祀和丧服礼制。他的女儿王元姬嫁给司马昭。王肃于 256 年去世，谥景侯。',
  '195 年据甘露元年卒、《三国志·方技传》载享年六十二折算。黄初年间初任散骑黄门侍郎，游戏约取 222 年洛阳。卒月游戏取岁末。'),
 ('xin_xianying',
  '辛宪英是辛毗之女、羊耽之妻。高平陵之变时，她劝弟弟辛敞尽职；钟会出征蜀汉前，又提醒儿子羊琇留心其举止、谨守职分。',
  '辛宪英是辛毗之女，嫁给羊耽。217 年曹丕受封为魏太子，辛毗告诉她曹丕欣喜的情形，她认为继承社稷更该有忧惧之心。249 年高平陵之变时，辛敞担心出城追随曹爽会惹祸，她劝弟弟承担参军职守。钟会领军伐蜀，她向羊祜说起对钟会的疑虑，又嘱咐随军的儿子羊琇谨守职分。羊琇在钟会兵败后平安还家。辛宪英于 269 年去世，享年七十九。',
  '《晋书》载辛氏字宪英，称陇西人。《三国志·辛毗传》记其家由陇西迁颍川阳翟。191 年据享年折算。游戏按 217 年十月曹丕获立之事安排她在颍川登场，归属表示家族所在势力。卒月游戏取岁末。'),
 ('xun_song',
  '荀崧字景猷，颍川临颍人。曾在西晋任官，后来渡江仕东晋，参与礼制和经学事务。守宛城受围时，女儿荀灌曾突围求援。',
  '荀崧字景猷，颍川临颍人，是荀彧的玄孙。西晋时袭安陵乡侯，任濮阳王司马允的文学。洛阳陷落后，他奉荀藩之命办理江北军务，后镇宛城，被杜曾围困。守城乏粮时，女儿荀灌突围，石览和周访所遣援军解围。东晋建立后，荀崧任尚书仆射，与刁协制定朝廷礼仪，任太常时又奏请增设经学博士。苏峻之乱中，他随侍晋成帝，叛军平定后病逝，谥敬。',
  '《晋书》本传作咸和三年卒，同传记他在咸和四年二月仍随侍成帝。游戏采用约 329 年卒，约 262 年生据享年六十七折算。濮阳王于 277 年受封，任其文学年月缺载，游戏取 280 年在颍川登场。')
)
UPDATE officers
SET biography = profiles.biography, notes = profiles.notes
FROM profiles
WHERE officers.id = profiles.id
  AND officers.biography = profiles.previous_biography
  AND officers.notes LIKE '史料依据为%';

UPDATE officers SET courtesy_name = '宪英'
WHERE id = 'xin_xianying' AND courtesy_name IS NULL;

UPDATE officers SET death_year_estimated = 1
WHERE id = 'xun_song' AND death_year = 329 AND death_year_estimated = 0;

WITH sources(officer_id, book, chapter, title, notes) AS (VALUES
 ('sima_wang', 'jinshu', '1167.html', '《晋书》卷三十七，义阳成王望传', '载出继司马朗、早年任官、讨王凌、出督雍凉、封王与卒年。'),
 ('sima_wang', 'jinshu', '1133.html', '《晋书》卷三，武帝纪', '载泰始七年六月大司马义阳王司马望卒。'),
 ('sima_wang', 'sanguozhi', '044.htm', '《三国志》卷四十四，姜维传', '载延熙二十年司马望、邓艾与姜维在长城一带相持。'),
 ('sima_wang', 'sanguozhi', '004.htm', '《三国志》卷四，高贵乡公纪及陈留王纪', '裴注引《晋诸公赞》载曹髦召司马望等讲宴。陈留王纪载司马望先后升骠骑将军、司徒。'),
 ('sima_zhou', 'jinshu', '1168.html', '《晋书》卷三十八，琅邪武王伷传', '载父母、正始初封爵、监守邺城、镇下邳与平吴。'),
 ('sima_zhou', 'jinshu', '1133.html', '《晋书》卷三，武帝纪', '载泰始五年二月督徐州诸军、咸宁三年八月徙封琅邪王及太康四年五月卒。'),
 ('wang_su', 'sanguozhi', '013.htm', '《三国志》卷十三，王朗传附王肃', '载随宋忠求学、仕魏、经注、奏议及甘露元年卒。裴注引王朗书载出生于会稽。'),
 ('wang_su', 'sanguozhi', '029.htm', '《三国志》卷二十九，方技传朱建平传', '载王肃病笃时年六十二。'),
 ('xin_xianying', 'jinshu', '1226.html', '《晋书》卷九十六，羊耽妻辛氏传', '载字宪英、亲属、高平陵之变与钟会伐蜀时的判断及泰始五年卒。'),
 ('xin_xianying', 'sanguozhi', '025.htm', '《三国志》卷二十五，辛毗传', '记其家由陇西迁颍川，裴注引夏侯湛所作辛宪英传。'),
 ('xin_xianying', 'sanguozhi', '001.htm', '《三国志》卷一，武帝纪', '载建安二十二年十月曹丕立为魏太子。'),
 ('xun_song', 'jinshu', '1205.html', '《晋书》卷七十五，荀崧传', '载荀氏家世、荀崧仕历、荀灌求援及制定东晋礼制、增设经学博士等事。'),
 ('xun_song', 'jinshu', '1137.html', '《晋书》卷七，成帝纪', '载咸和四年二月晋军奉成帝见温峤。荀崧本传记他此时随侍。'),
 ('xun_song', 'jinshu', '1133.html', '《晋书》卷三，武帝纪', '载咸宁三年八月司马允受封濮阳王。'),
 ('xun_song', 'jinshu', '1226.html', '《晋书》卷九十六，荀崧小女灌传', '载荀灌率人突围，向石览与周访求援。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_082', title,
       CASE book
           WHEN 'jinshu' THEN 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/'
           ELSE 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/'
       END || chapter,
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

DELETE FROM officer_relationships
WHERE target_officer_id = 'cao_cao' AND relationship_kind = 'RulerSubject'
  AND confidence = 'High' AND source = 'manual_curated'
  AND (source_officer_id, notes) IN (
    ('sima_wang', '司马望为司马氏宗族将领，魏晋之际镇守关中和西线。'),
    ('sima_zhou', '司马伷为司马懿之子，西晋宗室，参与魏晋之际军事政治。'),
    ('wang_su', '王肃为曹魏经学家和官员，王元姬之父，参与礼制学术争论。'),
    ('xun_song', '荀崧为西晋官员，荀氏名门之后，其女荀灌突围求援的故事最知名。')
  );

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('sima_wang', 'cao_mao', 'RulerSubject', 'High', '曹髦在位时常召司马望讲宴论学。', 'service_chronology_082'),
 ('sima_wang', 'sima_yan', 'RulerSubject', 'High', '司马炎封司马望为义阳王，后进位太尉、大司马。', 'service_chronology_082'),
 ('sima_zhou', 'sima_yi', 'ParentChild', 'High', '司马伷为司马懿与伏夫人之子。', 'service_chronology_082'),
 ('sima_yi', 'sima_zhou', 'ParentChild', 'High', '司马懿与伏夫人生司马伷。', 'service_chronology_082'),
 ('sima_zhou', 'cao_fang', 'RulerSubject', 'High', '曹芳正始初，司马伷封南安亭侯。', 'service_chronology_082'),
 ('sima_zhou', 'sima_yan', 'RulerSubject', 'High', '司马炎封司马伷为东莞王，后改封琅邪王，命他率军伐吴。', 'service_chronology_082'),
 ('wang_su', 'cao_pi', 'RulerSubject', 'High', '曹丕黄初年间，王肃为散骑黄门侍郎。', 'service_chronology_082'),
 ('wang_su', 'cao_rui', 'RulerSubject', 'High', '曹叡在位时，王肃任散骑常侍，就用兵、官制与礼制进言。', 'service_chronology_082'),
 ('xun_song', 'xun_guan', 'ParentChild', 'High', '荀灌为荀崧之女，曾出城求援解宛城之围。', 'service_chronology_082')
ON CONFLICT DO NOTHING;

DELETE FROM officer_tags WHERE officer_id = 'xun_song' AND tag_id = 'affiliation:cao_wei';

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('sima_wang', 'affiliation:western_jin'), ('sima_wang', 'context:jin_transition'), ('sima_wang', 'role:general'),
       ('sima_zhou', 'affiliation:western_jin'), ('sima_zhou', 'context:jin_transition'), ('sima_zhou', 'role:general'),
       ('wang_su', 'role:scholar'), ('xun_song', 'affiliation:western_jin'), ('xun_song', 'role:scholar')
ON CONFLICT DO NOTHING;

WITH entries(officer_id, entry_year, entry_month, faction, city, notes) AS (VALUES
 ('sima_wang', 251, 5, 'cao_cao', 'luoyang', '本传记先任洛阳典农中郎将，后从司马懿讨王凌。游戏取该役前后的五月在洛阳登场。'),
 ('sima_zhou', 245, 1, 'cao_cao', 'ye', '正始初封南安亭侯，后为宁朔将军监守邺。确切任官年月未详，游戏取成年当年在邺登场。'),
 ('wang_su', 222, 1, 'cao_cao', 'luoyang', '黄初年间任散骑黄门侍郎，游戏约取 222 年初在洛阳登场。'),
 ('xin_xianying', 217, 10, 'cao_cao', 'yingchuan', '《晋书》记她评论曹丕被立为魏太子一事。按曹丕于 217 年十月获立排期，以颍川代表其家族驻地。'),
 ('xun_song', 280, 1, 'wild', 'yingchuan', '《晋书》记荀崧早年任濮阳王文学。游戏按成年且濮阳王已受封的时间，在颍川以在野状态登场。')
)
UPDATE officer_life_events
SET event_year = entries.entry_year, event_month = entries.entry_month,
    faction_id = entries.faction, city_id = entries.city, notes = entries.notes
FROM entries
WHERE officer_life_events.id = 'expansion_003_start_' || entries.officer_id
  AND officer_life_events.officer_id = entries.officer_id
  AND (event_year, event_month, event_kind, faction_id, city_id, loyalty, officer_life_events.notes) =
      (190, 1, 'Appear', 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件')
  AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_082_sima_wang_changan', 'sima_wang', 257, 1, 'MoveToCity', 'cao_cao', 'changan',
  '《姜维传》载 257 年司马望与邓艾据长城以拒姜维。游戏于年初移驻长安，代表关中督军阶段。'),
 ('review_082_sima_wang_luoyang', 'sima_wang', 264, 8, 'MoveToCity', 'cao_cao', 'luoyang',
  '《陈留王纪》记咸熙元年八月，司马望由卫将军升骠骑将军。游戏取此时回洛阳。'),
 ('review_082_sima_zhou_xiapi', 'sima_zhou', 269, 2, 'MoveToCity', 'cao_cao', 'xiapi',
  '《武帝纪》记泰始五年二月司马伷督徐州诸军，本传记他继卫瓘镇下邳。游戏以曹魏一系承接西晋驻防。'),
 ('review_082_sima_wang_death', 'sima_wang', 271, 6, 'Die', NULL, NULL,
  '《武帝纪》载泰始七年六月义阳王司马望薨。'),
 ('review_082_sima_zhou_death', 'sima_zhou', 283, 5, 'Die', NULL, NULL,
  '《武帝纪》载太康四年五月琅邪王司马伷薨。'),
 ('review_082_wang_su_death', 'wang_su', 256, 12, 'Die', NULL, NULL,
  '本传载王肃卒于甘露元年，游戏于岁末登记。'),
 ('review_082_xin_xianying_death', 'xin_xianying', 269, 12, 'Die', NULL, NULL,
  '《晋书》本传载辛宪英卒于泰始五年，游戏于岁末登记。'),
 ('review_082_xun_song_death', 'xun_song', 329, 12, 'Die', NULL, NULL,
  '本传作咸和三年卒，与随侍成帝的记载相抵牾。游戏采用咸和四年岁末登记。')
ON CONFLICT DO NOTHING;
