CREATE TEMP TABLE wu_princess_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    old_notes TEXT NOT NULL,
    biography TEXT NOT NULL,
    notes TEXT NOT NULL
);

INSERT INTO wu_princess_review VALUES
 ('bu_lianshi',
  '步氏出自临淮淮阴，汉末随家人过江，受到孙权宠爱，生孙鲁班、孙鲁育。她生前未正式册立为皇后，去世后获追赠皇后印绶。',
  '史料依据为《三国志》卷五十，吴书五　妃嫔传第五。本传称步夫人，游戏沿用通名步练师。',
  '步夫人是临淮淮阴人，与步骘同族。汉末随母迁居庐江，孙策攻取庐江后，她们渡江东迁。步氏后来成为孙权夫人，生孙鲁班、孙鲁育。孙权有意立她为皇后，群臣则主张立徐夫人。册立久未议定，宫中已经称步氏为皇后。238 年步夫人去世，孙权追赠皇后印绶，葬她于蒋陵。',
  '《三国志》本传称步夫人，游戏沿用通名步练师。入孙权内廷的年月缺载，剧本约取 200 年吴县，随后按孙权迁治排期。'),
 ('sun_luban',
  '孙鲁班字大虎，孙权与步夫人之女，先嫁周循，后嫁全琮，因而称全公主。二宫之争中支持鲁王孙霸一方，又与妹妹孙鲁育交恶。孙亮被废前，她卷入诛孙綝的谋划。',
  '史料依据为《三国志》卷五十，吴书五　妃嫔传第五。相关人事见本卷及《孙亮传》，卒年未详。',
  '孙鲁班字大虎，是孙权与步夫人的长女。先嫁周瑜之子周循，后嫁全琮，称全公主。二宫之争中，她在孙权面前指控太子孙和及其母王夫人，支持改立鲁王孙霸。她又劝孙权为孙亮聘全尚之女。孙峻掌权时，她借孙仪案指称妹妹孙鲁育同谋，孙鲁育因此被杀。258 年，她与孙亮等密谋除掉孙綝。事泄后，孙亮被废，她被迁往豫章。',
  '生卒年和两次出嫁的确切年月均缺载。剧本约取孙权迁都建业时让全公主登场。《孙綝传》记她在孙亮被废后迁豫章，游戏取废黜的同月。'),
 ('sun_luyu',
  '孙鲁育字小虎，是孙权与步夫人的女儿，嫁朱据，女儿后来成为孙休的皇后。姐姐孙鲁班与她交恶，孙峻掌政时，她因受诬告而被杀。',
  '史料依据为《三国志》卷五十，吴书五　妃嫔传第五。又见《孙权步夫人传》《朱夫人传》及裴注所载朱氏事。',
  '孙鲁育字小虎，是孙权与步夫人的幼女。她先嫁朱据，后再嫁刘纂。她与朱据所生之女后来成为孙休的皇后。二宫之争时，姐姐孙鲁班想废孙和、立孙霸，孙鲁育反对，姐妹由此结怨。255 年孙仪谋杀孙峻事泄，孙鲁班指称孙鲁育与孙仪同谋，孙峻冤杀孙鲁育。后来孙亮追问此案，孙鲁班称自己是听信了朱据两子朱熊和朱损的话。',
  '生年缺载。《朱据传》载孙权于 229 年迁都后命朱据娶公主，游戏取当年九月在建业登场。《孙亮传》将孙仪案系于 255 年七月，游戏同月登记孙鲁育遇害。');

UPDATE officers AS officer
SET biography = review.biography,
    notes = CASE WHEN officer.notes = review.old_notes THEN review.notes ELSE officer.notes END
FROM wu_princess_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('bu_lianshi', 'role:empress')
ON CONFLICT DO NOTHING;

WITH reviewed_sources(officer_id, chapter, title, notes) AS (VALUES
 ('bu_lianshi', '050', '《三国志》卷五十，吴主权步夫人传',
  '载临淮淮阴籍、避乱经过、两位女儿、册后议论和追赠印绶。'),
 ('bu_lianshi', '047', '《三国志》卷四十七，吴主传',
  '据孙权驻吴、迁治秣陵、都武昌和迁都建业的记录排定游戏驻地。赤乌元年载步夫人卒并追赠皇后。'),
 ('sun_luban', '050', '《三国志》卷五十，吴主权步夫人传、孙休朱夫人传',
  '载两次婚配、二宫之争时与妹妹结怨，以及孙仪案后诬告孙鲁育。'),
 ('sun_luban', '059', '《三国志》卷五十九，孙和传',
  '载全公主指控太子孙和与王夫人，以及她阻止孙和复位。'),
 ('sun_luban', '064', '《三国志》卷六十四，孙綝传',
  '载她与孙亮、全尚等谋诛孙綝。孙亮被废后，公主被迁往豫章。'),
 ('sun_luyu', '050', '《三国志》卷五十，吴主权步夫人传、孙休朱夫人传',
  '载先嫁朱据、再嫁刘纂，与姐姐在二宫之争中结怨及受诬遇害。'),
 ('sun_luyu', '057', '《三国志》卷五十七，朱据传',
  '载黄龙元年孙权迁都建业后征朱据尚公主。'),
 ('sun_luyu', '064', '《三国志》卷六十四，孙峻传',
  '载五凤二年孙仪谋诛孙峻事泄，孙鲁育因此遇害。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_067', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM reviewed_sources
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('sun_quan', 'sun_luban', 'ParentChild', 'High', '孙鲁班是孙权与步夫人的长女。', 'service_chronology_067'),
 ('sun_luban', 'sun_quan', 'ParentChild', 'High', '孙鲁班是孙权与步夫人的长女。', 'service_chronology_067'),
 ('sun_quan', 'sun_luyu', 'ParentChild', 'High', '孙鲁育是孙权与步夫人的幼女。', 'service_chronology_067'),
 ('sun_luyu', 'sun_quan', 'ParentChild', 'High', '孙鲁育是孙权与步夫人的幼女。', 'service_chronology_067'),
 ('sun_luban', 'sun_luyu', 'Sibling', 'High', '孙鲁班与孙鲁育是同父同母的姊妹。', 'service_chronology_067'),
 ('sun_luyu', 'sun_luban', 'Sibling', 'High', '孙鲁班与孙鲁育是同父同母的姊妹。', 'service_chronology_067')
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET notes = '孙鲁班先配周循，后配全琮，因称全公主。', source = 'service_chronology_067'
WHERE relationship_kind = 'Spouse' AND source = 'manual_curated'
  AND notes = '孙鲁班为孙权长女，参与孙吴二宫之争。'
  AND (source_officer_id, target_officer_id) IN (('sun_luban', 'quan_cong'), ('quan_cong', 'sun_luban'));

UPDATE officer_relationships
SET notes = '孙鲁育先配朱据，后配刘纂。', source = 'service_chronology_067'
WHERE relationship_kind = 'Spouse' AND source = 'manual_curated'
  AND notes = '孙鲁育为孙权之女，与朱据婚配，卷入吴国内部纷争。'
  AND (source_officer_id, target_officer_id) IN (('sun_luyu', 'zhu_ju'), ('zhu_ju', 'sun_luyu'));

UPDATE officer_life_events
SET event_year = 200, city_id = 'wu',
    notes = '入孙权内廷的确切年月缺载。剧本约取 200 年吴县，沿用该剧本对孙权接掌江东的安排。'
WHERE id = 'expansion_003_start_bu_lianshi' AND event_kind = 'Appear'
  AND (event_year, event_month) = (190, 1) AND faction_id = 'sun_quan' AND city_id = 'jianye'
  AND notes = 'expansion_003 扩充人物初始登场事件';

UPDATE officer_life_events
SET event_month = 9, notes = '两次出嫁的年月缺载。剧本约取 229 年九月孙权迁都建业时登场。'
WHERE id = 'expansion_003_start_sun_luban' AND event_kind = 'Appear'
  AND (event_year, event_month) = (229, 1) AND faction_id = 'sun_quan' AND city_id = 'jianye'
  AND notes = 'expansion_003 扩充人物初始登场事件；年代校订017：以成年或已知活动安排，部署为玩法近似。';

UPDATE officer_life_events
SET event_year = 229, event_month = 9,
    notes = '据黄龙元年孙权迁都建业后征朱据尚公主的记载排期。具体婚期缺载，剧本取迁都同月。'
WHERE id = 'expansion_003_start_sun_luyu' AND event_kind = 'Appear'
  AND (event_year, event_month) = (190, 1) AND faction_id = 'sun_quan' AND city_id = 'jianye'
  AND notes = 'expansion_003 扩充人物初始登场事件';

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad200', 'ad208', 'ad220') AND officer_id = 'bu_lianshi'
  AND faction_id = 'sun_quan' AND source_city_id = 'jianye' AND city_id = 'kuaiji';

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
VALUES
 ('review_067_bu_lianshi_moling', 'bu_lianshi', 211, 1, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '孙权于 211 年徙治秣陵，游戏用建业表示后来改名的秣陵，月次为游戏排期。'),
 ('review_067_bu_lianshi_wuchang', 'bu_lianshi', 221, 5, 'MoveToCity', 'sun_quan', 'jiangxia', NULL,
  '孙权于 221 年都武昌。游戏用江夏表示武昌，步夫人的驻地和月次据孙权驻地安排。'),
 ('review_067_bu_lianshi_jianye', 'bu_lianshi', 229, 9, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '黄龙元年九月孙权迁都建业，游戏把步夫人移回建业。'),
 ('review_067_bu_lianshi_death', 'bu_lianshi', 238, 12, 'Die', NULL, NULL, NULL,
  '赤乌元年步夫人卒，闰月获追赠皇后。卒月缺载，游戏以岁末登记。'),
 ('review_067_sun_luban_yuzhang', 'sun_luban', 258, 9, 'MoveToCity', 'sun_quan', 'yuzhang', NULL,
  '《孙綝传》载孙亮被废后公主迁豫章，游戏取废黜的同月。'),
 ('review_067_sun_luyu_death', 'sun_luyu', 255, 7, 'Die', NULL, NULL, NULL,
  '《孙亮传》载五凤二年七月孙仪案发，《孙峻传》载事连孙鲁育。游戏以同月登记。')
ON CONFLICT DO NOTHING;

DROP TABLE wu_princess_review;
