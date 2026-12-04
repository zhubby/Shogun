CREATE TEMP TABLE reviewed_jiangdong_service (
    officer_id TEXT PRIMARY KEY,
    event_id TEXT NOT NULL,
    old_year INTEGER,
    year INTEGER NOT NULL,
    month INTEGER NOT NULL,
    city_id TEXT NOT NULL,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    service_note TEXT NOT NULL
);

INSERT INTO reviewed_jiangdong_service VALUES
('zhou_yu', 'start_zhou_yu', 193, 198, 1, 'jianye',
 '周瑜字公瑾，庐江舒人。早年与孙策相交，共同经营江东。曹操南征时与程普统兵，采纳黄盖火攻，在赤壁获胜，又和曹仁争江陵。筹议入蜀时病卒。',
 '周瑜字公瑾，庐江舒人。与孙策少时相交，曾由丹杨助他渡江。后来一度在袁术辖下任居巢长，198 年返吴，孙策授建威中郎将。孙策去世后，他与长史张昭共同辅佐孙权。赤壁时与程普分任左右督，采纳黄盖火攻之议。后与曹仁争南郡，领南郡太守。210 年筹议入蜀途中病卒。',
 '《三国志》卷五十四系周瑜自居巢归孙策于建安三年。游戏以这次正式归附安排登场，正月为近似月份，建业代表孙氏驻地。'),
('lu_su', 'start_lu_su', 190, 200, 1, 'jianye',
 '鲁肃字子敬，临淮东城人，经周瑜引荐事孙权。曹操南下时，他联络刘备并主张抵抗。周瑜死后统其所部，负责荆州方面交涉及防务。',
 '鲁肃字子敬，临淮东城人。早年曾资粮助周瑜，随他东渡。孙策去世后，经周瑜推荐见孙权，劝其立足江东，伺机取荆州。208 年刘表死后奉命赴荆州，在当阳长坂与刘备商议联手抗曹。周瑜死后接领其部，先驻江陵，后屯陆口。215 年与关羽会谈，处理双方对荆州的争议。217 年卒。',
 '《三国志》卷五十四记孙策死后周瑜荐鲁肃。官渡剧本开局将孙权接班后的第一批任用并入 200 年正月，属于剧本近似。'),
('lu_xun', 'start_lu_xun', 201, 203, 1, 'jianye',
 '陆逊字伯言，初名议，吴郡吴人。早年处理地方军政，与吕蒙取荆州时负责前线调度。夷陵之战以持重和火攻破刘备，后任吴丞相。晚年因二宫之争屡受责问，忧愤去世。',
 '陆逊字伯言，初名议，吴郡吴人。年轻时在孙权幕府任东西曹令史，后任海昌屯田都尉，并领县事。裴注载海昌遇旱时，他开仓赈贫、劝民农桑。219 年接替吕蒙屯陆口，后率部取宜都等地。222 年在夷陵击败刘备，244 年任丞相。晚年因太子孙和与鲁王孙霸的储位争议屡受责问，245 年卒。',
 '《三国志》卷五十八记陆逊二十一岁开始仕孙权。203 年是按传载年龄折算的玩法年份，正月为排期。'),
('lu_meng', 'review_030_start_lu_meng', NULL, 198, 1, 'danyang',
 '吕蒙字子明，汝南富陂人。少随孙氏从军，后参与攻皖城、争荆州，继鲁肃驻陆口。建安末用计进取公安、江陵，关羽军随之崩解。战后吕蒙病逝。',
 '吕蒙字子明，汝南富陂人。少年随姊夫邓当渡江，后受孙策任用，邓当去世后经张昭推荐接领其部。孙权勉励他读书，他的见识渐受鲁肃认可。208 年参与攻黄祖，后随周瑜争南郡，建议分兵救被围在夷陵的甘宁。214 年攻取皖城，217 年接替鲁肃驻陆口。建安末进取公安、江陵，关羽兵败后不久，吕蒙病卒。',
 '《三国志》卷五十四记少年随邓当及受孙策任用，缺载具体年份。198 年正月、丹杨是成年后在孙氏军中登场的玩法安排。'),
('zhang_zhao', 'start_zhang_zhao', 174, 195, 1, 'jianye',
 '张昭字子布，彭城人，避乱江东后受孙策重用，掌文书、内政。孙策死后协助孙权接任。此后屡向孙权进谏，孙吴建国后任辅吴将军。',
 '张昭字子布，彭城人。陶谦征辟时他辞而不就，后来渡江避乱。孙策创业时委他为长史、抚军中郎将，交付军政事务。孙策死后，他扶孙权接掌旧部，安顿政务。张昭传裴注引《江表传》记曹操南下时他主张迎曹。孙权称帝后，他以辅吴将军就第，236 年卒。',
 '《三国志》卷五十二见避乱渡江、受孙策任用。游戏以孙策渡江创业的 195 年作为登场近似，月份缺载。'),
('zhang_hong', 'start_zhang_hong', 171, 195, 1, 'jianye',
 '张纮字子纲，广陵人，曾为孙策谋事，与张昭同受倚重。曾受孙策委派到许，后返回江东。孙权时期建议以秣陵为治所，建业随后成为孙吴的重要中心。',
 '张纮字子纲，广陵人。避乱江东后为孙策谋事，曾奉使赴许，被留为侍御史。孙策去世后，曹操表张纮为会稽东部都尉，他回到江东，任孙权长史，处理文书。合肥军中他曾劝止孙权轻身临阵，后来建议将治所迁至秣陵。孙权采纳其议，张纮在回乡接取家属途中病卒。',
 '《三国志》卷五十三及裴注所载孙策幕府经历用于 195 年近似登场。游戏按孙氏阵营的长期归属安排开局。'),
('gan_ning', 'start_gan_ning', 193, 208, 1, 'jianye',
 '甘宁字兴霸，巴郡临江人。离开黄祖后归孙权，建言先取江夏，后参与攻黄祖和多次吴魏交兵。濡须时曾率小队夜袭曹营。',
 '甘宁字兴霸，巴郡临江人，早年有游侠经历。先依刘表，后留在黄祖部下，曾在夏口战事中射杀凌操。归孙权后，他建议先取江夏，208 年随军攻黄祖。随后守夷陵、从攻皖城，又参加濡须一带的吴魏交战。裴注引《江表传》载其率百余人夜入曹营一事。',
 '《三国志》卷五十五记甘宁从黄祖处归孙权，继而参加攻黄祖之战。归附确月缺载，游戏安排为 208 年正月，222 年卒为旧玩法估值。'),
('taishi_ci', 'start_taishi_ci', 184, 196, 1, 'jianye',
 '太史慈字子义，东莱黄人。早年曾为孔融突围请援，后事刘繇，与孙策交锋。被孙策招纳后受命往安抚刘繇余众，后来镇守南方。',
 '太史慈字子义，东莱黄县人，早年为东莱郡吏，曾避祸辽东。孔融在都昌被围，他突围向刘备请援。后来在神亭与孙策交手，刘繇败退后另据泾县，被孙策擒获并任用。他奉命赴豫章安抚刘繇旧部，后任建昌都尉、治海昏，拒刘磐侵扰。206 年卒。',
 '《三国志》卷四十九记本传所述泾县被擒与《吴历》神亭被擒有异。196 年入孙氏为按战事先后取的近似，200 年开局以豫章代表海昏防区。'),
('zhuge_jin', 'expansion_003_start_zhuge_jin', 190, 200, 1, 'jianye',
 '诸葛瑾字子瑜，琅邪阳都人，诸葛亮之兄。避乱江东后为孙权所用，曾出使刘备，后接吕蒙镇守公安，任大将军，长年参与吴国军政。',
 '诸葛瑾字子瑜，琅邪阳都人，诸葛亮之兄。避乱至江东，孙策去世后经弘咨推荐见孙权，后任长史、中司马。215 年奉命出使刘备，与诸葛亮只在正式会见中相见。吕蒙死后，他领南郡太守，驻公安。孙权称帝后任大将军、左都护，241 年卒。',
 '《三国志》卷五十二记孙策死后弘咨推荐诸葛瑾。官渡剧本把孙权接班后的任用并入正月。'),
('gu_yong', 'expansion_003_start_gu_yong', 190, 200, 1, 'jianye',
 '顾雍字元叹，吴郡吴人，早年从蔡邕学琴与书。孙权掌事后历任郡守等职，黄武年间任吴丞相，处理选官司法，任职十九年。',
 '顾雍字元叹，吴郡吴县人，早年从蔡邕学琴与书。先后任合肥长等地方官。孙权领会稽太守而未亲赴郡治，顾雍任郡丞并代理太守职务。后来入任左司马，又历任尚书令。225 年继孙邵任丞相，参与考察官吏、审理刑狱，243 年在任去世。',
 '《三国志》卷五十二载顾雍代理会稽太守及继孙邵为丞相。200 年、208 年开局均置于会稽，208 年驻地亦为玩法近似。');

UPDATE officer_life_events AS event
SET event_year = review.year,
    event_month = review.month,
    city_id = review.city_id,
    notes = review.service_note
FROM reviewed_jiangdong_service AS review
WHERE event.id = review.event_id AND event.officer_id = review.officer_id
  AND event.event_year = review.old_year AND event.event_month = 1
  AND event.event_kind = 'Appear' AND event.faction_id = 'sun_quan'
  AND event.city_id = 'jianye'
  AND event.notes IN ('根据第一版历史目录生成的初始登场事件', 'expansion_003 扩充人物初始登场事件');

INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT event_id, officer_id, year, month, 'Appear', 'sun_quan', city_id, service_note
FROM reviewed_jiangdong_service AS review
WHERE old_year IS NULL AND NOT EXISTS (
    SELECT 1 FROM officer_life_events AS event
    WHERE event.officer_id = review.officer_id
      AND event.event_kind IN ('Appear', 'ServeFaction', 'MoveToCity')
)
ON CONFLICT(id) DO NOTHING;

-- In the 220 snapshot the Jiangling takeover has already happened.
UPDATE officer_life_events
SET event_month = 1,
    notes = '《三国志》卷五十四记吕蒙取荆州后病卒，具体日期缺载。220 年剧本已经进入荆州易手后的阶段，开局按已故处理。'
WHERE id = 'chronology_016_death_lu_meng' AND officer_id = 'lu_meng'
  AND event_year = 220 AND event_month = 12 AND event_kind = 'Die'
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

UPDATE officers AS officer
SET biography = review.biography
FROM reviewed_jiangdong_service AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

UPDATE officers
SET notes = '史料依据为《三国志》卷五十三，吴书八　张严程阚薛传第八。本传记卒年六十，旧年月据事迹和享年折算。'
WHERE id = 'zhang_hong'
  AND notes = '史料依据为《三国志》卷五十二，吴书七　张顾诸葛步传第七。本传记卒年六十，旧年月据事迹和享年折算。';

UPDATE officer_external_ids
SET external_id = '《三国志》卷五十三，吴书八　张严程阚薛传第八',
    source_url = 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/053.htm'
WHERE officer_id = 'zhang_hong' AND source = 'biography_review_024'
  AND external_id = '《三国志》卷五十二，吴书七　张顾诸葛步传第七'
  AND source_url = 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/052.htm';

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_030', source.external_id, source.source_url,
       source.confidence, review.service_note
FROM reviewed_jiangdong_service AS review
JOIN officer_external_ids AS source ON source.officer_id = review.officer_id
WHERE source.source = 'biography_review_024'
ON CONFLICT DO NOTHING;

UPDATE scenario_officer_postings SET city_id = 'kuaiji'
WHERE scenario_id IN ('ad200', 'ad208') AND officer_id = 'gu_yong'
  AND faction_id = 'sun_quan' AND source_city_id = 'jianye' AND city_id = 'wu';

UPDATE scenario_officer_postings SET city_id = 'wu'
WHERE scenario_id = 'ad200' AND officer_id = 'lu_su'
  AND faction_id = 'sun_quan' AND source_city_id = 'jianye' AND city_id = 'shouchun';

INSERT INTO scenario_officer_postings (scenario_id, officer_id, faction_id, source_city_id, city_id)
SELECT source.scenario_id, 'taishi_ci', 'sun_quan', source.city_id, destination.city_id
FROM scenario_city_states AS source
JOIN scenario_city_states AS destination
  ON destination.scenario_id = source.scenario_id AND destination.faction_id = source.faction_id
WHERE source.scenario_id = 'ad200' AND source.city_id = 'jianye'
  AND source.faction_id = 'sun_quan' AND destination.city_id = 'yuzhang'
ON CONFLICT (scenario_id, officer_id) DO NOTHING;

DROP TABLE reviewed_jiangdong_service;
