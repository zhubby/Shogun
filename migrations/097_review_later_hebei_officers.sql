WITH profiles(id, old_biography, biography, old_notes, notes) AS (VALUES
 ('feng_ji',
  '逢纪字元图，南阳人，跟随袁绍经营河北，曾建议从韩馥手中取冀州。袁绍死后，他与审配拥立袁尚，袁谭因求援不获杀逢纪。',
  '逢纪字元图。袁绍离开董卓时，逢纪与许攸一同随他到冀州。191 年，逢纪建议借公孙瓒南下之势，说服韩馥交出冀州。袁绍准备南攻曹操时，命逢纪与审配统理军事。两人原有嫌隙，官渡败后有人以审配之子被俘为由劝袁绍撤换审配，逢纪仍出言为他辩护。202 年袁绍死后，两人拥立袁尚。袁尚派逢纪随袁谭驻守黎阳，后来袁谭请求增兵未获准，迁怒杀了逢纪。',
  '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。字与籍贯见本传裴注。',
  '字见裴注引《英雄记》。旧档籍贯作南阳，两部本传及所引《英雄记》未见明确籍贯。生年缺载。游戏以渤海起兵的阶段安排登场，卒月依黎阳交战的次序约取 202 年九月。'),
 ('jiang_yiqu',
  '蒋义渠是袁绍部将。袁绍从官渡败退渡河，率少数骑兵到蒋义渠营中，借其军营召集散兵，再退回河北。',
  '蒋义渠是袁绍部将。200 年官渡军败，袁绍与袁谭渡过黄河，到黎阳北岸投蒋义渠的军营。蒋义渠把营帐让给袁绍，请他发布号令。溃散的将士得知袁绍的下落，陆续前来归队。',
  '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。该段以后官职和生卒未详。',
  '蒋义渠接应袁绍的经过见《后汉书·袁绍传》。字号、籍贯、生卒年和此后的经历缺载。190 年及 200 年开局以河间为剧本驻地。'),
 ('lu_kuang',
  '吕旷原为袁氏方面将领。袁谭与袁尚争斗时，他与吕翔率众归曹，各受列侯封爵。',
  '吕旷是东平人，曾在袁尚军中领兵。203 年袁谭被困平原，曹操率军北上，袁尚撤回邺城。吕旷与吕翔屯于阳平，带兵投奔曹操，受封列侯。袁谭私下给吕旷将军印绶，吕旷将印绶送交曹操，曹操由此得知袁谭仍在联络部众。',
  '史料依据为《三国志》卷一，魏书一　武帝纪第一。《三国演义》写其战死于赵云枪下，具体卒年不见史载。',
  '《武帝纪》以东平称吕旷，字号、生卒年和两吕间的亲属关系缺载。190 年与 200 年开局驻河间，转仕以东平城代表阳平一带。赵云杀吕旷见于《三国演义》。'),
 ('lu_xiang',
  '吕翔原为袁氏方面将领。在袁谭、袁尚交兵时，他与吕旷率部投奔曹操，得到封爵。',
  '吕翔是东平人，曾在袁尚军中领兵。203 年，袁尚因曹操北上而撤去平原之围，吕翔与吕旷屯阳平，带兵归降曹操，受封列侯。《袁绍传》记袁谭后来私铸将军印，试图笼络两人，曹操察觉了袁谭的用意。',
  '史料依据为《三国志》卷一，魏书一　武帝纪第一。小说另写吕翔死于张飞之手，史书记载没有这一经过。',
  '《三国志》作吕翔，《后汉书》卷七十四下同一处作高翔，游戏从《三国志》。字号、生卒年缺载。190 年与 200 年开局驻即墨，转仕以东平城代表阳平一带。张飞杀吕翔见于《三国演义》。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profiles.old_biography THEN profiles.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profiles.old_notes THEN profiles.notes ELSE officers.notes END
FROM profiles
WHERE officers.id = profiles.id;

UPDATE officers
SET native_place = NULL
WHERE id = 'feng_ji' AND native_place = '南阳'
  AND notes = '字见裴注引《英雄记》。旧档籍贯作南阳，两部本传及所引《英雄记》未见明确籍贯。生年缺载。游戏以渤海起兵的阶段安排登场，卒月依黎阳交战的次序约取 202 年九月。';

UPDATE officers SET native_place = '东平'
WHERE id IN ('lu_kuang', 'lu_xiang') AND native_place IS NULL;

WITH sources(officer_id, book, chapter, title, note) AS (VALUES
 ('feng_ji', 'sanguozhi', '006', '《三国志》卷六，袁绍传', '载逢纪随袁绍至冀州、献取冀州之策、为审配辩护、拥立袁尚与被袁谭所杀。'),
 ('feng_ji', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载初平二年七月袁绍取得冀州，建安七年九月曹操北征袁谭。'),
 ('feng_ji', 'houhanshu', '074', '《后汉书》卷七十四上，袁绍传', '载逢纪字元图、参与接掌冀州、任护军并与审配拥立袁尚。'),
 ('feng_ji', 'houhanshu', '074b', '《后汉书》卷七十四下，袁绍传附袁谭', '载逢纪受命随袁谭到黎阳，增兵未获准后被袁谭所杀。'),
 ('jiang_yiqu', 'houhanshu', '074', '《后汉书》卷七十四上，袁绍传', '载袁绍官渡败后到黎阳北岸，蒋义渠让出营帐，袁军残部闻讯归集。'),
 ('jiang_yiqu', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载建安五年十月军败后袁绍、袁谭渡河北返。'),
 ('lu_kuang', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载东平吕旷与吕翔屯阳平率众归降并封列侯，裴注引《魏书》载吕旷将袁谭私赠的印绶交给曹操。'),
 ('lu_kuang', 'sanguozhi', '006', '《三国志》卷六，袁绍传附袁谭', '载吕旷与吕翔在袁尚自平原撤回后归曹，袁谭私铸印绶。'),
 ('lu_xiang', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载东平吕翔于建安八年冬与吕旷自阳平率部归降，封列侯。'),
 ('lu_xiang', 'sanguozhi', '006', '《三国志》卷六，袁绍传附袁谭', '载袁尚将领吕翔与吕旷转附曹操、袁谭私铸将军印。'),
 ('lu_xiang', 'houhanshu', '074b', '《后汉书》卷七十四下，袁绍传附袁谭', '记袁尚将领吕旷与高翔归曹。《三国志》同一事件作吕翔。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_097', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
           ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102'
       END || '/OEBPS/Text/' || chapter || '.htm',
       'High', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_external_ids
SET notes = CASE officer_id
    WHEN 'feng_ji' THEN '裴注引《英雄记》载字元图。'
    ELSE '本传简记袁绍与袁谭渡河，蒋义渠接应详见《后汉书·袁绍传》。'
END
WHERE source = 'biography_review_024' AND external_id = '《三国志》卷六，魏书六　董二袁刘传第六'
  AND (officer_id, notes) IN (
    ('feng_ji', '字与籍贯见本传裴注。'),
    ('jiang_yiqu', '该段以后官职和生卒未详。')
  );

WITH roster_entries(officer_id, city_id, note) AS (VALUES
 ('feng_ji', 'nanpi', '逢纪随袁绍出奔冀州，游戏以讨董开局的南皮代表其渤海驻地。'),
 ('jiang_yiqu', 'ye', '史载蒋义渠在官渡战后接应袁绍。入仕年份缺载，游戏约在 190 年安排他登场，早期开局将他部署在河间。'),
 ('lu_kuang', 'ye', '吕旷入仕年份缺载。游戏约在 190 年安排登场，早期开局安排他驻守河间。'),
 ('lu_xiang', 'ye', '吕翔入仕年份缺载。游戏约在 190 年安排登场，早期开局安排他驻守即墨。')
)
UPDATE officer_life_events
SET city_id = roster_entries.city_id, notes = roster_entries.note
FROM roster_entries
WHERE officer_life_events.id = 'expansion_003_start_' || roster_entries.officer_id
  AND officer_life_events.officer_id = roster_entries.officer_id
  AND (event_year, event_month, event_kind, faction_id, officer_life_events.city_id, loyalty, notes) =
      (190, 1, 'Appear', 'yuan_shao', 'ye', 76, 'expansion_003 扩充人物初始登场事件')
  AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_097_feng_ji_ye', 'feng_ji', 191, 7, 'MoveToCity', 'yuan_shao', 'ye',
  '初平二年袁绍接掌冀州。游戏按七月以邺代表冀州驻地。'),
 ('review_097_feng_ji_death', 'feng_ji', 202, 9, 'Die', NULL, NULL,
  '袁谭屯黎阳时，因向袁尚求援未果而杀逢纪。确切月份缺载，游戏约取曹操秋征黎阳的阶段。'),
 ('review_097_lu_kuang_cao', 'lu_kuang', 203, 10, 'ServeFaction', 'cao_cao', 'dongping',
  '《武帝纪》记建安八年冬吕旷在阳平率部归曹，游戏随曹军北上取十月，以东平表示其驻地。'),
 ('review_097_lu_xiang_cao', 'lu_xiang', 203, 10, 'ServeFaction', 'cao_cao', 'dongping',
  '《武帝纪》记建安八年冬吕翔与吕旷同归曹操，游戏随曹军北上取十月，以东平表示其驻地。')
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET target_officer_id = 'yuan_shang', notes = '曾为袁尚将领，建安八年冬改投曹操。', source = 'service_chronology_097'
WHERE target_officer_id = 'yuan_shao' AND relationship_kind = 'RulerSubject'
  AND confidence = 'High' AND source = 'manual_curated'
  AND (source_officer_id, notes) IN (
    ('lu_kuang', '吕旷为袁氏旧将，袁谭、袁尚败后转附曹操。'),
    ('lu_xiang', '吕翔为袁氏旧将，与吕旷一同归附曹操，见于河北平定过程。')
  )
  AND NOT EXISTS (
    SELECT 1 FROM officer_relationships AS existing
    WHERE existing.source_officer_id = officer_relationships.source_officer_id
      AND existing.target_officer_id = 'yuan_shang' AND existing.relationship_kind = 'RulerSubject'
  );

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('feng_ji', 'yuan_shang', 'RulerSubject', 'High', '逢纪与审配拥立袁尚，受命随袁谭驻守黎阳。', 'service_chronology_097'),
 ('lu_kuang', 'cao_cao', 'RulerSubject', 'High', '吕旷在阳平率部归曹后受封列侯，并将袁谭私送的印绶交给曹操。', 'service_chronology_097'),
 ('lu_xiang', 'cao_cao', 'RulerSubject', 'High', '吕翔与吕旷同在阳平率部归曹，受封列侯。', 'service_chronology_097')
ON CONFLICT DO NOTHING;
