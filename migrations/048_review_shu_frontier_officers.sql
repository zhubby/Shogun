CREATE TEMP TABLE frontier_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    volume TEXT NOT NULL,
    title TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO frontier_review VALUES
('ctk_5f20_7ffc',
 '张翼字伯恭，犍为武阳人。先后治数郡，任庲降都督，后随诸葛亮北伐，多次与姜维共领兵。蜀亡后钟会在成都起事，张翼死于乱中。',
 '张翼字伯恭，犍为武阳人。刘备平定益州后，他任州府书佐，后来历任江阳长、涪陵令和数郡太守。任庲降都督时遇刘胄起兵，即使已被召回，仍等到接任者马忠抵达才离营。后随诸葛亮出兵。姜维欲再发动北伐时，他以国小民劳为由劝止，仍随军出战。264 年正月，张翼死于成都兵变。',
 '045', '《三国志》卷四十五，张翼传',
 '本传载益州任事、与姜维议兵和卒月。游戏以益州平定阶段安排入仕，约 220 年以梓潼代表其早期地方任事。'),
('wu_yi',
 '吴懿字子远，陈留人，早年随刘焉入蜀。刘璋命他在与刘备交战时守御，后来吴懿归刘备。其妹吴氏后来成为刘备皇后。230 年他与魏延入羌中作战，诸葛亮去世后任车骑将军，督汉中。',
 '吴懿字子远，《三国志》作吴壹，陈留人。早年随刘焉入蜀。刘璋命他领兵在涪县抵御刘备，他随后归降，任护军讨逆将军。230 年和魏延进至南安界，击败魏军。234 年诸葛亮去世后，吴懿任车骑将军，持节督汉中。237 年卒。',
 '045', '《三国志》卷四十五，杨戏传附吴壹事迹',
 '早年入蜀、涪县归降和卒年见《杨戏传》附载。《后主传》将督汉中记于建兴十二年秋，游戏取同年九月排期。'),
('chen_shi_shu',
 '陈式随刘备参与汉中战事，所部在马鸣阁道受徐晃击破。蜀汉建兴七年，他奉诸葛亮命进攻武都、阴平，蜀军取得两郡。',
 '陈式是刘备部将。争夺汉中时，他奉命率军切断马鸣阁道，被徐晃击败。刘备东征孙吴时，他与吴班率水军驻在夷陵。229 年春，诸葛亮命他进攻武都、阴平，蜀军取得两郡。陈式的生卒年和籍贯缺载。',
 '033', '《三国志》卷三十三，后主传',
 '攻武都、阴平见《后主传》，汉中与夷陵事分别见《徐晃传》《先主传》。游戏用梓潼、永安和汉中标示三段驻地。'),
('fu_qian',
 '傅佥是傅肜之子。魏伐蜀时，他与蒋舒驻守阳安关口，蒋舒开关出降，傅佥拒降而死。魏军由此取得进入汉中的据点。',
 '傅佥是蜀将傅肜之子。傅肜在刘备伐吴败退时断后战死，傅佥后来任左中郎、关中都督。263 年钟会率魏军入汉中，部将进攻阳安关口。蒋舒出降，魏军乘虚攻入，傅佥在关城战死。',
 '044', '《三国志》卷四十四，姜维传',
 '阳安关战死见《姜维传》，傅氏父子的任事见《杨戏传》附载。早期入仕年月缺载，游戏沿用约 243 年汉中部署。'),
('luo_xian',
 '罗宪字令则，襄阳人，蜀汉时任巴东领军。蜀亡后拒吴军入境，与永安军民坚守，援军到达后解围。归晋后继续任官，并曾荐举蜀中人物。',
 '罗宪字令则，襄阳人，少有文名，师从谯周。蜀汉时任太子舍人，两次出使孙吴。后来调任巴东太守，辅佐阎宇。263 年魏军入蜀，阎宇奉召西还，罗宪留守永安。刘禅投降后，罗宪归附魏方，击退来攻的步协，又坚守至援军到达、陆抗撤围。入晋后曾荐举蜀中人才，270 年卒。',
 '057', '《晋书》卷五十七，罗宪传',
 '出使、守永安和入晋见本传，另见《霍峻传》裴注引《襄阳记》。游戏以刘璿立为太子的 238 年为任事阶段，成都代表初期任职。'),
('zhuge_zhan',
 '诸葛瞻字思远，诸葛亮之子，成年后娶蜀汉公主，累官卫将军。邓艾越阴平入蜀时，他率军在绵竹拦截，兵败，与长子诸葛尚战死。',
 '诸葛瞻字思远，诸葛亮之子。十七岁娶公主，任骑都尉，次年任羽林中郎将。擅长书画，蜀人因追念其父而敬重他。261 年任行都护、卫将军，与董厥同理尚书事务。邓艾自阴平入蜀时，诸葛瞻率军退守绵竹，拒绝招降，263 年与长子诸葛尚一同战死。',
 '035', '《三国志》卷三十五，诸葛亮传附诸葛瞻',
 '任官与战死见《诸葛亮传》附载。约 227 年生由本传所载年岁折算，游戏约取 243 年首次任官，按成年规则开放军令。'),
('zhuge_shang',
 '诸葛尚是诸葛瞻长子、诸葛亮之孙。魏军入蜀时随父守绵竹，城破后父子先后身亡。本传只简述其战死，裴注另补其临阵感叹。',
 '诸葛尚是诸葛瞻的长子、诸葛亮的孙子。263 年邓艾进逼绵竹，他随父亲作战，父子均战死。裴松之引《华阳国志》记载，他在出战前感叹父子受蜀汉厚恩，悔未及早处置黄皓。',
 '035', '《三国志》卷三十五，诸葛亮传附诸葛氏事迹',
 '《诸葛亮传》只记他与父亲一同战死，临阵言语见裴注所引。生年缺载，游戏将登场安排在 263 年蜀汉迎战阶段。');

UPDATE officers AS officer
SET biography = review.biography
FROM frontier_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_048', title,
       CASE WHEN volume = '057'
            THEN 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1187.html'
            ELSE 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || volume || '.htm'
       END,
       'High', source_note
FROM frontier_review
WHERE EXISTS (SELECT 1 FROM officers WHERE id = frontier_review.officer_id)
ON CONFLICT DO NOTHING;

WITH placements(id, old_year, old_city, year, month, city, notes) AS (VALUES
 ('ctk_start_ctk_5f20_7ffc', 214, NULL, 214, 6, 'chengdu', '刘备平定益州后，张翼任州府书佐。游戏安排于当年夏在成都入仕。'),
 ('expansion_003_start_chen_shi_shu', 217, 'hanzhong', 218, 1, 'zitong', '汉中之战中随刘备作战，游戏以约 218 年和梓潼代表初期部署。'),
 ('expansion_003_start_luo_xian', 238, 'jiangzhou', 238, 1, 'chengdu', '立刘璿为太子后任太子舍人。游戏以当年成都入局，任命月份缺载。'),
 ('expansion_003_start_zhuge_zhan', 245, 'chengdu', 243, 1, 'chengdu', '十七岁任骑都尉。由早期年龄折算约 243 年，游戏按成年规则开放军令。'),
 ('expansion_003_start_zhuge_shang', 262, 'chengdu', 263, 9, 'chengdu', '随父抵御魏军，具体入仕年月缺载。游戏在战事同年秋安排登场，以成都代表绵竹方向。')
)
UPDATE officer_life_events AS event
SET event_year = placements.year, event_month = placements.month, faction_id = 'liu_bei',
    city_id = placements.city, notes = placements.notes
FROM placements
WHERE event.id = placements.id AND event.event_year = placements.old_year
  AND event.event_month = 1 AND event.event_kind = 'Appear'
  AND event.city_id IS placements.old_city
  AND event.faction_id IS CASE WHEN placements.old_city IS NULL THEN NULL ELSE 'liu_bei' END
  AND (event.notes LIKE 'expansion_003 扩充人物初始登场事件；%'
    OR event.notes = '人物校订024：按史载活动时期或家族代际设定玩法登场年。');

UPDATE officers
SET notes = replace(notes, '游戏出场年217', '游戏出场年约 218')
WHERE id = 'chen_shi_shu' AND instr(notes, '游戏出场年217') > 0;

UPDATE officers
SET notes = replace(notes, '游戏出场年262', '游戏出场年约 263')
WHERE id = 'zhuge_shang' AND instr(notes, '游戏出场年262') > 0;

UPDATE officer_life_events
SET event_month = 1, notes = '咸熙元年正月，死于成都钟会兵变。'
WHERE id = 'chronology_016_death_ctk_5f20_7ffc' AND event_kind = 'Die'
  AND (event_year, event_month) = (264, 12)
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

WITH stages(id, officer, year, month, kind, city, notes) AS (VALUES
 ('review_048_zhang_yi_zitong', 'ctk_5f20_7ffc', 220, 1, 'MoveToCity', 'zitong', '曾任梓潼太守，年月缺载。游戏以约 220 年部署在梓潼。'),
 ('review_048_chen_shi_yongan', 'chen_shi_shu', 222, 1, 'MoveToCity', 'yongan', '与吴班率水军到夷陵。游戏用永安代表东征军的出发城。'),
 ('review_048_chen_shi_hanzhong', 'chen_shi_shu', 229, 3, 'MoveToCity', 'hanzhong', '建兴七年春攻武都、阴平，游戏用汉中表示出兵地。'),
 ('review_048_wu_yi_hanzhong', 'wu_yi', 234, 9, 'MoveToCity', 'hanzhong', '诸葛亮卒后督汉中。游戏在同年九月安排调任。'),
 ('review_048_wu_yi_death', 'wu_yi', 237, 12, 'Die', NULL, '建兴十五年卒，月份缺载。'),
 ('review_048_luo_xian_yongan', 'luo_xian', 263, 9, 'MoveToCity', 'yongan', '魏伐蜀时奉命守永安，游戏在同年秋安排调任。'),
 ('review_048_fu_qian_death', 'fu_qian', 263, 12, 'Die', NULL, '蜀汉末年守阳安关战死，月份取剧本约定。'),
 ('review_048_zhuge_shang_death', 'zhuge_shang', 263, 12, 'Die', NULL, '与诸葛瞻一同战死，月份取剧本约定。'),
 ('review_048_luo_xian_death', 'luo_xian', 270, 12, 'Die', NULL, '泰始六年卒，月份缺载。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer, year, month, kind, CASE WHEN city IS NOT NULL THEN 'liu_bei' END, city, notes
FROM stages
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS old
    WHERE old.officer_id = stages.officer AND old.event_kind = stages.kind
      AND (old.event_year, old.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

DROP TABLE frontier_review;
