CREATE TEMP TABLE reviewed_liu_bei_service (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO reviewed_liu_bei_service VALUES
('zhao_yun',
 '赵云字子龙，常山真定人，先随公孙瓒，后事刘备。长坂败退时护送幼主刘禅及甘夫人脱险。随诸葛亮初次北伐时与邓芝守箕谷，退军后仍受任用。',
 '赵云字子龙，常山真定人。早年属公孙瓒，曾在刘备援田楷时率领骑兵。裴注引《赵云别传》记他因兄丧离开公孙瓒，后在邺与刘备重逢。208 年长坂败退时，他保护幼年刘禅与甘夫人脱险。入蜀后获任翊军将军。228 年与邓芝据箕谷，失利后收兵固守。次年去世。',
 '《三国志》卷三十六及裴注引《赵云别传》。游戏将早期属公孙瓒及 200 年重归刘备分别入履历，具体月份取近似值。'),
('zhuge_liang',
 '诸葛亮字孔明，琅邪阳都人。早年避乱居荆州，受刘备三顾出仕，参与联孙抗曹、建立蜀汉。刘备去世后辅佐刘禅，整顿军政，南征后多次北伐，病逝五丈原。',
 '诸葛亮字孔明，琅邪阳都人。避乱荆州，徐庶向刘备推荐他。刘备三访而见，诸葛亮提出结援孙权、经营荆益的方略。208 年出使江东，促成孙刘联兵。入蜀后镇守成都，筹备兵粮。223 年受刘备遗命辅佐刘禅，225 年南征，随后主持北伐。234 年与司马懿对峙于渭南，同年病卒。',
 '《三国志》卷三十五载徐庶推荐、出使江东及受托辅政。本传未记三顾的月日，游戏安排于 207 年十一月。'),
('pang_tong',
 '庞统字士元，襄阳人，早负名望。先任郡功曹，后在刘备处任军师中郎将，随军入蜀，提出夺取益州的多种方案。围雒县时中流矢而死。',
 '庞统字士元，襄阳人。曾任郡功曹，也曾在周瑜幕下任职。刘备领荆州后，他代理耒阳令，因治事失当被免。经鲁肃与诸葛亮推荐，刘备任他为治中从事、军师中郎将。随刘备入蜀时，他提出三种进取方案，刘备采用袭取涪城的中策。214 年进攻雒城时中箭而死。',
 '《三国志》卷三十七载治中从事与入蜀诸策。209 年登场与江夏驻地用于表现荆州归附阶段。'),
('fa_zheng',
 '法正字孝直，右扶风郿人。入益州后先仕刘璋，出使时与刘备结交，后来协助刘备夺取益州。汉中战役中，他建议进据定军山，战后为尚书令、护军将军。',
 '法正字孝直，右扶风郿人。建安初随孟达入蜀，任刘璋的新都令、军议校尉。受张松推荐出使刘备，211 年再奉刘璋之命迎刘备入蜀，私下献取益州之策。后来任蜀郡太守、扬武将军。217 年劝刘备争取汉中，定军山之战参与决策。刘备为汉中王后任他为尚书令、护军将军。220 年卒。',
 '《三国志》卷三十七及《先主传》载法正先为刘璋属吏，又在 211 年迎刘备入蜀。游戏以此年作为实际转属的近似。'),
('ma_chao',
 '马超字孟起，扶风茂陵人。接领父亲马腾留在关西的军队，与韩遂等起兵，在渭南战败。退往陇右后又受挫，曾依张鲁，终归刘备，后官至骠骑将军。',
 '马超字孟起，右扶风茂陵人。早年奉父亲马腾之命协助钟繇讨郭援，部将庞德斩获郭援。马腾入朝后，马超接掌其军。211 年与韩遂等起兵，败于渭南，后在陇右再起，受挫后投张鲁。214 年转投刘备，率兵到成都城下。刘备称帝后任骠骑将军，222 年卒。',
 '《三国志》卷三十六载随钟繇讨郭援及归刘备。早期开局用马腾阵营、武威表示关西任事，实际月日另有缺载。'),
('huang_zhong',
 '黄忠字汉升，南阳人。曾在刘表部下任中郎将，后在长沙从刘备。入蜀、夺定军山时屡战有功，汉中战事中斩夏侯渊。刘备为汉中王后拜他为后将军。',
 '黄忠字汉升，南阳人。刘表任他为中郎将，与刘磐共守长沙攸县。曹操取得荆州后，他仍留长沙，属韩玄。刘备南定诸郡，黄忠转归刘备。入蜀时屡任前锋，219 年汉中定军山击败夏侯渊。刘备称汉中王后拜他为后将军，次年去世。',
 '《三国志》卷三十六载从刘表、属韩玄和归刘备的先后。游戏以长沙代攸县，以 200 年作为刘表麾下的近似开局。'),
('wei_yan',
 '魏延字文长，义阳人。随刘备入蜀有功，获任汉中太守，后为蜀汉北伐主将之一。诸葛亮去世后，他与杨仪争夺军队调度，兵败后被马岱追杀。',
 '魏延字文长，义阳人。以部曲随刘备入蜀，历任牙门将军。刘备称汉中王后任他镇守汉中。诸葛亮北伐期间，他曾在阳溪击破费瑶、郭淮，多次请求另率一军进发。234 年诸葛亮死后，他与杨仪争执撤军和统兵安排，兵败后被马岱追杀。',
 '《三国志》卷四十将早期事迹系于随刘备入蜀。《魏略》所载子午道提议见裴注。游戏以 211 年入蜀阶段安排登场。'),
('huang_quan',
 '黄权字公衡，巴西阆中人。曾劝刘璋谨慎对待刘备入蜀，刘备取成都后任用他。夷陵战时，他督江北军，归路断绝后降魏，后来官至车骑将军。',
 '黄权字公衡，巴西阆中人。刘璋召他任主簿。他劝刘璋勿迎刘备入蜀，后出任广汉长，坚守至刘璋投降。转事刘备后，他主张争取汉中以保护巴蜀。夷陵之战时督江北军，归路被切断后降魏，刘备仍善待留蜀家属。入魏后任车骑将军，240 年卒。',
 '《三国志》卷四十三载刘璋任主簿与 214 年转事刘备。早年确切年月缺载，游戏安排在 208 年益州班底。'),
('li_yan',
 '李严字正方，南阳人，先仕刘璋，后归刘备。刘备临终命他与诸葛亮共同辅政。改名李平后督运北伐粮草，因未能接续运输又前后陈述不一，被废为民。',
 '李严字正方，南阳人。早年在刘表治下任县职，曹操入荆州时西入益州，任刘璋的成都令。213 年督兵拒刘备于绵竹，后率众归降。受刘备遗命时任中都护，留镇永安。后改名李平，231 年负责北伐粮运，因粮道难继请退军，又改称粮足，事发后被废为民。234 年卒。',
 '《三国志》卷四十记入蜀、绵竹归附及督运失职。游戏将成都任职安排在 208 年末，绵竹转仕月份取近似。'),
('mi_fang',
 '糜芳字子方，糜竺之弟，随刘备而后任南郡太守。吕蒙夺取荆州时，糜芳以江陵归吴。孙吴史料又记他随军攻蕲春等后续活动。',
 '糜芳字子方，糜竺之弟。曾获曹操表任为彭城相，仍随刘备。任南郡太守时驻江陵，与关羽关系不睦。219 年吕蒙进取荆州，糜芳以江陵归孙权。入吴后曾随贺齐袭蕲春，生卒年缺载。',
 '《三国志》卷三十八、四十七及六十可交叉查阅。游戏用江陵记录 219 年末转归孙权，月份取近似。'),
('guan_yu',
 '关羽字云长，本字长生，河东解人。随刘备起兵，曾暂归曹操，在白马斩颜良后回归刘备。刘备入蜀后留镇荆州，北围樊城时俘于禁军，后遭孙吴袭取后方，在临沮方向遇害。',
 '关羽字云长，本字长生，河东解县人。早年随刘备起兵。200 年暂归曹操，在白马斩颜良，随后回到刘备麾下。刘备进取益州后，他受命镇守荆州。219 年围樊城，俘于禁部众。孙权军袭取江陵后，关羽自麦城撤退，被擒后与儿子关平一同遇害。',
 '《三国志》卷三十六记关羽、关平遇害，卷四十七系于建安二十四年十二月。当前 220 年剧本按荆州易手之后开局。'),
('guan_ping',
 '关平是关羽之子，随关羽驻荆州。孙权军接取荆州后，关羽、关平撤退受阻，在临沮一带一同被擒杀害。',
 '关平是关羽的儿子。建安末孙权军夺取江陵，他与父亲撤退时被潘璋部将马忠擒获，随后遇害。吴主传记被擒地点为章乡，关羽传记父子死于临沮。《三国演义》另有收养关平的情节。',
 '《三国志》卷三十六及卷四十七称关平为关羽之子。公历换算后游戏以 220 年初处理父子离场。');

-- Retain the original event IDs and custom timings. The label matches stock rows.
WITH changes(event_id, old_year, year, month, kind, city_id, notes) AS (VALUES
 ('start_zhao_yun', 186, 200, 1, 'ServeFaction', 'pingyuan', '《赵云别传》记赵云于邺与已依袁绍的刘备重逢。200 年剧本取正月，平原是刘备开局驻地的近似。'),
 ('start_zhuge_liang', 207, 207, 11, 'Appear', 'jiangxia', '三顾的确切月份缺载。207 年十一月与江夏为玩法近似，对应刘备荆州驻地。'),
 ('start_pang_tong', 209, 209, 1, 'Appear', 'jiangxia', '以刘备在荆州任用庞统的阶段安排。江夏代表刘备荆州驻地，确切受辟时间未载。'),
 ('start_fa_zheng', 214, 211, 1, 'ServeFaction', 'chengdu', '211 年法正奉刘璋命迎刘备入蜀并向刘备献策。游戏以此近似安排转属，成都为益州地图据点。'),
 ('start_ma_chao', 214, 214, 6, 'ServeFaction', 'chengdu', '据《马超传》和《先主传》，马超在围成都时归刘备。月份依该年夏季战事取近似。'),
 ('start_huang_zhong', 209, 209, 1, 'ServeFaction', 'changsha', '《黄忠传》记刘备南定荆州诸郡后黄忠归附。游戏月份为近似。'),
 ('start_wei_yan', 209, 211, 1, 'Appear', 'changsha', '本传由随刘备入蜀起叙。游戏以 211 年正月近似登场，长沙代表荆州驻地。'),
 ('expansion_003_start_huang_quan', 214, 214, 6, 'ServeFaction', 'chengdu', '黄权在刘璋投降后转事刘备。月份依同年夏季的战事取近似。'),
 ('expansion_003_start_li_yan', 213, 213, 1, 'ServeFaction', 'jiangzhou', '建安十八年李严于绵竹率众归刘备，月份和江州驻地为玩法近似。')
)
UPDATE officer_life_events AS event
SET event_year = changes.year,
    event_month = changes.month,
    event_kind = changes.kind,
    city_id = changes.city_id,
    notes = changes.notes
FROM changes
WHERE event.id = changes.event_id AND event.event_year = changes.old_year
  AND event.event_month = 1 AND event.event_kind = 'Appear' AND event.faction_id = 'liu_bei'
  AND (event.notes = '根据第一版历史目录生成的初始登场事件'
    OR event.notes LIKE '根据第一版历史目录生成的初始登场事件；出场校订018：%'
    OR event.notes LIKE 'expansion_003 扩充人物初始登场事件；出场校订018：%');

WITH earlier(id, officer_id, trigger_id, year, month, faction, city, notes) AS (VALUES
 ('review_031_zhao_yun_gongsun', 'zhao_yun', 'start_zhao_yun', 191, 1, 'gongsun_zan', 'ji', '《赵云传》记赵云原属公孙瓒。191 年正月与蓟为剧本近似。'),
 ('review_031_fa_zheng_liu_zhang', 'fa_zheng', 'start_fa_zheng', 196, 1, 'liu_zhang', 'chengdu', '《法正传》记建安初入蜀依刘璋。196 年正月为近似排期。'),
 ('review_031_ma_chao_wuwei', 'ma_chao', 'start_ma_chao', 202, 1, 'ma_teng', 'wuwei', '马超早年为马腾所遣助钟繇对郭援。游戏以 202 年及武威代表关西任事。'),
 ('review_031_huang_zhong_liu_biao', 'huang_zhong', 'start_huang_zhong', 200, 1, 'liu_biao', 'changsha', '刘表任黄忠为中郎将，与刘磐共守长沙攸县。游戏以长沙代攸县，安排于 200 年开局。'),
 ('review_031_huang_quan_liu_zhang', 'huang_quan', 'expansion_003_start_huang_quan', 208, 1, 'liu_zhang', 'chengdu', '刘璋征召黄权任主簿，确切年份未载。游戏以 208 年正月代表其益州任事。'),
 ('review_031_li_yan_liu_zhang', 'li_yan', 'expansion_003_start_li_yan', 208, 12, 'liu_zhang', 'chengdu', '《李严传》记曹操入荆州后，李严西入益州并任成都令。游戏排在 208 年末。')
)
INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT earlier.id, earlier.officer_id, earlier.year, earlier.month, 'Appear',
       earlier.faction, earlier.city, earlier.notes
FROM earlier
JOIN officer_life_events AS transfer
  ON transfer.id = earlier.trigger_id AND transfer.event_kind = 'ServeFaction'
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE existing.officer_id = earlier.officer_id AND existing.event_kind <> 'Die'
      AND (existing.event_year, existing.event_month) < (transfer.event_year, transfer.event_month)
)
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT 'review_031_mi_fang_sun_quan', 'mi_fang', 219, 12, 'ServeFaction',
       'sun_quan', 'jiangling', '《吴主传》记吕蒙兵至江陵，糜芳以城降孙权。游戏在建安二十四年末安排转仕。'
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events
    WHERE officer_id = 'mi_fang' AND faction_id = 'sun_quan'
)
ON CONFLICT(id) DO NOTHING;

UPDATE officer_life_events
SET event_year = 220, event_month = 1,
    notes = '《吴主传》系于建安二十四年十二月。与公历纪年换算后，220 年剧本按荆州易手后的快照处理。'
WHERE event_kind = 'Die' AND event_month = 12 AND (
    (id = 'death_guan_yu' AND officer_id = 'guan_yu' AND event_year = 220
        AND notes = '根据人物死亡年生成的离场事件')
    OR (id = 'campaign_018_death_guan_ping' AND officer_id = 'guan_ping' AND event_year = 219
        AND notes = '参考《三国志·关羽传》；年内月份为十二月的游戏约定，开局后仍允许本局寿命分歧。')
);

UPDATE officers
SET death_year = 220,
    notes = replace(notes, '公历已近220年初', '换算公历为220年初')
WHERE id = 'guan_ping' AND death_year = 219
  AND notes LIKE '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。演义另有义子叙事。%';

UPDATE officers AS officer
SET biography = review.biography
FROM reviewed_liu_bei_service AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

-- Keep the player-visible appearance note in sync with the new event year.
UPDATE officers
SET notes = replace(notes, '游戏出场年214', '游戏出场年211')
WHERE id = 'fa_zheng' AND notes LIKE '%出场校订018：以入蜀战争后刘备的益州班底安排。游戏出场年214%';

UPDATE officers
SET notes = replace(notes, '游戏出场年209', '游戏出场年211')
WHERE id = 'wei_yan' AND notes LIKE '%出场校订018：以荆州入蜀阶段的将领班底安排。游戏出场年209%';

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_031', source.external_id, source.source_url,
       source.confidence, review.source_note
FROM reviewed_liu_bei_service AS review
JOIN officer_external_ids AS source ON source.officer_id = review.officer_id
WHERE source.source = 'biography_review_024'
ON CONFLICT DO NOTHING;

DROP TABLE reviewed_liu_bei_service;
