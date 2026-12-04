WITH profiles(id, old_biography, biography, old_notes, notes) AS (VALUES
 ('han_fu',
  '韩馥字文节，颍川人。董卓任他为冀州牧，关东军起兵后参与讨董。袁绍借外兵压力和部下劝说接收冀州，韩馥退往张邈处，因恐惧自杀。',
  '韩馥字文节，颍川郡人，曾任御史中丞。董卓任他为冀州牧。190 年，关东诸军起兵时，韩馥留驻邺城，由冀州调粮支援袁绍。次年，他与袁绍谋立刘虞为帝，刘虞拒绝。部将曲义反叛，公孙瓒又率军南下。韩馥听从袁绍使者的劝说，将冀州印绶交给袁绍。袁绍让他担任奋威将军，未给兵权。韩馥后来投奔张邈，见袁绍使者与张邈私语，以为两人谋害自己，便自尽。',
  '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。字和籍见《武帝纪》裴注引《英雄记》。',
  '字与籍贯见《武帝纪》裴注引《英雄记》。生年和卒年缺载。游戏用袁绍军的邺城容纳 190 年登场，约在 191 年交州印后的岁末登记离场。'),
 ('yuan_tan',
  '袁谭字显思，袁绍长子，曾任青州刺史。袁绍死后与袁尚争权，一度借曹操援助，后来又与曹操决裂。建安十年南皮失守，袁谭被杀。',
  '袁谭字显思，汝南汝阳人，袁绍长子，出继袁绍的兄长。他在青州排击田楷，196 年攻破孔融所守城池。200 年官渡兵败，他随袁绍渡河北退。袁绍死后，审配、逢纪拥立袁尚。袁谭自称车骑将军，屯黎阳抵御曹操。兄弟决裂后，袁谭败退平原，遣辛毗向曹操求援。曹操攻邺时，袁谭扩张地盘，随后与曹操决裂。205 年正月，曹操攻破南皮，袁谭与郭图一同被杀。',
  '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。173年为旧游戏估值。',
  '173 年为游戏估值。《后汉书》记袁绍派袁谭任青州刺史，裴注引《九州春秋》记他起初任都督，后由曹操拜为刺史。游戏以临淄代表其在青州的驻地，以 196 年攻破孔融所在城池的阶段排定调任。'),
 ('yuan_wei_han',
  '袁隗字次阳，汝南汝阳人，东汉末年位至太傅，是袁绍、袁术的叔父。关东起兵讨董后，董卓将袁隗及京中袁氏家属杀害。',
  '袁隗字次阳，汝南郡汝阳县人，袁逢之弟、袁绍与袁术的叔父。172 年十二月，他从大鸿胪升为司徒。182 年四月，他又由太常出任司徒。189 年四月，汉少帝刘辩即位，袁隗由后将军升任太傅，与何进同掌尚书事务。190 年关东诸军讨董，董卓于三月杀害袁隗、太仆袁基和留在京师的袁氏族人。',
  '史料依据为《后汉书》卷四十五，列传第三十五。生年缺少直接佐证，140为游戏估值。',
  '140 年为游戏估值。任司徒、太傅和遇害的月份见《后汉书》本纪，本传与《献帝纪》注引史料所记遇害的袁氏族人数有出入。'),
 ('yuan_yi',
  '袁遗字伯业，袁绍从兄。曾任山阳太守，参与讨董联合。袁绍后来任他为扬州刺史，他与袁术方交战失利，逃往沛地途中被人杀害。',
  '袁遗字伯业，汝南汝阳人，袁绍的堂兄。曾任长安令。张超曾向太尉朱儁推荐他，称赞他博览典籍。190 年，袁遗以山阳太守响应关东诸军，屯兵酸枣讨董。袁绍后来任他为扬州刺史。袁遗为袁术所败，逃往沛国，被军士杀害。曹操曾称赞袁遗成人后仍勤于学习。',
  '史料依据为《三国志》卷一，魏书一　武帝纪第一。字号与后续见《武帝纪》裴注引《英雄记》。',
  '身世与经历见《武帝纪》裴注引《英雄记》。生卒年月缺载。190 年开局以即墨作为袁绍军的驻地安排，游戏按扬州争夺的次序约于 193 年岁末排定离场。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profiles.old_biography THEN profiles.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profiles.old_notes THEN profiles.notes ELSE officers.notes END
FROM profiles
WHERE officers.id = profiles.id;

WITH sources(officer_id, book, chapter, title, note) AS (VALUES
 ('han_fu', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '裴注引《英雄记》载字、籍贯与任御史中丞。本纪载其留邺和初平二年七月袁绍接掌冀州。'),
 ('han_fu', 'sanguozhi', '006', '《三国志》卷六，袁绍传', '载袁绍与韩馥谋立刘虞，随后受韩馥所献的冀州印绶。'),
 ('han_fu', 'houhanshu', '074', '《后汉书》卷七十四上，袁绍传', '载韩馥的粮饷支援、部将曲义反叛、辞去奋威将军一职和投奔张邈后的死因。'),
 ('yuan_tan', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载袁谭陪袁绍败走官渡，后屯黎阳，与曹操交兵，于建安十年正月被杀。'),
 ('yuan_tan', 'sanguozhi', '006', '《三国志》卷六，袁绍传附袁谭', '载袁谭督青州、与袁尚争立、遣辛毗求援及南皮兵败。裴注引《九州春秋》记青州初职为都督。'),
 ('yuan_tan', 'houhanshu', '074', '《后汉书》卷七十四上，袁绍传附袁谭', '载袁谭出继袁绍之兄，出任青州刺史，并详记袁氏争立。'),
 ('yuan_tan', 'houhanshu', '070', '《后汉书》卷七十，孔融传', '载袁谭于建安元年春夏攻孔融。'),
 ('yuan_wei_han', 'houhanshu', '008', '《后汉书》卷八，孝灵帝纪', '载熹平元年十二月与光和五年四月两任司徒，中平六年四月升太傅，与何进参录尚书事。'),
 ('yuan_wei_han', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '载初平元年三月戊午董卓诛袁隗、袁基及其族人。'),
 ('yuan_wei_han', 'houhanshu', '045', '《后汉书》卷四十五，袁安传附袁隗', '载袁隗为袁逢之弟，早年官历与宗族关系。'),
 ('yuan_yi', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载山阳太守袁遗以酸枣为讨董营地。裴注引《英雄记》及《典论》载其长安令经历、荐举与败于袁术的经过。'),
 ('yuan_yi', 'sanguozhi', '006', '《三国志》卷六，袁术传', '裴注引《英雄记》载陈温病亡后袁绍遣袁遗领扬州，败散后奔沛国，被军士杀害。'),
 ('yuan_yi', 'houhanshu', '074', '《后汉书》卷七十四上，袁绍传', '载山阳太守袁遗参与关东诸军讨董。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_093', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
           ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102'
       END || '/OEBPS/Text/' || chapter || '.htm',
       'High', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET event_year = 172, event_month = 12,
    notes = '《灵帝纪》载熹平元年十二月，袁隗由大鸿胪升任司徒，游戏自此在洛阳登记。'
WHERE (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) =
      ('ad180_yuan_wei_luoyang', 'yuan_wei_han', 180, 1, 'ServeFaction', 'han_court', 'luoyang', 82,
       '太平道将兴剧本灵帝朝初始归属')
  AND requires_defeated_faction_id IS NULL;

WITH entries(id, officer_id, year, old_faction_id, city_id, old_note, note) AS (VALUES
 ('expansion_003_start_han_fu', 'han_fu', 190, 'yuan_shao', 'ye', 'expansion_003 扩充人物初始登场事件',
  '《武帝纪》载韩馥留邺。190 年剧本将邺划给袁绍，韩馥随所驻城池编入袁绍军。'),
 ('expansion_003_start_yuan_yi', 'yuan_yi', 190, 'yuan_shao', 'ye', 'expansion_003 扩充人物初始登场事件',
  '190 年袁遗以山阳太守之职屯酸枣。剧本将他编入袁绍军，并把即墨设为开局驻地。'),
 ('start_yuan_tan', 'yuan_tan', 191, 'yuan_shao', 'ye', '根据第一版历史目录生成的初始登场事件',
  '袁谭早年出仕时间缺载，游戏先于 191 年正月在袁绍军的邺城安排登场。')
)
UPDATE officer_life_events
SET notes = entries.note
FROM entries
WHERE (officer_life_events.id, officer_life_events.officer_id, event_year, event_month, event_kind,
       faction_id, officer_life_events.city_id, notes) =
      (entries.id, entries.officer_id, entries.year, 1, 'Appear', entries.old_faction_id, entries.city_id,
       entries.old_note)
  AND requires_defeated_faction_id IS NULL;

WITH departures(id, officer_id, year, month, old_note, note) AS (VALUES
 ('ad190_die_yuan_wei', 'yuan_wei_han', 190, 3, 'ad180 补充人物离场',
  '《献帝纪》载初平元年三月戊午，董卓杀太傅袁隗及袁氏族人。'),
 ('death_yuan_tan', 'yuan_tan', 205, 1, '根据人物死亡年生成的离场事件',
  '《武帝纪》和《袁绍传》载建安十年正月袁谭在南皮兵败被杀。')
)
UPDATE officer_life_events
SET event_month = departures.month, notes = departures.note
FROM departures
WHERE (officer_life_events.id, officer_life_events.officer_id, event_year, event_month, event_kind, notes) =
      (departures.id, departures.officer_id, departures.year, 12, 'Die', departures.old_note)
  AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_093_han_fu_death', 'han_fu', 191, 12, 'Die', NULL, NULL,
  '韩馥交出冀州后离邺，投奔张邈，后来自尽。卒年及月缺载，游戏暂排在 191 年岁末。'),
 ('review_093_yuan_tan_qingzhou', 'yuan_tan', 196, 6, 'MoveToCity', 'yuan_shao', 'linzi',
  '《孔融传》记袁谭于建安元年春夏攻破孔融所守城池。游戏用临淄代表其青州驻地，约取六月。'),
 ('review_093_yuan_yi_death', 'yuan_yi', 193, 12, 'Die', NULL, NULL,
  '裴注引《英雄记》记袁遗领扬州失利，逃往沛国被杀。具体卒年及月缺载，游戏约取 193 年岁末。')
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET notes = '袁遗是袁绍的堂兄。袁绍曾任袁遗领扬州，袁遗为袁术所败。', source = 'service_chronology_093'
WHERE (source_officer_id, target_officer_id, relationship_kind, confidence, source, notes) =
      ('yuan_yi', 'yuan_shao', 'RulerSubject', 'High', 'manual_curated',
       '袁遗为袁氏族人和山阳太守，参与关东联盟，后来死于群雄混战。');

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('yuan_tan', 'yuan_shang', 'Sibling', 'High', '袁谭与袁尚为袁绍之子，袁绍死后两人争立。', 'service_chronology_093'),
 ('yuan_shang', 'yuan_tan', 'Sibling', 'High', '袁尚与袁谭为袁绍之子，袁绍死后两人争立。', 'service_chronology_093'),
 ('yuan_wei_han', 'liu_bian', 'RulerSubject', 'High', '汉少帝即位后，以袁隗为太傅，与何进同掌尚书事务。', 'service_chronology_093')
ON CONFLICT DO NOTHING;
