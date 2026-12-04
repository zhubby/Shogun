UPDATE officers
SET biography = '朱氏是朱据与孙鲁育之女，也是孙休的外甥女。赤乌末年，孙权为孙休纳朱氏为妃。孙休封琅邪王后，朱氏随他移居丹阳。255 年孙鲁育遇害，孙休忧惧，暂遣朱氏回建业，孙峻随后令她回到孙休身边。262 年八月，孙休立朱氏为皇后。孙休去世后，她被尊为皇太后，孙皓即位后降为景皇后，居安定宫。265 年七月，朱氏受孙皓逼迫而死，合葬定陵。',
    notes = '名字和生年缺载。《妃嫔传》记赤乌末为妃，游戏约排在 250 年末。赴丹阳、会稽的确切月份缺载，按孙休藩邸的迁居顺序安排。'
WHERE id = 'empress_zhu_sunxiu'
  AND biography = '朱氏是朱据与孙鲁育之女，孙权为儿子孙休娶她为妃。孙休即位后立她为皇后。孙皓即位后先尊为景皇后，后来逼她自杀。'
  AND notes = '史料依据为《三国志》卷五十，吴书五　妃嫔传第五。本传称朱夫人，个人名缺载。';

UPDATE officers
SET biography = '滕氏是滕牧之女、滕胤的族中晚辈。滕胤案发后，滕牧被迁往边郡，孙休即位后获赦归朝。孙皓封乌程侯后，聘滕氏为妃。264 年十月，孙皓立她为皇后。后来滕氏逐渐失宠，得到孙皓母何太后庇护，仍保有后位，常在升平宫侍奉何氏。280 年吴亡，滕氏随孙皓迁往洛阳。',
    notes = '名字、生卒年缺载。受聘月份缺载，游戏约排在 259 年正月，以吴郡代表乌程。吴亡后迁洛阳的月份为游戏排期。'
WHERE id = 'empress_teng_sunhao'
  AND biography = '滕氏是滕牧之女，孙皓封乌程侯时纳为妃。孙皓即位后立她为皇后。吴亡后，她随孙皓迁到洛阳。'
  AND notes = '史料依据为《三国志》卷五十，吴书五　妃嫔传第五。史书称滕夫人或滕皇后，个人名和卒年未详。';

INSERT INTO officers
 (id, name, native_place, death_year, gender,
  leadership, strength, intelligence, politics, charm, confidence, biography, notes)
VALUES
 ('empress_he_sunhao', '何太后', '丹阳句容', NULL, 'Female',
  25, 18, 66, 57, 70, 'High',
  '何氏是丹阳句容人，父亲何遂原为骑士。孙权召何氏入宫，赐给孙和，何氏后来生下孙皓。孙和被赐死后，她抚养孙皓和他的三个弟弟。264 年孙皓即位，尊母亲为昭献皇后，居升平宫，随后进为皇太后。滕皇后失宠后，何太后仍加以照护。',
  '名字、生卒年缺载。《妃嫔传》记何氏生孙皓，游戏参照孙皓推算生年，约取 243 年建业登场。长沙据孙和受封时的去处，新都以地图丹阳代表。能力数值为游戏设定。'),
 ('lady_zhang_sunhe', '张妃', NULL, 253, 'Female',
  23, 18, 64, 53, 66, 'High',
  '张氏是张承的女儿、诸葛恪的外甥女，由孙权为孙和聘为嫡妃。252 年孙和受封南阳王，前往长沙。孙权去世后，张氏派黄门陈迁赴建业向中宫上疏，并问候诸葛恪。253 年诸葛恪被杀，孙峻将孙和迁往新都，遣使赐死。张氏随后自尽。',
  '名字和生年缺载。游戏以孙和封南阳王的 252 年正月为登场月。新都以地图丹阳代表。史书仅记孙和、张氏在诸葛恪遇害后去世，游戏取 253 年末。能力数值为游戏设定。')
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('empress_he_sunhao', 'role:empress'),
 ('empress_he_sunhao', 'affiliation:eastern_wu'),
 ('empress_he_sunhao', 'basis:history'),
 ('lady_zhang_sunhe', 'role:spouse'),
 ('lady_zhang_sunhe', 'affiliation:eastern_wu'),
 ('lady_zhang_sunhe', 'basis:history'),
 ('empress_teng_sunhao', 'affiliation:western_jin')
ON CONFLICT DO NOTHING;

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('empress_zhu_sunxiu', '050', '《三国志》卷五十，孙休朱夫人传',
  '记朱氏为朱据与孙休之姊所生，赤乌末为妃，永安五年立后，甘露元年七月受逼而死。'),
 ('empress_zhu_sunxiu', '048', '《三国志》卷四十八，孙休传、孙皓传',
  '记琅邪王孙休先后移居丹阳、会稽，永安五年八月立朱氏为皇后。元兴元年九月降为景皇后，次年七月死。'),
 ('empress_teng_sunhao', '050', '《三国志》卷五十，孙皓滕夫人传',
  '记滕氏为滕牧女、滕胤族女，孙皓封乌程侯后聘为妃，吴亡后随孙皓赴洛阳。'),
 ('empress_teng_sunhao', '048', '《三国志》卷四十八，孙皓传',
  '记元兴元年十月立滕氏为皇后。'),
 ('empress_he_sunhao', '050', '《三国志》卷五十，孙和何姬传',
  '记何氏本贯、孙皓出生、孙和死后抚养诸子及升平宫尊号。'),
 ('empress_he_sunhao', '048', '《三国志》卷四十八，孙皓传',
  '记元兴元年九月追谥孙和为文皇帝，尊何氏为皇太后。'),
 ('lady_zhang_sunhe', '059', '《三国志》卷五十九，孙和传',
  '记孙和妃张氏之叔张休、舅诸葛恪、遣陈迁上疏及孙和获罪后自尽。'),
 ('lady_zhang_sunhe', '052', '《三国志》卷五十二，张昭传附张承',
  '记张承与诸葛瑾女成婚，所生女由孙权为孙和纳娶。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_066', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('empress_he_sunhao', 'sun_he', 'Spouse', 'High', '何氏为孙和姬。', 'service_chronology_066'),
 ('sun_he', 'empress_he_sunhao', 'Spouse', 'High', '何氏为孙和姬。', 'service_chronology_066'),
 ('empress_he_sunhao', 'sun_hao', 'ParentChild', 'High', '何氏是孙皓生母。', 'service_chronology_066'),
 ('sun_hao', 'empress_he_sunhao', 'ParentChild', 'High', '孙皓是何氏所生。', 'service_chronology_066'),
 ('lady_zhang_sunhe', 'sun_he', 'Spouse', 'High', '张氏为孙和嫡妃。', 'service_chronology_066'),
 ('sun_he', 'lady_zhang_sunhe', 'Spouse', 'High', '张氏为孙和嫡妃。', 'service_chronology_066'),
 ('lady_zhang_sunhe', 'ctk_5f20_627f_32', 'ParentChild', 'High', '张妃是张承与诸葛瑾之女所生。', 'service_chronology_066'),
 ('ctk_5f20_627f_32', 'lady_zhang_sunhe', 'ParentChild', 'High', '张承之女嫁孙和。', 'service_chronology_066')
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET event_year = 250, event_month = 12,
    notes = '赤乌末年，孙权为孙休纳朱氏为妃。婚期缺载，游戏约取 250 年末建业。'
WHERE id = 'expansion_003_start_empress_zhu_sunxiu'
  AND officer_id = 'empress_zhu_sunxiu' AND event_kind = 'Appear'
  AND (event_year, event_month) = (190, 1)
  AND faction_id = 'sun_quan' AND city_id = 'jianye'
  AND notes = 'expansion_003 扩充人物初始登场事件';

UPDATE officer_life_events
SET event_year = 259, city_id = 'wu',
    notes = '孙皓封乌程侯后聘滕氏为妃。婚期缺载，游戏约取 259 年正月，以吴郡代表乌程。'
WHERE id = 'expansion_003_start_empress_teng_sunhao'
  AND officer_id = 'empress_teng_sunhao' AND event_kind = 'Appear'
  AND (event_year, event_month) = (190, 1)
  AND faction_id = 'sun_quan' AND city_id = 'jianye'
  AND notes = 'expansion_003 扩充人物初始登场事件';

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad200', 'ad208', 'ad220')
  AND faction_id = 'sun_quan' AND source_city_id = 'jianye'
  AND (officer_id, city_id) IN (
      ('empress_zhu_sunxiu', 'lujiang'), ('empress_teng_sunhao', 'yuzhang')
  );

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes, requires_defeated_faction_id)
VALUES
 ('review_066_zhu_danyang', 'empress_zhu_sunxiu', 252, 5, 'MoveToCity', 'sun_quan', 'danyang', NULL,
  '孙休受封琅邪王后，朱氏随居丹阳。游戏约取孙亮即位后的五月。', NULL),
 ('review_066_zhu_kuaiji', 'empress_zhu_sunxiu', 254, 1, 'MoveToCity', 'sun_quan', 'kuaiji', NULL,
  '孙休后来获准由丹阳移居会稽。随迁月份缺载，游戏约取 254 年正月。', NULL),
 ('review_066_zhu_jianye', 'empress_zhu_sunxiu', 258, 10, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '孙休于永安元年十月即位，游戏同月安排朱氏从会稽回建业。', NULL),
 ('review_066_zhu_death', 'empress_zhu_sunxiu', 265, 7, 'Die', NULL, NULL, NULL,
  '甘露元年七月，孙皓逼杀景皇后朱氏。', NULL),
 ('review_066_teng_jianye', 'empress_teng_sunhao', 264, 10, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '元兴元年十月，孙皓立滕氏为皇后。', NULL),
 ('review_066_teng_luoyang', 'empress_teng_sunhao', 280, 5, 'MoveToCity', 'cao_cao', 'luoyang', NULL,
  '吴亡后随孙皓迁洛阳。迁居月份缺载，游戏约取五月，西晋沿用曹氏势力表示。', 'sun_quan'),
 ('review_066_he_appear', 'empress_he_sunhao', 243, 1, 'Appear', 'sun_quan', 'jianye', 80,
  '何氏是孙皓生母。初入孙和宫邸的年月缺载，游戏约取孙皓出生前后。', NULL),
 ('review_066_he_changsha', 'empress_he_sunhao', 252, 1, 'MoveToCity', 'sun_quan', 'changsha', NULL,
  '《妃嫔传》追叙孙和受封南阳王后居长沙。游戏同月安排何氏随行。', NULL),
 ('review_066_he_xindu', 'empress_he_sunhao', 253, 12, 'MoveToCity', 'sun_quan', 'danyang', NULL,
  '诸葛恪死后孙和被徙新都，何氏后来抚养诸子。以丹阳代表新都，取岁末为游戏排期。', NULL),
 ('review_066_he_jianye', 'empress_he_sunhao', 264, 9, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '元兴元年九月，孙皓尊何氏为皇太后。', NULL),
 ('review_066_zhang_appear', 'lady_zhang_sunhe', 252, 1, 'Appear', 'sun_quan', 'changsha', 80,
  '孙和已纳张氏为嫡妃。太元二年正月，孙和封南阳王，赴长沙，游戏以此作为张氏登场节点。', NULL),
 ('review_066_zhang_arrive_xindu', 'lady_zhang_sunhe', 253, 12, 'MoveToCity', 'sun_quan', 'danyang', NULL,
  '孙和获罪后迁往新都，张氏与他最后辞别。游戏以丹阳代表新都，取岁末为游戏排期。', NULL),
 ('review_066_zhang_death', 'lady_zhang_sunhe', 253, 12, 'Die', NULL, NULL, NULL,
  '孙和被赐死后张氏自尽，游戏取岁末登记。', NULL)
ON CONFLICT DO NOTHING;
