WITH profiles(id, old_biography, biography, old_notes, notes) AS (VALUES
 ('chen_deng',
  '陈登字元龙，下邳淮浦人。曾协助刘备领徐州，后奉曹操任广陵太守，内应讨吕布。任内对抗孙氏军队。裴注引《魏略》《先贤行状》等补叙其政绩；《华佗传》载华佗为他诊治。',
  '陈登字元龙，下邳国淮浦县人，陈珪之子。二十五岁举孝廉，任东阳长。陶谦表他为典农校尉，他在徐州察看田土、兴修灌溉。陶谦去世后，陈登与糜竺等迎刘备领徐州。吕布据徐州时，陈登奉命赴许。曹操任他为广陵太守，令他暗中招合部众。曹军攻下邳，陈登领广陵兵为前锋，战后进为伏波将军。他曾在匡琦抵御孙氏军队，后迁东城太守。陈登曾请华佗诊治，后来旧疾复发，享年三十九。',
  '史料依据为《三国志》卷七，魏书七　吕布张邈臧洪传第七。各书对其任所与诊治细节分载，确切生卒未详。',
  '本传记享年三十九，生卒年缺载。180 年彭城驻地和迎刘备、领广陵的月份为剧本安排。匡琦攻守见裴注引《先贤行状》。'),
 ('chen_gui',
  '陈珪字汉瑜，陈登之父、沛相。他劝吕布拒绝与袁术结亲，又令陈登赴许与曹操联络。袁术军来攻时，陈珪建议分化对方将领。',
  '陈珪字汉瑜，下邳人，太尉陈球之侄、陈登之父，曾任沛相。袁术年轻时与他交好，后来写信邀他效力，又以他的儿子陈应作人质。陈珪回信拒绝。197 年，袁术称帝，遣韩胤迎娶吕布之女。陈珪劝吕布追回女儿，断绝婚约。陈登奉命赴许后，曹操加陈珪秩至中二千石。袁术遣张勋等进攻吕布，陈珪建议争取韩暹、杨奉。吕布用计，两人转而帮助他击败张勋。',
  '史料依据为《三国志》卷七，魏书七　吕布张邈臧洪传第七。同卷陈登籍贯据裴注所引，陈氏另有下邳记法。',
  '生卒年和任沛相年月缺载。180 年东海和 190 年下邳是徐州剧本的驻地安排。陈球、陈珪的亲属关系及袁术招揽事见《袁术传》。'),
 ('chen_gong',
  '陈宫字公台，东郡人。先随曹操，后与张邈等迎吕布入兖州。吕布据徐州后，他仍为其参谋。下邳被曹操攻破时，陈宫与吕布一同被处死。',
  '陈宫字公台，东郡武阳人。早年追随曹操。192 年刘岱战死，陈宫参与劝说兖州官员迎曹操领州。194 年曹操再征陶谦，留陈宫屯东郡。陈宫与张邈、张超等合谋迎吕布入兖州。吕布转入徐州后，陈宫继续为他献策。曹操围攻下邳，陈宫主张让吕布领兵出城、自己守城，相互策应。城破前陈宫被吕布部将缚交曹军，随后与吕布、高顺同被处死。',
  '史料依据为《三国志》卷七，魏书七　吕布张邈臧洪传第七。裴注《典略》作东郡人；明确县名及确切生年缺少直接史证。',
  '《后汉书》记为武阳人，《典略》记东郡。154 年为游戏估值。游戏以濮阳代表东郡驻地，约在 189 年岁末安排他投曹。卒期按下邳之战对应的 199 年初登记。'),
 ('gao_shun',
  '高顺是吕布部将，训练士卒严格，其精锐人称陷阵营。他曾领兵击败刘备与曹军援兵。下邳失守后与吕布、陈宫同被杀。',
  '高顺是吕布的部将。他治军严整，所领七百余人装备精良，号称陷阵营。196 年六月郝萌在下邳反叛，吕布逃入高顺营，高顺领兵平定叛乱。吕布随后疏远高顺，把他的部队交给亲戚魏续，临战仍让高顺领兵。198 年，高顺率军攻破刘备所守的沛城，击败曹操派来的援军。曹操进围下邳，高顺与陈宫被本军将领缚交曹军，城破后与吕布、陈宫同被处死。',
  '史料依据为《三国志》卷七，魏书七　吕布张邈臧洪传第七。陷阵营见裴注引《英雄记》。下邳城破在建安三年十二月，通常换算为公历199年初。',
  '字号、籍贯和生年缺载，160 年为游戏估值。游戏在有明确记载的下邳平叛时安排登场。三人遇害见《后汉书·吕布传》，游戏按同一月份登记。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profiles.old_biography THEN profiles.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profiles.old_notes THEN profiles.notes ELSE officers.notes END
FROM profiles
WHERE officers.id = profiles.id;

UPDATE officers SET native_place = '东郡武阳'
WHERE id = 'chen_gong' AND native_place = '东郡';

WITH sources(officer_id, book, chapter, title, note) AS (VALUES
 ('chen_deng', 'sanguozhi', '007', '《三国志》卷七，吕布传附陈登', '载广陵任职、与曹操谋吕布、加伏波将军和享年三十九。裴注引《先贤行状》记典农校尉及匡琦之战。'),
 ('chen_deng', 'sanguozhi', '029', '《三国志》卷二十九，华佗传', '载陈登患病、华佗诊治及疾病复发。'),
 ('chen_deng', 'sanguozhi', '032', '《三国志》卷三十二，先主传', '载陈登在陶谦死后劝刘备领徐州。'),
 ('chen_deng', 'sanguozhi', '046', '《三国志》卷四十六，孙策传', '裴注引《江表传》记陈登治射阳及孙策拟攻广陵。'),
 ('chen_gui', 'sanguozhi', '006', '《三国志》卷六，袁术传', '载陈珪任沛相，为陈球之侄，袁术以陈应为人质招揽陈珪及陈珪回书。'),
 ('chen_gui', 'sanguozhi', '007', '《三国志》卷七，吕布传', '载谏止袁术结亲、陈登使许后增秩及分化韩暹、杨奉的计策。'),
 ('chen_gui', 'houhanshu', '075', '《后汉书》卷七十五，吕布传', '载陈珪父子协调与曹操的关系，参与化解袁术来攻。'),
 ('chen_gong', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '裴注引《世语》记陈宫劝兖州官员迎曹操领州。本纪载陈宫叛迎吕布。'),
 ('chen_gong', 'sanguozhi', '007', '《三国志》卷七，吕布传', '载陈宫在下邳献策、被俘和遇害，裴注引《典略》记其字公台和早年经历。'),
 ('chen_gong', 'houhanshu', '075', '《后汉书》卷七十五，吕布传', '载陈宫为武阳人，曹操留他屯东郡，后与吕布一同被杀。'),
 ('gao_shun', 'sanguozhi', '007', '《三国志》卷七，吕布传', '裴注引《英雄记》载陷阵营、郝萌之乱及魏续接掌高顺部众。'),
 ('gao_shun', 'sanguozhi', '032', '《三国志》卷三十二，先主传', '载高顺攻沛城、破夏侯惇援兵，裴注引《英雄记》记破沛月份。'),
 ('gao_shun', 'houhanshu', '075', '《后汉书》卷七十五，吕布传', '载高顺在下邳遭本军将领所执，与吕布、陈宫一同被杀。'),
 ('gao_shun', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '载建安三年十二月癸酉曹操在徐州击破吕布，对应公历 199 年初。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_096', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
           ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102'
       END || '/OEBPS/Text/' || chapter || '.htm',
       'High', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH early_rosters(id, officer_id, year, city_id, loyalty, old_note, note) AS (VALUES
 ('ad180_chen_deng_pengcheng', 'chen_deng', 180, 'pengcheng', 82, '太平道将兴剧本初始归属',
  '180 年开局安排陈登驻彭城。史载他受陶谦表为典农校尉，具体任职年月缺载。'),
 ('ad180_chen_gui_donghai', 'chen_gui', 180, 'donghai', 80, '太平道将兴剧本初始归属',
  '180 年开局安排陈珪驻东海。史载他曾任沛相，早年官历和赴任年月缺载。'),
 ('expansion_003_start_chen_deng', 'chen_deng', 190, 'xiapi', 76, 'expansion_003 扩充人物初始登场事件',
  '190 年开局以下邳代表陈登在徐州的驻地，史载陶谦表陈登为典农校尉。'),
 ('expansion_003_start_chen_gui', 'chen_gui', 190, 'xiapi', 76, 'expansion_003 扩充人物初始登场事件',
  '190 年开局以下邳为陈珪驻地。史载陈珪为下邳人，后来任沛相。')
)
UPDATE officer_life_events
SET notes = early_rosters.note
FROM early_rosters
WHERE (officer_life_events.id, officer_life_events.officer_id, event_year, event_month, faction_id,
       officer_life_events.city_id, officer_life_events.loyalty, notes) =
      (early_rosters.id, early_rosters.officer_id, early_rosters.year, 1, 'tao_qian',
       early_rosters.city_id, early_rosters.loyalty, early_rosters.old_note)
  AND event_kind IN ('Appear', 'ServeFaction') AND requires_defeated_faction_id IS NULL;

WITH entries(id, officer_id, old_year, year, month, faction_id, city_id, note) AS (VALUES
 ('start_chen_gong', 'chen_gong', 172, 189, 12, 'cao_cao', 'puyang',
  '《典略》记陈宫早年随曹操。初从年月缺载，游戏约取 189 年岁末，以濮阳代表东郡。'),
 ('start_gao_shun', 'gao_shun', 178, 196, 6, 'lu_bu', 'xiapi',
  '裴注引《英雄记》载建安元年六月，郝萌在下邳叛吕布，高顺领兵平乱。游戏据此安排登场。')
)
UPDATE officer_life_events
SET event_year = entries.year, event_month = entries.month,
    faction_id = entries.faction_id, city_id = entries.city_id, notes = entries.note
FROM entries
WHERE (officer_life_events.id, officer_life_events.officer_id, event_year, event_month, event_kind,
       officer_life_events.faction_id, officer_life_events.city_id, notes) =
      (entries.id, entries.officer_id, entries.old_year, 1, 'Appear', 'lu_bu', 'puyang',
       '根据第一版历史目录生成的初始登场事件')
  AND loyalty IS NULL AND requires_defeated_faction_id IS NULL;

UPDATE officer_life_events
SET event_year = 199, event_month = 1,
    notes = '《吕布传》载随吕布在下邳兵败后被杀，游戏按《献帝纪》所记下邳之战对应的公历月份登记。'
WHERE (id, officer_id, event_year, event_month, event_kind, notes) IN (
        ('death_chen_gong', 'chen_gong', 199, 12, 'Die', '根据人物死亡年生成的离场事件'),
        ('death_gao_shun', 'gao_shun', 198, 12, 'Die', '根据人物死亡年生成的离场事件')
      )
  AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_096_chen_deng_liu_bei', 'chen_deng', 194, 12, 'ServeFaction', 'liu_bei', 'xiapi',
  '陶谦卒，陈登等迎刘备领徐州。交接月份缺载，游戏取 194 年岁末。'),
 ('review_096_chen_deng_guangling', 'chen_deng', 197, 7, 'ServeFaction', 'cao_cao', 'guangling',
  '陈登赴许后受曹操任命，领广陵太守。游戏约取袁术称帝当年七月。'),
 ('review_096_chen_gong_lu_bu', 'chen_gong', 194, 6, 'ServeFaction', 'lu_bu', 'puyang',
  '194 年夏，陈宫与张邈等迎吕布入兖州。游戏约取六月，以濮阳表示吕布在兖州的驻地。')
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET notes = '陶谦曾表陈登为典农校尉，陈登因地开渠，兴修灌溉。', source = 'service_chronology_096'
WHERE (source_officer_id, target_officer_id, relationship_kind, confidence, source, notes) =
      ('chen_deng', 'tao_qian', 'RulerSubject', 'High', 'manual_curated',
       '陈登字元龙，为徐州名士和广陵太守，辅佐刘备、曹操对抗吕布。');

DELETE FROM officer_relationships
WHERE (source_officer_id, target_officer_id, relationship_kind, confidence, source, notes) =
      ('chen_gui', 'tao_qian', 'RulerSubject', 'High', 'manual_curated',
       '陈珪为徐州士族长者，曾与陈登父子合谋离间吕布和袁术。');

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('chen_deng', 'liu_bei', 'RulerSubject', 'High', '陶谦死后，陈登劝刘备接掌徐州。', 'service_chronology_096'),
 ('chen_deng', 'cao_cao', 'RulerSubject', 'High', '曹操任陈登为广陵太守，令他在徐州联络部众，内应攻吕布。', 'service_chronology_096'),
 ('chen_gong', 'cao_cao', 'RulerSubject', 'High', '陈宫早年随曹操，曹操再征陶谦时令他屯东郡。', 'service_chronology_096'),
 ('chen_gong', 'lu_bu', 'RulerSubject', 'High', '陈宫拥吕布入兖州，随后随吕布据徐州。', 'service_chronology_096'),
 ('gao_shun', 'lu_bu', 'RulerSubject', 'High', '高顺领兵随吕布征战，在下邳兵败后同被杀。', 'service_chronology_096')
ON CONFLICT DO NOTHING;
