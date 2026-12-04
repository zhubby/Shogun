CREATE TEMP TABLE late_wei_commander_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_title TEXT NOT NULL,
    source_url TEXT NOT NULL,
    notes TEXT NOT NULL
);

INSERT INTO late_wei_commander_review VALUES
 ('deng_ai',
  '邓艾字士载，义阳棘阳人。早年经司马懿擢用，经营淮南屯田，后在陇右多次与姜维交战。263年率军经阴平入蜀、破绵竹，刘禅出降。次年受钟会构陷被捕，途中被魏军杀死。',
  '邓艾字士载，义阳棘阳人。早年为屯田属吏，经司马懿征辟，迁尚书郎。他踏勘陈、项至寿春一带的水土，建议兴修水利、开田积粮。241 年广开漕渠，为淮南输粮调兵提供水路。任南安太守后，他多次在陇右迎击姜维。263 年他经阴平入蜀，在绵竹击败诸葛瞻，随后受刘禅投降。次年被征入朝，钟会败亡后，卫瓘遣田续追杀邓艾与其子邓忠。',
  '《三国志》卷二十八，邓艾传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/028.htm',
  '生年 197 为估算。裴注引《世语》载早年为襄城典农部民，游戏取约 215 年在颍川登场，以寿春代表淮南水利军务，以陇西代表南安一带军务。能力数值为游戏设定。'),
 ('zhong_hui',
  '钟会字士季，钟繇之子。魏朝任官，参与司马师、司马昭的军政谋议。263年与邓艾等灭蜀，随后扣押邓艾，并与姜维谋在成都起事，兵变时被杀。',
  '钟会字士季，颍川长社人，钟繇幼子。魏正始年间任秘书郎，后来参与司马师与司马昭的军政谋议。诸葛诞据寿春起兵时，他参与谋划平乱。263 年钟会率魏军由斜谷、骆谷进取汉中，又与姜维相持于剑阁。刘禅降后，他奏报邓艾有反状并将其拘押，继而与姜维在成都举兵。264 年部下军士哗变，钟会与姜维均被杀。',
  '《三国志》卷二十八，钟会传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/028.htm',
  '本传记死时年四十，225 年生据此折算。秘书郎的确切任官年月缺载，游戏取约 243 年洛阳。能力数值为游戏设定。'),
 ('yang_hu',
  '羊祜字叔子，泰山南城人。出镇荆州时经营屯田、安抚当地，并与吴将陆抗相持。后来建议晋廷伐吴，临终推荐杜预接掌荆州军务。',
  '羊祜字叔子，泰山南城人，羊徽瑜之弟。早年数次辞辟，司马昭任大将军时经公车征拜中书侍郎。西晋建立后，羊祜于 269 年出镇襄阳，督荆州诸军，兴办屯田，安抚边民，与吴将陆抗隔境相持。他向晋廷陈述伐吴之策，278 年病重时推荐杜预接掌荆州军务，随后去世。',
  '《晋书》卷三十四，羊祜传',
  'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1164.html',
  '221 年生依享年折算。任中书侍郎在司马昭任大将军以后、曹髦在位时，游戏取约 256 年洛阳。西晋军务沿用游戏内曹魏势力槽位表示。'),
 ('du_yu',
  '杜预字元凯，京兆杜陵人。在西晋接任荆州军务，力主乘势伐吴，进兵江陵，参与完成统一。归镇后兴修水利、整顿地方，也著《春秋左氏经传集解》。',
  '杜预字元凯，京兆杜陵人。司马昭掌政后，他娶高陆公主，任尚书郎。263 年随钟会伐蜀，任镇西长史，成都兵变中得以脱身。入晋后参与修订律令。278 年接掌荆州军务，后来率军攻取江陵，参与平吴。回镇后，他修治水道与灌溉工程，也撰有《春秋左氏经传集解》。晚年受召入朝，行至邓县去世。',
  '《晋书》卷三十四，杜预传',
  'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1164.html',
  '222 年生依享年折算。尚书郎授官年月缺载，游戏取约 256 年洛阳，以长安代表随军伐蜀的集结地。西晋军务沿用游戏内曹魏势力槽位表示。'),
 ('ctk_5f20_7279',
  '张特字子产，涿郡人。诸葛恪围合肥新城时，他以暂议归降争取时间，修补城防，继续固守，直至吴军退走。',
  '张特字子产，涿郡人，早年在诸葛诞麾下任牙门将。毌丘俭接掌东线军务后，命他屯守合肥新城。253 年诸葛恪围城，张特与乐方等率兵坚守。他以商议投降争取时间，夜间拆取木材修补缺口，次日继续迎战。吴军久攻未克，撤围而退。曹魏随后加张特为杂号将军、封列侯，后任安丰太守。',
  '《三国志》卷四，齐王芳纪裴注引《魏略》',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm',
  '生卒年均缺载，220 年为游戏估值。游戏取 253 年围城前入局，以合肥代表新城。');

UPDATE officers AS officer
SET biography = review.biography, notes = review.notes
FROM late_wei_commander_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography
  AND officer.notes LIKE '史料依据为%';

UPDATE officer_external_ids
SET notes = '本传另载毌丘俭、文钦与司马孚援救合肥。张特守城经过详见《齐王芳纪》裴注引《魏略》。'
WHERE officer_id = 'ctk_5f20_7279' AND source = 'biography_review_024'
  AND notes = '围城具体事见《毌丘俭传》裴注引《魏略》；生年缺载。';

UPDATE officers
SET leadership = 93, strength = 80, intelligence = 93, politics = 79, charm = 69
WHERE id = 'deng_ai' AND (leadership, strength, intelligence, politics, charm) = (48, 32, 72, 76, 68);

UPDATE officers
SET leadership = 86, strength = 54, intelligence = 94, politics = 82, charm = 67
WHERE id = 'zhong_hui' AND (leadership, strength, intelligence, politics, charm) = (48, 32, 72, 76, 68);

INSERT INTO officers (
    id, name, courtesy_name, native_place, death_year, gender,
    leadership, strength, intelligence, politics, charm, confidence, biography, notes
) VALUES (
    'chen_tai', '陈泰', '玄伯', '颍川许昌', 260, 'Male',
    87, 61, 87, 84, 76, 'High',
    '陈泰字玄伯，颍川许昌人，陈群之子。魏青龙年间任散骑侍郎，后任并州刺史。嘉平初年接任雍州刺史，与郭淮协力应对姜维在曲山的进兵。255 年王经败退狄道，陈泰率援军自山道进抵城东南，举烽鸣鼓，姜维撤围。后来陈泰入朝任尚书仆射，260 年去世，追赠司空，谥穆侯。',
    '事见《三国志·陈群传》附陈泰事迹。生年及卒月缺载。剧本部署年月与能力数值为游戏设定。'
)
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_055', source_title, source_url, 'High', notes
FROM late_wei_commander_review
WHERE EXISTS (SELECT 1 FROM officers WHERE id = late_wei_commander_review.officer_id)
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes) VALUES
 ('chen_tai', 'service_chronology_055', '《三国志》卷二十二，陈群传附陈泰事迹',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/022.htm',
  'High', '青龙中任散骑侍郎，正始中任并州刺史，嘉平初任雍州刺史。景元元年卒。'),
 ('deng_ai', 'service_chronology_055', '《三国志》卷四，陈留王纪',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm',
  'High', '咸熙元年春正月拘捕邓艾，本纪在同月记其遇害。'),
 ('zhong_hui', 'service_chronology_055', '《三国志》卷四，陈留王纪',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm',
  'High', '咸熙元年春正月在蜀中起兵，随后被杀。'),
 ('yang_hu', 'service_chronology_055', '《晋书》卷三，武帝纪',
  'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html',
  'High', '泰始五年督荆州诸军，出镇襄阳。咸宁四年十一月卒。'),
 ('du_yu', 'service_chronology_055', '《晋书》卷三，武帝纪',
  'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html',
  'High', '咸宁四年十一月接任都督荆州诸军事。太康五年末闰月卒，折合公历为 285 年。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('chen_tai', 'role:general'), ('chen_tai', 'affiliation:cao_wei'), ('chen_tai', 'basis:history'),
 ('deng_ai', 'role:general'), ('zhong_hui', 'role:general'),
 ('yang_hu', 'affiliation:western_jin'), ('du_yu', 'affiliation:western_jin')
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('chen_tai', 'chen_qun', 'ParentChild', 'High', '陈泰为陈群之子，承袭颍阴侯。', 'service_chronology_055'),
 ('chen_qun', 'chen_tai', 'ParentChild', 'High', '陈泰为陈群之子，承袭颍阴侯。', 'service_chronology_055')
ON CONFLICT DO NOTHING;

WITH revised_starts(id, old_year, old_faction, old_city, year, city, notes) AS (VALUES
 ('expansion_003_start_deng_ai', 215, 'cao_cao', 'xuchang', 215, 'yingchuan', '裴注引《世语》记邓艾早年为襄城典农部民。游戏取约 215 年和颍川。'),
 ('expansion_003_start_zhong_hui', 243, 'cao_cao', 'xuchang', 243, 'luoyang', '魏正始年间任秘书郎，游戏取约 243 年和洛阳。'),
 ('chronology_016_start_yang_hu', 239, 'cao_cao', 'xuchang', 256, 'luoyang', '司马昭任大将军时，羊祜经公车征拜中书侍郎，游戏取约 256 年。'),
 ('chronology_016_start_du_yu', 240, 'cao_cao', 'xuchang', 256, 'luoyang', '司马昭掌政后杜预出任尚书郎，游戏取约 256 年。'),
 ('ctk_start_ctk_5f20_7279', 253, NULL, NULL, 253, 'hefei', '诸葛恪围城前张特已屯守合肥新城，游戏取 253 年正月入局。')
)
UPDATE officer_life_events AS event
SET event_year = revised_starts.year, faction_id = 'cao_cao', city_id = revised_starts.city, notes = revised_starts.notes
FROM revised_starts
WHERE event.id = revised_starts.id AND (event.event_year, event.event_month) = (revised_starts.old_year, 1)
  AND event.event_kind = 'Appear' AND event.faction_id IS revised_starts.old_faction
  AND event.city_id IS revised_starts.old_city
  AND event.notes IN (
      'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。',
      '成年登场；曹氏势力与许昌为玩法部署，并非确切任官地点。',
      '人物校订024：按史载活动时期或家族代际设定玩法登场年。'
  );

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad208', 'ad220') AND officer_id = 'deng_ai'
  AND faction_id = 'cao_cao' AND source_city_id = 'xuchang' AND city_id = 'xiapi';

WITH revised_deaths(officer_id, year, month, notes) AS (VALUES
 ('deng_ai', 264, 1, '《陈留王纪》在咸熙元年正月记邓艾与钟会遇害。'),
 ('zhong_hui', 264, 1, '《陈留王纪》载咸熙元年正月兵变身亡。'),
 ('yang_hu', 278, 11, '《武帝纪》载咸宁四年十一月卒。'),
 ('du_yu', 285, 1, '《武帝纪》载太康五年末闰月卒，折合公历为 285 年，游戏取年初排期。')
)
UPDATE officer_life_events AS event
SET event_month = revised_deaths.month, notes = revised_deaths.notes
FROM revised_deaths
WHERE event.id = 'chronology_016_death_' || revised_deaths.officer_id
  AND (event.event_year, event.event_month) = (revised_deaths.year, 12)
  AND event.event_kind = 'Die'
  AND event.notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
VALUES
 ('review_055_chen_tai_appear', 'chen_tai', 234, 1, 'Appear', 'cao_cao', 'luoyang', 80, '青龙中除散骑侍郎，游戏取约 234 年洛阳。'),
 ('review_055_chen_tai_bingzhou', 'chen_tai', 242, 1, 'MoveToCity', 'cao_cao', 'jinyang', NULL, '正始中出任并州刺史，游戏取约 242 年晋阳。'),
 ('review_055_chen_tai_yongzhou', 'chen_tai', 249, 1, 'MoveToCity', 'cao_cao', 'changan', NULL, '嘉平初任雍州刺史，以长安代表关陇军务驻地。'),
 ('review_055_chen_tai_court', 'chen_tai', 256, 1, 'MoveToCity', 'cao_cao', 'luoyang', NULL, '解狄道之围后入朝任尚书右仆射，游戏取约 256 年洛阳。'),
 ('review_055_chen_tai_death', 'chen_tai', 260, 12, 'Die', NULL, NULL, NULL, '景元元年卒，卒月缺载，游戏取岁末。'),
 ('review_055_deng_ai_huainan', 'deng_ai', 241, 1, 'MoveToCity', 'cao_cao', 'shouchun', NULL, '正始二年开广漕渠，以寿春代表淮南水利军务，月份为游戏排期。'),
 ('review_055_deng_ai_longyou', 'deng_ai', 249, 1, 'MoveToCity', 'cao_cao', 'longxi', NULL, '嘉平元年，以南安太守随郭淮防御姜维。以陇西代表南安一带驻地，月份为游戏排期。'),
 ('review_055_zhong_hui_expedition', 'zhong_hui', 263, 5, 'MoveToCity', 'cao_cao', 'changan', NULL, '景元四年五月诏命钟会率军伐蜀，游戏以长安代表关中集结。'),
 ('review_055_du_yu_expedition', 'du_yu', 263, 5, 'MoveToCity', 'cao_cao', 'changan', NULL, '任钟会镇西长史，以长安代表关中集结。'),
 ('review_055_yang_hu_jingzhou', 'yang_hu', 269, 2, 'MoveToCity', 'cao_cao', 'xiangyang', NULL, '泰始五年出镇襄阳，曹魏势力槽位承接西晋军务。'),
 ('review_055_du_yu_jingzhou', 'du_yu', 278, 11, 'MoveToCity', 'cao_cao', 'xiangyang', NULL, '咸宁四年十一月继督荆州诸军事，游戏延用襄阳驻地。')
ON CONFLICT DO NOTHING;

DROP TABLE late_wei_commander_review;
