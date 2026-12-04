WITH profiles(id, old_biography, biography, notes) AS (VALUES
 ('sun_yi',
  '孙翊字叔弼，孙坚之子，以勇烈著称。孙权掌权后任他为丹杨太守。建安九年，孙翊遭边鸿等谋杀，其妻徐氏后来协助惩治凶手。',
  '孙翊字叔弼，是孙坚与吴夫人所生，孙权的弟弟，另名孙俨。朱治举他为孝廉，司空府也曾辟召他。203 年，孙翊以偏将军领丹阳太守，当时年二十。他任用妫览为大都督、戴员为郡丞。次年，近侍边鸿杀害孙翊。裴注引《吴历》载，孙翊的妻子徐氏后来同孙高、傅婴等人合谋，惩处妫览和戴员。',
  '生年据 203 年领丹阳太守时年二十推算。200 年开局以孙氏家属身份驻建业，203 年调任丹阳的月份和 204 年卒月均为游戏排期。'),
 ('sun_kuang',
  '孙匡字季佐，是孙坚之子、孙翊之弟。孙策将父亲的爵位让给他，曹操也曾为孙匡安排与曹氏子女结亲。他被举为孝廉、茂才，尚未赴任便早逝。',
  '孙匡字季佐，是孙坚与吴夫人的儿子，孙翊的弟弟。《孙策传》裴注引《魏书》说，孙策曾将父亲的侯爵让给孙匡。曹操后来把自己弟弟的女儿嫁给孙匡。孙匡获举为孝廉、茂才，未及任事便去世，时年二十余岁。他的儿子孙泰后来担任长水校尉。',
  '生卒年月缺载。游戏约取 186 年出生，200 年入孙氏家属名册，寿春为早期剧本驻地。洞口之战受罚者据裴松之考订列在孙朗档案。'),
 ('sun_lang',
  '孙朗是孙坚庶子。裴注引《吴书》记他在洞口军中失火、烧毁粮具，孙权将他改姓丁并幽禁。',
  '孙朗又名孙仁，是孙坚庶出的幼子。据《宗室传》裴注，222 年吕范在洞口迎击魏将曹休，任定武中郎将的孙朗下令放火，烧毁了军用的芒草。吕范将他遣回吴县，孙权令他改姓丁，并终身禁锢。',
  '生卒年月缺载。《江表传》将洞口之事系于孙匡，裴松之据本传卒年记法及《三朝录》《志林》，考订受罚者当为孙朗。游戏取洞口战事开始的 222 年九月登场，以吴城代表被遣回之地。'),
 ('sun_yu',
  '孙瑜字仲异，孙静之子。孙权任其领兵，先后任丹杨太守、奋威将军，曾随周瑜攻麻、保二屯。他招集流民，也延请学者教授部下子弟。',
  '孙瑜字仲异，是孙静之子、孙皎的哥哥。他以恭义校尉领兵，204 年出任丹阳太守，招抚部众逾万人。206 年，他与周瑜攻破麻、保二屯，后来随孙权在濡须抵御曹操，曾劝孙权持重用兵。孙瑜升任奋威将军后，自溧阳移驻牛渚，又礼聘济阴学者马普，教授将吏子弟。215 年去世，时年三十九。',
  '生年据本传享年折算。200 年豫章是游戏按早期领兵所设的驻地。204 年赴丹阳的月份与 215 年卒月取游戏排期。'),
 ('sun_jiao',
  '孙皎字叔朗，孙静之子、孙权从弟。年轻时领兵防备江夏，多次拒敌，后任都护征虏将军。吕蒙袭荆州时，他承担后继策应，战后不久去世。',
  '孙皎字叔朗，是孙静之子、孙瑜的弟弟。初任护军校尉，率部多次抵御曹军，后任都护征虏将军，接替程普督守夏口。他曾与甘宁争执，经孙权来信规劝，两人和解。219 年吕蒙攻取荆州南郡，孙皎领军在后接应，同年去世。孙权追录其功，封孙皎之子孙胤为丹阳侯。',
  '生年、授官年月和卒月缺载。游戏参照曹操 213 年正月进攻濡须的记载安排登场，以丹阳代表孙氏辖区中的驻地。督夏口以江夏表示，调任时间为游戏排期。'),
 ('sun_shao',
  '孙韶字公礼，是孙河兄长之子。孙河被杀后，他接领部众，长期在京口等地经营江防，曾为广陵太守、镇北将军。',
  '孙韶字公礼，是孙河的侄子。204 年，孙河在丹阳遇害，十七岁的孙韶收拢孙河旧部，修固京城防务。孙权回军时试探守军，见孙韶部众应对有备，便任他为承烈校尉。孙韶后来历任广陵太守、扬威将军，封建德侯。孙权称帝后，拜他为镇北将军。孙韶长期侦察江北守军动向，受孙权嘉许。241 年去世。',
  '生年据 204 年接掌军队时年十七推算。登场和卒月缺载，游戏以建业代表京口一带的江防驻地。孙韶与担任丞相的孙邵分别建档。'),
 ('sun_huan',
  '孙桓字叔武，是孙权宗室孙河之子。夷陵用兵时先负责迎敌，在夷道被刘备军围困，陆逊取得胜利后解围。后任建武将军，督筑牛渚。',
  '孙桓字叔武，是孙河之子。他能应对议论，孙权称他为宗室中的颜渊，任为武卫都尉。孙桓随军在华容讨关羽，招降其余部五千人。222 年，孙桓任安东中郎将，在夷道被刘备军围困。陆逊看重他得士众之心，估计他能守住，待反攻后才解围。孙桓随后追击刘备，以功升任建武将军，封丹徒侯，后来在牛渚督筑横江坞时去世。',
  '生年据 222 年任安东中郎将时年二十五推算。游戏以 219 年末在华容的战事安排登场，以江陵代表华容；卒年缺载。'),
 ('sun_deng',
  '孙登字子高，孙权长子，由徐夫人抚育。孙权称王后立其为太子，安排诸葛恪、顾谭等为僚友。孙登曾留镇武昌，赤乌四年先于父亲去世。',
  '孙登字子高，是孙权长子，自幼受徐夫人抚养。221 年，孙权受封吴王，同年立孙登为太子，选诸葛恪、张休、顾谭、陈表为东宫僚友。229 年孙权称帝、迁都建业，命陆逊辅佐孙登留镇武昌。孙登留守期间上表整顿法令，协助防备地方盗贼。241 年五月，孙登病逝，年三十三，临终上疏推举孙和为继嗣。',
  '生年据本传享年折算。221 年以孙权受封吴王的月份编入名册，游戏以江夏代表武昌。卒月据《吴主传》。')
)
UPDATE officers
SET biography = profiles.biography, notes = profiles.notes
FROM profiles
WHERE officers.id = profiles.id AND officers.biography = profiles.old_biography
  AND officers.notes LIKE '史料依据为《三国志》卷%';

WITH births(id, year) AS (VALUES
 ('sun_yi', 184), ('sun_kuang', 186), ('sun_shao', 188), ('sun_huan', 198)
)
UPDATE officers
SET birth_year = births.year, birth_year_estimated = 1
FROM births
WHERE officers.id = births.id AND officers.birth_year IS NULL
  AND officers.birth_year_estimated = 0;

WITH sources(officer_id, chapter, title, note) AS (VALUES
 ('sun_yi', '051', '《三国志》卷五十一，孙翊传、孙韶传', '载孙翊字叔弼，建安八年领丹阳太守时年二十，次年遇害。妫览等人的死事见裴注引《吴历》。'),
 ('sun_yi', '046', '《三国志》卷四十六，孙坚传', '裴注引《志林》载孙翊为吴夫人所生。'),
 ('sun_kuang', '046', '《三国志》卷四十六，孙策传', '裴注引《魏书》载孙策让爵于孙匡，本传载曹操以弟女配孙匡。'),
 ('sun_kuang', '051', '《三国志》卷五十一，孙匡传', '载字季佐、获举孝廉茂才、二十余岁去世及孙泰任长水校尉。'),
 ('sun_lang', '046', '《三国志》卷四十六，孙坚传裴注引《志林》', '载孙朗是孙坚庶子，又名孙仁。'),
 ('sun_lang', '051', '《三国志》卷五十一，孙匡传裴注', '裴松之按语辨明洞口受罚者应为孙朗，说明《江表传》张冠李戴。'),
 ('sun_lang', '047', '《三国志》卷四十七，吴主传', '载黄武元年九月魏将曹休等出洞口，孙权以吕范督军迎战。'),
 ('sun_yu', '051', '《三国志》卷五十一，孙瑜传', '载领兵、领丹阳、攻麻保二屯、延请马普授业与卒年。'),
 ('sun_jiao', '051', '《三国志》卷五十一，孙皎传', '载领兵拒守濡须、督夏口、与甘宁和解、后援吕蒙取荆州及卒年。'),
 ('sun_jiao', '047', '《三国志》卷四十七，吴主传', '载曹操建安十八年正月进攻濡须、建安二十四年吴取荆州。'),
 ('sun_shao', '051', '《三国志》卷五十一，孙韶传', '载孙韶为孙河侄子，年十七接其众，镇守江防，赤乌四年卒。'),
 ('sun_huan', '051', '《三国志》卷五十一，孙桓传', '载父亲孙河、出任武卫都尉、华容招降、夷陵战功与督筑横江坞期间去世。'),
 ('sun_huan', '058', '《三国志》卷五十八，陆逊传', '载孙桓在夷道被围，陆逊判断其足以守住，战胜后得解围。'),
 ('sun_deng', '059', '《三国志》卷五十九，孙登传', '载徐夫人抚养、立为太子、任用东宫僚友、留镇武昌、去世年龄与临终上疏。'),
 ('sun_deng', '047', '《三国志》卷四十七，吴主传', '载孙权封吴王、迁都建业留孙登于武昌以及孙登赤乌四年五月卒。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_090', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH openings(id, old_year, year, month, city_id, note) AS (VALUES
 ('sun_yi', 190, 200, 1, 'jianye', '裴注引《典略》记孙策临终前，张昭等曾议将部众托付孙翊。官渡剧本据此将孙翊列入孙氏家属名册。'),
 ('sun_kuang', 190, 200, 1, 'jianye', '《孙策传》载曹操将弟女嫁孙匡。游戏在 200 年正月编入孙氏名册。'),
 ('sun_lang', 190, 222, 9, 'wu', '裴松之以洞口受罚者为孙朗，游戏取曹休出兵的黄武元年九月，并以吴城表示被遣回之地。'),
 ('sun_yu', 190, 200, 1, 'jianye', '孙瑜以恭义校尉领兵，年月缺载。游戏取 200 年正月，随剧本分配驻地。'),
 ('sun_jiao', 190, 213, 1, 'danyang', '孙皎早年多次参与濡须防务，游戏以曹操 213 年正月攻濡须为登场近似，以丹阳作驻地。'),
 ('sun_shao', 190, 204, 1, 'jianye', '孙河遇害后，孙韶以十七岁接领其部众。游戏取该年正月，用建业表示京口。'),
 ('sun_huan', 190, 219, 12, 'jiangling', '《孙桓传》载随军讨关羽于华容。游戏以该年末和江陵表示华容阶段。'),
 ('sun_deng', 227, 221, 11, 'jiangxia', '孙权受封吴王后，同年立孙登为太子。游戏取封王的十一月，以江夏表示武昌。')
)
UPDATE officer_life_events AS event
SET event_year = openings.year, event_month = openings.month,
    city_id = openings.city_id, notes = openings.note
FROM openings
WHERE event.id = 'expansion_003_start_' || openings.id AND event.officer_id = openings.id
  AND (event.event_year, event.event_month, event.event_kind, event.faction_id, event.city_id) =
      (openings.old_year, 1, 'Appear', 'sun_quan', 'jianye')
  AND event.notes IN (
      'expansion_003 扩充人物初始登场事件',
      'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。'
  );

UPDATE officer_life_events
SET event_month = 5, notes = '《吴主传》载赤乌四年五月太子孙登卒。'
WHERE (id, officer_id, event_year, event_month, event_kind, notes) =
      ('chronology_016_death_sun_deng', 'sun_deng', 241, 12, 'Die',
       '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。');

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_090_sun_yi_danyang', 'sun_yi', 203, 1, 'MoveToCity', 'sun_quan', 'danyang',
  '建安八年孙翊任丹阳太守，游戏约取正月。'),
 ('review_090_sun_yi_death', 'sun_yi', 204, 12, 'Die', NULL, NULL,
  '本传记建安九年孙翊被边鸿杀害，具体月份缺载，游戏取岁末。'),
 ('review_090_sun_yu_danyang', 'sun_yu', 204, 1, 'MoveToCity', 'sun_quan', 'danyang',
  '建安九年孙瑜领丹阳太守，游戏约取正月。'),
 ('review_090_sun_yu_death', 'sun_yu', 215, 12, 'Die', NULL, NULL,
  '本传载孙瑜卒于建安二十年，游戏取岁末。'),
 ('review_090_sun_jiao_jiangxia', 'sun_jiao', 217, 1, 'MoveToCity', 'sun_quan', 'jiangxia',
  '本传载孙皎代程普督夏口。任命年月缺载，游戏约取 217 年正月，以江夏代表夏口。'),
 ('review_090_sun_jiao_death', 'sun_jiao', 219, 12, 'Die', NULL, NULL,
  '本传载孙皎卒于建安二十四年，游戏按荆州战事后的岁末登记。'),
 ('review_090_sun_shao_death', 'sun_shao', 241, 12, 'Die', NULL, NULL,
  '《孙韶传》载赤乌四年卒，具体月份缺载，游戏取岁末。')
ON CONFLICT DO NOTHING;

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad200', 'ad208', 'ad220')
  AND faction_id = 'sun_quan' AND source_city_id = 'jianye'
  AND ((officer_id, city_id) IN (
      ('sun_jiao', 'lujiang'), ('sun_huan', 'shouchun'),
      ('sun_shao', 'hefei'), ('sun_lang', 'hefei')
  ) OR (officer_id = 'sun_yu' AND city_id = 'yuzhang' AND scenario_id <> 'ad200'));

UPDATE officer_relationships
SET notes = '孙韶是孙河的侄子。孙河遇害后，孙韶接掌他的部众，奉孙权之命驻守江防。',
    source = 'service_chronology_090'
WHERE (source_officer_id, target_officer_id, relationship_kind, source, notes) =
      ('sun_shao', 'sun_quan', 'RulerSubject', 'manual_curated',
       '孙韶为孙河养子，孙吴宗室将领，长期守卫吴郡和建业外围。');

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('sun_yu', 'sun_jiao', 'Sibling', 'High', '孙瑜、孙皎均为孙静之子。', 'service_chronology_090'),
 ('sun_jiao', 'sun_yu', 'Sibling', 'High', '《孙皎传》记孙瑜为孙皎兄长。', 'service_chronology_090'),
 ('sun_yi', 'sun_kuang', 'Sibling', 'High', '《孙匡传》记孙匡是孙翊之弟。', 'service_chronology_090'),
 ('sun_kuang', 'sun_yi', 'Sibling', 'High', '《孙匡传》记孙翊是孙匡之兄。', 'service_chronology_090')
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('sun_yi', 'role:general'), ('sun_yu', 'role:general'), ('sun_jiao', 'role:general'),
       ('sun_shao', 'role:general'), ('sun_huan', 'role:general')
ON CONFLICT DO NOTHING;
