CREATE TEMP TABLE shu_southern_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_page TEXT NOT NULL,
    source_title TEXT NOT NULL,
    source_notes TEXT NOT NULL
);

INSERT INTO shu_southern_review VALUES
 ('ctk_5f20_5db7',
  '张嶷字伯岐，巴郡南充国人。早年救县长夫人脱险，入蜀汉后讨治地方叛乱，任越巂太守多年，恢复当地政务与交通。延熙十七年随姜维出战，于狄道一带阵亡。',
  '张嶷字伯岐，巴郡南充国人。早年任县功曹，曾在县城遇袭时救出县长夫人。其后任都尉、牙门将，随马忠处理汶山和南中的叛乱。任越巂太守期间，他修复郡城，与当地部落约定重新开放通往成都的旧道。254 年，他从越巂回到成都，受任荡寇将军，随姜维出陇西，与魏将徐质交兵时阵亡。',
  '043.htm', '《三国志》卷四十三，张嶷传',
  '本传及裴注载张嶷的早年经历、治越巂和阵亡。《后主传》记延熙三年春遣张嶷平越巂。游戏用江州、梓潼、江阳代表早期巴郡、广汉和南中驻地。'),
 ('ma_zhong_shu',
  '马忠字德信，巴西阆中人，少时曾名狐笃。夷陵后受刘备赏识，诸葛亮南征后治理牂牁，后来任庲降都督，处理南中事务。',
  '马忠字德信，巴西阆中人。少时由母族抚养，名狐笃，后来恢复马姓，改名为忠。222 年刘备在夷陵兵败，他送援兵到永安，受到刘备赏识。诸葛亮南征时，他出任牂牁太守，安抚战后的百姓。233 年接替张翼任庲降都督，平定刘胄之乱，后来把都督驻地移至味县，并与张嶷恢复越巂的治理。249 年去世。',
  '043.htm', '《三国志》卷四十三，马忠传',
  '本传载从永安送兵到治理南中的履历。游戏以江阳代指南中驻地，任官月份取近似。'),
 ('huo_yi',
  '霍弋字绍先，霍峻之子。曾任太子舍人，后治理南中，官至安南将军。蜀亡消息传到南中后，他先确认刘禅安全，再率郡归晋方，继续治理当地。',
  '霍弋字绍先，南郡枝江人，霍峻之子。刘备末年任太子舍人，刘禅即位后任谒者，后来到汉中任诸葛亮的记室。其后任永昌太守、监军将军，治理南中，263 年升任安南将军。成都失守后，他等到得知刘禅已东迁，才上表率南中六郡归附魏廷。司马昭让他继续都督南中。',
  '041.htm', '《三国志》卷四十一，霍峻传附霍弋事迹',
  '本传载太子舍人、汉中任事及南中官职，归附经过见裴注引《汉晋春秋》。游戏取 222 年末、约 227 年及约 250 年为驻地排期，江阳代表南中。'),
 ('li_hui_shu', '',
  '李恢字德昂，建宁俞元人。早年任郡督邮。刘备攻刘璋时，李恢在绵竹求见刘备，后来奉命赴汉中联络马超。221 年接替邓方任庲降都督，驻平夷。诸葛亮南征时，李恢率军向建宁进发，在昆明解围，随后与诸葛亮所部呼应。229 年改领建宁太守，后迁居汉中，231 年去世。',
  '043.htm', '《三国志》卷四十三，李恢传',
  '本传载投奔刘备、联络马超、任庲降都督及卒年。游戏以梓潼代表刘备在绵竹一带的驻军，以江阳代指南中，入仕和调任的具体月次为近似。'),
 ('lu_kai_shu', '',
  '吕凯字季平，永昌不韦人，早年任永昌郡吏。刘备去世后，雍闿倒向孙吴，吕凯与郡丞王伉率吏民守住永昌，并回书拒绝招降。诸葛亮平定南中后，任命吕凯为云南太守，封阳迁亭侯。吕凯后来在当地叛乱中遇害。',
  '043.htm', '《三国志》卷四十三，吕凯传',
  '本传载守永昌、领云南及遇害，卒年缺载。游戏以 223 年守永昌阶段登场，以江阳代表南中驻地。');

UPDATE officers AS officer
SET biography = review.biography
FROM shu_southern_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography
  AND review.old_biography <> '';

INSERT INTO officers
    (id, name, courtesy_name, native_place, death_year, gender,
     leadership, strength, intelligence, politics, charm, confidence, biography, notes)
SELECT review.officer_id, data.name, data.courtesy_name, data.native_place,
       data.death_year, 'Male', data.leadership, data.strength, data.intelligence,
       data.politics, data.charm, 'High', review.biography,
       '能力值为游戏设定。' || review.source_notes
FROM (
    SELECT 'li_hui_shu' AS id, '李恢' AS name, '德昂' AS courtesy_name, '建宁俞元' AS native_place,
           231 AS death_year, 73 AS leadership, 55 AS strength, 78 AS intelligence,
           75 AS politics, 69 AS charm
    UNION ALL SELECT 'lu_kai_shu', '吕凯', '季平', '永昌不韦', NULL, 65, 39, 74, 76, 73
) AS data
JOIN shu_southern_review AS review ON review.officer_id = data.id
WHERE review.old_biography = ''
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('li_hui_shu', 'role:general'), ('li_hui_shu', 'basis:history'), ('li_hui_shu', 'affiliation:shu_han'),
 ('lu_kai_shu', 'role:official'), ('lu_kai_shu', 'basis:history'), ('lu_kai_shu', 'affiliation:shu_han')
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_049', review.source_title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || review.source_page,
       'High', review.source_notes
FROM shu_southern_review AS review
JOIN officers AS officer ON officer.id = review.officer_id
WHERE true
ON CONFLICT DO NOTHING;

WITH starts(id, old_year, old_faction, old_city, year, month, city, old_notes, notes) AS (VALUES
 ('ctk_start_ctk_5f20_5db7', 212, NULL, NULL, 214, 7, 'jiangzhou',
  'Characters_of_the_Three_Kingdoms 导入人物初始登场事件',
  '早年任县功曹，刘备平定益州后获召为从事。游戏取 214 年夏、以江州代表巴郡任事。'),
 ('expansion_003_start_ma_zhong_shu', 222, 'liu_bei', 'jiangzhou', 222, 8, 'yongan',
  'expansion_003 扩充人物初始登场事件；出场校订018：以夷陵战后进入蜀汉军政的阶段安排。年份、月份、驻城和归属均为玩法部署，不作确切任官记录。',
  '夷陵战败后奉命送援军至永安，受刘备赏识。游戏以 222 年秋排期。'),
 ('expansion_003_start_huo_yi', 223, 'liu_bei', 'jiangyang', 222, 12, 'chengdu',
  'expansion_003 扩充人物初始登场事件；出场校订018：霍峻之子，以后主即位前后的后辈班底安排；现有地图以江阳代指益南部署。年份、月份、驻城和归属均为玩法部署，不作确切任官记录。',
  '刘备末年为太子舍人。游戏以 222 年末和成都代表早期任职。')
)
UPDATE officer_life_events AS event
SET event_year = starts.year, event_month = starts.month, faction_id = 'liu_bei',
    city_id = starts.city, notes = starts.notes
FROM starts
WHERE event.id = starts.id AND event.event_year = starts.old_year AND event.event_month = 1
  AND event.event_kind = 'Appear' AND event.faction_id IS starts.old_faction
  AND event.city_id IS starts.old_city AND event.notes = starts.old_notes;

WITH corrections(id, old_notes, new_notes) AS (VALUES
 ('ma_zhong_shu',
  '出场校订018：以夷陵战后进入蜀汉军政的阶段安排。游戏出场年222；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '游戏安排在 222 年夷陵战后于永安登场，南中驻地以江阳表示。'),
 ('huo_yi',
  '出场校订018：霍峻之子，以后主即位前后的后辈班底安排；现有地图以江阳代指益南部署。游戏出场年223；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '游戏安排在 222 年末于成都登场，后来调至汉中和江阳。江阳代表南中驻地。')
)
UPDATE officers AS officer
SET notes = replace(officer.notes, corrections.old_notes, corrections.new_notes)
FROM corrections
WHERE officer.id = corrections.id AND instr(officer.notes, corrections.old_notes) > 0;

WITH stages(id, officer_id, year, month, kind, faction, city, notes) AS (VALUES
 ('review_049_li_hui_start', 'li_hui_shu', 213, 1, 'Appear', 'liu_bei', 'zitong',
  '刘备攻刘璋时在绵竹求见刘备。游戏取约 213 年，借梓潼表示蜀北驻地。'),
 ('review_049_li_hui_nanzhong', 'li_hui_shu', 221, 12, 'MoveToCity', 'liu_bei', 'jiangyang',
  '章武元年接任庲降都督，驻平夷。江阳代指南中，月份为游戏排期。'),
 ('review_049_ma_zhong_chengdu', 'ma_zhong_shu', 223, 7, 'MoveToCity', 'liu_bei', 'chengdu',
  '建兴元年诸葛亮开府后任门下督，游戏取年中。'),
 ('review_049_lu_kai_start', 'lu_kai_shu', 223, 7, 'Appear', 'liu_bei', 'jiangyang',
  '与王伉率吏民守永昌，拒雍闿。游戏以刘备去世后数月和江阳代表该阶段。'),
 ('review_049_ma_zhong_nanzhong', 'ma_zhong_shu', 225, 12, 'MoveToCity', 'liu_bei', 'jiangyang',
  '诸葛亮南征期间任牂牁太守。游戏以南征结束阶段调驻江阳。'),
 ('review_049_zhang_ni_guanghan', 'ctk_5f20_5db7', 227, 3, 'MoveToCity', 'liu_bei', 'zitong',
  '建兴五年领兵处理广汉、绵竹的动乱。游戏以梓潼代表广汉，月份取近似。'),
 ('review_049_huo_yi_hanzhong', 'huo_yi', 227, 3, 'MoveToCity', 'liu_bei', 'hanzhong',
  '诸葛亮北驻汉中，征霍弋为记室。游戏按诸葛亮驻汉中的阶段安排，任命月份缺载。'),
 ('review_049_ma_zhong_staff', 'ma_zhong_shu', 230, 1, 'MoveToCity', 'liu_bei', 'chengdu',
  '建兴八年召为丞相参军，协理留府事务。月份取近似。'),
 ('review_049_li_hui_hanzhong', 'li_hui_shu', 230, 1, 'MoveToCity', 'liu_bei', 'hanzhong',
  '229 年解交州刺史后领建宁太守，随后迁居汉中。迁居年月缺载，游戏取约 230 年。'),
 ('review_049_li_hui_death', 'li_hui_shu', 231, 12, 'Die', NULL, NULL,
  '卒于建兴九年，月份取年末作新局履历截止。'),
 ('review_049_ma_zhong_command', 'ma_zhong_shu', 233, 4, 'MoveToCity', 'liu_bei', 'jiangyang',
  '建兴十一年接替张翼任庲降都督。江阳代指南中，月份为游戏排期。'),
 ('review_049_zhang_ni_nanzhong', 'ctk_5f20_5db7', 233, 4, 'MoveToCity', 'liu_bei', 'jiangyang',
  '233 年随马忠处理南中事务，240 年任越巂太守。游戏以江阳代指该区域。'),
 ('review_049_ma_zhong_death', 'ma_zhong_shu', 249, 12, 'Die', NULL, NULL,
  '卒于延熙十二年，月份取年末作新局履历截止。'),
 ('review_049_huo_yi_nanzhong', 'huo_yi', 250, 1, 'MoveToCity', 'liu_bei', 'jiangyang',
  '曾任太子中庶子，后领庲降与永昌军政。确切调任年月缺载，约 250 年为游戏排期。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction, city, notes
FROM stages
WHERE EXISTS (SELECT 1 FROM officers WHERE id = stages.officer_id)
  AND NOT EXISTS (
      SELECT 1 FROM officer_life_events AS existing
      WHERE existing.officer_id = stages.officer_id AND existing.event_kind = stages.kind
        AND (existing.event_year, existing.event_month) = (stages.year, stages.month)
  )
ON CONFLICT DO NOTHING;

DROP TABLE shu_southern_review;
