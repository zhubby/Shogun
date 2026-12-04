UPDATE officers
SET biography = '徐荣是玄菟郡人，任董卓麾下中郎将，曾举荐同郡公孙度出任辽东太守。190 年，曹操率军西进，在荥阳汴水被徐荣击败。徐荣随后在梁县击败孙坚部并俘获颍川太守李旻。董卓被杀后，王允派徐荣与胡轸在新丰迎击李傕等人。胡轸投降，徐荣战死。',
    notes = '《公孙度传》由同郡一语可知徐荣属玄菟郡，县籍、生年失载。新丰之战在李傕攻入长安前，游戏约取 192 年六月。180 年天水和 190 年长安均为剧本驻地。'
WHERE id = 'xu_rong'
  AND biography = '徐荣是董卓部将。关东联军起兵时，他在荥阳一带击败曹操，并在梁县一带迎战孙坚。董卓死后，他奉王允朝廷之命出战李傕等，在新丰遇害。'
  AND notes = '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。荥阳战事另见《武帝纪》，确切生年未详。';

UPDATE officers SET native_place = '玄菟郡'
WHERE id = 'xu_rong' AND native_place IS NULL;

UPDATE officers
SET biography = '董旻字叔颖，陇西临洮人，董卓之弟。189 年，何进被杀后，时任奉车都尉的董旻与何进旧部吴匡合兵，攻杀车骑将军何苗。董卓掌权后任命董旻为左将军，封鄠侯，使他领兵。192 年董卓在长安被杀，董旻也在郿坞一带的董氏清算中被杀。',
    notes = '生年失载。董旻的卒月据董卓于 192 年四月伏诛后的宗族案排定。180 年安定和 190 年长安均为剧本驻地。'
WHERE id = 'dong_min'
  AND biography = '董旻字叔颖，董卓之弟。他曾协助吴匡攻杀何苗，董卓执政时任左将军、封鄠侯。董卓被杀后，董旻也被诛。'
  AND notes = '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。何苗事另见《后汉书·何进传》。';

UPDATE officers
SET biography = '李肃是五原郡人，与吕布同郡，任董卓部骑都尉。192 年四月，王允、士孙瑞与吕布谋诛董卓，李肃等扮作卫士守候北掖门。董卓入门时，李肃先以戟刺伤他，随后吕布执行诏命。董卓死后，李肃奉命赴陕县讨牛辅，失利退至弘农，被吕布处死。',
    notes = '县籍、生年失载。牛辅之战在董卓死后、李傕攻陷长安前，游戏约取 192 年五月登记卒月。以赤兔马游说吕布见《三国演义》。180 年天水和 190 年长安均为剧本驻地。'
WHERE id = 'li_su'
  AND biography = '李肃在董卓身边任骑都尉。王允、吕布谋诛董卓时，他持诏参与伏诛。后来奉命攻牛辅失利，被吕布杀死。'
  AND notes = '史料依据为《三国志》卷七，魏书七　吕布张邈臧洪传第七。《三国演义》中借赤兔马游说吕布是小说扩写。';

UPDATE officers SET native_place = '五原郡'
WHERE id = 'li_su' AND native_place IS NULL;

UPDATE officers
SET biography = '董白是董卓之孙女。《英雄记》记她尚未及笄便获封渭阳君。董卓在郿城东设坛，她乘车前往，在郿的都尉、中郎将等官员为她导从。董卓命侄子董璜在坛上授予她印绶。192 年董氏遭清算，史书对董白个人的结局没有明确记载。',
    notes = '董白生卒与获封年月失载。剧本以约 180 年出生安排开局年龄，以长安代表关中的郿城活动，并以 192 年四月董氏遭清算安排退场。'
WHERE id = 'dong_bai'
  AND biography = '董白是董卓之孙女。董卓掌权时，她未及笄即被封为渭阳君，授印仪式由董卓家族主持。《英雄记》记下了这一受封经过。'
  AND notes = '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。事见《董卓传》裴注，确切生卒缺载。';

UPDATE officers SET birth_year = 180, birth_year_estimated = 1
WHERE id = 'dong_bai' AND birth_year IS NULL AND birth_year_estimated = 0;

WITH refs(officer_id, book, chapter, title, notes) AS (VALUES
 ('xu_rong', 'sanguozhi', '008', '《三国志》卷八，公孙度传',
  '记徐荣与公孙度同郡，任董卓中郎将时荐度为辽东太守。'),
 ('xu_rong', 'sanguozhi', '001', '《三国志》卷一，武帝纪',
  '记曹操率军至荥阳汴水，遇徐荣而败。'),
 ('xu_rong', 'houhanshu', '072', '《后汉书》卷七十二，董卓传',
  '记徐荣在梁县击败孙坚，在新丰迎击李傕时战死。'),
 ('dong_min', 'houhanshu', '069', '《后汉书》卷六十九，何进传',
  '记董旻任奉车都尉，与吴匡一同攻杀何苗。'),
 ('dong_min', 'sanguozhi', '006', '《三国志》卷六，董卓传',
  '记董旻受封鄠侯，任左将军，后因董卓之败在郿遇害。字见裴注引《英雄记》。'),
 ('dong_min', 'houhanshu', '072', '《后汉书》卷七十二，董卓传',
  '记董卓死后朝廷遣皇甫嵩攻郿坞，董氏遭清算。'),
 ('li_su', 'sanguozhi', '006', '《三国志》卷六，董卓传',
  '记李肃与吕布同郡，参与诛董卓，后讨牛辅兵败而死。'),
 ('li_su', 'sanguozhi', '007', '《三国志》卷七，吕布传',
  '载吕布籍属五原郡九原。董卓传称李肃与吕布同郡。'),
 ('li_su', 'houhanshu', '072', '《后汉书》卷七十二，董卓传',
  '记李肃先刺伤董卓，后奉吕布命征讨牛辅，在弘农被杀。'),
 ('dong_bai', 'sanguozhi', '006', '《三国志》卷六，董卓传裴注引《英雄记》',
  '记董卓孙女董白未及笄受封渭阳君，董璜于郿城为她授印。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_076', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'sanguozhi' THEN '10a0b1ab3019d8821262f7402366d14fb4aaa102'
           ELSE '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
       END || '/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM refs
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET notes = '李肃曾任董卓部骑都尉，后来协助吕布执行诛董卓的诏命。',
    source = 'service_chronology_076'
WHERE source_officer_id = 'li_su' AND target_officer_id = 'dong_zhuo'
  AND relationship_kind = 'RulerSubject' AND confidence = 'High'
  AND source = 'manual_curated'
  AND notes = '李肃为董卓部属，演义中以说降吕布、献赤兔马的情节知名。';

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('li_su', 'lu_bu', 'RulerSubject', 'High', '董卓被杀后，吕布遣李肃赴陕县讨牛辅。', 'service_chronology_076'),
 ('xu_rong', 'li_jue', 'Enemy', 'High', '徐荣奉王允命在新丰迎击李傕，战死。', 'service_chronology_076'),
 ('li_jue', 'xu_rong', 'Enemy', 'High', '李傕一方在新丰击败徐荣所部。', 'service_chronology_076'),
 ('dong_min', 'he_miao', 'Enemy', 'High', '董旻与吴匡合兵攻杀何苗。', 'service_chronology_076'),
 ('he_miao', 'dong_min', 'Enemy', 'High', '何苗在与吴匡、董旻交战时被杀。', 'service_chronology_076')
ON CONFLICT DO NOTHING;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_076_xu_rong_death', 'xu_rong', 192, 6, 'Die', NULL, NULL,
  '《后汉书·董卓传》记徐荣在新丰战死。游戏取李傕攻入长安的月份登记。'),
 ('review_076_dong_min_death', 'dong_min', 192, 4, 'Die', NULL, NULL,
  '据董卓于初平三年四月被诛及随后的宗族案登记。'),
 ('review_076_li_su_death', 'li_su', 192, 5, 'Die', NULL, NULL,
  '《董卓传》记李肃讨牛辅兵败后被吕布诛杀。确切月份失载，游戏约取五月。'),
 ('review_076_dong_bai_departure', 'dong_bai', 192, 4, 'BecomeUnavailable', NULL, NULL,
  '剧本以董卓被诛、宗族遭清算的时间安排退场。董白个人的结局未明确记载。')
ON CONFLICT DO NOTHING;
