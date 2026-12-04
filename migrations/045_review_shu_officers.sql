CREATE TEMP TABLE shu_officer_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    volume TEXT NOT NULL,
    source_title TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO shu_officer_review VALUES
('ma_liang',
 '马良字季常，襄阳宜城人。兄弟皆有才名，乡人以白眉称其最优。刘备领荆州后辟他任事，后曾出使吴国。夷陵战前赴武陵招抚诸部，蜀军败后遇害。',
 '马良字季常，襄阳宜城人。兄弟五人有才名，乡人因他眉间有白毛而称他为白眉。刘备领荆州后征辟他为从事。刘备入蜀时，他留在荆州，曾写信祝贺诸葛亮攻下雒城。后来奉命出使孙权。刘备称帝后，他任侍中，东征时赴武陵招纳五溪各部，222 年夷陵兵败后遇害。',
 '039', '《三国志》卷三十九，马良传',
 '征辟、留守荆州、出使与遇害见《马良传》。约 187 年生据卒年及享年折算。游戏以江夏代表刘备早期的荆州部署。'),
('ma_su',
 '马谡字幼常，马良之弟，曾任越巂太守、丞相参军。诸葛亮第一次北伐时，他督军守街亭，败于张郃，蜀军因此退兵。马谡随后获罪死去。',
 '马谡字幼常，襄阳宜城人，是马良的弟弟。他任荆州从事，随刘备入蜀，后来历任县令、越巂太守和丞相参军。228 年诸葛亮出祁山，派马谡率军在前。马谡在街亭败于张郃，蜀军失去继续进兵的据点，退回汉中。《马良传》称他下狱后死去，《诸葛亮传》称诸葛亮处死马谡。',
 '039', '《三国志》卷三十九，马良传附马谡',
 '《马良传》载马谡卒时三十九岁，约 190 年生据此折算。街亭失利和死法另参《诸葛亮传》。随刘备入蜀的驻地和月次为游戏安排。'),
('wang_ping',
 '王平字子均，巴西宕渠人，曾随曹操军入汉中，后来归刘备。街亭失守时约束残兵退回；蜀汉后期镇守汉中，在兴势阻止曹爽进攻。',
 '王平字子均，巴西宕渠人。幼年由母族何氏抚养，后来复姓王。他随杜濩、朴胡到洛阳，任校尉，随曹军征汉中时归刘备。街亭兵败时，王平用鼓声稳住所部，收拢溃兵撤回。后来督守汉中，244 年派兵抢占兴势，等到援军赶到，曹爽撤兵。248 年卒。',
 '043', '《三国志》卷四十三，王平传',
 '归刘备、街亭、兴势与卒年见《王平传》。游戏取 215 年巴地诸部归附阶段安排王平入曹军，219 年汉中争夺末期安排归蜀，确切年月缺载。'),
('wu_ban',
 '吴班字元雄，陈留人，吴壹族弟。刘备伐吴时他率军进至夷陵一带，曾与陈式等屯水军。蜀汉后来以他为骠骑将军，封绵竹侯。',
 '吴班字元雄，陈留人，吴壹的族弟，父亲吴匡曾在何进幕府任职。吴班以任侠闻名，刘备时任领军。伐吴时，他与冯习进军秭归，又与陈式率水军驻夷陵。刘禅时升任骠骑将军，持节，封绵竹侯。生卒年缺载。',
 '045', '《三国志》卷四十五，杨戏传附吴班事迹',
 '家世与历官见《杨戏传》附录，夷陵战事见《先主传》。游戏从 221 年东征阶段安排登场，以永安代表入峡前的驻地。'),
('chen_dao',
 '陈到字叔至，汝南人，自豫州时随刘备。蜀汉建立后官至永安都督、征西将军，名位常列赵云之后。永安驻军的白毦兵事见《华阳国志》所录诸葛亮文书。',
 '陈到字叔至，汝南人。刘备在豫州时，他开始追随刘备，以忠勇闻名，名位常在赵云之后。蜀汉建立后，陈到任永安都督、征西将军，封亭侯。226 年李严移驻江州，留下陈到率军守永安，陈到仍归李严节制。',
 '045', '《三国志》卷四十五，杨戏传附陈到事迹',
 '随刘备及历官见《杨戏传》附录，226 年驻守见《李严传》。游戏以刘备领豫州时期安排登场，沿用约 170 年生、约 230 年卒的年龄估值。');

UPDATE officers AS officer
SET biography = review.biography
FROM shu_officer_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

UPDATE officer_external_ids
SET external_id = '《三国志》卷四十五，杨戏传附吴班事迹',
    source_url = replace(source_url, '/034.htm', '/045.htm'),
    notes = '家世和历官见《杨戏传》附录，夷陵战事见《先主传》。'
WHERE officer_id = 'wu_ban' AND source = 'biography_review_024'
  AND source_url LIKE '%/034.htm';

UPDATE officers
SET notes = replace(
    notes,
    '史料依据为《三国志》卷三十四，蜀书四　二主妃子传第四。本传附见《穆皇后传》，参《先主传》《陆逊传》。 出场校订018：以刘备取得益州后的将领班底安排。游戏出场年214；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
    '家世与历官见《三国志·杨戏传》附录。夷陵战事见《先主传》，游戏取 221 年东征阶段安排登场。'
)
WHERE id = 'wu_ban';

UPDATE officers
SET notes = replace(notes, '游戏出场年219', '游戏于约 215 年安排入曹军，约 219 年转仕刘备')
WHERE id = 'wang_ping' AND notes LIKE '%游戏出场年219%';

UPDATE officers
SET birth_year = 190, birth_year_estimated = 1
WHERE id = 'ma_su' AND birth_year IS NULL;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_045', source_title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || volume || '.htm',
       'High', source_note
FROM shu_officer_review
WHERE EXISTS (SELECT 1 FROM officers WHERE id = shu_officer_review.officer_id)
ON CONFLICT DO NOTHING;

WITH placements(id, old_year, old_city, year, month, faction, city, notes) AS (VALUES
 ('expansion_003_start_ma_liang', 209, 'xiangyang', 209, 1, 'liu_bei', 'jiangxia',
  '刘备领荆州后辟为从事。游戏取约 209 年，并以江夏代表刘备荆州驻城。'),
 ('expansion_003_start_ma_su', 209, 'xiangyang', 209, 1, 'liu_bei', 'jiangxia',
  '以荆州从事身份随刘备入蜀。游戏沿用约 209 年，江夏代表当时的荆州驻地。'),
 ('expansion_003_start_wang_ping', 219, 'hanzhong', 215, 9, 'cao_cao', 'luoyang',
  '随杜濩、朴胡到洛阳，任校尉。游戏按约 215 年巴地诸部归附阶段入局。'),
 ('expansion_003_start_wu_ban', 214, 'chengdu', 221, 7, 'liu_bei', 'yongan',
  '刘备东征时与冯习攻至秭归。游戏取东征之始，以永安代表入峡前的部署。')
)
UPDATE officer_life_events AS event
SET event_year = placements.year, event_month = placements.month, faction_id = placements.faction,
    city_id = placements.city, notes = placements.notes
FROM placements
WHERE event.id = placements.id AND event.event_year = placements.old_year AND event.event_month = 1
  AND event.event_kind = 'Appear' AND event.faction_id = 'liu_bei' AND event.city_id = placements.old_city
  AND event.notes LIKE 'expansion_003 扩充人物初始登场事件；出场校订018：%年份、月份、驻城和归属均为玩法部署，不作确切任官记录。';

UPDATE officer_life_events
SET event_year = 198, notes = '从刘备于豫州时期，确切年月缺载。游戏约取 198 年，沿用平原剧本驻地。'
WHERE id = 'start_chen_dao' AND event_kind = 'Appear' AND event_year = 188 AND event_month = 1
  AND faction_id = 'liu_bei' AND city_id = 'pingyuan' AND notes = '根据第一版历史目录生成的初始登场事件';

WITH stages(id, officer, year, month, kind, faction, city, notes) AS (VALUES
 ('review_045_ma_su_yizhou', 'ma_su', 214, 6, 'MoveToCity', 'liu_bei', 'chengdu',
  '随刘备入蜀，后来出任县令。游戏以益州平定的当年安排后续驻地。'),
 ('review_045_wang_ping_shu', 'wang_ping', 219, 6, 'ServeFaction', 'liu_bei', 'hanzhong',
  '汉中战事中归刘备。游戏以曹军撤离后的月份近似排期。'),
 ('review_045_ma_liang_death', 'ma_liang', 222, 6, 'Die', NULL, NULL,
  '夷陵兵败时遇害，游戏以猇亭战事月份排期。'),
 ('review_045_chen_dao_yongan', 'chen_dao', 226, 1, 'MoveToCity', 'liu_bei', 'yongan',
  '建兴四年李严移屯江州，陈到驻永安。具体月份缺载。'),
 ('review_045_ma_su_death', 'ma_su', 228, 12, 'Die', NULL, NULL,
  '街亭战败后获罪身死。具体月份缺载。'),
 ('review_045_wang_ping_death', 'wang_ping', 248, 12, 'Die', NULL, NULL,
  '延熙十一年卒。具体月份缺载。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer, year, month, kind, faction, city, notes
FROM stages
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS old
    WHERE old.officer_id = stages.officer AND old.event_kind = stages.kind
      AND (old.event_year, old.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

DROP TABLE shu_officer_review;
