WITH profiles(id, old_biography, biography, old_notes, notes) AS (VALUES
 ('yuan_shao',
  '袁绍字本初，汝南汝阳人，出身累世任三公的袁氏。参与谋诛宦官，后为讨董联盟首领。取得冀州后击败公孙瓒，官渡败于曹操，未能恢复军势便去世。',
  '袁绍字本初，汝南汝阳人。少年为郎，曾任濮阳长。188 年入西园军任校尉。189 年与何进谋诛宦官，何进遇害后率兵搜杀宦官。董卓欲废少帝，袁绍出奔，随后受任渤海太守。190 年，他被关东诸军推为盟主，屯兵河内。次年韩馥交出印绶，袁绍领冀州牧。199 年易京攻破，公孙瓒死，袁绍据有冀、青、幽、并四州。200 年在官渡败于曹操，渡河退至蒋义渠营，随后平定冀州叛城。202 年五月病逝。',
  '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。汉魏史书对其生父与出继关系有异说；旧生年为游戏估值。',
  '《后汉书》正文记袁成为父，注引《魏书》等记袁绍为袁逢所生、出继伯父袁成。154 年为游戏估值。190 年开局以南皮代表其渤海根基，随后以邺代表接领冀州后的驻地。'),
 ('yuan_shu',
  '袁术字公路，汝南汝阳人，早年曾任虎贲中郎将。汉末据寿春，自称皇帝，其势力因对外受挫和粮乏而瓦解。出逃未成，于建安四年病死。',
  '袁术字公路，汝南汝阳人，司空袁逢之子。举孝廉，历任郎中、虎贲中郎将等职。董卓任他为后将军，他避祸奔南阳，收纳孙坚，遣孙坚讨董。193 年，刘表截断粮道，曹操在匡亭一带击败袁术，袁术退入九江，后来据寿春。197 年，他自称天子，建号仲氏，设置百官。孙策与他断绝关系，袁术遣军攻吕布也遭败。江淮饥荒，兵众离散。199 年，他北投袁谭受刘备阻截，折返寿春途中，于六月病死在江亭。',
  '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。155年缺少直接史证，沿用为游戏估值。',
  '155 年为游戏估值。史载 190 年袁术屯南阳，剧本以寿春为其开局据点。接掌扬州时陈温的死因，《三国志》本传与裴注引《英雄记》记载各异。'),
 ('tao_qian',
  '陶谦字恭祖，丹杨人。历任地方官，曾随张温征西，又任徐州刺史。曹操两次率军攻徐州，陶谦请求外援。病重时嘱咐糜竺等迎刘备，随后病逝。',
  '陶谦字恭祖，丹阳郡丹阳县人。年轻时在州郡任职，举孝廉后曾任尚书郎、舒县令，后任张温的司马，随军西讨边章。徐州黄巾军起事，陶谦以徐州刺史击退来军。献帝迁长安后，陶谦遣使绕道奉贡，升任徐州牧、安东将军，封溧阳侯。193 年曹操攻徐州，陶谦兵败退守剡县。次年曹操再来，因张邈迎吕布据兖州而撤军。陶谦当年病重，对别驾糜竺说只有刘备能安定徐州。陶谦去世后，糜竺等迎刘备主州。',
  '史料依据为《三国志》卷八，魏书八　二公孙陶四张传第八。曹嵩被杀与徐州用兵经过见《武帝纪》及裴注，生年据享年。',
  '132 年据裴注引《吴书》所载享年六十三按虚岁倒推，卒月缺载。180 年下邳部署是剧本安排。曹嵩之死在《三国志》及裴注中有不同记载。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profiles.old_biography THEN profiles.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profiles.old_notes THEN profiles.notes ELSE officers.notes END
FROM profiles
WHERE officers.id = profiles.id;

UPDATE officers SET native_place = '丹阳郡丹阳县'
WHERE id = 'tao_qian' AND native_place = '丹阳';

WITH references_to_add(officer_id, book, chapter, title, note) AS (VALUES
 ('yuan_shao', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载关东联军推袁绍为盟主、袁绍屯河内、乌巢被袭及官渡败退。'),
 ('yuan_shao', 'sanguozhi', '006', '《三国志》卷六，袁绍传', '载讨董、接掌冀州、攻灭公孙瓒、官渡败退后平定冀州叛城。'),
 ('yuan_shao', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '载建安四年三月攻易京，七年五月庚戌袁绍薨。'),
 ('yuan_shao', 'houhanshu', '074', '《后汉书》卷七十四上，袁绍传', '载濮阳长、西园校尉、渤海太守、韩馥奉印及袁绍生父与出继之异说。'),
 ('yuan_shu', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '记袁术在讨董时屯南阳，初平四年被刘表截断粮道，败于曹操后奔九江。'),
 ('yuan_shu', 'sanguozhi', '006', '《三国志》卷六，袁术传', '记袁术家世、举孝廉、南阳与九江用兵、建号仲氏、部众离散与裴注所引陈温死因异说。'),
 ('yuan_shu', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '载建安二年春袁术称天子，四年六月去世。'),
 ('yuan_shu', 'houhanshu', '075', '《后汉书》卷七十五，袁术传', '载孙策绝交、袁术拟投袁谭受刘备阻截，以及六月至江亭病死。'),
 ('tao_qian', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载曹操初平四年秋征陶谦、兴平元年复征及陶谦去世。'),
 ('tao_qian', 'sanguozhi', '008', '《三国志》卷八，陶谦传', '载陶谦任徐州刺史、奉贡后迁徐州牧，193 年战败退守剡县，194 年病卒。裴注引《吴书》记享年六十三。'),
 ('tao_qian', 'sanguozhi', '032', '《三国志》卷三十二，先主传', '载刘备援徐州、归陶谦屯小沛、陶谦临终托言及糜竺等迎刘备。'),
 ('tao_qian', 'sanguozhi', '038', '《三国志》卷三十八，麋竺传', '载陶谦任麋竺为别驾从事，死后麋竺奉遗命迎刘备。'),
 ('tao_qian', 'houhanshu', '073', '《后汉书》卷七十三，陶谦传', '载籍贯为丹阳郡丹阳县，随张温征边章、任徐州刺史及兴平元年病卒。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_087', title,
    CASE book
        WHEN 'sanguozhi' THEN 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/'
        ELSE 'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/'
    END || chapter || '.htm',
    'High', note
FROM references_to_add
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH early_service(officer_id, year, old_faction_id, old_city_id, city_id, note) AS (VALUES
 ('yuan_shao', 172, 'yuan_shao', 'ye', 'puyang', '袁绍少年为郎，曾任濮阳长。就任年月缺载，游戏约取 172 年正月。'),
 ('yuan_shu', 173, 'yuan_shu', 'shouchun', 'luoyang', '袁术举孝廉后为郎中。就任年月缺载，游戏约取 173 年正月洛阳登场。'),
 ('tao_qian', 150, 'han_court', 'luoyang', 'luoyang', '陶谦曾任尚书郎。就任年月缺载，游戏约取 150 年正月洛阳登场。')
)
UPDATE officer_life_events
SET faction_id = 'han_court', city_id = early_service.city_id, notes = early_service.note
FROM early_service
WHERE officer_life_events.id = 'start_' || early_service.officer_id
  AND (event_year, event_month, event_kind, officer_life_events.faction_id, officer_life_events.city_id, notes) =
      (early_service.year, 1, 'Appear', early_service.old_faction_id, early_service.old_city_id,
       '根据第一版历史目录生成的初始登场事件')
  AND loyalty IS NULL AND requires_defeated_faction_id IS NULL;

UPDATE officer_life_events
SET notes = '180 年开局以陶谦镇守下邳，属剧本安排。史载陶谦随张温征边章后出任徐州刺史。'
WHERE id = 'ad180_tao_qian_xiapi'
  AND (officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) =
      ('tao_qian', 180, 1, 'ServeFaction', 'tao_qian', 'xiapi', 88, '太平道将兴剧本初始归属')
  AND requires_defeated_faction_id IS NULL;

WITH departures(officer_id, year, month, note) AS (VALUES
 ('yuan_shao', 202, 5, '《献帝纪》记建安七年五月庚戌袁绍薨。'),
 ('yuan_shu', 199, 6, '《献帝纪》记建安四年六月袁术死，《袁术传》载病死于江亭。'),
 ('tao_qian', 194, 12, '《陶谦传》载陶谦兴平元年病卒。卒月缺载，游戏以当年岁末登记。')
)
UPDATE officer_life_events
SET event_month = departures.month, notes = departures.note
FROM departures
WHERE officer_life_events.id = 'death_' || departures.officer_id
  AND (event_year, event_month, event_kind, notes) =
      (departures.year, 12, 'Die', '根据人物死亡年生成的离场事件')
  AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
VALUES
 ('review_087_yuan_shao_bohai', 'yuan_shao', 190, 1, 'ServeFaction', 'yuan_shao', 'nanpi', 80,
  '袁绍受任渤海太守后举兵讨董，190 年被推为盟主。剧本以南皮代表其渤海根基。'),
 ('review_087_yuan_shao_ye', 'yuan_shao', 191, 7, 'MoveToCity', 'yuan_shao', 'ye', 80,
  '袁绍在初平二年接领冀州。游戏于同年七月以邺代表冀州驻地。'),
 ('review_087_yuan_shu_shouchun', 'yuan_shu', 190, 1, 'ServeFaction', 'yuan_shu', 'shouchun', 80,
  '袁术据南阳参与讨董，193 年兵败奔九江。190 年剧本提前以寿春为袁术军的据点。')
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET notes = '韩馥交出冀州印绶后，袁绍任他为奋威将军，未给兵权。韩馥随后辞去。',
    source = 'service_chronology_087'
WHERE (source_officer_id, target_officer_id, relationship_kind, confidence, source, notes) =
      ('han_fu', 'yuan_shao', 'RulerSubject', 'High', 'manual_curated',
       '韩馥为冀州牧，关东讨董诸侯之一，后将冀州让给袁绍。');

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('yuan_shao', 'yuan_shu', 'Enemy', 'High', '袁氏同族在讨董后分立。袁绍南联刘表，袁术北联公孙瓒。', 'service_chronology_087'),
 ('yuan_shu', 'yuan_shao', 'Enemy', 'High', '袁氏同族在讨董后分立。袁术北联公孙瓒，袁绍南联刘表。', 'service_chronology_087'),
 ('sun_jian', 'yuan_shu', 'RulerSubject', 'High', '孙坚赴鲁阳会合袁术。袁术表孙坚行破虏将军、领豫州刺史，以孙坚为讨董前锋。', 'service_chronology_087'),
 ('liu_bei', 'tao_qian', 'RulerSubject', 'High', '刘备援徐州后归陶谦。陶谦表他为豫州刺史，屯小沛。', 'service_chronology_087'),
 ('mi_zhu', 'tao_qian', 'RulerSubject', 'High', '糜竺曾任陶谦的别驾从事。陶谦死后，糜竺奉遗命迎刘备。', 'service_chronology_087')
ON CONFLICT DO NOTHING;
