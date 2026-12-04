CREATE TEMP TABLE late_wei_emperor_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_title TEXT NOT NULL,
    notes TEXT NOT NULL,
    old_appearance_year INTEGER NOT NULL,
    appearance_year INTEGER NOT NULL,
    appearance_month INTEGER NOT NULL,
    appearance_notes TEXT NOT NULL
);

INSERT INTO late_wei_emperor_review VALUES
 ('cao_fang',
  '曹芳字兰卿。魏明帝将其养于宫中，临终立为太子，由曹爽、司马懿辅政。高平陵之变后司马氏掌权，嘉平六年曹芳被废为齐王。入晋后改封邵陵县公。',
  '曹芳字兰卿。魏明帝在宫中抚养曹芳和曹询，235 年封曹芳为齐王。239 年明帝病重，立他为太子，曹芳同日即位，由曹爽、司马懿辅政。249 年曹芳出谒高平陵，司马懿乘机罢免曹爽兄弟，后来诛杀曹爽。254 年，司马师以郭太后之命废曹芳，令其复为齐王。晋受禅后，曹芳改封邵陵县公，274 年去世，谥厉。',
  '《三国志》卷四，齐王芳纪',
  '本纪记曹芳在宫中由魏明帝抚养，宗属缺载。裴注引《魏氏春秋》载任城王曹楷之子一说，引《魏世谱》载泰始十年卒、年四十三，232 年生据此推算。',
  250, 239, 1, '景初三年正月即位，游戏以同年月将其编入洛阳名册。'),
 ('cao_mao',
  '曹髦字彦士，东海定王曹霖之子。曹芳被废后继位。甘露五年，他公开反对司马昭专权，率宫中近卫出宫，被贾充麾下成济所杀。',
  '曹髦字彦士，是魏文帝曹丕之孙、东海定王曹霖之子，少好学，早年获封高贵乡公。254 年曹芳被废后，曹髦受迎入洛阳即位。他曾在太学与博士论经，也与裴秀、钟会等讨论文章。260 年，他为夺回军政权力，召见王沈、王经、王业，随后率宫中随从出宫讨司马昭，在宫门附近被贾充麾下的成济所杀。',
  '《三国志》卷四，高贵乡公纪',
  '本纪载其甘露五年五月卒、年二十，按此估算生于 241 年。裴注引《帝集》自述生于正始三年九月，即 242 年。遇害经过见裴注引《汉晋春秋》等书。',
  259, 254, 10, '正元元年十月即位，游戏以同年月将其编入洛阳名册。'),
 ('cao_huan',
  '曹奂原名曹璜，字景明，燕王曹宇之子。曹髦遇害后即位，咸熙二年禅位司马炎，受封陈留王。魏陈留王一系在晋朝保留奉祀魏宗庙的地位。',
  '曹奂原名曹璜，字景明，是曹操之孙、燕王曹宇之子。258 年封常道乡公。曹髦遇害后，司马炎奉命迎他到洛阳，曹奂于 260 年即位。其在位期间由司马昭主持军政，魏军灭蜀，司马昭进爵晋王。咸熙二年十二月，曹奂将帝位禅给司马炎，改封陈留王，后来居于邺宫。晋廷准他沿用魏朝历法与礼制。',
  '《三国志》卷四，陈留王纪',
  '本纪所记禅位时年二十，246 年生据此估算。裴注引《魏世谱》记太安元年卒、年五十八，月日缺载。太安元年横跨公历 302、303 年，资料保留原纪年。受封后居邺宫及礼制待遇另见《晋书·武帝纪》。',
  264, 260, 6, '景元元年六月即位，游戏以同年月将其编入洛阳名册。');

UPDATE officers AS officer
SET biography = review.biography, notes = review.notes, birth_year_estimated = 1
FROM late_wei_emperor_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_056', review.source_title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm',
       'High', review.notes
FROM late_wei_emperor_review AS review
JOIN officers AS officer ON officer.id = review.officer_id
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id)
SELECT officer_id, 'role:emperor' FROM late_wei_emperor_review
WHERE TRUE
UNION ALL
SELECT officer_id, 'role:ruler' FROM late_wei_emperor_review
WHERE TRUE
ON CONFLICT DO NOTHING;

DELETE FROM officer_tags
WHERE officer_id IN (SELECT officer_id FROM late_wei_emperor_review)
  AND tag_id = 'role:official';

DELETE FROM officer_relationships
WHERE source_officer_id IN (SELECT officer_id FROM late_wei_emperor_review)
  AND target_officer_id = 'cao_cao' AND relationship_kind = 'RulerSubject'
  AND source = 'manual_curated';

UPDATE officer_life_events AS event
SET event_year = review.appearance_year, event_month = review.appearance_month,
    city_id = 'luoyang', notes = review.appearance_notes
FROM late_wei_emperor_review AS review
WHERE event.id = 'expansion_003_start_' || review.officer_id
  AND (event.event_year, event.event_month) = (review.old_appearance_year, 1)
  AND event.event_kind = 'Appear' AND event.faction_id = 'cao_cao' AND event.city_id = 'xuchang'
  AND event.notes = 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。';

UPDATE officer_life_events
SET event_month = 5, notes = '甘露五年五月遇害，游戏采用本纪所载月份。'
WHERE id = 'chronology_016_death_cao_mao' AND event_kind = 'Die'
  AND (event_year, event_month) = (260, 12)
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

DROP TABLE late_wei_emperor_review;
