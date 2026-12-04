CREATE TEMP TABLE reviewed_cao_service (
    officer_id TEXT PRIMARY KEY,
    event_id TEXT NOT NULL,
    old_year INTEGER NOT NULL,
    year INTEGER NOT NULL,
    month INTEGER NOT NULL,
    kind TEXT NOT NULL,
    city_id TEXT NOT NULL,
    service_note TEXT NOT NULL,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO reviewed_cao_service VALUES
('cheng_yu', 'start_cheng_yu', 159, 192, 5, 'Appear', 'puyang',
 '《三国志》卷十四记曹操领兖州后征辟程昱，任守寿张令。《武帝纪》系领兖州于初平三年。月份为玩法安排，濮阳代表兖州驻地。',
 '程昱字仲德，东郡东阿人。张邈迎吕布时，他与荀彧等保住鄄城、范、东阿，为曹操保留兖州据点。此后守仓亭、屯鄄城，赤壁前判断孙权会联合刘备。魏初死后追赠车骑将军。',
 '程昱字仲德，东郡东阿人。184 年东阿县丞王度响应黄巾，他说服避难吏民回城据守。曾辞刘岱征辟，192 年入曹操幕府，代理寿张县令。194 年张邈迎吕布，他说服范县令靳允据城，又遣骑断绝仓亭津。荀彧、枣祗等分别守住鄄城、东阿，三城得以保全。后来任济阴太守，曾屯鄄城。208 年曹操南征，他判断孙权会联合刘备。魏初去世，追赠车骑将军。',
 '本传记断仓亭津，驻守地点为鄄城等地。裴注引《魏书》载其享年八十，生年为折算值。'),
('man_chong', 'start_man_chong', 188, 192, 5, 'Appear', 'puyang',
 '《三国志》卷二十六记曹操领兖州后辟满宠为从事。《武帝纪》系领兖州于初平三年。月份为玩法安排，濮阳代表兖州驻地。',
 '满宠字伯宁，山阳昌邑人。先任许令、汝南太守，襄樊战中建议曹仁固守。此后长期镇守淮南，建设合肥新城应对孙吴，晚年任太尉。',
 '满宠字伯宁，山阳昌邑人。早年为郡督邮，192 年曹操领兖州后辟他为从事，后来任许令、汝南太守。208 年从征荆州，随后屯当阳。219 年汉水暴涨、关羽围樊城，他劝曹仁坚守，徐晃援军抵达后解围。魏明帝时督扬州诸军，主张另筑合肥新城以利守御。238 年入朝任太尉，242 年卒。',
 '本传记十八岁为郡督邮，未载这一任命的年份。170 年为游戏年龄估值。'),
('guo_jia', 'start_guo_jia', 188, 196, 10, 'Appear', 'xuchang',
 '《三国志》卷十四记郭嘉经荀彧推荐，任曹操司空军祭酒。游戏依曹操就任司空的时间安排建安元年十月登场，实际受辟月未载。',
 '郭嘉字奉孝，颍川阳翟人，经荀彧推荐为曹操司空军祭酒。曾建议速攻吕布、静待袁氏兄弟内争，并赞成北征乌桓。曹军回师途中，他病重去世。',
 '郭嘉字奉孝，颍川阳翟人。曾北见袁绍，认为其难以决断，随即离去。戏志才去世后，荀彧荐他给曹操，他受任司空军祭酒。198 年围下邳，与荀攸同劝曹操继续攻吕布。袁绍死后，他主张暂缓追逼袁谭、袁尚，待两人相争。207 年力主北征乌桓，自柳城还师后病重去世。',
 '本传卒年年龄用于折算生年。对刘备如何处置，《魏书》与《傅子》记述相反，裴松之已指出。'),
('dong_zhao', 'expansion_003_start_dong_zhao', 190, 196, 9, 'Appear', 'xuchang',
 '《三国志》卷十四记董昭于建安元年建议曹操迁奉献帝至许。游戏以迁都前后为进入曹操阵营的时点，月份为玩法安排。',
 '董昭字公仁，济阴定陶人。曾在袁绍和张杨处任职，后来协助曹操迎汉帝至许，参与谋议魏公、九锡。入魏后历任太常、司徒。',
 '董昭字公仁，济阴定陶人。先为袁绍参军事，曾领巨鹿、魏郡。离袁绍后经河内，为张杨所留，劝张杨替曹操通奏朝廷。196 年献帝返洛阳，董昭建议移驾许县。后来参与谋议曹操进爵国公、加九锡。关羽围樊城时，他建议将孙权计划袭取关羽后方的消息传入守军。魏明帝时升任司徒，236 年卒。',
 '本传所载袁绍、张杨与天子官署经历早于协助曹操迁都。生年据卒年和本传年龄折算。'),
('xun_you', 'start_xun_you', 175, 197, 1, 'ServeFaction', 'xuchang',
 '《三国志》卷十记献帝迁许后曹操征召荀攸，至迟于建安三年已从征张绣。游戏以建安二年正月近似安排入曹。',
 '荀攸字公达，颍川颍阴人。早年谋诛董卓事泄下狱，后为曹操军师。官渡时建议截粮，又协助谋划攻吕布、平河北等行动。南征孙权途中去世。',
 '荀攸字公达，颍川颍阴人，是荀彧的族侄。189 年受何进征召，任黄门侍郎。谋诛董卓事泄下狱，出狱后请任蜀郡太守，道阻留在荆州。献帝迁许后，曹操征召他，先任汝南太守、尚书，继为军师。198 年与郭嘉劝曹操继续攻下邳。官渡时先建议徐晃、史涣截击袁绍运粮队，后来与贾诩赞成袭乌巢。214 年随曹操南征孙权，途中去世。',
 '本传称荀攸为荀彧从子，属于族叔侄。《魏书》与本传对荀攸脱狱经过记述有异。'),
('zhong_yao', 'expansion_003_start_zhong_yao', 190, 196, 10, 'ServeFaction', 'xuchang',
 '《三国志》卷十三记钟繇协助献帝离开长安，后受曹操表荐督关中。游戏以献帝迁许后的建安元年十月编入曹操阵营。',
 '钟繇字元常，颍川长社人。曾协助汉献帝东归，曹操命其镇关中，维系当地诸军归附。入魏官至太傅，亦以书法传世。',
 '钟繇字元常，颍川长社人。东汉末任黄门侍郎，在长安劝李傕、郭汜接纳曹操的使者，并与韩斌谋助献帝离开长安。曹操后来表荐他代理司隶校尉，都督关中诸军。他赴长安与马腾、韩遂交涉，官渡相持时向曹军送马二千余匹。入魏后历任太尉、太傅，230 年卒，以书法传世。',
 '本传载官渡时自关中送马。200 年和 208 年开局用长安体现其关中任事，属剧本驻地。'),
('jia_xu', 'start_jia_xu', 165, 199, 11, 'ServeFaction', 'xuchang',
 '《三国志·武帝纪》记建安四年冬十一月张绣归曹，《贾诩传》记贾诩参与并随之入曹。游戏沿用纪载月份。',
 '贾诩字文和，武威姑臧人。董卓死后曾劝李傕等合兵返长安，后为张绣谋事并劝其归曹。官渡、关中等战事中为曹操献策，魏初任太尉。',
 '贾诩字文和，武威姑臧人。董卓入洛阳后，他任平津都尉、讨虏校尉，曾在牛辅军中。192 年董卓、牛辅死后，他劝李傕等返攻长安。后来先投段煨，再到南阳为张绣谋事。199 年冬，他劝张绣率部归曹，自己亦入曹操幕府。官渡时赞成袭击乌巢，关中之战时劝曹操离间马超、韩遂。魏初任太尉，223 年卒。',
 '董卓与牛辅时期、李傕时期和在张绣处的行迹见本传。归曹时间可与《武帝纪》对读。'),
('chen_qun', 'expansion_003_start_chen_qun', 190, 199, 1, 'Appear', 'xuchang',
 '《三国志》卷二十二记吕布败后曹操辟陈群为司空西曹掾属。游戏置于建安四年正月，具体受辟月缺载。',
 '陈群字长文，颍川许人。先为刘备别驾，后来仕曹操，入魏后参与制定选官制度，所议九品官人法获采纳。魏文帝临终命他与曹真、司马懿等辅政。',
 '陈群字长文，颍川许人。父陈纪，祖父陈寔。刘备领豫州时辟他为别驾。他劝刘备慎往徐州，指出袁术与吕布可能前后夹击。吕布败亡后，他任曹操司空西曹掾属，荐陈矫、戴乾。曹丕即魏王后，陈群制定九品官人法。魏文帝临终命他与曹真、司马懿等辅政，魏明帝时官至司空。',
 '本传把曹操征辟系在吕布败亡之后。卒于青龙四年十二月，公历纪年换算可能列作 237 年初。'),
('liu_ye', 'expansion_003_start_liu_ye', 190, 200, 1, 'Appear', 'xuchang',
 '《三国志》卷十四先记刘勋因孙策袭庐江而投曹，后记曹操任刘晔为司空仓曹掾。游戏于建安五年正月近似登场。',
 '刘晔字子扬，淮南成德人，汉室宗亲。投曹后参与淮南与汉中军谋，曾建议夺取汉中后乘势进蜀，也曾预判孙权出兵荆州。入魏任官至太中大夫。',
 '刘晔字子扬，淮南成德人，为汉光武帝之子阜陵王刘延的后裔。郑宝死后，他把其部众交给庐江太守刘勋。孙策袭取庐江、刘勋投曹之后，刘晔任曹操司空仓曹掾。215 年随征张鲁，建议攻取汉中后乘势入蜀。关羽死后，他判断刘备将出兵报复，又指出孙权称藩旨在缓解魏蜀夹攻。晚年曾任大鸿胪，离任后复为太中大夫。',
 '本传未给出确切生卒年，其太和六年改任太中大夫亦不等于卒年。'),
('sima_yi', 'start_sima_yi', 197, 208, 6, 'Appear', 'ye',
 '《晋书》卷一记建安六年司马懿辞曹操之辟，曹操任丞相后才就职。游戏以建安十三年六月为登场时点，邺城为当年曹氏驻地近似。',
 '司马懿字仲达，河内温人。先仕曹操、曹丕，后与诸葛亮相持于关陇，曾领兵平定辽东。曹叡死后与曹爽同辅政，249年发动高平陵之变，掌握魏朝政局。',
 '司马懿字仲达，河内温县人。201 年辞曹操征辟，曹操于 208 年任丞相后，再辟他为文学掾，他才就职。后受曹丕倚重，魏明帝时在关陇与诸葛亮相持，238 年领兵平定辽东公孙渊。239 年与曹爽同受遗命辅政，249 年发动高平陵之变，夺取曹爽所掌政权。251 年卒。',
 '就任文学掾的具体月份缺载。游戏取《三国志·武帝纪》所载曹操任丞相的月份。');

UPDATE officer_life_events AS event
SET event_year = review.year,
    event_month = review.month,
    event_kind = review.kind,
    city_id = review.city_id,
    notes = review.service_note
FROM reviewed_cao_service AS review
WHERE event.id = review.event_id AND event.officer_id = review.officer_id
  AND event.event_year = review.old_year AND event.event_month = 1
  AND event.event_kind = 'Appear' AND event.faction_id = 'cao_cao'
  AND event.city_id = 'xuchang'
  AND event.notes IN ('根据第一版历史目录生成的初始登场事件', 'expansion_003 扩充人物初始登场事件');

-- Represent attested service before joining Cao. Each date and city is a campaign placement.
WITH earlier(id, officer_id, year, month, faction_id, city_id, notes) AS (VALUES
    ('review_029_xun_you_han', 'xun_you', 189, 8, 'han_court', 'luoyang', '何进执政时征召荀攸入朝。月份为玩法安排，洛阳代表汉廷驻地。'),
    ('review_029_zhong_yao_han', 'zhong_yao', 190, 1, 'han_court', 'luoyang', '钟繇早年任汉廷官职。确切受官年月缺载，游戏于 190 年正月编入汉室。'),
    ('review_029_jia_xu_dong', 'jia_xu', 190, 1, 'dong_zhuo', 'hongnong', '董卓入洛阳后贾诩历任平津都尉、讨虏校尉，曾在牛辅军中。游戏以弘农代表陕县一带，月份为玩法安排。')
)
INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT earlier.id, earlier.officer_id, earlier.year, earlier.month, 'Appear',
       earlier.faction_id, earlier.city_id, earlier.notes
FROM earlier JOIN reviewed_cao_service AS review USING (officer_id)
JOIN officer_life_events AS event ON event.id = review.event_id AND event.notes = review.service_note
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE existing.officer_id = earlier.officer_id
      AND (existing.event_year, existing.event_month) < (event.event_year, event.event_month)
)
ON CONFLICT(id) DO NOTHING;

UPDATE officers AS officer
SET biography = review.biography
FROM reviewed_cao_service AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_029', source.external_id, source.source_url,
       source.confidence, review.source_note
FROM reviewed_cao_service AS review
JOIN officer_external_ids AS source ON source.officer_id = review.officer_id
WHERE source.source = 'biography_review_024'
ON CONFLICT DO NOTHING;

-- Keep opening deployments synchronized with revised assignments. Change stock rows only.
UPDATE scenario_officer_postings
SET city_id = 'changan'
WHERE scenario_id IN ('ad200', 'ad208') AND officer_id = 'zhong_yao'
  AND faction_id = 'cao_cao' AND source_city_id = 'xuchang' AND city_id = 'yingchuan';

UPDATE scenario_officer_postings
SET source_city_id = 'puyang', city_id = 'runan'
WHERE scenario_id IN ('ad200', 'ad208', 'ad220') AND officer_id = 'man_chong'
  AND faction_id = 'cao_cao' AND source_city_id = 'xuchang' AND city_id = 'shanyang'
  AND EXISTS (
    SELECT 1 FROM officer_life_events AS event JOIN reviewed_cao_service AS review
      ON event.id = review.event_id AND event.notes = review.service_note
    WHERE review.officer_id = 'man_chong'
);

UPDATE scenario_officer_postings
SET source_city_id = 'ye'
WHERE scenario_id = 'ad220' AND officer_id = 'sima_yi'
  AND faction_id = 'cao_cao' AND source_city_id = 'xuchang' AND city_id = 'luoyang'
  AND EXISTS (
    SELECT 1 FROM officer_life_events AS event JOIN reviewed_cao_service AS review
      ON event.id = review.event_id AND event.notes = review.service_note
    WHERE review.officer_id = 'sima_yi'
);

DROP TABLE reviewed_cao_service;
