WITH profiles(id, old_biography, biography, old_notes, notes) AS (VALUES
 ('shi_yi_jiaozhou',
  '士壹是士燮之弟。早年在中原任职，汉末避乱归交州，由士燮上表请领合浦太守，参与家族经营。士徽兵变后，士壹也被吴廷追究。',
  '士壹是士燮之弟，苍梧郡广信人。初为郡督邮，送交州刺史丁宫还京时受到赏识。丁宫任司徒后征辟他，继任的黄琬也以礼相待。董卓掌权后，士壹逃归乡里。交州刺史朱符遇害，士燮上表请士壹领合浦太守。士燮归附孙权后，士壹获授偏将军、封都乡侯，曾向孙权进贡马匹。226 年士燮去世后，士徽拒绝交接，吴军平定交趾，士壹获免死、削职为民，数年后因罪被诛。',
  '史料依据为《三国志》卷四十九，吴书四　刘繇太史慈士燮传第四。其生年为游戏估值，与孙吴官员是仪是不同人物。',
  '生年 145 年为游戏估值，获罪的案情和处死年份缺载。180 年剧本安排他治理南海，后续以郁林代表地图未单列的合浦。孙吴的同音人物另有是仪。'),
 ('shi_wei_jiaozhou',
  '士䵋是士燮之弟。士燮经营交州时，上表请以士䵋领九真太守。士氏在交趾诸郡形成家族势力，后来遭孙吴收束。',
  '士䵋是士燮的弟弟，苍梧郡广信人，曾任徐闻令。交州刺史朱符遇害后，州郡不安，士燮上表请士䵋领九真太守。226 年士燮去世后，士徽拒绝交接，吴军进驻交趾。士䵋后来出降，孙权宽免其罪，削职为民。数年后，士䵋与士壹因罪被诛。',
  '史料依据为《三国志》卷四十九，吴书四　刘繇太史慈士燮传第四。确切生卒未详，148年为游戏估值。',
  '生年 148 年为游戏估值，任九真太守及被诛年份缺载。苍梧是 180 年的开局驻地，后续用交趾代表地图未单列的九真。'),
 ('shi_wu_jiaozhou',
  '士武是士燮之弟，由士燮上表请领南海太守。士氏兄弟分领几个交州属郡，是东汉末交州的一支地方家族。',
  '士武是士䵋之弟，苍梧郡广信人。交州刺史朱符遇害后，士燮令诸弟分任属郡，士武由此领南海太守。裴松之注引《神仙传》讲到士燮求医，附载士武先已病故。士徽拒绝换任太守及士壹、士䵋被诛是后来士氏家族的事迹。',
  '史料依据为《三国志》卷四十九，吴书四　刘繇太史慈士燮传第四。确切生卒未详，151年为游戏估值。',
  '生年 151 年为游戏估值。南海任职与病故年月缺载，180 年开局安排在郁林，后续按所领郡改驻南海。'),
 ('yan_yan',
  '严颜是刘璋部将，任巴郡太守。张飞从荆州入蜀至江州，击败并擒获严颜。严颜拒绝屈服，张飞见其有气节，释其为宾客。',
  '严颜任刘璋的巴郡太守，守江州。刘备与刘璋决裂后，张飞等从荆州溯江入蜀，击破江州，生擒严颜。张飞责问他为何拒战，严颜以州土被侵作答，临刑也神色自若。张飞敬重他的气节，释放他，并待以上宾之礼。此后的任官与行踪失载。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。此后历次出战和旧卒年无直接记载，故保留卒年未详。',
  '字、籍贯和生卒年月缺载。150 年是游戏估值。180 年江州太守为剧本安排。游戏以 214 年益州战事的排期登记江州之战，并在刘璋军退出地图后结束严颜的原任。'),
 ('zhang_song',
  '张松字子乔，蜀郡成都人，任刘璋别驾。出使曹操未受礼遇，此后建议刘璋联络刘备，又私下为刘备提供益州情报。兄张肃告发后，张松被刘璋杀死。',
  '张松是蜀郡人，任益州牧刘璋的别驾。208 年曹操取得荆州后，张松出使曹营，未受礼遇，回蜀后劝刘璋与曹操断绝往来。刘璋后来担心曹操攻取汉中，张松劝他邀刘备入蜀对付张鲁。裴注引《吴书》记张松等向刘备说明益州的地理、兵力和仓储，绘图交付。212 年刘备准备离开益州，张松写信劝其留下。其兄、广汉太守张肃担心牵连，向刘璋告发，张松被捕处死。',
  '史料依据为《三国志》卷三十一，蜀书一　刘二牧传第一。字见裴注，生年旧录为游戏估值。',
  '《先主传》称蜀郡人，县里缺载。160 年为游戏估值，卒月缺载。180 年永安太守是剧本安排，讨董后驻成都代表州府别驾的任所。'),
 ('zhao_fan',
  '赵范是刘表旧部，担任桂阳太守。刘备控制荆州南部后，赵范归降。裴注引《赵云别传》说，他想将寡嫂樊氏嫁给赵云，遭赵云辞谢，后来逃走。',
  '赵范在汉末任桂阳太守。赤壁之战后，刘备南取荆州四郡，赵范与金旋、韩玄、刘度相继归降。《赵云传》裴注引《赵云别传》说，赵云接领桂阳太守后，赵范有意为寡嫂樊氏与赵云议婚，赵云辞谢，赵范随后逃走。此后的去向失载。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。桂阳为任所，籍贯、生卒未详。',
  '史料所载任所为桂阳，字、籍贯、生卒和赴任时间缺载。180 年长沙太守属于剧本安排，208 年赤壁剧本开局按战前任所置于桂阳。')
)
UPDATE officers AS officer
SET biography = CASE WHEN officer.biography = profiles.old_biography
                     THEN profiles.biography ELSE officer.biography END,
    notes = CASE WHEN officer.notes = profiles.old_notes
                 THEN profiles.notes ELSE officer.notes END
FROM profiles
WHERE officer.id = profiles.id
  AND (officer.biography = profiles.old_biography OR officer.notes = profiles.old_notes);

WITH sources(officer_id, chapter, title, note) AS (VALUES
 ('shi_yi_jiaozhou', '049', '《三国志》卷四十九，士燮传附士壹', '载士壹的郡督邮经历、丁宫征辟、黄琬礼遇、领合浦、封侯进贡及受诛。'),
 ('shi_yi_jiaozhou', '052', '《三国志》卷五十二，步骘传', '系步骘任交州刺史于建安十五年，补证士氏受孙权节制的时段。'),
 ('shi_wei_jiaozhou', '049', '《三国志》卷四十九，士燮传附士䵋', '载士䵋任徐闻令、领九真太守，以及士徽事后除为庶人、数岁坐法被诛。'),
 ('shi_wu_jiaozhou', '049', '《三国志》卷四十九，士燮传附士武', '载士武领南海太守；裴注引《神仙传》附记其病故，年月失载。'),
 ('yan_yan', '036', '《三国志》卷三十六，张飞传', '载张飞攻江州、生擒巴郡太守严颜并释为宾客。'),
 ('yan_yan', '032', '《三国志》卷三十二，先主传', '载张飞等自荆州入蜀、平定沿途郡县，以及建安十九年益州归于刘备。'),
 ('zhang_song', '031', '《三国志》卷三十一，刘璋传', '载张松出使曹操、谏绝曹氏及参与迎刘备。'),
 ('zhang_song', '032', '《三国志》卷三十二，先主传', '载蜀郡籍贯、别驾官职、张肃告发与被杀；裴注引《吴书》载地图和益州情报。'),
 ('zhao_fan', '032', '《三国志》卷三十二，先主传', '载赵范以桂阳太守身份归降刘备。'),
 ('zhao_fan', '036', '《三国志》卷三十六，赵云传裴注', '裴注引《赵云别传》载赵云代为桂阳太守及赵范议婚、逃走。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_099', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' ||
       chapter || '.htm', 'High', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH appointments(id, note) AS (VALUES
 ('ad180_shi_yi_nanhai', '180 年南海为剧本驻地。《士燮传》载士壹归乡后领合浦。'),
 ('ad180_shi_wei_cangwu', '180 年苍梧为剧本驻地。《士燮传》载士䵋自徐闻令改领九真。'),
 ('ad180_shi_wu_yulin', '180 年郁林为剧本驻地。《士燮传》载士武领南海。'),
 ('ad180_yan_yan_jiangzhou', '《张飞传》载严颜在江州任巴郡太守。180 年的任命属剧本安排。'),
 ('ad180_zhang_song_yongan', '史载张松任刘璋别驾。180 年永安太守属剧本安排。'),
 ('ad180_zhao_fan_changsha', '史载赵范任桂阳太守。180 年长沙太守属剧本安排。')
)
UPDATE officer_life_events AS event
SET notes = appointments.note
FROM appointments
WHERE event.id = appointments.id AND event.event_year = 180
  AND event.event_month = 1 AND event.event_kind = 'ServeFaction'
  AND event.notes = '太平道将兴剧本初始归属';

UPDATE officer_life_events
SET faction_id = 'liu_zhang', city_id = 'chengdu', event_kind = 'ServeFaction',
    notes = '《刘璋传》《先主传》载张松任刘璋别驾。任官年月缺载，游戏自讨董剧本开始将他置于成都州府。'
WHERE (id, officer_id, event_year, event_month, event_kind, loyalty, notes) =
      ('ctk_start_zhang_song', 'zhang_song', 190, 1, 'Appear', 76,
       'Characters_of_the_Three_Kingdoms 导入人物初始登场事件')
  AND faction_id IS NULL AND city_id IS NULL AND requires_defeated_faction_id IS NULL;

UPDATE officers SET native_place = '蜀郡'
WHERE id = 'zhang_song' AND native_place = '蜀郡成都';

UPDATE officer_life_events
SET city_id = 'jiangzhou',
    notes = '《张飞传》载严颜守江州。讨董剧本起延用当地军职，赴任年月属剧本安排。'
WHERE (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) =
      ('ad190_restore_yan_yan_chengdu', 'yan_yan', 190, 1, 'ServeFaction', 'liu_zhang',
       'chengdu', 78, '太平道将兴剧本后续剧本归属恢复');

DELETE FROM officer_life_events
WHERE (id, officer_id, event_year, event_month, event_kind, notes) =
      ('death_yan_yan', 'yan_yan', 220, 12, 'Die', '根据人物死亡年生成的离场事件')
  AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL
  AND requires_defeated_faction_id IS NULL
  AND EXISTS (SELECT 1 FROM officers WHERE id = 'yan_yan' AND death_year IS NULL);

WITH postings(id, officer_id, year, month, kind, faction_id, city_id, prior_id, note) AS (VALUES
 ('review_099_shi_yi_hepu', 'shi_yi_jiaozhou', 195, 1, 'MoveToCity', 'shi_xie', 'yulin',
  'ad180_shi_yi_nanhai', '朱符遇害后，士壹领合浦太守。史书未载赴任月日，游戏约在 195 年，以郁林代表合浦。'),
 ('review_099_shi_wei_jiuzhen', 'shi_wei_jiaozhou', 195, 1, 'MoveToCity', 'shi_xie', 'jiaozhi',
  'ad180_shi_wei_cangwu', '朱符遇害后，士䵋领九真太守。史书未载赴任月日，游戏约在 195 年，以交趾代表九真。'),
 ('review_099_shi_wu_nanhai', 'shi_wu_jiaozhou', 195, 1, 'MoveToCity', 'shi_xie', 'nanhai',
  'ad180_shi_wu_yulin', '朱符遇害后，士武领南海太守。史书未载赴任月日，游戏约在 195 年。'),
 ('review_099_shi_yi_sun', 'shi_yi_jiaozhou', 210, 7, 'ServeFaction', 'sun_quan', 'yulin',
  'ad180_shi_yi_nanhai', '建安十五年步骘领交州，士氏奉其节制。游戏约取七月，以郁林代表合浦。'),
 ('review_099_shi_wei_sun', 'shi_wei_jiaozhou', 210, 7, 'ServeFaction', 'sun_quan', 'jiaozhi',
  'ad180_shi_wei_cangwu', '建安十五年步骘领交州，士氏奉其节制。游戏约取七月，以交趾代表九真。'),
 ('review_099_zhao_fan_guiyang', 'zhao_fan', 208, 1, 'MoveToCity', 'liu_biao', 'guiyang',
  'expansion_003_start_zhao_fan', '《先主传》载赵范任桂阳太守。始任时间缺载，游戏用赤壁剧本的年初表示战前驻地。')
)
INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
SELECT posting.id, posting.officer_id, posting.year, posting.month, posting.kind,
       posting.faction_id, posting.city_id, prior.loyalty, posting.note
FROM postings AS posting
JOIN officer_life_events AS prior ON prior.id = posting.prior_id
WHERE prior.notes IN (
  '180 年南海为剧本驻地。《士燮传》载士壹归乡后领合浦。',
  '180 年苍梧为剧本驻地。《士燮传》载士䵋自徐闻令改领九真。',
  '180 年郁林为剧本驻地。《士燮传》载士武领南海。',
  'expansion_003 扩充人物初始登场事件'
)
ON CONFLICT DO NOTHING;

WITH departures(id, officer_id, event_year, event_month, prior_id, faction_id, note) AS (VALUES
 ('review_099_shi_yi_removed', 'shi_yi_jiaozhou', 226, 12, 'review_099_shi_yi_sun', 'sun_quan',
  '士徽事平后，士壹被免为庶人，后因罪被诛。游戏以 226 年岁末登记免官。'),
 ('review_099_shi_wei_removed', 'shi_wei_jiaozhou', 226, 12, 'review_099_shi_wei_sun', 'sun_quan',
  '士徽事平后，士䵋被免为庶人，后因罪被诛。游戏以 226 年岁末登记免官。'),
 ('review_099_yan_yan_captured', 'yan_yan', 214, 6, 'ad190_restore_yan_yan_chengdu', 'liu_zhang',
  '张飞夺江州后释放严颜，待为宾客。游戏待刘璋军退出地图后结束严颜在旧势力的职务。')
)
INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id,
  requires_defeated_faction_id, notes)
SELECT departure.id, departure.officer_id, departure.event_year, departure.event_month,
       'BecomeUnavailable', departure.faction_id,
       CASE departure.officer_id WHEN 'yan_yan' THEN 'liu_zhang' END, departure.note
FROM departures AS departure
JOIN officer_life_events AS prior ON prior.id = departure.prior_id
WHERE (departure.officer_id <> 'yan_yan' OR prior.city_id = 'jiangzhou')
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET notes = '《先主传》载建安十七年张肃告发，张松被刘璋处死。卒月缺载，游戏取岁末。'
WHERE (id, officer_id, event_year, event_month, event_kind, notes) =
      ('chronology_016_death_zhang_song', 'zhang_song', 212, 12, 'Die',
       '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。');

UPDATE scenario_city_states SET governor_id = 'zhao_fan'
WHERE (scenario_id, city_id, faction_id) = ('ad208', 'guiyang', 'liu_biao')
  AND governor_id IS NULL
  AND EXISTS (SELECT 1 FROM officer_life_events WHERE id = 'review_099_zhao_fan_guiyang');

UPDATE scenario_city_states SET governor_id = 'yan_yan'
WHERE (scenario_id, city_id, faction_id) = ('ad208', 'jiangzhou', 'liu_zhang')
  AND governor_id IS NULL
  AND EXISTS (
    SELECT 1 FROM officer_life_events
    WHERE id = 'ad190_restore_yan_yan_chengdu' AND city_id = 'jiangzhou'
  );

UPDATE officer_relationships
SET notes = '《先主传》载赵范任桂阳太守，随荆南诸郡归降刘备。《赵云别传》另记议婚和逃走。',
    source = 'service_chronology_099'
WHERE (source_officer_id, target_officer_id, relationship_kind, source, notes) =
      ('zhao_fan', 'liu_biao', 'RulerSubject', 'manual_curated',
       '赵范为桂阳太守，刘备平定荆南后归附，演义中有为赵云议婚情节。');

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('yan_yan', 'liu_zhang', 'RulerSubject', 'High', '《张飞传》载严颜以刘璋部将、巴郡太守身份守江州。', 'service_chronology_099'),
 ('zhang_song', 'liu_zhang', 'RulerSubject', 'High', '《刘璋传》载张松任别驾，奉使曹营。', 'service_chronology_099'),
 ('shi_wei_jiaozhou', 'shi_wu_jiaozhou', 'Sibling', 'High', '《士燮传》记士武为士䵋之弟。', 'service_chronology_099'),
 ('shi_wu_jiaozhou', 'shi_wei_jiaozhou', 'Sibling', 'High', '《士燮传》记士䵋为士武之兄。', 'service_chronology_099')
ON CONFLICT DO NOTHING;
