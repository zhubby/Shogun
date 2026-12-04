CREATE TEMP TABLE shu_service_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    page TEXT NOT NULL,
    title TEXT NOT NULL,
    notes TEXT NOT NULL
);

INSERT INTO shu_service_review VALUES
 ('huang_quan',
  '黄权字公衡，巴西阆中人。刘璋召他任主簿。他劝刘璋勿迎刘备入蜀，后出任广汉长，坚守至刘璋投降。转事刘备后，他主张争取汉中以保护巴蜀。夷陵之战时督江北军，归路被切断后降魏，刘备仍善待留蜀家属。入魏后任车骑将军，240 年卒。',
  '黄权字公衡，巴西阆中人。他曾劝刘璋勿迎刘备入蜀，后任广汉长，直到刘璋投降才归刘备。黄权建议攻取汉中，以保巴蜀。夷陵之战中，他督江北军防备曹魏。蜀军败退后，黄权归路断绝，于 222 年率部降魏，刘备仍善待留蜀家属。黄权在魏官至车骑将军、仪同三司，240 年卒。',
  '043', '《三国志》卷四十三，黄权传', '《文帝纪》记黄权于黄初三年八月归魏。游戏以洛阳代表入魏后的驻地。'),
 ('li_yan',
  '李严字正方，南阳人。早年在刘表治下任县职，曹操入荆州时西入益州，任刘璋的成都令。213 年督兵拒刘备于绵竹，后率众归降。受刘备遗命时任中都护，留镇永安。后改名李平，231 年负责北伐粮运，因粮道难继请退军，又改称粮足，事发后被废为民。234 年卒。',
  '李严字正方，南阳人，早年任刘表治下的县职，入蜀后任刘璋的成都令。在绵竹率部降刘备后，任犍为太守。刘备临终时命他与诸葛亮辅佐刘禅，李严以中都护留镇永安，后来移驻江州，改名李平。231 年因连雨不能接济北伐军粮，催请撤军，事后又改称军粮充足。他被免官并迁往梓潼，234 年卒。',
  '040', '《三国志》卷四十，李严传', '《后主传》记 226 年春移驻江州，231 年八月免官迁梓潼。游戏以永安承接 223 年托孤后的任事阶段。'),
 ('ctk_5f20_7ecd',
  '张绍是张飞次子。兄张苞早夭后，他承袭西乡侯，任侍中、尚书仆射。邓艾抵近成都时，刘禅遣他与谯周、邓良奉印绶请降。',
  '张绍是张飞次子。兄长张苞早夭，张绍承袭西乡侯，官至侍中、尚书仆射。263 年邓艾进逼成都，刘禅遣他与谯周、邓良奉印绶至魏营。刘禅迁洛阳后，张绍也获魏廷封为列侯。张绍的生卒年月缺载。',
  '033', '《三国志》卷三十三，后主传', '承袭和任官见《张飞传》。遣使及魏封列侯见《后主传》。游戏沿用约 230 年入仕，约 205 年生为年龄估值。'),
 ('xi_zheng',
  '郤正本名纂，字令先，河南偃师人。蜀汉时入秘书官署，擅长典籍文辞。蜀亡后随刘禅入洛阳，帮助他应付礼仪与问对，入晋后出任巴西太守。',
  '郤正本名纂，字令先，河南偃师人。年轻时博览典籍，能作文，入蜀汉秘书官署，后来任秘书令。他与黄皓共事多年，始终没有进入黄皓的亲信圈。蜀亡后，郤正离开家人随刘禅前往洛阳，协助他应对礼仪。晋初任安阳令，272 年迁巴西太守，278 年卒，著有诗、论、赋近百篇。',
  '042', '《三国志》卷四十二，郤正传', '赴洛及历官见本传，东迁年月参《后主传》。约 235 年入仕是游戏排期，确切生年缺载。'),
 ('luo_xian', '',
  '', '041', '《三国志》卷四十一，霍峻传附罗宪事迹',
  '裴注引《襄阳记》记罗宪守永安、向魏求援及江防战事。游戏在 264 年初安排转仕，已有魏方城池时才会进入其军中。'),
 ('huo_yi', '',
  '', '041', '《三国志》卷四十一，霍峻传附霍弋事迹',
  '裴注引《汉晋春秋》，霍弋等获悉刘禅东迁后才率南中归附。游戏在 264 年春安排转仕。'),
 ('huang_chong_shu', '',
  '黄崇是黄权留在蜀地的儿子，曾任尚书郎。263 年他随诸葛瞻抵御邓艾，在涪县屡次建议抢先据守险要。魏军已经进入平地后，他随诸葛瞻退守绵竹，率军作战时阵亡。史料缺载其字和生年。',
  '043', '《三国志》卷四十三，黄权传附黄崇事迹',
  '任尚书郎、劝诸葛瞻据险和绵竹战死均见《黄权传》。游戏以约 260 年成都入局，能力数值为游戏设定。');

UPDATE officers AS officer
SET biography = review.biography
FROM shu_service_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography
  AND review.old_biography <> '';

INSERT INTO officers
    (id, name, death_year, gender, leadership, strength, intelligence, politics, charm, confidence, biography, notes)
SELECT officer_id, '黄崇', 263, 'Male', 69, 55, 74, 62, 65, 'High', biography, notes
FROM shu_service_review
WHERE officer_id = 'huang_chong_shu'
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('huang_chong_shu', 'role:official'), ('huang_chong_shu', 'basis:history'),
       ('huang_chong_shu', 'affiliation:shu_han')
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_051', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || page || '.htm',
       'High', notes
FROM shu_service_review
WHERE EXISTS (SELECT 1 FROM officers WHERE id = officer_id)
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES ('huang_quan', 'huang_chong_shu', 'ParentChild', 'High', '黄崇为黄权留在蜀地的儿子。', 'service_chronology_051'),
       ('huang_chong_shu', 'huang_quan', 'ParentChild', 'High', '黄权为黄崇的父亲。', 'service_chronology_051')
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET faction_id = 'liu_bei', city_id = 'chengdu',
    notes = '承袭父爵并为蜀汉任事，游戏以约 230 年成都排期。'
WHERE id = 'ctk_start_ctk_5f20_7ecd' AND (event_year, event_month) = (230, 1)
  AND event_kind = 'Appear' AND faction_id IS NULL AND city_id IS NULL
  AND notes = '人物校订024：按史载活动时期或家族代际设定玩法登场年。';

WITH stages(id, officer_id, year, month, kind, faction_id, city_id, notes) AS (VALUES
 ('review_051_huang_quan_wei', 'huang_quan', 222, 8, 'ServeFaction', 'cao_cao', 'luoyang', '率江北所部归魏，见《文帝纪》。洛阳是游戏安排的入魏驻地。'),
 ('review_051_li_yan_yongan', 'li_yan', 223, 4, 'MoveToCity', 'liu_bei', 'yongan', '受遗命辅政，任中都护，留镇永安。'),
 ('review_051_li_yan_jiangzhou', 'li_yan', 226, 3, 'MoveToCity', 'liu_bei', 'jiangzhou', '建兴四年春移驻江州，月份为游戏近似。'),
 ('review_051_li_yan_dismissed', 'li_yan', 231, 8, 'BecomeUnavailable', NULL, NULL, '因粮运失职被废为民，迁往梓潼。'),
 ('review_051_li_yan_death', 'li_yan', 234, 12, 'Die', NULL, NULL, '建兴十二年得知诸葛亮去世后病卒，月份缺载。'),
 ('review_051_huang_quan_death', 'huang_quan', 240, 12, 'Die', NULL, NULL, '正始元年卒，月份缺载。'),
 ('review_051_huang_chong_start', 'huang_chong_shu', 260, 1, 'Appear', 'liu_bei', 'chengdu', '任尚书郎，入仕年月缺载。游戏约取 260 年。'),
 ('review_051_huang_chong_death', 'huang_chong_shu', 263, 12, 'Die', NULL, NULL, '绵竹之战中阵亡，游戏取 263 年年末。'),
 ('review_051_luo_xian_wei', 'luo_xian', 264, 1, 'ServeFaction', 'cao_cao', 'yongan', '刘禅投降后据永安归附魏方，游戏取 264 年初排期。'),
 ('review_051_huo_yi_wei', 'huo_yi', 264, 3, 'ServeFaction', 'cao_cao', 'jiangyang', '确认刘禅东迁后归附魏廷。具体月份缺载，江阳代表南中。'),
 ('review_051_xi_zheng_wei', 'xi_zheng', 264, 3, 'ServeFaction', 'cao_cao', 'luoyang', '随刘禅东迁，在洛阳获封关内侯。'),
 ('review_051_zhang_shao_wei', 'ctk_5f20_7ecd', 264, 3, 'ServeFaction', 'cao_cao', 'luoyang', '蜀亡后获魏廷封为列侯。游戏以 264 年春代表该阶段。'),
 ('review_051_xi_zheng_death', 'xi_zheng', 278, 12, 'Die', NULL, NULL, '咸宁四年卒，月份缺载。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction_id, city_id, notes
FROM stages
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS old WHERE old.officer_id = stages.officer_id
      AND old.event_kind = stages.kind AND (old.event_year, old.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

DROP TABLE shu_service_review;
