CREATE TEMP TABLE sima_clan_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    page TEXT NOT NULL,
    title TEXT NOT NULL,
    notes TEXT NOT NULL
);

INSERT INTO sima_clan_review VALUES
 ('sima_shi',
  '司马师字子元，司马懿长子。与父亲参与高平陵之变，司马懿死后主持魏政。废曹芳、立曹髦，又领军讨毌丘俭、文钦，平乱后病逝。',
  '司马师字子元，河内温县人，司马懿与张春华的长子。魏景初年间任散骑常侍，后升中护军。249 年参与父亲谋夺曹爽兵权，在高平陵之变中率兵控制司马门。司马懿去世后，他继掌朝政，升大将军。254 年，他杀李丰、夏侯玄等人，随后废曹芳，依郭太后之意迎立曹髦。次年亲征毌丘俭、文钦，平乱后病逝于许昌。晋朝建立后追尊为景皇帝。',
  '1132', '《晋书》卷二，景帝纪',
  '本纪称景初中拜散骑常侍，游戏取 238 年洛阳登场。208 年按正元二年卒、史载享年四十八折算。卒地许昌，卒月在闰正月，游戏以二月排期。'),
 ('sima_zhao',
  '司马昭字子上，司马懿次子，继兄司马师掌魏政。曹髦出宫讨他时被其部众杀死。后来遣钟会、邓艾等灭蜀，受封晋王，去世后由司马炎继承。',
  '司马昭字子上，河内温县人，司马师的同母弟。238 年封新城乡侯，正始初任洛阳典农中郎将，减轻农事杂役。255 年继司马师执掌魏政，任大将军。后来平定诸葛诞在寿春的起兵。260 年曹髦率侍从出宫讨伐司马昭，成济在贾充麾下刺死曹髦。263 年司马昭遣钟会、邓艾、诸葛绪分道攻蜀，刘禅出降。次年进封晋王，265 年去世，由司马炎继位，入晋后追尊为文皇帝。',
  '1132', '《晋书》卷二，文帝纪',
  '景初二年封新城乡侯，任洛阳典农中郎将见正始初。游戏用洛阳安排早期登场。211 年按咸熙二年卒、史载享年五十五折算。'),
 ('sima_yan',
  '司马炎字安世，司马昭之子。承袭晋王后接受曹奂禅位，建立西晋。太康元年诸路军攻灭孙吴，晋朝完成统一。晚年围绕太子及宗室的安排影响其后政局。',
  '司马炎字安世，河内温县人，司马昭与王元姬的长子。魏嘉平年间封北平亭侯，曾迎曹奂赴洛阳即位。司马昭去世后，他承袭晋王与相国之位，在泰始元年接受曹奂禅位，建立西晋。279 年命杜预、王濬等分路伐吴，次年孙皓出降，晋廷统一三国旧境。290 年司马炎去世，太子司马衷继位。',
  '1133', '《晋书》卷三，武帝纪',
  '嘉平中封北平亭侯，确切年月缺载，游戏取 254 年洛阳登场。236 年按太熙元年卒、史载享年五十五折算。受禅在泰始元年十二月，折合公历为 266 年初。'),
 ('sima_you',
  '司马攸字大猷，司马昭之子，出继司马师。入晋封齐王，任司空等职，声望较高。晋武帝后来命他出镇齐国，他在赴任前病逝。',
  '司马攸字大猷，河内温县人，司马昭与王元姬之子，出继伯父司马师，嗣封舞阳侯。曾任散骑常侍、步兵校尉。西晋建立后受封齐王，参与朝政，历任骠骑将军、太子太傅、司空。晋武帝晚年忧其声望威胁太子地位，命他出镇齐国。司马攸抱病入朝辞行，283 年在赴任前去世。',
  '1168', '《晋书》卷三十八，齐献王攸传',
  '本传记其出继、袭爵及齐王任官。248 年按太康四年卒、史载享年三十六折算，同传记司马师卒时年十岁，两处年龄有出入。游戏取约 264 年洛阳登场，按统一成年规则于 266 年可任事。'),
 ('sima_fu',
  '司马孚字叔达，司马懿之弟，历仕曹魏，官至太傅。曹髦死后，他曾赴现场收殓。晋代魏后受封安平王，仍以魏臣自居，泰始八年去世。',
  '司马孚字叔达，河内温县人，司马懿之弟。早年为曹植的文学掾，后任太子中庶子。220 年曹操去世，司马孚与和洽整肃朝班、筹办丧事，奉曹丕继魏王位。他任度支尚书时建议预备精兵应对蜀军进攻，并在上邽组织屯田。高平陵之变中协助司马师控制司马门，后来位至太傅。260 年曹髦遇害，司马孚往哭，与群臣请以王礼安葬。晋初封安平王、拜太宰，272 年去世，遗令仍自称魏臣。',
  '1167', '《晋书》卷三十七，安平献王孚传',
  '曹植文学掾任职年月缺载，游戏取约 214 年邺城。游戏用约 226 年洛阳表示曹叡即位后任度支尚书阶段。180 年按泰始八年卒、史载享年九十三折算。'),
 ('zhang_chunhua',
  '张春华是河内平皋人，司马懿之妻，生司马师、司马昭等。史书记录她早年替家中保守司马懿称病的秘密，晚年曾因夫妇失和绝食抗议。晋朝追尊为宣穆皇后。',
  '张春华为河内平皋人，父张汪曾任粟邑令。她嫁给司马懿，生司马师、司马昭、司马干及南阳公主。《晋书》记载，司马懿称病辞辟期间，她曾为防消息泄露杀死目睹司马懿起身的婢女。晚年夫妇失和，她一度绝食，诸子随之绝食，司马懿致歉后，她才作罢。247 年张春华去世，264 年追号宣穆妃，司马炎建立晋朝后追尊为宣穆皇后。',
  '1161', '《晋书》卷三十一，宣穆张皇后传',
  '189 年按正始八年卒、史载享年五十九折算。《宣帝纪》载卒于当年夏四月。称病期间的婚姻细节缺载，游戏用约 207 年河内安排她以司马懿夫人身份登场。');

UPDATE officers AS officer
SET biography = review.biography, notes = review.notes
FROM sima_clan_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography
  AND officer.notes LIKE '史料依据为《晋书》%';

UPDATE officers
SET birth_year_estimated = 1
WHERE id IN ('sima_shi', 'sima_zhao', 'sima_yan')
  AND (id, birth_year, death_year) IN (
      ('sima_shi', 208, 255), ('sima_zhao', 211, 265), ('sima_yan', 236, 290)
  );

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_054', review.title,
       'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/' || review.page || '.html',
       'High', review.notes
FROM sima_clan_review AS review
JOIN officers AS officer ON officer.id = review.officer_id
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes) VALUES
 ('sima_shi', 'service_chronology_054', '《三国志》卷四，三少帝纪',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm',
  'High', '《齐王纪》载高平陵之变、曹芳被废，《高贵乡公纪》载平淮南及司马师卒于许昌。'),
 ('sima_zhao', 'service_chronology_054', '《三国志》卷四，三少帝纪',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm',
  'High', '《高贵乡公纪》及裴注载曹髦遇害，《陈留王纪》载伐蜀、封晋王、咸熙二年八月卒。'),
 ('sima_you', 'service_chronology_054', '《晋书》卷三，武帝纪',
  'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html',
  'High', '泰始元年封齐王，太康四年三月薨。'),
 ('sima_fu', 'service_chronology_054', '《晋书》卷三，武帝纪',
  'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html',
  'High', '泰始元年封安平王，泰始八年二月薨。'),
 ('zhang_chunhua', 'service_chronology_054', '《晋书》卷一，宣帝纪',
  'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1131.html',
  'High', '建安六年司马懿称病辞辟，正始八年夏四月张夫人薨。')
ON CONFLICT DO NOTHING;

WITH revised_starts(officer_id, old_year, year, city, notes) AS (VALUES
 ('sima_shi', 226, 238, 'luoyang', '魏景初中拜散骑常侍，游戏取约 238 年与洛阳。'),
 ('sima_zhao', 229, 238, 'luoyang', '景初二年封新城乡侯，游戏以洛阳为驻地。'),
 ('sima_yan', 254, 254, 'luoyang', '魏嘉平中封北平亭侯，游戏取约 254 年与洛阳。'),
 ('sima_you', 190, 264, 'luoyang', '魏末历任散骑常侍、步兵校尉，五等爵设立时改封安昌侯。游戏取约 264 年与洛阳。'),
 ('sima_fu', 190, 214, 'ye', '早年为曹植的文学掾，游戏取约 214 年与邺城。'),
 ('zhang_chunhua', 190, 207, 'henei', '婚期缺载，游戏取约 207 年河内，表示司马懿夫人登场。')
)
UPDATE officer_life_events AS event
SET event_year = revised_starts.year, city_id = revised_starts.city, notes = revised_starts.notes
FROM revised_starts
WHERE event.id = 'expansion_003_start_' || revised_starts.officer_id
  AND (event.event_year, event.event_month) = (revised_starts.old_year, 1)
  AND event.event_kind = 'Appear' AND event.faction_id = 'cao_cao'
  AND event.city_id = 'xuchang' AND event.notes LIKE 'expansion_003 扩充人物初始登场事件%';

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad200', 'ad208', 'ad220')
  AND officer_id IN ('sima_fu', 'zhang_chunhua') AND faction_id = 'cao_cao'
  AND source_city_id = 'xuchang' AND city_id = 'luoyang';

WITH revised_deaths(officer_id, year, month, notes) AS (VALUES
 ('sima_shi', 255, 2, '正元二年闰正月卒于许昌，游戏以二月排期。'),
 ('sima_zhao', 265, 8, '咸熙二年八月卒。'),
 ('sima_yan', 290, 4, '太熙元年夏四月卒于含章殿。')
)
UPDATE officer_life_events AS event
SET event_month = revised_deaths.month, notes = revised_deaths.notes
FROM revised_deaths
WHERE event.id = 'chronology_016_death_' || revised_deaths.officer_id
  AND (event.event_year, event.event_month) = (revised_deaths.year, 12)
  AND event.event_kind = 'Die' AND event.notes LIKE '补齐资料卒年%';

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_054_sima_fu_luoyang', 'sima_fu', 226, 12, 'MoveToCity', 'cao_cao', 'luoyang',
  '曹叡即位后任度支尚书，以 226 年末洛阳部署。'),
 ('review_054_sima_zhao_guanzhong', 'sima_zhao', 249, 12, 'MoveToCity', 'cao_cao', 'changan',
  '领安西将军屯关中以应对姜维进兵，以长安代表关中驻地，月份为游戏排期。'),
 ('review_054_sima_zhao_xuchang', 'sima_zhao', 251, 1, 'MoveToCity', 'cao_cao', 'xuchang',
  '转安东将军镇许昌，在讨王凌前到任，月份为游戏排期。'),
 ('review_054_sima_zhao_luoyang', 'sima_zhao', 255, 1, 'MoveToCity', 'cao_cao', 'luoyang',
  '司马师东征毌丘俭、文钦时，司马昭兼中领军留镇洛阳。'),
 ('review_054_zhang_chunhua_death', 'zhang_chunhua', 247, 4, 'Die', NULL, NULL,
  '魏正始八年夏四月卒。'),
 ('review_054_sima_fu_death', 'sima_fu', 272, 2, 'Die', NULL, NULL,
  '泰始八年二月卒。'),
 ('review_054_sima_you_death', 'sima_you', 283, 3, 'Die', NULL, NULL,
  '太康四年三月卒于赴齐国前。')
ON CONFLICT DO NOTHING;

DELETE FROM officer_relationships
WHERE source_officer_id IN ('sima_shi', 'sima_zhao', 'sima_yan', 'sima_you')
  AND target_officer_id = 'cao_cao' AND relationship_kind = 'RulerSubject'
  AND source = 'manual_curated';

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('sima_shi', 'cao_rui', 'RulerSubject', 'High', '魏明帝景初年间，司马师任散骑常侍。', 'service_chronology_054'),
 ('sima_zhao', 'cao_rui', 'RulerSubject', 'High', '魏明帝景初二年封司马昭为新城乡侯。', 'service_chronology_054'),
 ('sima_yan', 'cao_huan', 'RulerSubject', 'High', '司马炎在曹奂朝任中抚军，后承袭晋王。', 'service_chronology_054'),
 ('sima_you', 'cao_huan', 'RulerSubject', 'High', '咸熙年间，司马攸改封安昌侯，迁卫将军。', 'service_chronology_054'),
 ('sima_fu', 'cao_zhi', 'RulerSubject', 'High', '司马孚早年为曹植的文学掾。', 'service_chronology_054'),
 ('sima_fu', 'cao_pi', 'RulerSubject', 'High', '司马孚曾任太子中庶子，曹丕继位后任中书郎。', 'service_chronology_054'),
 ('sima_fu', 'sima_yi', 'Sibling', 'High', '司马孚是司马懿之弟，见《晋书·安平献王孚传》。', 'service_chronology_054'),
 ('sima_yi', 'sima_fu', 'Sibling', 'High', '司马孚是司马懿之弟，见《晋书·安平献王孚传》。', 'service_chronology_054'),
 ('sima_fu', 'sima_lang', 'Sibling', 'High', '司马朗是司马孚的长兄，见《晋书·安平献王孚传》。', 'service_chronology_054'),
 ('sima_lang', 'sima_fu', 'Sibling', 'High', '司马朗是司马孚的长兄，见《晋书·安平献王孚传》。', 'service_chronology_054'),
 ('sima_yan', 'sima_you', 'Sibling', 'High', '司马炎和司马攸同为司马昭与王元姬之子。', 'service_chronology_054'),
 ('sima_you', 'sima_yan', 'Sibling', 'High', '司马炎和司马攸同为司马昭与王元姬之子。', 'service_chronology_054'),
 ('sima_you', 'wang_yuanji', 'ParentChild', 'High', '司马攸为王元姬之子，见《晋书·文明王皇后传》。', 'service_chronology_054'),
 ('wang_yuanji', 'sima_you', 'ParentChild', 'High', '司马攸为王元姬之子，见《晋书·文明王皇后传》。', 'service_chronology_054')
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('sima_shi', 'context:jin_transition'), ('sima_shi', 'role:general'),
 ('sima_zhao', 'context:jin_transition'), ('sima_zhao', 'role:general'),
 ('sima_yan', 'context:jin_transition'), ('sima_yan', 'affiliation:western_jin'), ('sima_yan', 'role:emperor'),
 ('sima_you', 'context:jin_transition'), ('sima_you', 'affiliation:western_jin'),
 ('sima_fu', 'context:jin_transition'), ('sima_fu', 'affiliation:western_jin'),
 ('zhang_chunhua', 'context:jin_transition'), ('zhang_chunhua', 'role:empress')
ON CONFLICT DO NOTHING;

DROP TABLE sima_clan_review;
