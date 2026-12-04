INSERT INTO officers
 (id, name, courtesy_name, native_place, birth_year, birth_year_estimated, death_year, gender,
  leadership, strength, intelligence, politics, charm, confidence, biography, notes)
VALUES
 ('wei_yao', '韦曜', '弘嗣', '吴郡云阳', 204, 1, 273, 'Male', 38, 27, 89, 79, 64, 'High',
  '韦曜字弘嗣，吴郡云阳人，本名韦昭，史书为避司马昭名讳称他为韦曜。历任丞相掾、西安令、尚书郎，在太子孙和属下任中庶子。孙亮即位后，诸葛恪举荐他任太史令，与华核、薛莹等编撰《吴书》。孙休任他为中书郎、博士祭酒，命他校定群书。孙皓朝领左国史，孙皓欲为父孙和作本纪，他坚持依其生前地位作列传。273 年韦曜获罪下狱，华核上疏求情，孙皓仍将他处死。',
  '本传称凤凰二年下狱，接叙其被杀。生年约据华核求情疏所称年七十折算。太子中庶子确切授职年份缺载，游戏取 242 年孙和立为太子后在建业登场。卒月缺载，游戏取岁末。能力数值为游戏设定。'),
 ('hua_he', '华核', '永先', '吴郡武进', NULL, 0, NULL, 'Male', 43, 31, 86, 85, 74, 'High',
  '华核字永先，吴郡武进人。早年任上虞尉、典农都尉，后任秘府郎、中书丞。孙亮时与韦曜、薛莹等共撰《吴书》。蜀汉灭亡后，华核上表陈说吴国失去西面屏障。267 年孙皓在盛夏大修宫室，他上疏劝停工程，保全农时、增加储粮。后任东观令、领右国史。他曾为同僚韦曜求情，也请召还薛莹完成史书。275 年华核获谴免官，数年后去世。',
  '生年与确切卒年缺载。游戏由有纪年依据的修史阶段起安排其在建业登场，取 252 年孙亮即位月近似。能力数值为游戏设定。'),
 ('xue_zong', '薛综', '敬文', '沛郡竹邑', NULL, 0, 243, 'Male', 49, 32, 86, 84, 75, 'High',
  '薛综字敬文，沛郡竹邑人。年少时随族人避乱交州，从刘熙学。士燮归附孙权后，孙权征薛综为五官中郎，他后来任合浦、交趾太守，随吕岱南征九真。吕岱被召还后，他上疏陈说选任交州长吏关系边郡安危。薛综曾为建昌侯孙虑的长史。入朝后，他参与劝阻孙权亲征辽东，后为选曹尚书、太子少傅。243 年春去世，留有《私载》等著述。',
  '生年缺载。游戏取士燮归附次年约 211 年，以交趾代表交州初仕阶段。孙虑死后薛综入朝的具体月日缺载，剧本取 232 年建业。卒月仅知在春季。能力数值为游戏设定。'),
 ('xue_ying', '薛莹', '道言', '沛郡竹邑', NULL, 0, 282, 'Male', 53, 37, 86, 84, 71, 'High',
  '薛莹字道言，薛综之子。早年任秘府中书郎，参与编撰《吴书》。孙休即位后任散骑中常侍。孙皓时历任左执法、选曹尚书、太子少傅。271 年督众开凿圣溪，因巨石阻工而罢役，后出任武昌左部督，因旧事获罪徙广州。华核上疏说修史须借助薛莹的才学，孙皓召他回任左国史。280 年薛莹为孙皓起草请降书，入晋后任散骑常侍。282 年去世，有著述《新议》。',
  '生年与卒月缺载。游戏取 252 年孙亮朝修《吴书》的阶段在建业登场，以江夏代表武昌，约 274 年代表回朝复职阶段。吴亡后的洛阳任事以游戏的曹氏势力表示西晋，须在本局孙吴失去最后一城后才触发。能力数值为游戏设定。')
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('wei_yao', 'role:scholar'), ('wei_yao', 'affiliation:eastern_wu'), ('wei_yao', 'basis:history'),
 ('hua_he', 'role:scholar'), ('hua_he', 'affiliation:eastern_wu'), ('hua_he', 'basis:history'),
 ('xue_zong', 'role:scholar'), ('xue_zong', 'role:administrator'),
 ('xue_zong', 'affiliation:eastern_wu'), ('xue_zong', 'basis:history'),
 ('xue_ying', 'role:scholar'), ('xue_ying', 'affiliation:eastern_wu'),
 ('xue_ying', 'affiliation:western_jin'), ('xue_ying', 'basis:history')
ON CONFLICT DO NOTHING;

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('wei_yao', '065', '《三国志》卷六十五，韦曜传', '本传载本名韦昭、任太史令、编撰《吴书》及获罪经过。华核救韦曜疏称其年已七十。'),
 ('wei_yao', '048', '《三国志》卷四十八，孙休传', '载韦曜为博士祭酒，孙休欲与韦曜、盛冲讲论，张布从中阻挠。'),
 ('hua_he', '065', '《三国志》卷六十五，华核传', '本传载历官、267 年疏劝停修宫室、任东观令领右国史、275 年免官及数年后卒。'),
 ('hua_he', '053', '《三国志》卷五十三，薛综传附薛莹事迹', '转录华核请召回薛莹的奏疏，其中提到五人共同整理《吴书》。'),
 ('xue_zong', '053', '《三国志》卷五十三，薛综传', '本传载交州任事、谏阻孙权亲涉海路、辅导太子及赤乌六年春卒。'),
 ('xue_zong', '049', '《三国志》卷四十九，士燮传', '士燮于建安十五年在步骘到交州后奉其节度。薛综的受召在此事之后，具体年月缺载。'),
 ('xue_ying', '053', '《三国志》卷五十三，薛综传附薛莹事迹', '记圣溪罢工、华核请召回、入晋任散骑常侍和太康三年卒。'),
 ('xue_ying', '048', '《三国志》卷四十八，孙皓传', '天纪四年晋军逼近，孙皓用薛莹、胡冲等人的建议，分别遣使向晋军首领送信。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_063', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('wei_yao', 'sun_he', 'RulerSubject', 'High', '韦曜曾在太子孙和的东宫任中庶子。', 'service_chronology_063'),
 ('wei_yao', 'sun_liang', 'RulerSubject', 'High', '孙亮即位后，韦曜经诸葛恪举荐任太史令。', 'service_chronology_063'),
 ('hua_he', 'sun_hao', 'RulerSubject', 'High', '孙皓任华核为东观令，领右国史。', 'service_chronology_063'),
 ('xue_zong', 'sun_quan', 'RulerSubject', 'High', '薛综历任地方和朝廷诸职，后任太子少傅。', 'service_chronology_063'),
 ('xue_zong', 'xue_ying', 'ParentChild', 'High', '《薛综传》载薛莹是薛综之子、薛珝之弟。', 'service_chronology_063'),
 ('xue_ying', 'xue_zong', 'ParentChild', 'High', '《薛综传》载薛莹是薛综之子、薛珝之弟。', 'service_chronology_063'),
 ('xue_ying', 'sun_hao', 'RulerSubject', 'High', '薛莹在孙皓时领左国史，吴亡前任光禄勋。', 'service_chronology_063'),
 ('xue_ying', 'sima_yan', 'RulerSubject', 'High', '薛莹入晋后在武帝朝任散骑常侍。', 'service_chronology_063')
ON CONFLICT DO NOTHING;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes, requires_defeated_faction_id)
VALUES
 ('review_063_wei_yao_appear', 'wei_yao', 242, 1, 'Appear', 'sun_quan', 'jianye', 82,
  '太子中庶子任职确切年月缺载，以 242 年正月立孙和为太子时的建业代表这一阶段。', NULL),
 ('review_063_wei_yao_death', 'wei_yao', 273, 12, 'Die', NULL, NULL, NULL,
  '凤凰二年下狱，本传接叙其遇害。剧本以岁末登记。', NULL),
 ('review_063_hua_he_appear', 'hua_he', 252, 4, 'Appear', 'sun_quan', 'jianye', 83,
  '孙亮即位后参与编撰《吴书》，剧本以 252 年四月即位月安排史馆登场。', NULL),
 ('review_063_xue_zong_appear', 'xue_zong', 211, 1, 'Appear', 'sun_quan', 'jiaozhi', 83,
  '士燮归附后被召为五官中郎，历任合浦、交趾太守。游戏取约 211 年交趾。', NULL),
 ('review_063_xue_zong_jianye', 'xue_zong', 232, 7, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '《孙虑传》载孙虑卒于嘉禾元年。《薛综传》载其后薛综入朝任职，月份为游戏排期。', NULL),
 ('review_063_xue_zong_death', 'xue_zong', 243, 3, 'Die', NULL, NULL, NULL,
  '赤乌六年春卒，具体月份缺载，游戏以三月登记。', NULL),
 ('review_063_xue_ying_appear', 'xue_ying', 252, 4, 'Appear', 'sun_quan', 'jianye', 82,
  '据华核奏疏，薛莹在孙亮时参与共撰《吴书》。游戏取孙亮即位月。', NULL),
 ('review_063_xue_ying_wuchang', 'xue_ying', 271, 10, 'MoveToCity', 'sun_quan', 'jiangxia', NULL,
  '建衡三年圣溪工程罢役后出任武昌左部督，月份为游戏排期，以江夏代表武昌。', NULL),
 ('review_063_xue_ying_jianye', 'xue_ying', 274, 1, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '华核为修撰《吴书》荐其回朝任左国史，召还年月缺载，游戏取约 274 年。', NULL),
 ('review_063_xue_ying_jin', 'xue_ying', 280, 5, 'ServeFaction', 'cao_cao', 'luoyang', NULL,
  '孙吴覆灭后入晋，至洛阳任散骑常侍。任职月份缺载，游戏取吴亡后的五月。', 'sun_quan'),
 ('review_063_xue_ying_death', 'xue_ying', 282, 12, 'Die', NULL, NULL, NULL,
  '太康三年卒，月份缺载，游戏以岁末登记。', NULL)
ON CONFLICT DO NOTHING;
