UPDATE officers
SET biography = '孔融字文举，鲁国人，是太山都尉孔宙之子。少年曾登门拜访名士李膺。张俭被通缉时，孔融留他借宿，兄长孔褒因此得罪而死。孔融后来入司徒杨赐幕府，参与查核贪吏，屡举宦官亲属。董卓掌权后，孔融因言论触忤董卓，被派往北海任相。他收聚士民，曾被管亥围于都昌，太史慈突围请刘备发兵解围。196 年袁谭攻陷北海后，孔融逃入东山，后来被迁都许县的朝廷征为将作大匠，历任少府、太中大夫。他曾为杨彪辩护，也曾上疏举荐祢衡。208 年八月，曹操将他下狱处死。',
    notes = '生年据建安十三年卒、享年五十六折算。180 年驻北海及 190 年领北海是剧本部署。196 年北海失守后入许，准确赴任月份缺载，游戏约取当年九月，以曹氏势力表示许都朝廷任事阶段。'
WHERE id = 'kong_rong'
  AND biography = '孔融字文举，鲁国人，曾因少年时接待李膺而有名。汉末在北海收聚士人、抵抗黄巾，后归许都任少府等职。屡次议论政事，与曹操交恶，建安十三年被杀。'
  AND notes = '史料依据为《后汉书》卷七十，列传第六十。生年据本传享年折算。';

UPDATE officers
SET name = '许劭'
WHERE id = 'xu_zijiang' AND name = '许子将';

UPDATE officers
SET biography = '许劭字子将，汝南平舆人，曾任汝南郡功曹，受太守徐璆器重。他与从兄许靖以品评乡里人物知名，每月更换品题，时称月旦评。两人后来失和，许劭在任时曾排抑许靖。曹操早年请许劭评论自己，《后汉书》和《三国志》裴注所载评语有异。汉末多次征辟，许劭未赴任，随后避乱至广陵。陶谦厚待他，他因不安又转赴曲阿投刘繇。孙策平吴时，他随刘繇南奔豫章，年四十六去世。',
    notes = '生卒确年缺载，据随刘繇败退豫章及本传享年，游戏约取 150 年生、195 年卒。游戏在汝南安排早期登场。能力数值为游戏设定。',
    birth_year = 150,
    birth_year_estimated = 1,
    death_year = 195,
    death_year_estimated = 1
WHERE id = 'xu_zijiang'
  AND biography = '许劭字子将，汝南平舆人，以识鉴、品评人物闻名，和从兄许靖在乡里有月旦评。汉末避地江南，曾为刘繇所礼遇，后病卒。'
  AND notes = '史料依据为《后汉书》卷六十八，列传第五十八。现有显示名许子将由姓名和字构成，保留通称。'
  AND birth_year IS NULL AND death_year IS NULL;

UPDATE officers
SET biography = '张俭字元节，山阳高平人。165 年，山阳太守翟超请他任东部督邮。张俭上奏弹劾中常侍侯览及其母，但奏章被截。乡人朱并诬告张俭与同乡结党，朝廷通缉张俭。张俭辗转逃亡，许多人冒死收留他。逃至东莱后，李笃帮他出塞避难。184 年党禁解除，张俭返乡，谢绝朝廷多次征召。献帝初年，乡里发生饥荒，他散尽家财接济乡人。建安初年，他应召担任卫尉，此后闭门不问政事，年八十四卒于许下。',
    notes = '本传记建安初任卫尉，归隐逾年后卒，生卒确年缺载。游戏沿用约 115 年生、198 年卒的排期。张俭在 180 年开局仍在逃亡，184 年赦免后以在野身份回到山阳。能力数值为游戏设定。',
    death_year = 198,
    death_year_estimated = 1
WHERE id = 'ctk_5f20_4fed'
  AND biography = '张俭字元节，山阳高平人。任东部督邮时举报侯览，后因党锢遭捕，流亡途中许多人冒险收留他。赦免后回乡，曹操当政时曾征为卫尉。'
  AND notes = '史料依据为《后汉书》卷六十七，党锢列传第五十七。本传称他属于八及；旧卒年198与其建安初后经历难以确证。'
  AND death_year IS NULL;

UPDATE officers
SET intelligence = 84, politics = 74, charm = 82
WHERE id = 'xu_zijiang'
  AND (leadership, strength, intelligence, politics, charm) = (48, 32, 72, 76, 68);

UPDATE officers
SET leadership = 35, strength = 25, intelligence = 76, politics = 66, charm = 79
WHERE id = 'ctk_5f20_4fed'
  AND (leadership, strength, intelligence, politics, charm) = (75, 65, 74, 53, 57);

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('xu_zijiang', 'role:scholar'),
 ('ctk_5f20_4fed', 'role:official'),
 ('ctk_5f20_4fed', 'affiliation:han_court')
ON CONFLICT DO NOTHING;

WITH sources(officer_id, book, chapter, title, notes) AS (VALUES
 ('kong_rong', 'houhanshu', '070', '《后汉书》卷七十，孔融传', '载少访李膺、救护张俭、北海抗黄巾、袁谭攻城、征赴许下及建安十三年狱案。'),
 ('kong_rong', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '建安元年迁都许，建安十三年八月壬子杀太中大夫孔融。'),
 ('kong_rong', 'sanguozhi', '049', '《三国志》卷四十九，太史慈传', '载孔融都昌被围、太史慈突围求援、刘备遣兵解围。'),
 ('kong_rong', 'sanguozhi', '012', '《三国志》卷十二，崔琰传附孔融', '裴注引《续汉书》载李膺接见、为杨彪辩护及孔融之死。'),
 ('xu_zijiang', 'houhanshu', '068', '《后汉书》卷六十八，许劭传', '载任郡功曹、品评人物、与许靖月旦论人、辞辟、避地广陵及随刘繇至豫章。'),
 ('xu_zijiang', 'sanguozhi', '038', '《三国志》卷三十八，许靖传', '载许靖与从弟许劭齐名而不睦，许劭任功曹时排抑许靖。'),
 ('xu_zijiang', 'sanguozhi', '001', '《三国志》卷一，武帝纪注引《异同杂语》', '引许劭评曹操为治世之能臣、乱世之奸雄，与《后汉书》文字有别。'),
 ('ctk_5f20_4fed', 'houhanshu', '067', '《后汉书》卷六十七，张俭传', '载任山阳东部督邮、弹劾侯览、逃亡、党禁解除返乡、散财赈乡及建安初任卫尉。'),
 ('ctk_5f20_4fed', 'houhanshu', '070', '《后汉书》卷七十，孔融传', '载孔融接纳张俭，孔融、孔褒及其母相争担责，最后孔褒坐罪。'),
 ('ctk_5f20_4fed', 'houhanshu', '008', '《后汉书》卷八，孝灵帝纪', '载中平元年三月赦天下党人。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_079', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
           ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102'
       END || '/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

DELETE FROM officer_relationships
WHERE (source_officer_id, target_officer_id, relationship_kind, source, notes) =
      ('xu_zijiang', 'han_xian_di', 'RulerSubject', 'manual_curated',
       '许劭字子将，以月旦评品评人物闻名，曾评价曹操为治世能臣、乱世奸雄。');

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('kong_rong', 'ctk_5218_5b8f', 'RulerSubject', 'High', '灵帝朝入杨赐府，历侍御史等职。', 'service_chronology_079'),
 ('kong_rong', 'han_xian_di', 'RulerSubject', 'High', '献帝迁都许后，征孔融为将作大匠，后任少府。', 'service_chronology_079'),
 ('ctk_5f20_4fed', 'han_xian_di', 'RulerSubject', 'High', '献帝朝建安初年征张俭为卫尉。', 'service_chronology_079')
ON CONFLICT DO NOTHING;

UPDATE scenario_city_states
SET governor_id = NULL
WHERE scenario_id IN ('ad200', 'ad208') AND city_id = 'beihai' AND governor_id = 'kong_rong';

UPDATE officer_life_events
SET event_month = 8, notes = '《孝献帝纪》载建安十三年八月壬子，曹操杀太中大夫孔融。'
WHERE id = 'death_kong_rong' AND officer_id = 'kong_rong'
  AND (event_year, event_month, event_kind) = (208, 12, 'Die')
  AND notes = '根据人物死亡年生成的离场事件';

UPDATE officer_life_events
SET event_year = 184, event_month = 3, faction_id = 'wild', city_id = 'shanyang',
    notes = '中平元年三月赦党人，张俭结束逃亡回到乡里。游戏以山阳代表高平。'
WHERE id = 'ctk_start_ctk_5f20_4fed' AND officer_id = 'ctk_5f20_4fed'
  AND (event_year, event_month, event_kind) = (133, 1, 'Appear')
  AND faction_id IS NULL AND city_id IS NULL AND loyalty = 76
  AND notes = 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件';

UPDATE officer_life_events
SET notes = '本传记张俭建安初任卫尉，其后岁余卒于许下，享年八十四。游戏约取 198 年末。'
WHERE id = 'chronology_016_death_ctk_5f20_4fed' AND officer_id = 'ctk_5f20_4fed'
  AND (event_year, event_month, event_kind) = (198, 12, 'Die')
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

UPDATE officer_life_events
SET event_year = 180, faction_id = 'wild', city_id = 'runan',
    notes = '许劭早年为汝南郡功曹。游戏先以汝南乡里名士身份登场。'
WHERE id = 'expansion_003_start_xu_zijiang' AND officer_id = 'xu_zijiang'
  AND (event_year, event_month, event_kind, faction_id, city_id, loyalty) = (190, 1, 'Appear', 'han_court', 'luoyang', 76)
  AND notes = 'expansion_003 扩充人物初始登场事件';

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
VALUES
 ('review_079_kong_rong_xuchang', 'kong_rong', 196, 9, 'ServeFaction', 'cao_cao', 'xuchang', 72,
  '北海为袁谭所破，孔融后来应献帝征召入许。游戏以曹操军代表许都的部署。'),
 ('review_079_xu_shao_death', 'xu_zijiang', 195, 12, 'Die', NULL, NULL, NULL,
  '《许劭传》载随刘繇南奔豫章后卒，享年四十六。游戏约取 195 年末。'),
 ('review_079_zhang_jian_xuchang', 'ctk_5f20_4fed', 196, 9, 'ServeFaction', 'cao_cao', 'xuchang', 72,
  '张俭建安初年应诏任卫尉。游戏取献帝迁许后，并以曹操军代表许都的部署。'),
 ('review_079_zhang_jian_retire', 'ctk_5f20_4fed', 197, 1, 'BecomeUnavailable', NULL, NULL, NULL,
  '张俭应召后闭门不问政事。确切年月缺载，游戏约取 197 年初。')
ON CONFLICT DO NOTHING;
