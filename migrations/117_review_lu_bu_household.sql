WITH profiles(id, old_biography, old_notes, biography, notes) AS (VALUES
 ('lady_yan_lubu',
  '严氏是《三国演义》中吕布之妻。下邳被围时她劝吕布留在城内，反对他把家人托付陈宫。',
  '演义依据为《三国演义》第十九回　下邳城曹操鏖兵　白门楼吕布殒命。《吕布传》也有吕布妻劝阻出城的记载，但未写她姓严。',
  '《三国演义》写严氏是吕布的正妻，育有一女。袁术遣人来为儿子求亲时，严氏赞成联姻。曹操围下邳，吕布欲出城并将城防交给陈宫、高顺。严氏忧心二人无法同守，又提起自己曾在长安靠庞舒藏匿才得脱身，劝吕布留下。',
  '姓严及母女关系见《三国演义》第十六、十九回。《吕布传》裴注也记吕布妻劝阻出城，但未记她的姓名。游戏约于 192 年在长安登场，随后以濮阳和下邳代表家眷随军所居。生卒及下邳失守后的经历缺载。'),
 ('lady_cao_lu',
  '曹氏见于吕布家室的通俗叙事。史书记录吕布妻在下邳被围时劝其不要轻易离城，却未记她的姓氏。',
  '传说依据为《三国志》卷七，魏书七　吕布张邈臧洪传第七。现有曹氏称谓缺少正史支持，游戏人物与吕布家室异说并存。',
  '《三国演义》写曹氏是曹豹之女。吕布寓居小沛时，娶她为次妻。曹豹与张飞争执时曾提及这门亲事。袁术派人到徐州为儿子求亲时，曹氏已经去世，未留子女。',
  '事见《三国演义》第十四、十六回。《吕布传》裴注所引《英雄记》记曹豹在下邳与张飞相争，未载这门婚事。游戏约取 196 年在小沛登场，以彭城代表小沛，197 年初按小说情节离场。小说未给出出生和去世的具体年月。'),
 ('lu_lingqi',
  '吕布曾与袁术商议联姻，拟以女儿嫁袁术之子，后又改变决定。吕玲绮是以这位吕布之女为原型的近现代通俗创作姓名。',
  '创作依据为《三国志》卷七，魏书七　吕布张邈臧洪传第七。《吕布传》未载该女个人名、生卒或从军事迹。',
  '吕玲绮是游戏采用的通俗创作姓名，原型是《吕布传》所载吕布之女。袁术为儿子求娶她，吕布起初应允。女儿出发后，吕布听从陈珪劝说将她追回，断绝婚约。《英雄记》记曹操围下邳时，吕布为争取袁术来援，夜间亲自护送女儿出城，遇阻返回。',
  '正史未载她的本名、生卒或从军经历。母亲为严氏见《三国演义》第十六回，游戏中的武将能力属于创作设定。游戏取 197 年袁术求亲阶段安排在下邳登场。'),
 ('diao_chan',
  '貂蝉在《三国演义》中是王允府上的歌伎。王允安排她分别接近吕布和董卓，借二人矛盾推动吕布杀董卓。',
  '演义依据为《三国演义》第八回　王司徒巧使连环计　董太师大闹凤仪亭。《三国志·吕布传》仅记吕布与董卓侍婢私通，未载貂蝉姓名及连环计。',
  '《三国演义》写貂蝉幼年进入王允府，习学歌舞，王允待她如亲女。王允提出连环计，她答应协助，先与吕布相见，后被送入董卓府。董卓在凤仪亭撞见两人私会，与吕布决裂。董卓死后，吕布到郿坞接走貂蝉。曹操围下邳时，貂蝉也劝吕布不要轻易出城。',
  '连环计见《三国演义》第八、九回，小说第十九回仍写到她。《吕布传》记吕布与董卓侍婢私通，侍婢姓名缺载。游戏按诛董发生于 192 年四月安排长安的情节，三月入董府为剧本排期。生卒与下邳之战后的经历缺载。')
)
UPDATE officers AS officer
SET biography = CASE WHEN officer.biography = profiles.old_biography THEN profiles.biography ELSE officer.biography END,
    notes = CASE WHEN officer.notes = profiles.old_notes THEN profiles.notes ELSE officer.notes END
FROM profiles
WHERE officer.id = profiles.id
  AND (officer.biography = profiles.old_biography OR officer.notes = profiles.old_notes);

UPDATE officers
SET confidence = 'Low'
WHERE id = 'lady_cao_lu' AND confidence = 'Medium';

UPDATE officer_tags
SET tag_id = 'basis:romance'
WHERE officer_id = 'lady_cao_lu' AND tag_id = 'basis:tradition'
  AND NOT EXISTS (
      SELECT 1 FROM officer_tags WHERE officer_id = 'lady_cao_lu' AND tag_id = 'basis:romance'
  );

WITH sources(officer_id, book, revision, page, title, confidence, note) AS (VALUES
 ('lady_yan_lubu', 'sanguoyanyi', '761813427eb5685c395804493f9fbd7ad8dc7d8d', '392.html',
  '《三国演义》第十六回', 'Low', '写严氏为吕布正妻，生一女，并赞成与袁术联姻。'),
 ('lady_yan_lubu', 'sanguoyanyi', '761813427eb5685c395804493f9fbd7ad8dc7d8d', '395.html',
  '《三国演义》第十九回', 'Low', '写严氏劝吕布留在下邳，提起昔日庞舒在长安藏匿她。'),
 ('lady_yan_lubu', 'sanguozhi', '10a0b1ab3019d8821262f7402366d14fb4aaa102', '007.htm',
  '《三国志》卷七，吕布传', 'Medium', '裴注引《英雄记》《魏氏春秋》载吕布妻劝阻吕布出城，姓名缺载。'),
 ('lady_cao_lu', 'sanguoyanyi', '761813427eb5685c395804493f9fbd7ad8dc7d8d', '390.html',
  '《三国演义》第十四回', 'Low', '写曹豹对张飞称吕布是自己的女婿。'),
 ('lady_cao_lu', 'sanguoyanyi', '761813427eb5685c395804493f9fbd7ad8dc7d8d', '392.html',
  '《三国演义》第十六回', 'Low', '写吕布居小沛时娶曹豹之女为次妻，记她早亡无出。'),
 ('lady_cao_lu', 'sanguozhi', '10a0b1ab3019d8821262f7402366d14fb4aaa102', '007.htm',
  '《三国志》卷七，吕布传', 'Medium', '裴注引《英雄记》载曹豹与张飞相争，未见曹豹与吕布联姻的记载。'),
 ('lu_lingqi', 'sanguozhi', '10a0b1ab3019d8821262f7402366d14fb4aaa102', '007.htm',
  '《三国志》卷七，吕布传', 'High', '记陈珪劝吕布追回女儿、断绝婚约，裴注引《英雄记》记吕布夜送其女出城未果。'),
 ('lu_lingqi', 'sanguoyanyi', '761813427eb5685c395804493f9fbd7ad8dc7d8d', '392.html',
  '《三国演义》第十六回', 'Low', '称吕布之女为严氏所生，未写姓名。'),
 ('diao_chan', 'sanguoyanyi', '761813427eb5685c395804493f9fbd7ad8dc7d8d', '384.html',
  '《三国演义》第八回', 'Low', '写貂蝉入王允府习歌舞，参与连环计并在凤仪亭与吕布相会。'),
 ('diao_chan', 'sanguoyanyi', '761813427eb5685c395804493f9fbd7ad8dc7d8d', '385.html',
  '《三国演义》第九回', 'Low', '写董卓伏诛后吕布到郿坞接走貂蝉。'),
 ('diao_chan', 'sanguoyanyi', '761813427eb5685c395804493f9fbd7ad8dc7d8d', '395.html',
  '《三国演义》第十九回', 'Low', '写貂蝉在下邳劝吕布不要轻身出城。'),
 ('diao_chan', 'sanguozhi', '10a0b1ab3019d8821262f7402366d14fb4aaa102', '007.htm',
  '《三国志》卷七，吕布传', 'High', '记吕布与董卓侍婢私通，侍婢姓名缺载。'),
 ('diao_chan', 'houhanshu', '6c40e804141fa7cbe686629373fe1cd9b3ad9b78', '009.htm',
  '《后汉书》卷九，献帝纪', 'High', '载初平三年四月诛董卓，为游戏排定演义情节提供时间基准。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_117', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' || revision || '/OEBPS/Text/' || page,
       confidence, note
FROM sources WHERE TRUE
ON CONFLICT DO NOTHING;

WITH starts(officer_id, old_loyalty, year, faction_id, city_id, note) AS (VALUES
 ('lady_yan_lubu', 76, 192, 'wild', 'changan', '《三国演义》第十九回写严氏曾在长安避难，游戏取 192 年初在长安登记。'),
 ('lady_cao_lu', 70, 196, 'lu_bu', 'pengcheng', '《三国演义》第十六回写吕布居小沛时娶曹氏，游戏约取 196 年初，以彭城代表小沛。'),
 ('lu_lingqi', 70, 197, 'lu_bu', 'xiapi', '《吕布传》载吕布与袁术议婚。游戏取 197 年初安排在下邳登场。'),
 ('diao_chan', 70, 192, 'wild', 'changan', '《三国演义》第八回写貂蝉在长安王允府中参与连环计，游戏取 192 年初。')
)
UPDATE officer_life_events AS event
SET event_year = starts.year, faction_id = starts.faction_id, city_id = starts.city_id, notes = starts.note
FROM starts
WHERE event.id = 'expansion_003_start_' || starts.officer_id
  AND (event.officer_id, event.event_year, event.event_month, event.event_kind, event.faction_id, event.city_id, event.loyalty, event.notes) =
      (starts.officer_id, 190, 1, 'Appear', 'lu_bu', 'puyang', starts.old_loyalty, 'expansion_003 扩充人物初始登场事件')
  AND event.requires_defeated_faction_id IS NULL;

WITH stages(id, officer_id, start_city, start_year, year, month, kind, faction_id, city_id, notes) AS (VALUES
 ('review_117_yan_puyang', 'lady_yan_lubu', 'changan', 192, 194, 6, 'ServeFaction', 'lu_bu', 'puyang',
  '《三国演义》第十九回写严氏在长安避难后与吕布重聚。游戏以吕布入兖州的 194 年安排家眷在濮阳重聚。'),
 ('review_117_yan_xiapi', 'lady_yan_lubu', 'changan', 192, 196, 6, 'MoveToCity', 'lu_bu', 'xiapi',
  '《三国演义》第十九回写严氏随吕布在下邳。游戏取吕布袭取下邳的阶段排定迁居。'),
 ('review_117_cao_departure', 'lady_cao_lu', 'pengcheng', 196, 197, 1, 'BecomeUnavailable', 'lu_bu', NULL,
  '《三国演义》第十六回写曹氏在议婚时已去世。游戏按剧情顺序取 197 年初离场。'),
 ('review_117_diao_chan_dong', 'diao_chan', 'changan', 192, 192, 3, 'ServeFaction', 'dong_zhuo', 'changan',
  '《三国演义》第八回写貂蝉进入董卓府。游戏将此段放在董卓被诛前一月。'),
 ('review_117_diao_chan_lu', 'diao_chan', 'changan', 192, 192, 4, 'ServeFaction', 'lu_bu', 'changan',
  '《三国演义》第九回写吕布在董卓死后接走貂蝉。游戏按《献帝纪》所载诛董月份排期，以长安代表郿坞。'),
 ('review_117_diao_chan_xiapi', 'diao_chan', 'changan', 192, 196, 6, 'MoveToCity', 'lu_bu', 'xiapi',
  '《三国演义》第十九回写貂蝉在下邳劝吕布留城，游戏取吕布袭取下邳阶段作为迁居排期。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT stages.id, stages.officer_id, stages.year, stages.month, stages.kind, stages.faction_id, stages.city_id, stages.notes
FROM stages
JOIN officer_life_events AS start ON
    (start.id, start.officer_id, start.event_year, start.event_kind, start.city_id) =
    ('expansion_003_start_' || stages.officer_id, stages.officer_id, stages.start_year, 'Appear', stages.start_city)
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE (existing.officer_id, existing.event_year, existing.event_month, existing.event_kind) =
          (stages.officer_id, stages.year, stages.month, stages.kind)
)
ON CONFLICT DO NOTHING;

WITH couples(officer_id, old_note, note) AS (VALUES
 ('lady_yan_lubu', '《三国演义》称吕布妻为严氏，史书只记吕布有妻，未载其姓。',
  '《三国演义》第十六回写严氏为吕布正妻，《吕布传》所载妻子姓名缺载。'),
 ('diao_chan', '关系取自《三国演义》的连环计叙事。',
  '《三国演义》第十六回写吕布纳貂蝉为妾。')
)
UPDATE officer_relationships AS relationship
SET notes = couples.note, source = 'service_chronology_117'
FROM couples
WHERE (relationship.relationship_kind, relationship.source, relationship.confidence, relationship.notes) =
      ('Spouse', 'biography_review_024', 'Low', couples.old_note)
  AND (relationship.source_officer_id, relationship.target_officer_id) IN
      ((couples.officer_id, 'lu_bu'), ('lu_bu', couples.officer_id));

WITH relationships(first, second, kind, note) AS (VALUES
 ('lady_cao_lu', 'lu_bu', 'Spouse', '《三国演义》第十六回写吕布娶曹豹之女为次妻。'),
 ('lady_yan_lubu', 'lu_lingqi', 'ParentChild', '《三国演义》第十六回写严氏是吕布之女的母亲，和游戏的吕玲绮形象相连。')
)
INSERT INTO officer_relationships (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
SELECT first, second, kind, 'Low', note, 'service_chronology_117' FROM relationships WHERE TRUE
UNION ALL
SELECT second, first, kind, 'Low', note, 'service_chronology_117' FROM relationships WHERE TRUE
ON CONFLICT DO NOTHING;
