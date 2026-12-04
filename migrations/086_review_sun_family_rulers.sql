WITH profiles(id, old_biography, biography, notes) AS (VALUES
 ('sun_jian',
  '孙坚字文台，吴郡富春人。早年从军，参加讨黄巾与凉州战事。讨董时领兵北上，阳人之战打败董卓军。后与刘表方面作战，被黄祖军射杀。',
  '孙坚字文台，吴郡富春人。早年任县吏，参与平定会稽之乱，先后任盐渎、盱眙、下邳三县县丞。184 年随朱儁讨黄巾，后参与张温在关中的军务。任长沙太守时击败区星，封乌程侯。讨董卓时，袁术表奏他行破虏将军、领豫州刺史。191 年，孙坚重整败退的部众，在阳人大破董卓军，随后进入洛阳，修治遭毁的陵墓。此后奉袁术之命攻刘表，击败黄祖并渡汉水，围襄阳时在岘山为黄祖部众所杀。孙权称帝后追谥他为武烈皇帝。',
  '卒年取裴松之采信的初平二年（191 年），由《吴录》所载享年三十七推算生年。《三国志》本传和《后汉书》记卒于初平三年（192 年），裴注引《英雄记》另记初平四年正月（193 年）。游戏按 191 年岁末排期，180 年吴郡为剧本驻地。'),
 ('sun_ce',
  '孙策字伯符，孙坚长子。早年依袁术，后率旧部渡江，先后击败刘繇、王朗等，建立孙氏在江东的统治。建安五年遭许贡旧客袭击，伤重去世，孙权接掌其众。',
  '孙策字伯符，吴郡富春人，孙坚长子，少时与周瑜相交。194 年投袁术，领回孙坚旧部，后奉命攻取陆康所守的庐江。他借援助吴景之机渡江，击败刘繇，又逐走会稽太守王朗，自领会稽太守，任用张昭、张纮等人。198 年任讨逆将军，封吴侯。次年击破刘勋，又接管豫章。200 年，孙策被故吴郡太守许贡的门客袭伤，临终把印绶交给弟弟孙权，嘱张昭等人辅佐。孙策去世时年二十六，后来被追谥为长沙桓王。',
  '生年据本传享年折算。《孙策传》记 194 年从袁术，此后攻庐江再渡江。《献帝纪》将曲阿之战系于 194 年，游戏约取 195 年正月改入孙氏军，建业代表江东驻地。官渡剧本正月由孙策领军，卒月按岁末排期。关于遇袭时所筹军事，本传载将袭许，裴注另载将攻陈登。'),
 ('sun_quan',
  '孙权字仲谋，孙坚次子。孙策遇害后继掌江东，赤壁时与刘备联合抵御曹操，后来取得荆州。229年称帝，定都建业。晚年储位争端牵动朝臣，死后孙亮即位。',
  '孙权字仲谋，孙坚与吴夫人的次子。年轻时随孙策经营江东，十五岁任阳羡长。200 年，孙策遇害，孙权在张昭、周瑜等人的扶持下接掌江东，受表为讨虏将军、领会稽太守，驻吴。208 年，他击败黄祖，并遣周瑜、程普等与刘备合兵抗曹，在赤壁取胜。219 年，他命吕蒙等袭取公安、江陵，擒获关羽。221 年受魏封为吴王，次年陆逊在夷陵击败刘备。229 年四月，孙权在武昌称帝，九月迁都建业。太子孙登去世后，孙和与孙霸的储位之争牵连朝臣。250 年，孙权废孙和、赐死孙霸，改立幼子孙亮。252 年四月病逝，谥大皇帝，孙亮继位。',
  '吴郡富春是孙氏籍贯，裴注引《江表传》称孙权生于父亲任下邳丞时。生年按本传所记 252 年卒、年七十一折算。官渡剧本正月已将孙权列入孙策麾下，建业为剧本驻地。')
)
UPDATE officers
SET biography = profiles.biography, notes = profiles.notes
FROM profiles
WHERE officers.id = profiles.id AND officers.biography = profiles.old_biography
  AND officers.notes LIKE '史料依据为《三国志》卷%';

UPDATE officers SET native_place = '吴郡富春', birth_year_estimated = 1
WHERE id = 'sun_quan' AND native_place = '扬州吴郡富春县'
  AND birth_year = 182 AND birth_year_estimated = 0;

WITH references_to_add(officer_id, book, chapter, title, note) AS (VALUES
 ('sun_jian', 'sanguozhi', '046', '《三国志》卷四十六，孙坚传', '载籍贯、早年历任县丞、讨黄巾、任长沙太守、阳人之战及襄阳战死。裴注并录不同卒年。'),
 ('sun_jian', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '载初平二年二月阳人之战，另记初平三年孙坚攻刘表，战殁于襄阳。'),
 ('sun_jian', 'sanguozhi', '050', '《三国志》卷五十，孙破虏吴夫人传', '载吴夫人与孙坚成婚、生四子一女，并曾助孙权处理军国事务。'),
 ('sun_ce', 'sanguozhi', '046', '《三国志》卷四十六，孙策传', '载兴平元年从袁术、渡江击刘繇与王朗、许贡客行刺、授孙权印绶及卒时年二十六。'),
 ('sun_ce', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '载兴平元年孙策破刘繇，建安五年许贡客射伤孙策，孙权接续其事业。'),
 ('sun_ce', 'sanguozhi', '054', '《三国志》卷五十四，周瑜传', '载孙策与周瑜少时相好、周瑜助孙策渡江、孙策纳大桥。'),
 ('sun_quan', 'sanguozhi', '047', '《三国志》卷四十七，吴主传', '载任阳羡长、接掌江东、赤壁之战、取荆州、称吴王与称帝、迁都建业及神凤元年四月卒。'),
 ('sun_quan', 'sanguozhi', '046', '《三国志》卷四十六，孙坚传、孙策传', '载孙权为孙坚之子，孙策临终授孙权印绶。'),
 ('sun_quan', 'sanguozhi', '048', '《三国志》卷四十八，孙亮传', '载孙亮为孙权幼子，神凤元年四月孙权薨后即位。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_086', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book WHEN 'sanguozhi' THEN '10a0b1ab3019d8821262f7402366d14fb4aaa102'
                 ELSE '6c40e804141fa7cbe686629373fe1cd9b3ad9b78' END ||
       '/OEBPS/Text/' || chapter || '.htm', 'High', note
FROM references_to_add
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET event_year = 194, faction_id = 'yuan_shu', city_id = 'shouchun',
    notes = '《孙策传》载兴平元年从袁术，领回孙坚旧部。游戏取正月，寿春见该传裴注引《江表传》。'
WHERE (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes) =
      ('start_sun_ce', 'sun_ce', 193, 1, 'Appear', 'sun_quan', 'jianye', '根据第一版历史目录生成的初始登场事件');

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES ('review_086_sun_ce_jiangdong', 'sun_ce', 195, 1, 'ServeFaction', 'sun_quan', 'jianye',
        '《孙策传》《周瑜传》载孙策渡江击刘繇，游戏约取 195 年正月，建业代表江东驻地。')
ON CONFLICT DO NOTHING;

WITH events(id, old_year, old_month, new_month, old_notes, notes) AS (VALUES
 ('start_sun_jian', 173, 1, 1, '根据第一版历史目录生成的初始登场事件',
  '《孙坚传》载其早年任县吏及从讨会稽。游戏以 173 年和建业作为登场安排。'),
 ('ad180_sun_jian_wu', 180, 1, 1, '太平道将兴剧本初始归属',
  '太平道将兴剧本将孙坚列为孙氏军君主，驻吴郡。史载这一时期孙坚历任县丞。'),
 ('death_sun_jian', 191, 12, 12, '根据人物死亡年生成的离场事件',
  '裴松之取初平二年，《孙坚传》和《献帝纪》作初平三年，《英雄记》作初平四年正月。游戏取 191 年岁末。'),
 ('death_sun_ce', 200, 12, 12, '根据人物死亡年生成的离场事件',
  '《孙策传》《献帝纪》记建安五年孙策遭许贡客袭击后去世。游戏取岁末。'),
 ('start_sun_quan', 200, 1, 1, '根据第一版历史目录生成的初始登场事件',
  '《吴主传》载孙权早年任阳羡长。官渡剧本从 200 年正月起把他列入孙策军中，安排驻建业。'),
 ('death_sun_quan', 252, 12, 4, '根据人物死亡年生成的离场事件',
  '《吴主传》载神凤元年夏四月孙权薨，年七十一。')
)
UPDATE officer_life_events AS event
SET event_month = events.new_month, notes = events.notes
FROM events
WHERE (event.id, event.event_year, event.event_month, event.notes) =
      (events.id, events.old_year, events.old_month, events.old_notes);

UPDATE officer_relationships
SET confidence = 'High', notes = '《孙坚传》载孙策、孙权均为孙坚与吴夫人所生，孙策为兄。',
    source = 'service_chronology_086'
WHERE (source_officer_id, target_officer_id) IN (('sun_ce', 'sun_quan'), ('sun_quan', 'sun_ce'))
  AND relationship_kind = 'Sibling' AND source = 'characters_of_the_three_kingdoms';

UPDATE officer_relationships
SET confidence = 'High', notes = '《孙坚传》载孙权为孙坚之子，称帝后追谥孙坚为武烈皇帝。',
    source = 'service_chronology_086'
WHERE (source_officer_id, target_officer_id, relationship_kind, source) =
      ('sun_quan', 'sun_jian', 'ParentChild', 'characters_of_the_three_kingdoms');

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('sun_ce', 'lady_wu_sunjian', 'ParentChild', 'High', '《孙坚传》裴注载孙策为吴夫人所生。', 'service_chronology_086'),
 ('lady_wu_sunjian', 'sun_ce', 'ParentChild', 'High', '《孙坚传》裴注载吴夫人生孙策。', 'service_chronology_086'),
 ('sun_quan', 'lady_wu_sunjian', 'ParentChild', 'High', '《孙坚传》裴注载孙权为吴夫人所生。', 'service_chronology_086'),
 ('lady_wu_sunjian', 'sun_quan', 'ParentChild', 'High', '《孙坚传》裴注载吴夫人生孙权。', 'service_chronology_086')
ON CONFLICT DO NOTHING;
