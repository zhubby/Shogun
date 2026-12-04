UPDATE officers
SET biography = '甘夫人是沛人、刘禅生母。刘备领豫州时驻小沛，纳甘氏为妾。刘备先后几度失去正妻，甘夫人常代管家事。她随刘备到荆州，生下刘禅。208 年刘备在当阳长坂败退，赵云护送甘夫人和年幼的刘禅脱险。甘夫人去世后葬于南郡。222 年，刘备追谥她为皇思夫人，遣人迎柩入蜀。刘禅即位后，准诸葛亮等所请，追谥她为昭烈皇后，与刘备合葬。'
WHERE id = 'lady_gan'
  AND biography = '甘夫人是沛人、刘禅生母。刘备在小沛时纳她为妾。长坂溃退时，赵云保护甘夫人与幼主脱险。甘夫人去世后，刘禅即位时追谥为昭烈皇后。';

UPDATE officers
SET notes = '生卒年月缺载。游戏约取 194 年末，以地图上的下邳代表小沛阶段。赤壁剧本以江夏作为刘备家眷的开局驻地。222 年受追谥时她已经去世，游戏以该年岁末标记履历的最晚界限。'
WHERE id = 'lady_gan'
  AND notes = '史料依据为《三国志》卷三十四，蜀书四　二主妃子传第四。有关长坂另见《赵云传》。确切生年仅为旧游戏估值。';

UPDATE officers
SET biography = '糜夫人是东海朐县人，糜竺之妹。196 年，刘备出兵抵御袁术，吕布乘虚攻占下邳。刘备移军广陵郡海西，部下缺少军粮和财物。糜竺将妹妹嫁给刘备，又给他僮客二千及金银钱财，帮助他重新收整部众。糜夫人此后的事迹失载。'
WHERE id = 'lady_mi'
  AND biography = '糜夫人是东海朐人糜竺的妹妹。吕布夺下邳后，刘备转至海西，糜竺将妹妹嫁给刘备，并提供家僮和财物协助重整部众。';

UPDATE officers
SET notes = '史书有麋、糜两种写法，游戏沿用糜氏。名、生卒及婚期月次缺载，游戏按 196 年徐州战事取年末登场，以可选开局中的下邳替代海西。208 年江夏驻地为游戏部署。《三国演义》的长坂投井为小说情节。'
WHERE id = 'lady_mi'
  AND notes = '史料依据为《三国志》卷三十八，蜀书八　许麋孙简伊秦传第八。本传未记她在长坂的结局，投井情节出自演义。';

UPDATE officers
SET biography = '孙夫人是孙权之妹。赤壁战事后，孙权将她嫁给刘备以巩固两家关系。《法正传》记她才捷刚猛，仆从常持刀侍立。《赵云别传》记刘备西征后，孙权遣舟迎回妹妹，孙夫人打算带年幼的刘禅回江东，赵云和张飞截江将刘禅留下。孙夫人此后的生平失载。'
WHERE id = 'lady_sun'
  AND biography = '孙夫人是孙权之妹。孙刘联合期间嫁刘备，刘备入益州后，她回到江东。《赵云别传》还记她离开时赵云、张飞拦回刘禅。';

UPDATE officers
SET notes = '名和生卒年月缺载。孙尚香见后世戏曲等作品。婚期与返吴月次为游戏估值，约取 209 年末、211 年末。地图以江夏代表刘备军的公安阶段，以建业代表孙权当时移治的秣陵。'
WHERE id = 'lady_sun'
  AND notes = '史料依据为《三国志》卷三十七，蜀书七　庞统法正传第七。正史未载个人名，孙尚香是后世常用名。';

UPDATE officers
SET biography = '穆皇后吴氏是陈留人，吴壹之妹。吴家与刘焉有旧，举家随他入蜀。刘焉为儿子刘瑁娶吴氏为妻，刘瑁去世后，吴氏寡居。刘备平定益州后，在法正等人劝说下纳她为夫人。219 年，她被立为汉中王后。221 年五月，刘备命诸葛亮持节授她皇后玺绶。223 年刘禅继位，尊她为皇太后，称长乐宫。245 年去世，与刘备合葬惠陵。'
WHERE id = 'empress_mu'
  AND biography = '穆皇后吴氏是吴懿之妹，陈留人，早年随家族入蜀。初嫁刘焉子刘瑁，刘瑁死后改嫁刘备，先为汉中王后，后来立为蜀汉皇后。刘禅即位后尊她为皇太后。';

UPDATE officers
SET notes = '名与生年缺载，约 174 年出生为配合早年婚姻阶段的游戏估值。登记约 189 年末随刘焉入蜀，约 214 年末归入刘备内廷。后者须待本局刘璋势力失去全部城池。245 年卒的具体月份缺载，剧本取岁末。'
WHERE id = 'empress_mu'
  AND notes = '史料依据为《三国志》卷三十四，蜀书四　二主妃子传第四。吴氏是姓氏称法，正史未记其字；160年生是旧游戏估值。';

UPDATE officers
SET birth_year = NULL, birth_year_estimated = 0
WHERE id IN ('lady_gan', 'lady_mi', 'lady_sun')
  AND (birth_year, birth_year_estimated) = (160, 1);

UPDATE officers
SET birth_year = 174
WHERE id = 'empress_mu' AND (birth_year, birth_year_estimated) = (160, 1);

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('lady_gan', 'role:empress'),
       ('empress_mu', 'role:empress'),
       ('lady_sun', 'affiliation:shu_han')
ON CONFLICT DO NOTHING;

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('lady_gan', '034', '《三国志》卷三十四，甘皇后传', '载沛籍、入刘备内廷、摄内事、刘禅出生、长坂脱险以及两次追谥。'),
 ('lady_gan', '036', '《三国志》卷三十六，赵云传', '载当阳长坂败退时，赵云保护甘夫人与幼年刘禅脱险。'),
 ('lady_gan', '032', '《三国志》卷三十二，先主传', '载陶谦表刘备为豫州刺史，刘备屯小沛。'),
 ('lady_mi', '038', '《三国志》卷三十八，糜竺传', '载海西阶段糜竺以妹为刘备夫人，资助僮客与财物。'),
 ('lady_mi', '032', '《三国志》卷三十二，先主传', '载建安元年刘备与袁术交战、吕布夺下邳，刘备移军海西。'),
 ('lady_sun', '037', '《三国志》卷三十七，法正传', '载孙权以妹嫁给刘备，孙夫人随刘备居公安时的行止。'),
 ('lady_sun', '036', '《三国志》卷三十六，赵云传注引《赵云别传》', '载刘备入蜀后孙权遣舟迎妹，赵云和张飞截江留刘禅。'),
 ('lady_sun', '047', '《三国志》卷四十七，吴主传', '载建安十六年孙权徙治秣陵，次年改名建业。'),
 ('empress_mu', '034', '《三国志》卷三十四，穆皇后传', '载陈留籍、随刘焉入蜀、嫁刘瑁及刘备、受封、获尊皇太后和合葬惠陵。'),
 ('empress_mu', '031', '《三国志》卷三十一，刘二牧传', '载刘焉入蜀及其子刘瑁随行。'),
 ('empress_mu', '032', '《三国志》卷三十二，先主传', '载建安十九年刘备攻取益州，为入其内廷的时间下限。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_080', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES ('lady_gan', 'liu_shan', 'ParentChild', 'High', '刘禅是甘夫人所生。', 'service_chronology_080'),
       ('liu_shan', 'lady_gan', 'ParentChild', 'High', '甘夫人是刘禅生母。', 'service_chronology_080'),
       ('lady_sun', 'sun_quan', 'Sibling', 'High', '孙夫人是孙权之妹。', 'service_chronology_080'),
       ('sun_quan', 'lady_sun', 'Sibling', 'High', '孙权曾以妹妹嫁给刘备。', 'service_chronology_080'),
       ('lady_mi', 'mi_fang', 'Sibling', 'High', '《糜竺传》称糜夫人与糜芳均为糜竺的弟妹。', 'service_chronology_080'),
       ('mi_fang', 'lady_mi', 'Sibling', 'High', '《糜竺传》称糜夫人与糜芳均为糜竺的弟妹。', 'service_chronology_080')
ON CONFLICT DO NOTHING;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes,
  requires_defeated_faction_id)
VALUES
 ('review_080_gan_xiapi', 'lady_gan', 194, 12, 'Appear', 'liu_bei', 'xiapi', 82,
  '据刘备屯小沛时纳甘氏的记载安排登场。下邳和月次为游戏部署。', NULL),
 ('review_080_gan_jiangxia', 'lady_gan', 208, 9, 'MoveToCity', 'liu_bei', 'jiangxia', NULL,
  '长坂败退后获救。游戏以江夏表示刘备家眷获救后的落脚地。', NULL),
 ('review_080_gan_death_cutoff', 'lady_gan', 222, 12, 'Die', NULL, NULL, NULL,
  '甘夫人卒月与卒年缺载，章武二年追谥时已经去世。游戏用这一年岁末作为开局履历最晚界限。', NULL),
 ('review_080_mi_xiapi', 'lady_mi', 196, 12, 'Appear', 'liu_bei', 'xiapi', 82,
  '糜氏在刘备军退至海西时入其内廷。取约 196 年末并用下邳表示早期徐州活动。', NULL),
 ('review_080_sun_jiangxia', 'lady_sun', 209, 12, 'Appear', 'liu_bei', 'jiangxia', 78,
  '赤壁之后孙权以妹嫁刘备。游戏约取 209 年末，以江夏表示公安阶段。', NULL),
 ('review_080_sun_returns', 'lady_sun', 211, 12, 'ServeFaction', 'sun_quan', 'jianye', 78,
  '刘备西征后孙权遣舟迎妹。游戏约取 211 年末，以建业表示秣陵。', NULL),
 ('review_080_mu_liu_zhang', 'empress_mu', 189, 12, 'Appear', 'liu_zhang', 'chengdu', 78,
  '吴氏随家族入蜀。具体年月缺载，游戏约取 189 年末，以刘璋势力代表当时的刘氏益州。', NULL),
 ('review_080_mu_liu_bei', 'empress_mu', 214, 12, 'ServeFaction', 'liu_bei', 'chengdu', 82,
  '刘备平定益州后纳吴氏为夫人。游戏约取 214 年末，并等待刘璋势力失去全部城池。', 'liu_zhang')
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET notes = '《穆皇后传》记延熙八年去世，确切卒月缺载，游戏取岁末。'
WHERE id = 'chronology_016_death_empress_mu'
  AND (event_year, event_month, event_kind) = (245, 12, 'Die')
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';
