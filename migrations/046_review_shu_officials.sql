CREATE TEMP TABLE shu_official_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_title TEXT NOT NULL,
    source_page TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO shu_official_review VALUES
('xiang_chong',
 '向宠是向朗兄长之子，刘备时任牙门将。刘备东征失利时，他所领部队较为完整。诸葛亮在出师表中荐其掌军，后来向宠平定地方叛事时遇害。',
 '向宠是襄阳宜城人，向朗的侄子。刘备时期任牙门将。夷陵之战败退时，他所领军营仍保持完整。刘禅即位后，向宠受封都亭侯，后来任中部督，统率宿卫。诸葛亮在《出师表》中请刘禅就军营事务向他问计。向宠后来升任中领军，240 年率军征讨汉嘉时遇害。',
 '《三国志》卷四十一，向朗传附向宠', '041.htm',
 '《向朗传》附载向宠保全军营、领宿卫及殁于汉嘉。牙门将任职年月缺载，游戏取 221 年东征前在成都登场。'),
('xiang_lang',
 '向朗字巨达，襄阳宜城人，早年从司马徽受学。先仕刘表，再从刘备。蜀汉时任丞相长史，曾因隐瞒马谡逃亡获免职，晚年整理典籍。',
 '向朗字巨达，襄阳宜城人，早年从司马徽受学。刘表任命他为临沮长。刘表去世后，向朗归附刘备，曾主管秭归等四县军民事务。入蜀后历任巴西、牂牁、房陵太守，后来任丞相长史。228 年因知马谡逃亡而未上报被免官，数年后再度任职。晚年潜心校勘典籍，247 年去世。',
 '《三国志》卷四十一，向朗传及裴注', '041.htm',
 '本传记刘表卒后归刘备。免长史之年从裴松之注所推建兴六年。《武帝纪》记刘表卒于 208 年八月，游戏在该月安排转仕，以襄阳、江夏分别表示两段归属。'),
('yang_yi',
 '杨仪字威公，襄阳人，曾离开荆州归刘备。随诸葛亮北伐时管理军中部署，诸葛亮死后与魏延争权，率军退回蜀地。后来因怨言被贬，终自杀。',
 '杨仪字威公，襄阳人。先任荆州刺史傅群的主簿，后投关羽，受命出使刘备。刘备与他交谈后任用他，称汉中王后又擢为尚书。诸葛亮北伐时，杨仪负责分派各部、筹算粮秣。234 年诸葛亮病卒，杨仪率军撤回蜀地，与魏延的争执以魏延被杀告终。次年，杨仪因怨言被废为平民，迁往汉嘉，随后自尽。',
 '《三国志》卷四十，杨仪传', '040.htm',
 '本传记傅群任事、关羽举用、北伐及其结局。《后主传》记 235 年正月废徙汉嘉。游戏以曹军表现傅群一方，早期转仕与驻地为近似排期。'),
('chen_zhen',
 '陈震字孝起，南阳人。刘备领荆州时辟为从事，入蜀后历任郡守，蜀汉时为尚书令。孙权称帝后，他出使吴国，在武昌参与盟誓。',
 '陈震字孝起，南阳人。刘备领荆州牧时任从事，负责巡视诸郡，后来随刘备入蜀。益州平定后历任汶山、犍为太守，继而任尚书令。229 年孙权称帝，陈震以卫尉身份赴吴致贺，在武昌与孙权登坛盟誓。回蜀后受封城阳亭侯，235 年去世。',
 '《三国志》卷三十九，陈震传', '039.htm',
 '征辟、随军入蜀、武昌盟誓及卒年见本传。游戏以约 209 年江夏表现刘备荆州幕府，用 211 年的成都排期表现随军入蜀。'),
('deng_zhi',
 '邓芝字伯苗，义阳新野人。刘备取蜀后擢用他，后任尚书。夷陵战后奉诸葛亮之命出使孙吴，力促恢复联盟，后来任车骑将军。',
 '邓芝字伯苗，义阳新野人。汉末入蜀，依附巴西太守庞羲。刘备平定益州后提拔他为郫县令，后任广汉太守、尚书。223 年刘备去世，邓芝主动建议修好孙吴，受诸葛亮派遣说服孙权恢复联盟。诸葛亮去世后，邓芝督江州，官至车骑将军，251 年去世。',
 '《三国志》卷四十五，邓芝传', '045.htm',
 '郫县任职、主动请使和督江州均见本传。《后主传》记 223 年遣邓芝使吴。游戏取 214 年夏登场，约 235 年转驻江州。'),
('liu_feng',
 '刘封本寇氏，长沙刘氏外甥，后来为刘备收养。随军入蜀，后协助孟达进取上庸。关羽求援时他与孟达未出兵，后来上庸失守，返回成都后被刘备赐死。',
 '刘封本是罗侯寇氏之子，也是长沙刘氏的外甥。刘备到荆州后收他为养子。攻取益州时，刘封与诸葛亮、张飞等溯江进兵。219 年奉刘备命从汉中出发，接掌孟达所部，在上庸接受申耽投降。关羽求援时，刘封与孟达以山郡新附为由未出兵。后来两人失和，孟达降魏，与魏军合攻刘封。刘封败回成都，被刘备赐死。',
 '《三国志》卷四十，刘封传', '040.htm',
 '受养、上庸战事及赐死见本传。游戏以约 201 年末江夏表现刘备在新野一带任事的阶段。地图以汉中表示上庸方向的部署，卒月缺载。');

UPDATE officers AS officer
SET biography = review.biography
FROM shu_official_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_046', source_title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || source_page,
       'High', source_note
FROM shu_official_review
WHERE EXISTS (SELECT 1 FROM officers WHERE id = shu_official_review.officer_id)
ON CONFLICT DO NOTHING;

WITH assignments(id, old_year, old_city, year, month, kind, city, notes) AS (VALUES
 ('expansion_003_start_xiang_chong', 221, 'chengdu', 221, 1, 'Appear', 'chengdu', '刘备在位时任牙门将，后参加东征。游戏把 221 年正月和成都用作从军阶段排期。'),
 ('expansion_003_start_xiang_lang', 208, 'xiangyang', 208, 8, 'ServeFaction', 'jiangxia', '向朗在刘表死后归刘备。游戏按《武帝纪》载刘表卒月安排转仕，以江夏表示刘备军驻地。'),
 ('expansion_003_start_yang_yi', 214, 'chengdu', 219, 4, 'ServeFaction', 'chengdu', '由关羽遣使见刘备，随即为刘备延揽。游戏按刘备称汉中王之前的约 219 年排期。'),
 ('expansion_003_start_chen_zhen', 209, 'xiangyang', 209, 1, 'Appear', 'jiangxia', '刘备领荆州牧时辟为从事，以约 209 年与江夏表示早期任事。'),
 ('expansion_003_start_deng_zhi', 214, 'chengdu', 214, 6, 'Appear', 'chengdu', '刘备定蜀后起用邓芝，以 214 年夏和成都代表郫县任事。'),
 ('expansion_003_start_liu_feng', 201, 'runan', 201, 12, 'Appear', 'jiangxia', '刘备到荆州后收刘封为养子，以约 201 年末和江夏表示屯新野阶段。')
)
UPDATE officer_life_events AS event
SET event_year = assignments.year, event_month = assignments.month, event_kind = assignments.kind,
    city_id = assignments.city, notes = assignments.notes
FROM assignments
WHERE event.id = assignments.id AND event.event_year = assignments.old_year
  AND event.event_month = 1 AND event.event_kind = 'Appear'
  AND event.faction_id = 'liu_bei' AND event.city_id = assignments.old_city
  AND event.notes LIKE 'expansion_003 扩充人物初始登场事件；出场校订018：%';

WITH earlier(id, officer_id, transfer_id, year, faction, city, notes) AS (VALUES
 ('review_046_xiang_lang_liu_biao', 'xiang_lang', 'expansion_003_start_xiang_lang', 200, 'liu_biao', 'xiangyang', '刘表任向朗为临沮长，确切任命时间缺载。游戏以 200 年襄阳表示刘表治下的早期任事。'),
 ('review_046_yang_yi_fu_qun', 'yang_yi', 'expansion_003_start_yang_yi', 217, 'cao_cao', 'xiangyang', '杨仪先为傅群主簿，后转投关羽。游戏以约 217 年的曹军襄阳表示傅群一方。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT earlier.id, earlier.officer_id, earlier.year, 1, 'Appear', earlier.faction, earlier.city, earlier.notes
FROM earlier
JOIN officer_life_events AS transfer ON transfer.id = earlier.transfer_id AND transfer.event_kind = 'ServeFaction'
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE existing.officer_id = earlier.officer_id AND existing.event_kind <> 'Die'
      AND (existing.event_year, existing.event_month) < (transfer.event_year, transfer.event_month)
)
ON CONFLICT DO NOTHING;

WITH stages(id, officer_id, year, month, kind, faction, city, notes) AS (VALUES
 ('review_046_chen_zhen_shu', 'chen_zhen', 211, 10, 'MoveToCity', 'liu_bei', 'chengdu', '随刘备入蜀。游戏以 211 年秋和成都表示益州任事阶段。'),
 ('review_046_liu_feng_shangyong', 'liu_feng', 219, 7, 'MoveToCity', 'liu_bei', 'hanzhong', '刘备占领汉中后遣刘封东向上庸。游戏以 219 年夏和汉中表示该阶段。'),
 ('review_046_liu_feng_death', 'liu_feng', 220, 12, 'Die', NULL, NULL, '上庸失守后回成都，被刘备赐死，确切月份缺载。'),
 ('review_046_yang_yi_hanzhong', 'yang_yi', 227, 3, 'MoveToCity', 'liu_bei', 'hanzhong', '《杨仪传》载建兴五年随诸葛亮至汉中，游戏取春季排期。'),
 ('review_046_yang_yi_death', 'yang_yi', 235, 12, 'Die', NULL, NULL, '建兴十三年废徙汉嘉，后自尽，确切卒月缺载。'),
 ('review_046_chen_zhen_death', 'chen_zhen', 235, 12, 'Die', NULL, NULL, '建兴十三年卒，确切月份缺载。'),
 ('review_046_xiang_chong_death', 'xiang_chong', 240, 12, 'Die', NULL, NULL, '延熙三年在汉嘉遇害，确切月份缺载。'),
 ('review_046_xiang_lang_death', 'xiang_lang', 247, 12, 'Die', NULL, NULL, '延熙十年卒，确切月份缺载。'),
 ('review_046_deng_zhi_jiangzhou', 'deng_zhi', 235, 7, 'MoveToCity', 'liu_bei', 'jiangzhou', '诸葛亮卒后，邓芝先迁官，随后督江州。游戏取约 235 年夏排期。'),
 ('review_046_deng_zhi_death', 'deng_zhi', 251, 12, 'Die', NULL, NULL, '延熙十四年卒，确切月份缺载。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction, city, notes
FROM stages
WHERE EXISTS (SELECT 1 FROM officers WHERE id = stages.officer_id)
  AND NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE existing.officer_id = stages.officer_id AND existing.event_kind = stages.kind
      AND (existing.event_year, existing.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

UPDATE scenario_officer_postings
SET city_id = 'zitong'
WHERE scenario_id = 'ad220' AND officer_id = 'xiang_lang' AND faction_id = 'liu_bei'
  AND source_city_id = 'chengdu' AND city_id = 'fuling';

DELETE FROM scenario_officer_postings
WHERE scenario_id = 'ad220' AND faction_id = 'liu_bei' AND source_city_id = 'chengdu'
  AND ((officer_id = 'deng_zhi' AND city_id = 'jiangzhou')
    OR (officer_id = 'liu_feng' AND city_id = 'fuling'));

WITH dates(officer_id, old_display, new_display) AS (VALUES
 ('xiang_lang', '以刘表去世后转事刘备的阶段安排。游戏出场年208', '曾任刘表临沮长，游戏以约 200 年排期，208 年转仕'),
 ('yang_yi', '以刘备取得益州后的文官班底安排。游戏出场年214', '曾为傅群主簿，游戏以约 217 年排期，约 219 年转仕')
)
UPDATE officers AS officer
SET notes = replace(officer.notes, dates.old_display, dates.new_display)
FROM dates
WHERE officer.id = dates.officer_id AND instr(officer.notes, dates.old_display) > 0;

DROP TABLE shu_official_review;
