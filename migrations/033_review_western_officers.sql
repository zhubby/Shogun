CREATE TEMP TABLE reviewed_western_officers (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO reviewed_western_officers VALUES
('ma_teng',
 '马腾字寿成，扶风茂陵人。在凉州从军后与韩遂等聚兵，汉末与韩遂时合时争。后入朝任卫尉，将部众留给马超。马超起兵后，曹操方面诛杀马腾与其在邺家属。',
 '马腾字寿成，父族出自扶风茂陵，早年生活在陇西。《典略》载凉州募兵时，他应募从军，随后与韩遂结为异姓兄弟，也曾相互攻伐。建安初，钟繇、韦端出面调解两人。208 年马腾入朝任卫尉，马超接领部曲。马超兵败后的次年，马腾在邺被诛。',
 '《马超传》裴注引《典略》载应募、与韩遂交兵及建安十三年入朝。《后汉书·孝献帝纪》记马腾于 212 年五月被诛。'),
('han_sui',
 '韩遂字文约，金城人。凉州动乱时与边章等起兵，后与马腾或合或争。建安十六年参与关中联军，在渭南败于曹操，退回凉州，数年后去世。',
 '韩遂字文约，金城人。凉州兵乱时与边章等领兵。先与马腾结为异姓兄弟，后因部曲侵扰彼此交战。211 年与马超等起兵，据潼关抵御曹操，渭南战败后返凉州。215 年其首级被送至曹操军中。',
 '关中战事见《武帝纪》《马超传》及裴注。裴注引《典略》记韩遂死时七十余岁，确切生年有待考证。'),
('ma_dai',
 '马岱是马超从弟，仕蜀汉，官至平北将军，封陈仓侯。诸葛亮死后魏延与杨仪争夺军队，他奉杨仪之命追斩魏延。',
 '马岱是马超从弟，后来仕蜀，官至平北将军，封陈仓侯。234 年诸葛亮死后，魏延与杨仪争夺军队，马岱奉杨仪之命追斩魏延。其入蜀年月和卒年缺载。',
 '官爵见《马超传》，追斩魏延见《三国志》卷四十《魏延传》。游戏随马超的入蜀阶段安排转仕，生年沿用估值。'),
('zhao_ang',
 '赵昂字伟章，关陇官员。冀城为马超所据时，他与杨阜、姜叙等谋起兵，妻王异赞助其决断和军需。马超的势力退出冀城后，赵昂继续守御当地。',
 '赵昂字伟章，与杨阜、尹奉同郡，三人早年都任凉州从事。马超围冀城时，赵昂劝凉州刺史韦康继续坚守。韦康被杀后，他与杨阜等策划反击，又与妻王异共同守御祁山，等到援军解围。',
 '早年任职见《杨阜传》裴注引《魏略》，冀城与祁山事迹见同传裴注引皇甫谧《列女传》。早期剧本中的驻地是游戏部署。'),
('wang_yi',
 '王异是赵昂之妻。马超攻占冀城后，她与赵昂等谋划反击，协助组织守备，曾在粮穷时拿出衣物犒军。《列女传》记下她在关陇冲突中的多次谋议。',
 '王异是赵昂之妻。马超围冀城时，她拿出衣物犒劳守军。赵昂之子赵月被扣为人质后，王异仍支持他与杨阜等反击。马超借兵回攻时，她又与赵昂守祁山，直到援军赶到。',
 '事见《杨阜传》裴注引皇甫谧《列女传》。生卒和早期居地缺载，早期剧本中的驻地是游戏部署。'),
('li_jue',
 '李傕是董卓部将。董卓死后与郭汜等进攻长安，控制献帝及朝政。两军相互攻杀时，他曾劫持皇帝。献帝东归后李傕败退，建安三年被捕杀。',
 '李傕是北地人，曾在董卓女婿牛辅麾下任校尉。192 年与郭汜、张济等合兵攻取长安，同郭汜一度把持朝政。195 年两人交战，李傕挟持汉献帝。献帝东归后，他败退关中，198 年被段煨等击杀。',
 '事见《董卓传》及裴注。《后汉书·孝献帝纪》记 192 年六月长安失陷，198 年四月段煨等讨斩李傕。'),
('guo_si',
 '郭汜是董卓旧将。董卓死后与李傕等攻长安，控制汉献帝一段时间。后来与李傕交兵，长安秩序崩坏。献帝东归后，郭汜被其部将伍习所杀。',
 '郭汜曾在牛辅麾下任校尉。192 年与李傕等攻取长安，任后将军。195 年与李傕交兵，郭汜扣住公卿，随后又与李傕合兵追赶东归的汉献帝。197 年，郭汜在郿被部将伍习杀死。',
 '《三国志·董卓传》载郭汜在郿遇害，杀他的部将作五习。《后汉书·董卓传》作伍习。确切卒月缺载。'),
('fan_chou',
 '樊稠是董卓旧部。董卓死后随李傕、郭汜等攻入长安，后来率军抵挡马腾、韩遂。李傕怀疑他私纵韩遂，召集诸将时将其杀死。',
 '樊稠原是董卓部将。192 年与李傕等攻取长安，任右将军。194 年与郭汜击败韩遂、马腾，追韩遂到陈仓。两人在阵前交谈后分开，李傕因此怀疑樊稠私下与韩遂讲和。195 年，李傕在会商时杀死樊稠并收其部众。',
 '追击和会商经过见《董卓传》裴注引《九州春秋》。《后汉书·孝献帝纪》记樊稠于 195 年二月被杀。'),
('niu_fu',
 '牛辅是董卓女婿，领兵驻陕地，派李傕等向东作战。董卓被杀后，他因部众惊乱而逃营，随身携带金宝，途中遭亲随所杀。',
 '牛辅是董卓女婿，任中郎将，领兵屯陕县，派李傕、郭汜、张济进掠陈留、颍川。董卓死后，吕布命李肃持诏讨牛辅，李肃战败。牛辅后来因营中惊乱携财出逃，被随从所杀。',
 '事见《三国志·董卓传》及裴注。游戏以弘农代表陕县附近的驻军位置，首个剧本登场月为安排。'),
('hua_xiong',
 '华雄是董卓军都督。孙坚在阳人击破董卓军，当时华雄被斩。《三国演义》将其改写为在诸侯阵前被关羽斩杀。',
 '华雄是董卓军都督。191 年孙坚在阳人击败董卓军，华雄被孙坚所部斩杀。《三国演义》另写关羽在诸侯阵前斩华雄。',
 '《孙破虏传》将华雄之死记于阳人之战，未指明斩杀者。确切卒月缺载。'),
('hu_zhen',
 '胡轸为董卓方面将领，曾参与迎击孙坚。《英雄记》记他与吕布等不和，部队在阳人失利。董卓死后，他又曾与同僚奉命迎击李傕军。',
 '胡轸是董卓部将。《英雄记》载他与吕布等奉命迎击孙坚，军中不和，至阳人后阵势溃乱。董卓死后，王允遣胡轸与徐荣迎击李傕。徐荣战死，胡轸率部归降李傕。',
 '阳人战事见《孙破虏传》裴注，降李傕见《后汉书·董卓传》。晚年事迹与卒年缺载。'),
('li_ru',
 '李儒曾在董卓控制的朝廷任职。董卓废刘辩为弘农王后，曾派郎中令李儒逼其服毒。李傕掌政后曾举李儒为侍中，汉献帝反对。',
 '李儒曾任弘农王的郎中令。董卓废刘辩后，命李儒逼刘辩服毒。《三国演义》另写他是董卓的女婿和谋士。其晚年行迹及卒年缺载。',
 '《后汉书·皇后纪》何皇后条记董卓派郎中令李儒向弘农王进鸩。'),
('ctk_5f20_6d4e',
 '张济是武威祖厉人，原任董卓部将。董卓死后与李傕、郭汜等攻陷长安，后屯兵弘农。所部缺粮南下攻穰城，张济中流矢身亡，余众由张绣接领。',
 '张济是武威祖厉人，先在牛辅麾下任校尉。192 年随李傕等攻入长安，任镇东将军，出屯弘农。李傕与郭汜交兵时，他曾居中调解。196 年因军中缺粮自关中南下，攻穰城时中箭而死，张绣接领其部众。',
 '出屯弘农见《后汉书·孝献帝纪》初平三年九月。调解、南下和穰城战事见《董卓传》《刘表传》及《武帝纪》。'),
('ctk_5f20_7ee3',
 '张绣是武威祖厉人，随族父张济入关，后接领其部众屯宛。曾降曹后因故反叛，曹昂、典韦在战事中身亡。经贾诩劝说再降曹操，随军北上途中去世。',
 '张绣是武威祖厉人，早年任县吏，后随族父张济从军。张济战死后，他领其部众屯宛，与刘表相合。197 年先降曹操，随后再战。199 年冬听从贾诩建议，率部归曹。此后参与官渡等战，207 年随军北征乌桓途中去世。',
 '事见《三国志·张绣传》和《武帝纪》。卷一记 199 年十一月归曹。裴注另存其死亡经过的异说。');

UPDATE officers AS officer
SET biography = review.biography
FROM reviewed_western_officers AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_033',
       CASE review.officer_id
           WHEN 'ma_teng' THEN '《三国志》卷三十六，马超传及裴注'
           WHEN 'han_sui' THEN '《三国志》卷一，武帝纪及裴注'
           WHEN 'li_ru' THEN '《后汉书》卷十下，皇后纪下'
           ELSE source.external_id
       END,
       CASE review.officer_id
           WHEN 'ma_teng' THEN 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/036.htm'
           WHEN 'han_sui' THEN 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/001.htm'
           WHEN 'li_ru' THEN 'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/010b.htm'
           ELSE source.source_url
       END,
       source.confidence, review.source_note
FROM reviewed_western_officers AS review
JOIN officer_external_ids AS source ON source.officer_id = review.officer_id
WHERE source.source = 'biography_review_024'
ON CONFLICT DO NOTHING;

UPDATE officers SET death_year = NULL, death_year_estimated = 0
WHERE id = 'ma_dai' AND death_year = 235 AND death_year_estimated = 1;

UPDATE officers
SET notes = '《马超传》记官爵，《魏延传》记追斩魏延。生年为游戏估值，卒年缺载。'
WHERE id = 'ma_dai'
  AND notes = '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。追斩见《魏延传》。180、235是旧游戏估值。';

UPDATE officers
SET notes = '《后汉书·皇后纪》何皇后条载李儒任弘农王郎中令。确切籍贯与卒年缺载，生年为游戏估值。'
WHERE id = 'li_ru'
  AND notes = '史料依据为《后汉书》卷七十二，列传第六十二。《三国演义》扩写为董卓女婿和谋士。确切籍贯与卒年未详。';

DELETE FROM officer_life_events AS event
WHERE ((id = 'death_ma_dai' AND officer_id = 'ma_dai' AND event_year = 235)
    OR (id = 'death_li_ru' AND officer_id = 'li_ru' AND event_year = 198))
  AND event_month = 12 AND event_kind = 'Die'
  AND notes = '根据人物死亡年生成的离场事件'
  AND EXISTS (SELECT 1 FROM officers WHERE id = event.officer_id AND death_year IS NULL);

WITH deployments(event_id, old_faction, old_city, faction_id, city_id, notes) AS (VALUES
 ('expansion_003_start_niu_fu', 'dong_zhuo', 'changan', 'dong_zhuo', 'hongnong', '用弘农表示陕县一带。190 年正月为开局部署。'),
 ('expansion_003_start_li_jue', 'dong_zhuo', 'changan', 'dong_zhuo', 'hongnong', '以牛辅麾下驻陕县的阶段安排，游戏用弘农代表。'),
 ('expansion_003_start_guo_si', 'dong_zhuo', 'changan', 'dong_zhuo', 'hongnong', '以牛辅麾下驻陕县的阶段安排，游戏用弘农代表。'),
 ('expansion_003_start_hua_xiong', 'dong_zhuo', 'changan', 'dong_zhuo', 'luoyang', '阳人之战发生前，游戏安排在洛阳一带的董卓军中。'),
 ('expansion_003_start_hu_zhen', 'dong_zhuo', 'changan', 'dong_zhuo', 'luoyang', '以后来率部迎击孙坚的阶段安排，开局配置在洛阳。'),
 ('expansion_003_start_zhao_ang', 'ma_teng', 'wuwei', 'ma_teng', 'tianshui', '《魏略》记赵昂任凉州从事。开局以天水代表关陇活动区域，势力及年月为剧本安排。'),
 ('expansion_003_start_wang_yi', 'ma_teng', 'wuwei', 'ma_teng', 'tianshui', '游戏把王异与赵昂配在天水以代表冀城一带。开局年月及势力为剧本安排。'),
 ('ctk_start_ctk_5f20_6d4e', NULL, NULL, 'dong_zhuo', 'hongnong', '以牛辅麾下驻陕县的阶段安排，游戏用弘农代表。'),
 ('ctk_start_ctk_5f20_7ee3', NULL, NULL, 'dong_zhuo', 'hongnong', '张绣后来随族父张济从军。游戏把早期随军阶段并入 190 年开局。')
)
UPDATE officer_life_events AS event
SET faction_id = deployments.faction_id, city_id = deployments.city_id, notes = deployments.notes
FROM deployments
WHERE event.id = deployments.event_id AND event.event_year = 190 AND event.event_month = 1
  AND event.event_kind = 'Appear'
  AND event.faction_id IS deployments.old_faction AND event.city_id IS deployments.old_city
  AND event.notes IN ('expansion_003 扩充人物初始登场事件', 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件');

-- 180 年的势力仍使用剧本配置，并在可查履历中说明。
UPDATE officer_life_events
SET notes = '180 年剧本的势力与驻城配置。史料中的早期起事经过见人物生平。'
WHERE id IN ('ad180_ma_teng_wuwei', 'ad180_han_sui_jiuquan')
  AND notes = '太平道将兴剧本初始归属';

UPDATE officer_life_events
SET notes = '180 年剧本的势力与驻城配置。早期确切驻地缺载。'
WHERE id IN ('ad180_li_jue_anding', 'ad180_guo_si_anding', 'ad180_fan_chou_tianshui',
             'ad180_niu_fu_longxi', 'ad180_hua_xiong_longxi', 'ad180_hu_zhen_longxi',
             'ad180_li_ru_tianshui', 'ad180_zhao_ang_dunhuang', 'ad180_wang_yi_wuwei',
             'ad180_ma_dai_jiuquan')
  AND notes = '太平道将兴剧本初始归属';

UPDATE officer_life_events
SET notes = '早期入仕时间缺载。此年由游戏用作早期登场配置。'
WHERE id IN ('start_ma_teng', 'start_han_sui', 'start_ma_dai', 'start_li_ru')
  AND notes = '根据第一版历史目录生成的初始登场事件';

UPDATE officer_life_events
SET event_month = 5, notes = '《后汉书·孝献帝纪》系马腾之死于 212 年五月。'
WHERE id = 'death_ma_teng' AND event_year = 212 AND event_month = 12
  AND notes = '根据人物死亡年生成的离场事件';

WITH events(id, officer_id, year, month, kind, faction_id, city_id, notes) AS (VALUES
 ('review_033_hua_xiong_death', 'hua_xiong', 191, 12, 'Die', NULL, NULL, '阳人之战后华雄被斩，确切月份缺载。'),
 ('review_033_niu_fu_death', 'niu_fu', 192, 5, 'Die', NULL, NULL, '董卓死后、长安失陷前，牛辅被随从所杀。五月为近似排期。'),
 ('review_033_fan_chou_death', 'fan_chou', 195, 2, 'Die', NULL, NULL, '《后汉书·孝献帝纪》系樊稠之死于兴平二年二月。'),
 ('review_033_zhang_xiu_nanyang', 'ctk_5f20_7ee3', 196, 12, 'ServeFaction', 'wild', 'nanyang', '张绣接领张济部曲屯宛，与刘表相合。游戏用南阳在野表示这一支独立驻军，月份为近似。'),
 ('review_033_guo_si_death', 'guo_si', 197, 12, 'Die', NULL, NULL, '郭汜为部将伍习所杀，确切月份缺载。'),
 ('review_033_li_jue_death', 'li_jue', 198, 4, 'Die', NULL, NULL, '《后汉书·孝献帝纪》系段煨等讨斩李傕于建安三年四月。'),
 ('review_033_zhang_xiu_cao', 'ctk_5f20_7ee3', 199, 11, 'ServeFaction', 'cao_cao', 'xuchang', '《武帝纪》记张绣于建安四年十一月率部归曹。游戏以许昌为归附驻地。'),
 ('review_033_ma_dai_shu', 'ma_dai', 214, 6, 'ServeFaction', 'liu_bei', 'chengdu', '马岱后来仕蜀，入蜀年月缺载。游戏与马超归刘备同月安排。')
)
INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction_id, city_id, notes
FROM events
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE existing.officer_id = events.officer_id AND existing.event_kind = events.kind
      AND (existing.event_year, existing.event_month) = (events.year, events.month)
)
ON CONFLICT DO NOTHING;

INSERT INTO officers
    (id, name, courtesy_name, native_place, death_year, gender,
     leadership, strength, intelligence, politics, charm, confidence, biography, notes)
VALUES ('pang_de', '庞德', '令明', '南安狟道', 219, 'Male', 83, 91, 63, 43, 73, 'High',
 '庞德字令明，南安狟道人。早年任郡吏、州从事，后随马腾从军。202 年随马超助钟繇在平阳迎战郭援，亲自斩杀郭援。渭南战败后随马超辗转至汉中，留在张鲁麾下。215 年归曹，任立义将军。219 年随曹仁作战，樊城水涨时被关羽俘获，拒降被杀。',
 '《庞德传》载其籍贯、早年任职和樊城事迹，生年缺载。能力数值为游戏设定。')
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
VALUES ('pang_de', 'service_chronology_033', '《三国志》卷十八，庞德传',
 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/018.htm',
 'High', '本传题作庞悳，显示名用庞德。马腾旧部、随马超、留事张鲁及归曹的经过均见本传。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('pang_de', 'role:general'), ('pang_de', 'region:liangzhou'),
 ('pang_de', 'basis:history'), ('pang_de', 'affiliation:cao_wei')
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
    (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('pang_de', 'ma_teng', 'RulerSubject', 'High', '初平年间随马腾从军。', 'service_chronology_033'),
 ('pang_de', 'ma_chao', 'RulerSubject', 'High', '马腾入朝后，庞德留属马超。', 'service_chronology_033'),
 ('pang_de', 'zhang_lu', 'RulerSubject', 'High', '在汉中时为张鲁效力。', 'service_chronology_033')
ON CONFLICT DO NOTHING;

INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_033_pang_de_ma', 'pang_de', 192, 1, 'Appear', 'ma_teng', 'longxi', '《庞德传》记初平中随马腾从军。游戏以 192 年和陇西作近似安排。'),
 ('review_033_pang_de_hanzhong', 'pang_de', 214, 6, 'ServeFaction', 'zhang_lu', 'hanzhong', '随马超入汉中，后留事张鲁。游戏以马超离开张鲁的阶段标记，月份取近似。'),
 ('review_033_pang_de_cao', 'pang_de', 215, 11, 'ServeFaction', 'cao_cao', 'hanzhong', '《武帝纪》记张鲁于建安二十年十一月归曹。《庞德传》载庞德随众降。'),
 ('review_033_pang_de_death', 'pang_de', 219, 8, 'Die', NULL, NULL, '樊城水灾后，庞德被俘，拒降被杀。游戏以《武帝纪》所载秋八月标记。')
ON CONFLICT DO NOTHING;

DROP TABLE reviewed_western_officers;
