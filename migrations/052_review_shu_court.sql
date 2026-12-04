CREATE TEMP TABLE shu_court_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    page TEXT NOT NULL,
    title TEXT NOT NULL,
    notes TEXT NOT NULL
);

INSERT INTO shu_court_review VALUES
 ('qiao_zhou',
  '谯周字允南，巴西西充国人，治经史，蜀汉时为太子讲学并议论国政。邓艾逼近成都时，他劝刘禅降魏。入晋后曾受授官之命，晚年在洛阳病卒。',
  '谯周字允南，巴西西充国人，研治六经。诸葛亮任益州牧时命他主持劝学，后来谯周在东宫任职。他曾劝刘禅节制游乐，也与陈祗讨论连年征战的利弊，写成《仇国论》。263 年邓艾进逼成都，谯周劝刘禅降魏。谯周因病滞留汉中，267 年抵洛阳，270 年冬去世。',
  '042', '《三国志》卷四十二，谯周传',
  '劝学、东宫任职和著述见本传，任命年月缺载，游戏取约 233 年成都。泰始三年抵洛，泰始六年冬卒，月份为游戏排期。'),
 ('ctk_5f20_88d4',
  '张裔字君嗣，蜀郡成都人。为刘璋守德阳，败于张飞后在刘备治下受任。雍闿将他送往吴，邓芝出使后获遣还蜀，后为丞相长史。',
  '张裔字君嗣，蜀郡成都人，治《公羊春秋》。刘璋任他为鱼复长，后调回州府。张飞入蜀时，张裔领兵抵御，战败后出使刘备议降。刘备任他为巴郡太守，后使他掌管农具和军械的制作。张裔任益州郡太守时被雍闿拘送孙吴，后来因邓芝交涉得以还蜀，任留府长史，230 年卒。',
  '041', '《三国志》卷四十一，张裔传',
  '任官、被拘和获释见本传。游戏用约 208 年成都代表刘璋幕府，江州代表巴郡任职，约 221 年离场和约 224 年还蜀为近似排期。'),
 ('xu_jing',
  '许靖字文休，汝南平舆人，早年与从弟许劭以品评人物闻名。汉末经扬州、交州辗转至益州，刘备入成都后继续任其为官，蜀汉时为司徒。',
  '许靖字文休，汝南平舆人，与从弟许劭都以品评人物闻名。汉末任尚书郎，曾与周毖参与铨选。董卓杀周毖后，许靖离开朝廷，后来从会稽避乱至交州，受士燮礼遇。刘璋招他入蜀，历任巴郡、广汉、蜀郡太守。刘备平定益州后任命许靖为长史，称帝后拜为司徒。许靖喜爱奖掖后进，222 年去世。',
  '038', '《三国志》卷三十八，许靖传',
  '本传记董卓执政时任职、避乱受士燮礼遇，211 年转任蜀郡和章武二年去世。苍梧为游戏代表交州的驻地，避乱及入蜀的确切年月缺载。180 年在苍梧是早期剧本配置。'),
 ('huo_jun',
  '霍峻字仲邈，南郡枝江人。兄霍笃死后接领其部，刘表死后归刘备。守葭萌时以较少兵力抵御久攻，乘对手懈怠出击。刘备得益州后任他为梓潼太守。',
  '霍峻字仲邈，南郡枝江人，兄长霍笃去世后奉刘表之命接管其部众。208 年刘表死后，霍峻率部归刘备。刘备进攻刘璋时，霍峻留守葭萌，先拒绝张鲁使者提出的合守之议，又挡住刘璋部将的长期围攻，乘机出城破敌。益州平定后，霍峻任梓潼太守，三年后去世，时年四十。',
  '041', '《三国志》卷四十一，霍峻传',
  '守葭萌、任梓潼太守三年及享年见本传。游戏据 214 年平定益州推算约 217 年卒，并据享年折算生年。早期在刘表治下的确切年月缺载。'),
 ('mi_zhu',
  '糜竺字子仲，东海朐人，出身富室。陶谦死后持命迎刘备，刘备失徐州时又资助并结亲。后来随刘备入蜀，官至安汉将军。弟糜芳降吴后，糜竺请罪，刘备仍礼遇他。',
  '糜竺字子仲，东海朐人，家族世代经商，曾任陶谦的别驾从事。陶谦死后，糜竺奉其遗命迎刘备领徐州。196 年刘备失去下邳后，糜竺以家中财货和部曲资助他，并与刘备结为姻亲。益州平定后获拜安汉将军。糜芳降吴后，糜竺向刘备请罪，刘备仍依旧礼待他，糜竺约一年多后病逝。',
  '038', '《三国志》卷三十八，糜竺传',
  '陶谦遗命、资助刘备和请罪均见本传。《三国志》有麋笁等写法，游戏沿用糜竺。归刘备取约 194 年末，早期广陵及后来下邳均为游戏部署。'),
 ('sun_qian',
  '孙乾字公祐，北海人，获郑玄推荐后为刘备从事。刘备几经转徙，他屡次受命出使，曾到袁绍、刘表处联络。刘备定益州后授其秉忠将军，不久去世。',
  '孙乾字公祐，北海人，经郑玄推荐，在刘备领徐州后受辟为从事。刘备与曹操决裂后，孙乾受命联络袁绍。刘备前往荆州前，又派孙乾与糜竺出使刘表。益州平定后，孙乾任秉忠将军，与简雍同受礼遇，不久去世。',
  '038', '《三国志》卷三十八，孙乾传',
  '本传载刘备领徐州后征辟、两次出使和益州任官。游戏取约 195 年下邳登场，生卒年月均无确载。'),
 ('jian_yong',
  '简雍字宪和，涿郡人，年轻时即与刘备相交。历任从事中郎，刘备围成都时奉命说服刘璋出降，后为昭德将军。',
  '简雍字宪和，涿郡人，年轻时结识刘备，后来随刘备辗转各地。到荆州后，他与糜竺、孙乾同为从事中郎，多次受命出使。刘备围成都时遣简雍劝降，刘璋最终和他同车出城，简雍随后任昭德将军。简雍举止旷达，不拘礼节。史载旱年禁酒，他曾以诙谐的比喻劝刘备宽免仅被查出存有酿具的人。',
  '038', '《三国志》卷三十八，简雍传',
  '早年交游、劝降与禁酒轶事见本传，生卒缺载。184 年是游戏采用的刘备早期从军阶段，平原为剧本驻地。');

UPDATE officers AS officer
SET biography = review.biography
FROM shu_court_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officers
    (id, name, courtesy_name, native_place, gender, leadership, strength,
     intelligence, politics, charm, confidence, biography, notes)
VALUES ('dong_jue', '董厥', '龚袭', '义阳', 'Male', 71, 51, 76, 83, 70, 'High',
        '董厥字龚袭，义阳人，早年任诸葛亮丞相府令史，后任主簿。诸葛亮去世后，董厥历任尚书仆射、尚书令，后与诸葛瞻共同处理尚书事务。263 年魏军入蜀，董厥与张翼前往阳安关方向接应守军，后与姜维会合退守剑阁。蜀亡后他到洛阳出任相国参军，后来奉命回蜀慰劳。',
        '出处为《三国志·诸葛亮传》附载，《姜维传》参见剑阁战事。入仕年月、生卒均缺载。游戏约取 232 年成都登场，能力数值为游戏设定。')
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('dong_jue', 'role:official'), ('dong_jue', 'basis:history'), ('dong_jue', 'affiliation:shu_han')
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_052', review.title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || review.page || '.htm',
       'High', review.notes
FROM shu_court_review AS review
JOIN officers AS officer ON officer.id = review.officer_id
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
VALUES ('dong_jue', 'service_chronology_052', '《三国志》卷三十五，诸葛亮传附董厥事迹',
        'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/035.htm',
        'High', '本传附录载董厥任丞相府官、继陈祗掌尚书和蜀亡后任官，字及籍贯见裴注引《晋百官表》。剑阁战事另见《姜维传》。')
ON CONFLICT DO NOTHING;

UPDATE officers
SET birth_year = 178, birth_year_estimated = 1, death_year = 217, death_year_estimated = 1,
    notes = '《三国志·霍峻传》载其在任三年、享年四十。游戏据 214 年平定益州推算约 217 年卒，生年据享年折算。'
WHERE id = 'huo_jun' AND birth_year IS NULL AND death_year IS NULL
  AND notes LIKE '史料依据为《三国志》卷四十一%本传记任官三年%游戏出场年208%';

WITH adjustments(id, old_year, old_kind, old_faction, old_city, old_notes, year, month, kind, faction, city, notes) AS (VALUES
 ('start_mi_zhu', 183, 'Appear', 'liu_bei', 'pingyuan', '根据第一版历史目录生成的初始登场事件',
  194, 12, 'ServeFaction', 'liu_bei', 'xiapi', '陶谦去世后奉其遗命迎刘备，游戏取约 194 年末，并以下邳代表徐州。'),
 ('start_sun_qian', 183, 'Appear', 'liu_bei', 'pingyuan', '根据第一版历史目录生成的初始登场事件',
  195, 1, 'Appear', 'liu_bei', 'xiapi', '刘备领徐州后召孙乾任从事。游戏取约 195 年并以下邳代表徐州。'),
 ('start_jian_yong', 178, 'Appear', 'liu_bei', 'pingyuan', '根据第一版历史目录生成的初始登场事件',
  184, 1, 'Appear', 'liu_bei', 'pingyuan', '年轻时结识刘备并随从，正式任事年月缺载。游戏以约 184 年和早期剧本的平原驻地表示。'),
 ('ctk_start_ctk_5f20_88d4', 183, 'Appear', NULL, NULL, 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件',
  208, 1, 'Appear', 'liu_zhang', 'chengdu', '刘璋时为鱼复长，后任州从事。游戏以约 208 年成都代表州府任职。'),
 ('expansion_003_start_huo_jun', 208, 'Appear', 'liu_bei', 'xiangyang',
  'expansion_003 扩充人物初始登场事件；出场校订018：以刘表去世后追随刘备的阶段安排。年份、月份、驻城和归属均为玩法部署，不作确切任官记录。',
  203, 1, 'Appear', 'liu_biao', 'xiangyang', '奉刘表之命接管兄长部众。确切时间缺载，游戏以约 203 年襄阳代表荆州任事。')
)
UPDATE officer_life_events AS event
SET event_year = adjustments.year, event_month = adjustments.month,
    event_kind = adjustments.kind, faction_id = adjustments.faction,
    city_id = adjustments.city, notes = adjustments.notes
FROM adjustments
WHERE event.id = adjustments.id AND (event.event_year, event.event_month) = (adjustments.old_year, 1)
  AND event.event_kind = adjustments.old_kind AND event.faction_id IS adjustments.old_faction
  AND event.city_id IS adjustments.old_city AND event.notes = adjustments.old_notes;

WITH stages(id, officer_id, year, month, kind, faction, city, notes) AS (VALUES
 ('review_052_xu_jing_luoyang', 'xu_jing', 189, 10, 'ServeFaction', 'dong_zhuo', 'luoyang',
  '董卓掌政期间奉命与周毖主持铨选。游戏取约 189 年秋部署于洛阳。'),
 ('review_052_xu_jing_jiaozhou', 'xu_jing', 197, 1, 'ServeFaction', 'shi_xie', 'cangwu',
  '避乱入交州，受士燮礼遇。游戏用约 197 年苍梧代表寄居交州阶段。'),
 ('review_052_xu_jing_yizhou', 'xu_jing', 207, 1, 'ServeFaction', 'liu_zhang', 'jiangzhou',
  '应刘璋招请入蜀，历任巴郡及广汉太守。游戏用约 207 年江州代表出任巴郡。'),
 ('review_052_huo_jun_liu_bei', 'huo_jun', 208, 8, 'ServeFaction', 'liu_bei', 'jiangxia',
  '刘表去世后率部投刘备，游戏以刘表卒月和江夏驻地安排。'),
 ('review_052_xu_jing_shujun', 'xu_jing', 211, 1, 'MoveToCity', 'liu_zhang', 'chengdu',
  '建安十六年转任蜀郡，具体月份缺载。'),
 ('review_052_xu_jing_liu_bei', 'xu_jing', 214, 7, 'ServeFaction', 'liu_bei', 'chengdu',
  '刘备平定益州后任左将军长史，游戏以约 214 年夏排期。'),
 ('review_052_zhang_yi_bajun', 'ctk_5f20_88d4', 214, 7, 'ServeFaction', 'liu_bei', 'jiangzhou',
  '刘备平定益州后任张裔为巴郡太守，游戏以江州代表巴郡。'),
 ('review_052_huo_jun_zitong', 'huo_jun', 214, 7, 'MoveToCity', 'liu_bei', 'zitong',
  '刘备平定益州后，任霍峻为梓潼太守，游戏取约 214 年夏。'),
 ('review_052_mi_zhu_chengdu', 'mi_zhu', 214, 7, 'MoveToCity', 'liu_bei', 'chengdu',
  '益州平定后获拜安汉将军，游戏取约 214 年夏成都排期。'),
 ('review_052_sun_qian_chengdu', 'sun_qian', 214, 7, 'MoveToCity', 'liu_bei', 'chengdu',
  '益州平定后升任秉忠将军，游戏取约 214 年夏成都排期。'),
 ('review_052_jian_yong_chengdu', 'jian_yong', 214, 7, 'MoveToCity', 'liu_bei', 'chengdu',
  '劝刘璋出降后升任昭德将军，游戏取约 214 年夏成都排期。'),
 ('review_052_huo_jun_death', 'huo_jun', 217, 12, 'Die', NULL, NULL,
  '任梓潼太守三年后卒，游戏取约 217 年末。'),
 ('review_052_zhang_yi_detained', 'ctk_5f20_88d4', 221, 7, 'BecomeUnavailable', NULL, NULL,
  '任益州郡太守时被雍闿拘送孙吴，确切年月缺载，游戏取约 221 年。'),
 ('review_052_zhang_yi_returns', 'ctk_5f20_88d4', 224, 1, 'Appear', 'liu_bei', 'chengdu',
  '刘备死后，邓芝出使孙吴并交涉张裔还蜀。游戏取约 224 年成都。'),
 ('review_052_dong_jue_start', 'dong_jue', 232, 1, 'Appear', 'liu_bei', 'chengdu',
  '任诸葛亮丞相府令史，入仕年月缺载。游戏取约 232 年与成都。'),
 ('review_052_dong_jue_wei', 'dong_jue', 264, 3, 'ServeFaction', 'cao_cao', 'luoyang',
  '蜀亡次年春到洛阳任相国参军。游戏取春季排期。'),
 ('review_052_qiao_zhou_luoyang', 'qiao_zhou', 267, 1, 'ServeFaction', 'cao_cao', 'luoyang',
  '泰始三年抵洛阳，实际月份缺载。游戏使用曹魏势力表示承继其统治的晋廷。'),
 ('review_052_qiao_zhou_death', 'qiao_zhou', 270, 12, 'Die', NULL, NULL,
  '泰始六年冬卒，具体月份缺载。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction, city, notes
FROM stages
WHERE EXISTS (SELECT 1 FROM officers WHERE id = stages.officer_id)
  AND NOT EXISTS (
    SELECT 1 FROM officer_life_events AS old
    WHERE old.officer_id = stages.officer_id AND old.event_kind = stages.kind
      AND (old.event_year, old.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

DROP TABLE shu_court_review;
