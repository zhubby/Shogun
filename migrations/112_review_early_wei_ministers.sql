WITH profiles(id, old_biography, old_notes, biography, notes) AS (VALUES
 ('hua_xin',
  '华歆字子鱼，平原高唐人。汉末任豫章太守，孙策入境后相迎，后应征归曹。曹魏建立后历任司徒、太尉，曾劝明帝节制劳役。',
  '史料依据为《三国志》卷十三，魏书十三　锺繇华歆王朗传第十三。太和五年十二月卒，公历换算至232年初。',
  '华歆字子鱼，平原高唐人。何进辅政时征为尚书郎。董卓迁都后，他经南阳到徐州，受太傅马日磾征辟，后任豫章太守。孙策进入豫章时，华歆出迎。孙策死后，曹操在官渡上表征召华歆，孙权同意放行。华歆任议郎、参司空军事，后接替荀彧任尚书令。曹丕称帝后任他为司徒，曹叡即位后转任太尉。魏攻蜀时，华歆上疏劝明帝停兵养民。太和五年十二月去世。',
  '《华歆传》裴注引《魏书》记享年七十五。游戏沿用 232 年卒，对应太和五年岁末。190 年以洛阳表示早年任事，193 年正月、200 年十月分别代表赴豫章和应征入许，确切任官年月缺载。'),
 ('wang_lang',
  '王朗字景兴，东海郯人，治经。任会稽太守时曾抵御孙策，失利后辗转归曹。入魏历任司空、司徒，曾就刑法、政务上书。',
  '史料依据为《三国志》卷十三，魏书十三　锺繇华歆王朗传第十三。本传记太和二年卒；诸葛亮在阵前骂死王朗是演义情节。',
  '王朗字景兴，东海郡人，曾从太尉杨赐学经。陶谦任徐州刺史时，他任治中，与赵昱劝陶谦向长安的天子遣使奉章，朝廷任他为会稽太守。孙策渡江后，王朗举兵抵御，兵败渡海至东冶，随后归降。曹操上表征召他，他辗转北归，历任谏议大夫、魏郡太守、大理等职，断狱主张慎刑。曹丕称帝后任司空，曹叡时迁司徒，228 年十一月去世。',
  '《王朗传》正文记东海郡，生年缺载。190 年彭城代表徐州任所，193 年正月代表会稽赴任。裴注引《汉晋春秋》记 198 年受征，本传称多年才到，游戏取 201 年入许。《明帝纪》记卒月，阵前与诸葛亮交锋为演义情节。'),
 ('sima_lang',
  '司马朗字伯达，司马懿之兄。汉末避乱后为曹操任用，历任县令、兖州刺史。随军至居巢时疫病流行，他往来探视并发放药物，自己染病而卒。',
  '史料依据为《三国志》卷十五，魏书十五　刘司马梁张温贾传第十五。本传记建安二十二年卒，生年据享年。',
  '司马朗字伯达，河内温县人，是司马懿的长兄。董卓迁都时，司马朗护送家人离开洛阳，后带宗族避乱黎阳，再归故里。受曹操征辟后，历任成皋令、堂阳长、元城令和丞相主簿，后来任兖州刺史。217 年，他随夏侯惇、臧霸等出征，军至居巢，疫病蔓延。他亲自巡视士卒并送去医药，随后染病去世。',
  '171 年据《司马朗传》所记卒年与享年四十七折算。本传所记受辟年龄与曹操任司空的年代有出入，游戏依《武帝纪》安排 196 年末入曹，以陈留为编组地。卒月缺载，游戏取岁末。'),
 ('jia_kui',
  '贾逵字梁道，河东襄陵人。先治地方，后奉曹操参与平定关中。任豫州刺史时在吴魏边境整军、兴修水道。石亭败后率部署掩护曹休退兵。',
  '史料依据为《三国志》卷十五，魏书十五　刘司马梁张温贾传第十五。太和二年卒，生年据享年折算。',
  '贾逵字梁道，河东襄陵人，初名衢。早年为郡吏、守绛邑长，抵御郭援，城陷后被俘，获救后受到钟繇举荐。曹操征马超时任他为弘农太守，后改任丞相主簿。曹操死后，他主持丧事，护送梓宫回邺。曹丕任他为豫州刺史，他整饬军备、修陂开渠。228 年曹休在石亭战败，贾逵抢先占据夹石，接济兵粮，使曹休所部得以撤出。贾逵随后病卒。',
  '174 年据裴注引《魏书》所记享年五十五折算。游戏约于 203 年从许昌登场，以钟繇举荐为依据。220 年末移驻谯代表豫州任事，卒月缺载，取岁末。'),
 ('jiang_ji',
  '蒋济字子通，楚国平阿人。曹操时以假报援兵解合肥之急，后参与魏朝边防谋议。高平陵之变时随司马懿行事，嘉平元年卒。',
  '史料依据为《三国志》卷十四，魏书十四　程郭董刘蒋刘传第十四。本传记其早年为郡计吏、州别驾。',
  '蒋济字子通，楚国平阿人，早年为郡计吏、州别驾。208 年孙权围合肥，蒋济使对方相信曹军援兵已近，孙权遂撤围。219 年关羽围樊城，蒋济与司马懿劝曹操联络孙权，从后方牵制关羽。曹丕时他任东中郎将，后来移运受阻的战船入淮。曹叡时曾上疏劝减征役，曹芳即位后累官太尉。249 年他随司马懿屯洛水浮桥，参与高平陵之变，同年四月去世。',
  '生年与早期任官年月缺载。208 年正月为赤壁剧本排期，以陈城代表曹氏可用的淮北驻地。249 年四月卒见《三少帝纪》。')
)
UPDATE officers AS officer
SET biography = CASE WHEN officer.biography = profiles.old_biography THEN profiles.biography ELSE officer.biography END,
    notes = CASE WHEN officer.notes = profiles.old_notes THEN profiles.notes ELSE officer.notes END
FROM profiles
WHERE officer.id = profiles.id
  AND (officer.biography = profiles.old_biography OR officer.notes = profiles.old_notes);

WITH sources(officer_id, chapter, title, note) AS (VALUES
 ('hua_xin', '013', '《三国志》卷十三，华歆传', '载早年官历、豫章、官渡受征、在魏任官及卒年。'),
 ('hua_xin', '003', '《三国志》卷三，明帝纪', '载太和五年十二月戊午，太尉华歆去世。'),
 ('wang_lang', '013', '《三国志》卷十三，王朗传', '载徐州与会稽经历、辗转应征与入魏官职。'),
 ('wang_lang', '003', '《三国志》卷三，明帝纪', '记太和二年十一月司徒王朗去世。'),
 ('sima_lang', '015', '《三国志》卷十五，司马朗传', '载自洛阳避乱、治县、任兖州刺史、居巢照料染疫士卒及病卒。'),
 ('sima_lang', '001', '《三国志》卷一，武帝纪', '载曹操于建安元年任司空，建安二十二年春军至居巢。'),
 ('jia_kui', '015', '《三国志》卷十五，贾逵传', '载绛邑、弘农、豫州水利和夹石救曹休，裴注记享年。'),
 ('jia_kui', '003', '《三国志》卷三，明帝纪', '载太和二年曹休在石亭战败。'),
 ('jiang_ji', '014', '《三国志》卷十四，蒋济传', '载合肥解围、樊城谋议、江淮军务及高平陵事变。'),
 ('jiang_ji', '004', '《三国志》卷四，齐王芳纪', '载嘉平元年四月丙子，太尉蒋济去世。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_112', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' ||
       chapter || '.htm', 'High', note
FROM sources WHERE TRUE
ON CONFLICT DO NOTHING;

WITH starts(id, year, month, faction, city, notes) AS (VALUES
 ('hua_xin', 190, 1, 'wild', 'luoyang', '《华歆传》记何进征华歆为尚书郎。讨董开局以洛阳在野代表其京师经历。'),
 ('wang_lang', 190, 1, 'tao_qian', 'pengcheng', '《王朗传》记王朗为陶谦治中。游戏以彭城为讨董剧本开局驻地。'),
 ('sima_lang', 196, 12, 'cao_cao', 'chenliu', '司马朗为曹操所辟。《武帝纪》载建安元年曹操任司空，游戏取岁末。'),
 ('jia_kui', 203, 1, 'cao_cao', 'xuchang', '《贾逵传》载郭援兵败后，钟繇赴许举荐贾逵。游戏约取 203 年正月。'),
 ('jiang_ji', 208, 1, 'cao_cao', 'chen', '以合肥解围所在的 208 年安排登场，开局陈城代表曹氏势力淮北驻地。')
)
UPDATE officer_life_events AS event
SET event_year = starts.year, event_month = starts.month, faction_id = starts.faction,
    city_id = starts.city, notes = starts.notes
FROM starts
WHERE event.id = 'expansion_003_start_' || starts.id
  AND (event.officer_id, event.event_year, event.event_month, event.event_kind, event.faction_id, event.city_id, event.loyalty, event.notes) =
      (starts.id, 190, 1, 'Appear', 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件')
  AND event.requires_defeated_faction_id IS NULL;

WITH stages(event_id, officer_id, start_city, year, month, kind, faction, city, notes) AS (VALUES
 ('review_112_hua_xin_yuzhang', 'hua_xin', 'luoyang', 193, 1, 'ServeFaction', 'wild', 'yuzhang',
  '《华歆传》记出任豫章太守。游戏约取 193 年，按汉廷所任的地方官登记为在野。'),
 ('review_112_hua_xin_xuchang', 'hua_xin', 'luoyang', 200, 10, 'ServeFaction', 'cao_cao', 'xuchang',
  '曹操在官渡上表征华歆。赴许确月缺载，游戏约取十月。'),
 ('review_112_wang_lang_kuaiji', 'wang_lang', 'pengcheng', 193, 1, 'ServeFaction', 'wild', 'kuaiji',
  '《王朗传》记陶谦遣使奉章后，朝廷任王朗为会稽太守。游戏约取 193 年，以在野表示汉廷所任的地方官。'),
 ('review_112_wang_lang_xuchang', 'wang_lang', 'pengcheng', 201, 1, 'ServeFaction', 'cao_cao', 'xuchang',
  '裴注引《汉晋春秋》记建安三年受征，本传记积年乃至。游戏约定 201 年初抵许。'),
 ('review_112_jia_kui_qiao', 'jia_kui', 'xuchang', 220, 12, 'MoveToCity', 'cao_cao', 'qiao',
  '《贾逵传》载曹丕行至谯时，以贾逵为豫州刺史。游戏约取 220 年岁末。')
)
INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
SELECT stages.event_id, stages.officer_id, stages.year, stages.month, stages.kind,
       stages.faction, stages.city, previous.loyalty, stages.notes
FROM stages JOIN officer_life_events AS previous ON previous.id = 'expansion_003_start_' || stages.officer_id
WHERE previous.officer_id = stages.officer_id AND previous.city_id = stages.start_city
  AND NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE existing.officer_id = stages.officer_id AND existing.event_kind = stages.kind
      AND (existing.event_year, existing.event_month) = (stages.year, stages.month)
  )
ON CONFLICT DO NOTHING;

WITH deaths(id, year, month, notes) AS (VALUES
 ('hua_xin', 232, 1, '《明帝纪》载太和五年十二月华歆去世，游戏按公历年份记在 232 年初。'),
 ('wang_lang', 228, 11, '《明帝纪》载太和二年十一月司徒王朗去世。'),
 ('sima_lang', 217, 12, '《司马朗传》载建安二十二年于居巢染疫而卒，月份缺载，游戏取岁末。'),
 ('jia_kui', 228, 12, '《贾逵传》载石亭战事后病卒，月份缺载，游戏取岁末。'),
 ('jiang_ji', 249, 4, '《齐王芳纪》载嘉平元年四月丙子，太尉蒋济去世。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, notes)
SELECT 'review_112_death_' || deaths.id, deaths.id, deaths.year, deaths.month, 'Die', deaths.notes
FROM deaths
JOIN officers AS officer ON officer.id = deaths.id AND officer.death_year = deaths.year
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events WHERE officer_id = deaths.id AND event_kind = 'Die'
)
ON CONFLICT DO NOTHING;

-- Keep the new service postings instead of the old treasury-balancing placements.
DELETE FROM scenario_officer_postings AS posting
WHERE posting.scenario_id IN ('ad208', 'ad220')
  AND (posting.faction_id, posting.source_city_id) = ('cao_cao', 'xuchang')
  AND (posting.officer_id, posting.city_id) IN (('hua_xin', 'shanyang'), ('wang_lang', 'dongping'))
  AND EXISTS (
    SELECT 1 FROM officer_life_events AS entry
    WHERE entry.id = 'review_112_' || posting.officer_id || '_xuchang'
      AND (entry.officer_id, entry.event_kind, entry.faction_id, entry.city_id) =
          (posting.officer_id, 'ServeFaction', 'cao_cao', 'xuchang')
  );
