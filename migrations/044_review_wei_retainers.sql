CREATE TEMP TABLE wei_retainer_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_title TEXT NOT NULL,
    source_page TEXT NOT NULL,
    source_notes TEXT NOT NULL
);

INSERT INTO wei_retainer_review VALUES
('dian_wei',
 '典韦是陈留己吾人，以膂力受夏侯惇、曹操赏识，后在曹操帐下为校尉。张绣突袭宛城时，他守门拒敌，掩护曹操撤离，最终因伤身亡。',
 '典韦是陈留己吾人。初平年间在张邈部将赵宠麾下当兵，后来转属夏侯惇。曹操在濮阳与吕布军交战时，典韦率人迎击，战后被曹操调任亲卫。197 年张绣突袭曹营，典韦守在营门抵挡敌军，掩护曹操撤离，最终伤重战死。',
 '《三国志》卷十八，典韦传', '018.htm',
 '本传载先属赵宠、后从夏侯惇以及宛城战死。《武帝纪》载建安二年正月曹操至宛。出生约 160 年为游戏估值，转入曹军以 194 年濮阳之战为依据。'),
('xu_chu',
 '许褚字仲康，谯国谯人。汉末聚众自保，归曹后负责近卫，号虎痴。曹操在潼关遇险时，他护送曹操渡河。入魏后仍掌禁兵，封牟乡侯。',
 '许褚字仲康，谯国谯人。汉末召集乡人和宗族筑垒自保，曹操经略淮、汝时率众归附，入宿卫。官渡相持时，他发觉近侍徐他等人的刺杀企图并制止。曹操征马超、韩遂时，许褚护送他渡过黄河。曹丕即位后，许褚任武卫将军，统领禁兵。曹叡即位后进封牟乡侯，死后谥壮侯。',
 '《三国志》卷十八，许褚传', '018.htm',
 '本传载曹操经略淮、汝时许褚归附。剧本取约 196 年曹操平汝南、颍川黄巾之后，任职地点近似。生年和卒年缺载，约 170 年生、约 230 年卒为游戏估值。'),
('li_dian',
 '李典字曼成，山阳钜野人。李氏族众早年为曹操效力，李典接领后随军平河北。孙权攻合肥时，他摒弃与张辽的嫌隙，同张辽、乐进共同守城。',
 '李典字曼成，山阳钜野人。李乾、李整先后领李氏部曲为曹操效力，李整去世后由李典接领。官渡对峙时，李典率宗族和部曲输送粮帛。随军进攻袁谭、袁尚时，他与程昱击退拦截运粮船的高蕃。215 年孙权围合肥，李典放下与张辽的旧怨，出兵合力解围。史书记他三十六岁去世，未记卒年。',
 '《三国志》卷十八，李典传', '018.htm',
 '本传载官渡输粮、合肥守城、三十六岁卒及曹丕即位后追念其功。《吴主传》载建安二十年孙权攻合肥。剧本据此取约 181 年生、约 216 年卒，首次入局取官渡战前。'),
('yue_jin',
 '乐进字文谦，阳平卫国人，早年在曹操帐下任吏，后募兵从军。多次攻城作战，受任右将军。与张辽、李典屯守合肥，参与抵御孙权进攻。',
 '乐进字文谦，阳平卫国人。初任曹操帐下吏，奉命回本郡募得千余人，随后任军司马等职。在濮阳、雍丘等地攻城有功，又参加官渡之战和平定河北。曹操南征荆州后，乐进留屯襄阳，后来与张辽、李典同守合肥。官至右将军，218 年卒，谥威侯。',
 '《三国志》卷十七，乐进传', '017.htm',
 '本传载募兵、襄阳及合肥守备。早年入仕年月和生年缺载，剧本以 190 年曹操起兵为入局近似，约 160 年生为游戏估值。'),
('li_tong',
 '李通字文达，江夏平春人。汉末在朗陵聚众，后来率部归曹，任汝南太守等职。关羽截断救援江陵的道路时，李通率军突破障碍支援曹仁，随后病逝。',
 '李通字文达，江夏平春人。汉末与同郡陈恭在朗陵举兵，饥荒时曾拿出家产赈济。建安初率部到许归附曹操，驻守汝南西界。官渡对峙时拒绝袁绍、刘表招揽，后来任汝南太守。周瑜、刘备围曹仁于江陵时，李通击破关羽设下的路障，接应曹仁，途中病逝。',
 '《三国志》卷十八，李通传', '018.htm',
 '本传载建安初率军归曹、接应曹仁时病卒，时年四十二。卒年取 209 年江陵之战期间，约 168 年生据享年折算。');

UPDATE officers AS officer
SET biography = review.biography
FROM wei_retainer_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

UPDATE officers
SET birth_year = 181, birth_year_estimated = 1, death_year = 216, death_year_estimated = 1,
    notes = '《李典传》载三十六岁卒。《吴主传》载 215 年孙权攻合肥。约 181 年生、约 216 年卒用于剧本排期。'
WHERE id = 'li_dian' AND birth_year = 174 AND birth_year_estimated = 1 AND death_year IS NULL
  AND notes = '史料依据为《三国志》卷十八，魏书十八　二李臧文吕许典二庞阎传第十八。本传记三十六岁卒而无确年。209年是李通卒年，李典此后仍参加合肥防务。';

INSERT INTO officers (id, name, gender, leadership, strength, intelligence, politics, charm, confidence, biography, notes)
VALUES ('niu_jin', '牛金', 'Male', 74, 82, 52, 36, 57, 'High',
 '牛金是曹魏将领。江陵被周瑜围攻时，他奉曹仁命率三百人迎击，陷入包围，后由曹仁率骑兵救出。牛金官至后将军。《晋书·宣帝纪》记他后来随司马懿在祁山一带作战，曾奉命击退马岱，又随军征辽东。',
 '《三国志·曹仁传》及《晋书·宣帝纪》载其任职与征战。籍贯和生卒年缺载。能力数值为游戏设计。')
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('niu_jin', 'role:general'), ('niu_jin', 'basis:history'), ('niu_jin', 'affiliation:cao_wei')
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_044', source_title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || source_page,
       'High', source_notes
FROM wei_retainer_review
WHERE EXISTS (SELECT 1 FROM officers WHERE id = wei_retainer_review.officer_id)
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes) VALUES
 ('niu_jin', 'service_chronology_044', '《三国志》卷九，曹仁传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/009.htm',
  'High', '曹仁传载牛金在江陵率部迎战、受围获救，后官至后将军。剧本取约 209 年江陵之战阶段入局，以襄阳代表荆北军中驻地。'),
 ('niu_jin', 'service_chronology_044', '《晋书》卷一，宣帝纪',
  'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1131.html',
  'High', '本纪载牛金于 231 年随司马懿抵御诸葛亮，235 年奉命击退马岱，并于 238 年从征辽东。剧本以长安代表关中军务。')
ON CONFLICT DO NOTHING;

WITH placements(id, old_year, year, faction, city, notes) AS (VALUES
 ('start_dian_wei', 178, 190, 'wild', 'chenliu', '张邈初平年间起兵时，典韦先属其部将赵宠。剧本以陈留在野代表这段经历。'),
 ('start_xu_chu', 188, 190, 'wild', 'qiao', '许褚早年聚众自保，剧本以 190 年和家乡谯代表这一阶段。'),
 ('start_li_dian', 192, 199, 'cao_cao', 'shanyang', '李整卒后接领李氏部曲。史载李典在官渡相持时已向曹军输送粮帛，剧本取战前约 199 年入局。'),
 ('start_yue_jin', 178, 190, 'cao_cao', 'xuchang', '曹操起兵后担任帐下吏，确切年月缺载。剧本以 190 年入局，按各剧本调配驻地。'),
 ('expansion_003_start_li_tong', 190, 190, 'wild', 'runan', '曾与陈恭在朗陵举兵，剧本以 190 年汝南在野代表归曹前的活动。')
)
UPDATE officer_life_events AS event
SET event_year = placements.year, faction_id = placements.faction, city_id = placements.city, notes = placements.notes
FROM placements
WHERE event.id = placements.id AND event.event_year = placements.old_year AND event.event_month = 1
  AND event.event_kind = 'Appear' AND event.faction_id = 'cao_cao' AND event.city_id = 'xuchang'
  AND event.notes IN ('根据第一版历史目录生成的初始登场事件', 'expansion_003 扩充人物初始登场事件');

UPDATE officer_life_events
SET event_year = 216, notes = '三十六岁卒。剧本在 215 年合肥守城之后取约 216 年作新局履历截止。'
WHERE id = 'death_li_dian' AND officer_id = 'li_dian' AND event_kind = 'Die'
  AND (event_year, event_month) = (209, 12)
  AND notes = '根据人物死亡年生成的离场事件';

WITH stages(id, officer_id, year, month, kind, faction, city, notes) AS (VALUES
 ('review_044_dian_wei_cao', 'dian_wei', 194, 7, 'ServeFaction', 'cao_cao', 'chenliu', '先转属夏侯惇，濮阳交战后成为曹操亲卫。阶段取 194 年，月份和驻地为剧本近似。'),
 ('review_044_xu_chu_cao', 'xu_chu', 196, 3, 'ServeFaction', 'cao_cao', 'xuchang', '曹操经略淮、汝时，许褚率部归附。剧本取 196 年征汝南、颍川黄巾之后。'),
 ('review_044_li_tong_cao', 'li_tong', 196, 10, 'ServeFaction', 'cao_cao', 'runan', '建安初率众到许归附，受命驻守汝南西界。剧本以 196 年末为近似。'),
 ('review_044_li_tong_death', 'li_tong', 209, 12, 'Die', NULL, NULL, '接应曹仁时途中病卒，剧本按 209 年江陵战事作新局履历截止。'),
 ('review_044_niu_jin_jingbei', 'niu_jin', 209, 1, 'Appear', 'cao_cao', 'xiangyang', '江陵战事时已为曹仁部曲将。剧本取约 209 年，以襄阳代表荆北武备部署。'),
 ('review_044_niu_jin_guanzhong', 'niu_jin', 231, 3, 'MoveToCity', 'cao_cao', 'changan', '随司马懿抵御诸葛亮。剧本以 231 年和长安代表关中军务。')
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

DROP TABLE wei_retainer_review;
