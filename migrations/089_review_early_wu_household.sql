WITH profiles(id, previous_biography, biography, notes) AS (VALUES
 ('lady_wu_sunjian',
  '吴夫人是吴郡吴人，早年迁居钱唐，嫁孙坚并生孙策、孙权等子女。孙权接掌江东时，她协助料理内外事务，临终嘱张昭等辅佐孙权。',
  '吴夫人是吴郡吴县人，早年失去双亲，迁居钱唐，与弟弟吴景相依。她嫁给孙坚，生下孙策、孙权、孙翊、孙匡和一女。孙策想处死进谏的功曹魏腾时，她据理劝阻，孙策于是释放魏腾。孙权接掌江东后，吴夫人协助处理军政事务。传载她在 202 年去世，临终将后事托付张昭等人，死后与孙坚合葬高陵。',
  '名字和生年缺载。《吴夫人传》和《吴主传》均记卒于 202 年，裴注引《志林》据会稽贡举簿推为 207 年。游戏取本传纪年，卒月按岁末登记。180 年吴郡为剧本驻地。'),
 ('lady_xie_sunquan',
  '谢夫人为会稽山阴人，父谢煚曾任尚书郎。孙权早年娶谢氏，后欲提高徐氏在家中的地位，谢夫人不同意，渐失宠而早亡。',
  '谢夫人是会稽山阴人，父亲谢煚曾任尚书郎、徐县令。吴夫人为孙权聘娶谢氏。孙权后来纳徐氏，要求谢氏居其下，谢氏拒绝，随后失宠而早逝。谢氏去世十余年后，弟弟谢承任五官郎中，后来出任武陵太守，并撰有《后汉书》。',
  '名字及生卒、婚嫁年月缺载。游戏以 200 年正月为登场时间，会稽为剧本驻地。'),
 ('lady_xu_sunquan',
  '徐夫人是吴郡富春人、徐琨之女，先嫁陆尚，守寡后入孙权府，抚育孙登。孙登虽由徐氏养育，仍是孙权另位夫人所生。',
  '徐夫人是吴郡富春人，父亲徐琨是孙坚外甥。她先嫁同郡陆尚，陆尚死后，任讨虏将军的孙权在吴聘她为妃，令她抚养孙登。孙权迁治后，徐氏被留在吴县。孙登将受封为太子时，曾以养母未受册立为由推辞。群臣请立徐氏为后，孙权属意步夫人，未予准许。徐氏后来病逝。',
  '名字和生卒年缺载。游戏将入孙权府约排在 208 年正月，以吴城表示吴县。据《孙登传》，徐氏对孙登有抚育之恩。'),
 ('lady_yuan_sunquan',
  '袁夫人是袁术之女，袁术败亡后入孙权后宫。孙权曾有立她为后的想法，她以无子等理由辞谢。',
  '袁夫人是袁术之女。199 年袁术死后，家属投奔庐江太守刘勋。孙策击败刘勋后收留袁氏家眷，袁氏后来入孙权宫。她没有亲生子女，孙权曾让她抚养其他妃嫔的孩子，均未能养成。步夫人去世后，孙权有意立袁氏为后，袁氏以无子为由辞谢。',
  '名字、生卒年和入孙权宫的具体时间缺载。游戏按袁氏家眷获孙策收留后的阶段，约取 200 年正月登场。丹阳为开局分配的驻地。'),
 ('lady_wang_sunhe',
  '王夫人是琅邪人，孙和生母，受孙权宠爱。孙和立太子后，孙鲁班向孙权告发王夫人，孙权震怒，王夫人忧惧而死。孙皓即位后追尊其为大懿皇后。',
  '王夫人是琅邪人，经选入宫，黄武年间受到孙权宠幸，生下孙和，所受宠爱仅次于步夫人。242 年孙和被立为太子，孙权一度想立王氏为皇后。全公主孙鲁班多次进谗，在孙权生病时又称王氏面有喜色。孙权严厉斥责王氏，王氏忧惧而死。孙和之子孙皓即位后，追尊祖母为大懿皇后。',
  '名字和生卒年月缺载。游戏按孙和的推算生年取 224 年登场，以江夏代表武昌。229 年随孙权迁都排期。此人为孙和之母，孙休的生母是南阳王夫人。'),
 ('pan_shu',
  '潘氏是会稽句章人，父亲获罪后与姐姐没入织室，后受孙权宠幸，生孙亮。太元年间立为皇后，在孙权病重期间被宫人杀害。',
  '潘氏是会稽句章人，父亲获罪被处死后，她与姐姐被没入宫中织室。孙权将潘氏召入后宫，她后来生下孙亮。250 年孙亮被立为太子，潘氏的姐姐获准出宫嫁人。251 年五月立潘氏为皇后。252 年二月，孙权病重，宫人趁潘氏病中昏睡将她杀害。事情败露后，涉案者数人被处死。孙权去世后，两人合葬蒋陵。',
  '《三国志》称潘夫人，游戏沿用通名潘淑。生年和入宫时间缺载，游戏按孙亮推算生年取 244 年建业登场。册立和卒月据《吴主传》。')
)
UPDATE officers
SET biography = profiles.biography, notes = profiles.notes
FROM profiles
WHERE officers.id = profiles.id AND officers.biography = profiles.previous_biography
  AND officers.notes LIKE '史料依据为《三国志》卷五十%';

WITH sources(officer_id, book, chapter, title, notes) AS (VALUES
 ('lady_wu_sunjian', 'sanguozhi', '050', '《三国志》卷五十，孙破虏吴夫人传', '载籍贯、迁居钱唐、助理军政和卒年异说。劝孙策释放魏腾见裴注引《会稽典录》。'),
 ('lady_wu_sunjian', 'sanguozhi', '046', '《三国志》卷四十六，孙坚传', '裴注引《志林》列孙策、孙权、孙翊、孙匡为吴氏所生。'),
 ('lady_wu_sunjian', 'sanguozhi', '047', '《三国志》卷四十七，吴主传', '载吴氏于建安七年去世。'),
 ('lady_xie_sunquan', 'sanguozhi', '050', '《三国志》卷五十，吴主权谢夫人传', '载谢氏出身会稽山阴、吴夫人为孙权聘娶谢氏，以及谢氏因与徐氏名分之争而失宠。'),
 ('lady_xu_sunquan', 'sanguozhi', '050', '《三国志》卷五十，吴主权徐夫人传', '载徐氏家世、先嫁陆尚、入孙权府、抚育孙登及被留吴县。'),
 ('lady_xu_sunquan', 'sanguozhi', '059', '《三国志》卷五十九，孙登传', '载孙登受徐氏抚育、辞太子及请求册立养母。'),
 ('lady_yuan_sunquan', 'sanguozhi', '050', '《三国志》卷五十，吴主权潘夫人传裴注引《吴录》', '载袁夫人为袁术之女，步夫人去世后孙权有意立袁氏为后。'),
 ('lady_yuan_sunquan', 'houhanshu', '075', '《后汉书》卷七十五，袁术传', '载袁术妻子投刘勋，孙策破刘勋后收留其家属，袁术之女后来入孙权宫。'),
 ('lady_wang_sunhe', 'sanguozhi', '050', '《三国志》卷五十，吴主权王夫人传', '载琅邪王氏于黄武中得幸，生孙和，遭全公主诋毁，死后获追尊。'),
 ('lady_wang_sunhe', 'sanguozhi', '059', '《三国志》卷五十九，孙和传', '载孙和立太子时年十九，其母受宠。'),
 ('pan_shu', 'sanguozhi', '050', '《三国志》卷五十，吴主权潘夫人传', '载入织室、入宫生孙亮、册后、遇害与合葬蒋陵。'),
 ('pan_shu', 'sanguozhi', '047', '《三国志》卷四十七，吴主传', '载太元元年五月立潘氏为皇后，次年二月潘氏薨。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_089', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book WHEN 'sanguozhi' THEN '10a0b1ab3019d8821262f7402366d14fb4aaa102'
                 ELSE '6c40e804141fa7cbe686629373fe1cd9b3ad9b78' END ||
       '/OEBPS/Text/' || chapter || '.htm', 'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH openings(officer_id, event_year, city_id, notes) AS (VALUES
 ('lady_wu_sunjian', 180, 'wu', '吴氏与孙坚成婚的具体时间缺载。180 年开局安排吴夫人与孙坚同驻吴郡。'),
 ('lady_xie_sunquan', 200, 'kuaiji', '吴夫人为孙权聘娶谢氏，具体时间缺载。游戏约取 200 年正月，会稽为剧本驻地。'),
 ('lady_xu_sunquan', 208, 'wu', '《徐夫人传》载孙权任讨虏将军、驻吴时纳徐氏，游戏约取 208 年正月。'),
 ('lady_yuan_sunquan', 200, 'jianye', '袁术死后，其家属经刘勋转入孙策势力。入宫年月缺载，游戏约取 200 年正月。'),
 ('lady_wang_sunhe', 224, 'jiangxia', '《王夫人传》载王氏于黄武年间得宠。游戏参照孙和的推算生年，取 224 年正月，以江夏代表武昌。'),
 ('pan_shu', 244, 'jianye', '入宫年月缺载。游戏按孙亮的推算生年，取 244 年正月。')
)
UPDATE officer_life_events AS event
SET event_year = openings.event_year, city_id = openings.city_id, notes = openings.notes
FROM openings
WHERE event.id = 'expansion_003_start_' || openings.officer_id
  AND event.officer_id = openings.officer_id
  AND (event.event_year, event.event_month, event.event_kind, event.faction_id, event.city_id, event.notes) =
      (190, 1, 'Appear', 'sun_quan', 'jianye', 'expansion_003 扩充人物初始登场事件');

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad200', 'ad208', 'ad220')
  AND faction_id = 'sun_quan' AND source_city_id = 'jianye'
  AND (officer_id, city_id) IN (
      ('lady_xie_sunquan', 'kuaiji'), ('lady_xu_sunquan', 'wu'),
      ('lady_wang_sunhe', 'yuzhang'), ('pan_shu', 'kuaiji')
  );

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_089_wu_death', 'lady_wu_sunjian', 202, 12, 'Die', NULL, NULL,
  '《吴夫人传》和《吴主传》均记吴氏卒于建安七年，游戏按岁末登记。'),
 ('review_089_wang_jianye', 'lady_wang_sunhe', 229, 9, 'MoveToCity', 'sun_quan', 'jianye',
  '《吴主传》载黄龙元年九月，孙权由武昌迁都建业。游戏按同月安排王氏随行。'),
 ('review_089_pan_death', 'pan_shu', 252, 2, 'Die', NULL, NULL,
  '《吴主传》载神凤元年二月，潘皇后薨。')
ON CONFLICT DO NOTHING;

WITH relations(first_id, second_id, notes) AS (VALUES
 ('lady_wu_sunjian', 'sun_yi', '《孙坚传》裴注引《志林》记孙翊为吴氏所生。'),
 ('lady_wu_sunjian', 'sun_kuang', '《孙坚传》裴注引《志林》记孙匡为吴氏所生。'),
 ('lady_yuan_sunquan', 'yuan_shu', '《潘夫人传》裴注引《吴录》记袁夫人是袁术之女。')
), directions(source_id, target_id, notes) AS (
 SELECT first_id, second_id, notes FROM relations
 UNION ALL
 SELECT second_id, first_id, notes FROM relations
)
INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
SELECT source_id, target_id, 'ParentChild', 'High', notes, 'service_chronology_089'
FROM directions
WHERE TRUE
ON CONFLICT DO NOTHING;
