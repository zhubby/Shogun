CREATE TEMP TABLE relatives_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO relatives_review VALUES
('xiahou_dun',
 '夏侯惇字元让，沛国谯人，早年随曹操起兵。与吕布军交战时受伤失去一目，后来历任河南尹、前将军等职，也曾组织军民修水利、种稻。',
 '夏侯惇字元让，沛国谯人。曹操起兵时便随军征战，曾领东郡太守。与吕布作战时被流箭射伤左眼。他后来兼领陈留、济阴，逢大旱蝗灾，带将士筑陂蓄水，劝民种稻。220 年任大将军，同年卒，谥忠侯。',
 '《夏侯惇传》载中箭伤左目、筑陂和任官。《文帝纪》记卒于延康元年四月。约 157 年生为游戏年龄估值。'),
('xiahou_yuan',
 '夏侯渊字妙才，沛国谯人。跟随曹操起兵，在关中、陇右多次用兵。后镇汉中，刘备攻定军山时，他率军救援另一处阵地，战死于黄忠所部。',
 '夏侯渊字妙才，沛国谯人，夏侯惇的族弟。曹操起兵时随军，官渡之后督运兖、豫、徐三州军粮。后在关中和陇右作战，曹操平张鲁后命他镇守汉中。219 年正月，夏侯渊分兵支援张郃，随后在定军山一带为刘备军所杀。',
 '《夏侯渊传》载督粮、关陇军务与汉中战事，定军山克敌见《黄忠传》。约 158 年生为游戏年龄估值。'),
('xiahou_shang',
 '夏侯尚字伯仁，夏侯渊从子，早年与曹丕交好。入魏后与徐晃等攻上庸，镇守荆州方面。伐吴时领军围江陵，后来病卒，谥悼侯。',
 '夏侯尚字伯仁，是夏侯渊的从子，与曹丕交好。曹操平定冀州时，他以军司马率骑兵从征。曹丕称帝后，他任征南将军、领荆州刺史，攻取上庸。其后与曹真围攻江陵，遇疫撤军。晚年病卒，谥悼侯。',
 '《夏侯尚传》载冀州从军、上庸与江陵战事。《晋书·天文志》记卒于黄初七年四月。游戏以约 204 年代表早期任事，220 年剧本用南阳表示随后经营的荆州北部。'),
('xiahou_ba',
 '夏侯霸字仲权，夏侯渊之子，早年在魏军中任将。高平陵之变后因忧受牵连而入蜀，为蜀汉效力，参与姜维北伐。',
 '夏侯霸字仲权，夏侯渊之子。黄初年间任魏偏将军，后来屯守陇西，任右将军、讨蜀护军。249 年曹爽被杀，夏侯玄也被朝廷召回，夏侯霸担心受牵连，从阴平入蜀。蜀汉厚待他，后来他以车骑将军与姜维出狄道，在洮西战胜王经。',
 '任魏将与入蜀缘由见《夏侯渊传》裴注引《魏略》。归蜀见《后主传》延熙十二年正月，洮西获胜见《姜维传》。游戏取黄初末期为登场阶段，234 年陇西驻地为剧本配置。'),
('xiahou_wei',
 '夏侯威字季权，夏侯渊之子。裴注记他年轻时与名士交游，历任荆州、兖州刺史。史书所存事迹还包括他对羊祜才器的赏识。',
 '夏侯威字季权，夏侯渊之子。裴注称他为人任侠，历任荆州、兖州刺史。夏侯威赏识羊祜，把兄长夏侯霸的女儿嫁给他。两个儿子夏侯骏、夏侯庄也在地方任官。',
 '历官见《夏侯渊传》裴注引《世语》，与羊祜的姻亲关系见《晋书·羊祜传》。入仕年月缺载，约 235 年为游戏排期。'),
('xiahou_hui_male',
 '夏侯惠字稚权，夏侯渊之子。裴注记他善撰论议，并与钟毓等辩论。曾为散骑黄门侍郎、燕相，英年早卒。',
 '夏侯惠字稚权，是夏侯渊的儿子、夏侯威的弟弟。他少有文才，擅长撰写奏议，任散骑黄门侍郎期间多次与钟毓辩论，后来任燕相和乐安太守，三十七岁去世。',
 '《夏侯渊传》裴注引《文章叙录》载历官和享年，生卒年缺载。约 237 年为游戏排期。'),
('xiahou_he',
 '夏侯和字义权，夏侯渊之子。魏时任过河南尹，入晋曾为太常。司马昭死后议及继承问题时，他曾与贾充谈及司马攸的处境。',
 '夏侯和字义权，是夏侯渊的儿子、夏侯惠的弟弟。他善于辩论，历任河南尹、太常。264 年钟会在成都谋反时，夏侯和以相国左司马身份出使当地，当面拒绝附从，事后进爵乡侯。',
 '家世与历官见《夏侯渊传》裴注。成都事见《三少帝纪》咸熙元年诏书。早年任官缺载，约 246 年为游戏排期。'),
('cao_chun',
 '曹纯字子和，曹仁之弟。随曹操征袁谭、乌桓，统领虎豹骑，南下时参与长坂追击。建安十五年卒，后谥威侯。',
 '曹纯字子和，曹仁的同母弟。十八岁任黄门侍郎，二十岁时随曹操到襄邑募兵。后来统领虎豹骑，围攻南皮时劝曹操继续进攻，部下斩袁谭。又随军征乌桓，南下时参加长坂追击。210 年卒，后追谥威侯。',
 '事迹见《曹仁传》裴注引《英雄记》《魏书》。襄邑募兵的确切月份缺载，游戏按曹操起兵阶段安排。'),
('cao_tai',
 '曹泰是曹仁之子，曹仁死后继承爵位，后来官至镇东将军，假节，封宁陵侯。其死后，儿子曹初承袭爵位。',
 '曹泰是曹仁之子。曹丕伐吴时，曹仁遣曹泰进攻濡须，孙吴守将朱桓击退了魏军。曹仁死后，曹泰继承爵位，后来官至镇东将军，假节，改封宁陵侯。他死后由儿子曹初承袭。',
 '家世及历官见《曹仁传》，濡须战事见《朱桓传》。早年任事缺载，游戏以曹仁率军攻濡须的 222 年冬安排登场。'),
('cao_zhao',
 '曹肇字长思，曹休之子，袭封长平侯。魏明帝病重时，燕王曹宇与曹肇等一度被列入辅政安排，最终由曹爽、司马懿受命。曹肇曾任屯骑校尉。',
 '曹肇是曹休之子，裴注载其字长思。父亲去世后，他袭封长平侯，曾任散骑常侍、屯骑校尉。魏明帝病重时，一度考虑让燕王曹宇和曹肇等人受托辅政，随后改变安排，令曹肇以列侯身份回到私第。正始年间去世，追赠卫将军。',
 '事见《曹休传》，字见裴注引《世语》。游戏以 228 年秋袭爵阶段安排登场，卒年仅知在正始年间。');

UPDATE officers AS officer
SET biography = review.biography
FROM relatives_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

WITH volumes(volume, officer_id) AS (VALUES
 ('004', 'xiahou_he'), ('009', 'xiahou_dun'), ('009', 'xiahou_yuan'),
 ('009', 'xiahou_shang'), ('009', 'xiahou_ba'), ('009', 'xiahou_wei'),
 ('009', 'xiahou_hui_male'), ('009', 'cao_chun'), ('009', 'cao_tai'), ('009', 'cao_zhao')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_043',
       CASE volume WHEN '004' THEN '《三国志》卷四' ELSE '《三国志》卷九' END || '，' || officer.name || '事迹',
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || volume || '.htm',
       'High', review.source_note
FROM relatives_review AS review
JOIN volumes ON volumes.officer_id = review.officer_id
JOIN officers AS officer ON officer.id = review.officer_id
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH placements(id, old_year, year, month, city_id, notes) AS (VALUES
 ('start_xiahou_dun', 175, 190, 1, 'xuchang', '曹操起兵时随军。采用 190 年讨董剧本开局及许昌部署。'),
 ('start_xiahou_yuan', 176, 190, 1, 'xuchang', '曹操起兵时随军。采用 190 年讨董剧本开局及许昌部署。'),
 ('expansion_003_start_xiahou_shang', 190, 204, 9, 'ye', '曹操平冀州时以军司马率骑从征。游戏按 204 年秋部署在邺。'),
 ('expansion_003_start_xiahou_ba', 190, 226, 1, 'luoyang', '黄初年间任偏将军，具体授官年月缺载。以黄初末期和洛阳代表。'),
 ('expansion_003_start_xiahou_wei', 190, 235, 1, 'luoyang', '历任荆州、兖州刺史，早年入仕年月缺载。游戏取约 235 年。'),
 ('expansion_003_start_xiahou_hui_male', 190, 237, 1, 'luoyang', '曾与钟毓同朝议事。授官年月缺载，游戏取约 237 年。'),
 ('expansion_003_start_xiahou_he', 190, 246, 1, 'luoyang', '早年任事缺载，游戏取约 246 年。'),
 ('expansion_003_start_cao_chun', 190, 190, 1, 'xuchang', '随曹操至襄邑募兵。以起兵阶段和许昌代表。'),
 ('expansion_003_start_cao_tai', 190, 222, 11, 'shouchun', '随父曹仁攻濡须。游戏按约 222 年冬和寿春安排登场。'),
 ('expansion_003_start_cao_zhao', 190, 228, 9, 'luoyang', '曹休卒后袭爵。以其父卒月和洛阳作游戏排期。')
)
UPDATE officer_life_events AS event
SET event_year = placements.year, event_month = placements.month,
    city_id = placements.city_id, notes = placements.notes
FROM placements
WHERE event.id = placements.id AND event.event_year = placements.old_year
  AND event.event_month = 1 AND event.event_kind = 'Appear'
  AND event.faction_id = 'cao_cao' AND event.city_id = 'xuchang'
  AND event.notes IN ('根据第一版历史目录生成的初始登场事件', 'expansion_003 扩充人物初始登场事件');

WITH deaths(id, year, month, notes) AS (VALUES
 ('death_xiahou_dun', 220, 4, '延康元年四月卒，见《文帝纪》。'),
 ('death_xiahou_yuan', 219, 1, '建安二十四年正月战死，见《夏侯渊传》。')
)
UPDATE officer_life_events AS event
SET event_month = deaths.month, notes = deaths.notes
FROM deaths
WHERE event.id = deaths.id AND event.event_kind = 'Die'
  AND (event.event_year, event.event_month) = (deaths.year, 12)
  AND event.notes = '根据人物死亡年生成的离场事件';

WITH stages(id, officer_id, year, month, kind, faction, city, notes) AS (VALUES
 ('review_043_cao_chun_death', 'cao_chun', 210, 12, 'Die', NULL, NULL, '建安十五年卒，月份缺载。'),
 ('review_043_xiahou_shang_death', 'xiahou_shang', 226, 4, 'Die', NULL, NULL, '黄初七年四月卒，见《晋书·天文志》。'),
 ('review_043_xiahou_ba_shu', 'xiahou_ba', 249, 1, 'ServeFaction', 'liu_bei', 'chengdu', '高平陵之变后入蜀，见《后主传》延熙十二年正月。游戏以成都代表接受归附。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction, city, notes
FROM stages
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS old
    WHERE old.officer_id = stages.officer_id AND old.event_kind = stages.kind
      AND (old.event_year, old.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

UPDATE scenario_officer_postings
SET source_city_id = 'ye', city_id = 'nanyang'
WHERE scenario_id = 'ad220' AND officer_id = 'xiahou_shang' AND faction_id = 'cao_cao'
  AND source_city_id = 'xuchang' AND city_id = 'chenliu';

INSERT INTO scenario_officer_postings (scenario_id, officer_id, faction_id, source_city_id, city_id)
VALUES ('ad234', 'xiahou_ba', 'cao_cao', 'luoyang', 'longxi')
ON CONFLICT DO NOTHING;

DROP TABLE relatives_review;
