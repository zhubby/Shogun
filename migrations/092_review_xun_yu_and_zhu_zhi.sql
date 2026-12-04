WITH profiles(id, old_biography, biography, old_notes, notes) AS (VALUES
 ('xun_yu',
  '荀彧字文若，颍川颍阴人。189 年举孝廉，任守宫令。后率宗族避乱至冀州，受袁绍礼遇，191 年转投曹操，任司马。194 年曹操征陶谦，荀彧留守鄄城，与程昱等保住兖州三城。次年劝曹操先定兖州、收麦储粮。196 年劝迎汉献帝，迁都许县后任侍中、守尚书令。官渡相持时，曹操粮少有意退兵，荀彧致书劝其坚守。他曾荐举荀攸、钟繇等人。212 年反对曹操进爵国公、加九锡，同年卒于寿春。',
  '荀彧字文若，颍川郡颍阴人。189 年举孝廉，任守宫令。董卓掌权后，荀彧曾被任为亢父令，旋即弃官，率宗族赴冀州避乱，受袁绍礼遇。191 年转投驻东郡的曹操，任司马。194 年曹操征陶谦，荀彧留守鄄城，与夏侯惇、程昱等保住兖州三城。次年劝曹操先定兖州、收麦储粮。196 年劝曹操迎奉汉献帝，迁都许县后任汉侍中、守尚书令。曹操在官渡因缺粮打算退兵，荀彧致书劝他坚守。他曾向曹操举荐荀攸、钟繇等人。212 年，他反对曹操进爵国公、加九锡。曹操南征时，荀彧受命参丞相军事，留于寿春，同年去世。',
  '史料依据为《三国志》卷十，魏书十　荀彧荀攸贾诩传第十。死因诸源叙述不同。《后汉书》亦有专传。',
  '生年按《荀彧传》所记享年五十推算。死因诸源叙述不同。《三国志》本传记在寿春以忧去世，《后汉书》与裴注引《魏氏春秋》记饮药。游戏以濮阳代表东郡驻地，随朝廷迁许后改驻许昌。许昌太守为剧本中的城务指派，史载其在许任汉侍中、守尚书令。'),
 ('zhu_zhi',
  '朱治字君理，丹杨故鄣人。早年追随孙坚，孙策依袁术时协助照应孙氏家属，后随孙策经营江东。孙权掌事后领吴郡太守，封毗陵侯。',
  '朱治字君理，丹杨郡故鄣人。早年曾任县吏，举孝廉后为州从事。188 年任司马，随孙坚在长沙、零陵、桂阳作战，后来参与阳人之战，随军入洛阳。孙坚死后，朱治助孙策倚袁术立足，又劝他回师江东。朱治遣人到曲阿接应吴夫人与孙权兄弟，后从钱唐进兵，在由拳击败许贡，入吴郡领太守事。孙策死后，他与张昭等迎奉孙权。202 年，孙权表他为九真太守，本传仍载他长期任事于吴郡。222 年封毗陵侯，次年拜安国将军、改封故鄣侯。晚年曾自请屯故鄣，岁余返吴。224 年去世。',
  '史料依据为《三国志》卷五十六，吴书十一　朱治朱然吕范朱桓传第十一。本传记黄武三年卒，生年据年龄折算。',
  '《朱治传》记享年六十九，生年据此推算。开始追随孙坚的年份缺载，180 年建业太守是剧本起点。战役约取 196 年改驻吴郡，任官确月缺载。九真太守的表授见于 202 年，传中未载赴九真，游戏继续将他安排在吴郡。卒月缺载，游戏取岁末。')
)
UPDATE officers AS officer
SET biography = CASE WHEN officer.biography = profiles.old_biography
                     THEN profiles.biography ELSE officer.biography END,
    notes = CASE WHEN officer.notes = profiles.old_notes
                 THEN profiles.notes ELSE officer.notes END
FROM profiles
WHERE officer.id = profiles.id
  AND (officer.biography = profiles.old_biography OR officer.notes = profiles.old_notes);

WITH sources(officer_id, book, chapter, title, note) AS (VALUES
 ('xun_yu', 'sanguozhi', '010', '《三国志》卷十，荀彧传', '载其早年官历、东郡从曹、留守鄄城、迁许任职、劝守官渡及寿春去世。'),
 ('xun_yu', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载董昭等劝曹操都许，建安元年九月车驾出轘辕而东。'),
 ('xun_yu', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '记建安元年八月庚申迁都许。'),
 ('xun_yu', 'houhanshu', '070', '《后汉书》卷七十，荀彧传', '载荀彧晚年随军、留于寿春，记其饮药而卒。'),
 ('zhu_zhi', 'sanguozhi', '056', '《三国志》卷五十六，朱治传', '载孙坚旧部经历、协助孙策接应家属、领吴郡、九真表授、封侯及卒年。'),
 ('zhu_zhi', 'sanguozhi', '056', '《三国志》卷五十六，朱然传', '载朱然原为朱治姊子，由朱治收为嗣子。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_092', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
                 ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102' END ||
       '/OEBPS/Text/' || chapter || '.htm', 'High', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH events(id, old_note, note) AS (VALUES
 ('death_xun_yu', '根据人物死亡年生成的离场事件',
  '《荀彧传》载建安十七年荀彧留于寿春去世，卒月缺载，游戏取岁末。'),
 ('ad180_zhu_zhi_jianye', '太平道将兴剧本初始归属',
  '史载朱治早年任县吏、举孝廉，后追随孙坚。180 年建业驻地及太守是剧本安排。'),
 ('expansion_003_start_zhu_zhi', 'expansion_003 扩充人物初始登场事件',
  '《朱治传》载 188 年任司马，后随孙坚讨董。讨董开局将他计入孙氏部曲，建业为地图上的江东驻点。')
)
UPDATE officer_life_events AS event
SET notes = events.note
FROM events
WHERE event.id = events.id AND event.notes = events.old_note;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
SELECT 'review_092_xun_yu_xu', 'xun_yu', 196, 9, 'MoveToCity', 'cao_cao', 'xuchang', NULL,
       '《献帝纪》载建安元年八月迁都许，《武帝纪》记九月车驾东出。游戏按《武帝纪》取九月，以许昌代表许县，安排荀彧入许任汉侍中、守尚书令。'
WHERE EXISTS (
    SELECT 1 FROM officer_life_events
    WHERE id = 'start_xun_yu' AND (event_year, event_month, event_kind, faction_id, city_id) =
          (191, 1, 'Appear', 'cao_cao', 'puyang')
)
AND NOT EXISTS (
    SELECT 1 FROM officer_life_events
    WHERE officer_id = 'xun_yu' AND event_kind = 'MoveToCity' AND event_year <= 196
)
ON CONFLICT DO NOTHING;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
SELECT 'review_092_zhu_zhi_wu', 'zhu_zhi', 196, 1, 'MoveToCity', 'sun_quan', 'wu', 76,
       '《朱治传》载朱治在由拳击败许贡后入吴郡领太守事。游戏按孙策进取江东的次序约取 196 年正月。'
WHERE EXISTS (
    SELECT 1 FROM officer_life_events
    WHERE id = 'expansion_003_start_zhu_zhi'
      AND (event_year, event_month, event_kind, faction_id, city_id, loyalty) =
          (190, 1, 'Appear', 'sun_quan', 'jianye', 76)
)
AND NOT EXISTS (
    SELECT 1 FROM officer_life_events
    WHERE officer_id = 'zhu_zhi' AND event_kind = 'MoveToCity' AND event_year <= 196
)
ON CONFLICT DO NOTHING;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, notes)
SELECT 'review_092_death_zhu_zhi', 'zhu_zhi', 224, 12, 'Die',
       '《朱治传》载黄武三年卒，卒月缺载，游戏取岁末。'
WHERE EXISTS (SELECT 1 FROM officers WHERE id = 'zhu_zhi' AND death_year = 224)
  AND NOT EXISTS (
    SELECT 1 FROM officer_life_events WHERE officer_id = 'zhu_zhi' AND event_kind = 'Die'
  )
ON CONFLICT DO NOTHING;

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad200', 'ad208', 'ad220')
  AND (officer_id, faction_id, source_city_id, city_id) = ('zhu_zhi', 'sun_quan', 'jianye', 'danyang')
  AND EXISTS (SELECT 1 FROM officer_life_events WHERE id = 'review_092_zhu_zhi_wu');

UPDATE scenario_city_states SET governor_id = 'zhu_zhi'
WHERE scenario_id IN ('ad200', 'ad208', 'ad220')
  AND (city_id, faction_id) = ('wu', 'sun_quan') AND governor_id IS NULL
  AND EXISTS (SELECT 1 FROM officer_life_events WHERE id = 'review_092_zhu_zhi_wu')
  AND NOT EXISTS (
    SELECT 1 FROM scenario_officer_postings AS posting
    WHERE posting.scenario_id = scenario_city_states.scenario_id AND posting.officer_id = 'zhu_zhi'
  );

UPDATE scenario_city_states SET governor_id = NULL
WHERE scenario_id IN ('ad190', 'ad220')
  AND (city_id, faction_id, governor_id) = ('xuchang', 'cao_cao', 'xun_yu')
  AND EXISTS (
    SELECT 1 FROM officer_life_events
    WHERE id = 'start_xun_yu' AND (event_year, event_kind) = (191, 'Appear')
  )
  AND EXISTS (
    SELECT 1 FROM officer_life_events
    WHERE id = 'death_xun_yu' AND (event_year, event_kind) = (212, 'Die')
  );

UPDATE officer_relationships
SET notes = '《朱治传》载朱治接应并辅护孙权兄弟，孙策死后与张昭等迎奉孙权。',
    source = 'service_chronology_092'
WHERE (source_officer_id, target_officer_id, relationship_kind, source, notes) =
      ('zhu_zhi', 'sun_quan', 'RulerSubject', 'manual_curated', '朱治为孙氏老臣，抚养孙权并长期治理吴郡。');

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('zhu_zhi', 'sun_jian', 'RulerSubject', 'High', '《朱治传》载朱治随孙坚从征，任司马、行都尉，后行督军校尉。', 'service_chronology_092'),
 ('zhu_zhi', 'sun_ce', 'RulerSubject', 'High', '《朱治传》载朱治助孙策依袁术，又劝他进取江东。', 'service_chronology_092')
ON CONFLICT DO NOTHING;
