WITH reviewed(id, previous_biography, biography, notes) AS (VALUES
 ('cao_ang',
  '曹昂字子脩，是曹操与刘氏之子，由丁夫人抚育。建安二年随军至宛城，张绣突袭时战死。裴注引《魏略》记曹操自述因乘其马而脱险。',
  '曹昂字子修，是曹操长子，刘夫人所生。刘夫人早逝，曹昂由丁夫人抚养，弱冠时举孝廉。197 年正月，他随曹操南征。张绣降而复叛，曹昂在宛城战死。《武帝纪》裴注引《世语》记曹昂把马交给曹操，曹操因此脱身。曹昂无亲生子，后来朝廷立曹琬继其后，追谥曹昂为丰愍王。',
  '生年缺载，据弱冠举孝廉并在 197 年随军战死的记载，游戏约取 177 年。190 年陈留和 196 年许昌为剧本驻地。卒月据《武帝纪》。'),
 ('cao_chong',
  '曹冲字仓舒，曹操与环夫人之子。幼年善于观察，曾以船的吃水量比较象与石的重量，也曾设法为因鼠咬马鞍获罪的库吏解围。建安十三年病逝，史载年十三。',
  '曹冲字仓舒，是曹操与环夫人之子。《三国志》记他小时候曾建议让象上船，在船身标出水线，再用重物装船至同一水线，分批称重。他还曾用衣物被鼠咬的事为看守仓库的吏员解围。曹操曾在群臣面前称许曹冲，有意让他继承家业。208 年，曹冲病卒，年十三。231 年追封为邓哀王。',
  '生年由建安十三年卒、年十三折算。出生和卒月缺载，游戏分别取 196 年九月和 208 年岁末。许昌是曹氏家眷的剧本驻地。'),
 ('cao_zhang',
  '曹彰字子文，曹操与卞夫人之子。建安末率军平定代郡、上谷乌桓叛事，获曹操以黄须儿称赞。曹丕即位后封任城王，黄初四年入朝时去世。',
  '曹彰字子文，是曹操与卞夫人之子。少年擅长骑射，多次随军出征。216 年封鄢陵侯。218 年受命为北中郎将、行骁骑将军，率军征讨代郡乌桓，在涿郡采纳田豫的建议稳住阵势，随后追至桑干。鲜卑首领轲比能见曹彰得胜，前来请服。曹彰赴长安复命，将战功归于诸将。曹操后来留他镇守长安。曹丕即位后令他就国，222 年封任城王。223 年六月，他入朝时病卒。',
  '史书未载生年，游戏约取 189 年。早期驻地沿用原剧本。统兵镇长安取曹操于 219 年撤出汉中后的阶段，月份为游戏排期。卒月据《文帝纪》。'),
 ('cao_zhi',
  '曹植字子建，曹操与卞夫人之子。少年能文，一度得到曹操器重。曹丕继位后数次改封，晚年为陈王。其诗赋是建安文学的重要作品，《洛神赋》尤为流传。',
  '曹植字子建，是曹操与卞夫人之子。十余岁时已能读经、写辞赋，铜雀台建成后曾应曹操之命作赋，受到称许。211 年封平原侯，后徙封临淄侯，一度参与曹氏嗣位之争。擅开司马门后日渐失宠。曹丕继位后，他屡次改封，最终封陈王。曹植晚年多次上疏求用，232 年十一月病卒，年四十一。传世作品有《洛神赋》等。',
  '生年由太和六年卒、年四十一折算。游戏于 204 年曹操取邺后安排少年登场，此前居所无确载。游戏以山阳代表鄄城和雍丘阶段的驻地。卒月据《明帝纪》。'),
 ('cao_xiong',
  '曹熊是曹操与卞夫人之子，与曹丕、曹彰、曹植同母。史书只记其早薨，魏建立后追封萧怀公，后追进为王。',
  '曹熊是曹操与卞夫人之子，与曹丕、曹彰、曹植同母。《三国志》记载他早逝，221 年追封萧怀公，229 年追封为王。其子曹炳于 234 年继承封国，后来去世，萧国因无嗣而撤除。',
  '生卒年月与具体任事缺载。游戏约取 195 年出生、196 年迁许后入局，以 220 年末代表 221 年获追封前已去世的情况。')
)
UPDATE officers
SET biography = reviewed.biography, notes = reviewed.notes
FROM reviewed
WHERE officers.id = reviewed.id AND officers.biography = reviewed.previous_biography
  AND officers.notes LIKE '史料依据为《三国志》卷%';

UPDATE officers SET courtesy_name = '子修'
WHERE id = 'cao_ang' AND courtesy_name = '子脩';

WITH dates(id, year) AS (VALUES ('cao_ang', 177), ('cao_zhang', 189), ('cao_xiong', 195))
UPDATE officers
SET birth_year = dates.year, birth_year_estimated = 1
FROM dates
WHERE officers.id = dates.id AND birth_year IS NULL AND birth_year_estimated = 0;

UPDATE officers SET death_year = 220, death_year_estimated = 1
WHERE id = 'cao_xiong' AND death_year IS NULL AND death_year_estimated = 0;

WITH stats(id, leadership, strength, intelligence, politics, charm) AS (VALUES
 ('cao_zhang', 77, 87, 62, 49, 70),
 ('cao_zhi', 42, 29, 87, 74, 80)
)
UPDATE officers
SET (leadership, strength, intelligence, politics, charm) =
    (stats.leadership, stats.strength, stats.intelligence, stats.politics, stats.charm)
FROM stats
WHERE officers.id = stats.id
  AND (officers.leadership, officers.strength, officers.intelligence, officers.politics, officers.charm) =
      (48, 32, 72, 76, 68);

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('cao_zhang', 'role:general'), ('cao_zhang', 'role:warrior'), ('cao_zhi', 'role:poet')
ON CONFLICT DO NOTHING;

DELETE FROM officer_tags
WHERE (officer_id, tag_id) IN (('cao_chong', 'role:official'), ('cao_xiong', 'role:official'));

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('cao_ang', '001', '《三国志》卷一，武帝纪', '载建安二年正月曹操征宛、张绣复叛与曹昂战死。裴注引《世语》载曹昂进马。'),
 ('cao_ang', '005', '《三国志》卷五，武宣卞皇后传裴注引《魏略》', '载刘氏早卒、丁夫人抚养曹昂，以及曹昂死后丁夫人与曹操失和。'),
 ('cao_ang', '020', '《三国志》卷二十，丰愍王昂传', '载字子修、弱冠举孝廉、无子及追封。'),
 ('cao_chong', '020', '《三国志》卷二十，邓哀王冲传', '载字仓舒、母环夫人、称象、为库吏解围及建安十三年卒，年十三。'),
 ('cao_zhang', '019', '《三国志》卷十九，任城威王彰传', '载骑射、任北中郎将讨代郡乌桓、留驻长安及封任城王。'),
 ('cao_zhang', '002', '《三国志》卷二，文帝纪', '载黄初四年六月，任城王彰薨于京都。'),
 ('cao_zhi', '019', '《三国志》卷十九，陈思王植传', '载铜雀台作赋、历次改封、嗣位争议及卒时年四十一。'),
 ('cao_zhi', '003', '《三国志》卷三，明帝纪', '载太和六年十一月，陈思王植薨。'),
 ('cao_zhi', '001', '《三国志》卷一，武帝纪', '载建安九年八月曹操取邺、十五年冬建铜雀台。'),
 ('cao_xiong', '019', '《三国志》卷十九，萧怀王熊传', '载曹熊早薨，黄初二年追封萧怀公、太和三年追封爵为王及其子曹炳继封。'),
 ('cao_xiong', '020', '《三国志》卷二十，武文世王公传', '载卞皇后生曹丕、曹彰、曹植、曹熊。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_081', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH brothers(id) AS (VALUES ('cao_pi'), ('cao_zhang'), ('cao_zhi'), ('cao_xiong'))
INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
SELECT first.id, second.id, 'Sibling', 'High',
       '《三国志·武文世王公传》记两人同为曹操与卞皇后所生。', 'service_chronology_081'
FROM brothers first CROSS JOIN brothers second
WHERE first.id <> second.id
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES ('cao_xiong', 'cao_cao', 'ParentChild', 'High', '曹熊为曹操与卞皇后之子。', 'service_chronology_081'),
       ('cao_cao', 'cao_xiong', 'ParentChild', 'High', '曹熊为曹操与卞皇后之子。', 'service_chronology_081')
ON CONFLICT DO NOTHING;

WITH debut(officer_id, event_year, event_month, city_id, notes) AS (VALUES
 ('cao_ang', 190, 1, 'chenliu', '游戏安排曹昂在陈留随曹氏家眷登场。出仕年月无确载。'),
 ('cao_chong', 196, 9, 'xuchang', '生年由建安十三年卒、年十三折算。游戏按迁许后曹氏家眷驻地安排登场。'),
 ('cao_zhang', 190, 1, 'xuchang', '早年经历见本传，生年与驻地采用剧本估值。'),
 ('cao_zhi', 204, 8, 'ye', '曹操于建安九年八月取邺。曹植少年能文，游戏从此时起将他安排在邺。'),
 ('cao_xiong', 196, 9, 'xuchang', '曹熊出生和早年驻地无确载，以曹氏家眷迁许阶段安排登场。')
)
UPDATE officer_life_events
SET event_year = debut.event_year, event_month = debut.event_month,
    city_id = debut.city_id, notes = debut.notes
FROM debut
WHERE officer_life_events.id = 'expansion_003_start_' || debut.officer_id
  AND (officer_life_events.event_year, officer_life_events.event_month, event_kind, faction_id,
       officer_life_events.city_id, loyalty, officer_life_events.notes) =
      (190, 1, 'Appear', 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件')
  AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_081_cao_ang_xuchang', 'cao_ang', 196, 9, 'MoveToCity', 'cao_cao', 'xuchang',
  '建安元年曹操迎汉献帝都许，游戏将随军前的曹昂驻地安排在许昌。'),
 ('review_081_cao_ang_death', 'cao_ang', 197, 1, 'Die', NULL, NULL,
  '《武帝纪》载建安二年正月曹操至宛，张绣复叛，曹昂遇害。'),
 ('review_081_cao_chong_death', 'cao_chong', 208, 12, 'Die', NULL, NULL,
  '《邓哀王冲传》载建安十三年病卒，卒月缺载，游戏取岁末。'),
 ('review_081_cao_zhang_changan', 'cao_zhang', 219, 6, 'MoveToCity', 'cao_cao', 'changan',
  '《任城威王彰传》载曹操东还后以曹彰行越骑将军，留长安。游戏取 219 年撤军后的六月。'),
 ('review_081_cao_zhang_shanyang', 'cao_zhang', 222, 1, 'MoveToCity', 'cao_cao', 'shanyang',
  '《任城威王彰传》载黄初三年封任城王，具体月份缺载。游戏以山阳作为任城附近驻地。'),
 ('review_081_cao_zhang_death', 'cao_zhang', 223, 6, 'Die', NULL, NULL,
  '《文帝纪》载黄初四年六月甲戌，任城王曹彰薨于京都。'),
 ('review_081_cao_zhi_shanyang', 'cao_zhi', 222, 1, 'MoveToCity', 'cao_cao', 'shanyang',
  '《陈思王植传》载黄初三年为鄄城王，次年徙封雍丘。游戏以山阳作为这段时期的驻地。'),
 ('review_081_cao_zhi_chen', 'cao_zhi', 232, 2, 'MoveToCity', 'cao_cao', 'chen',
  '《陈思王植传》载太和六年二月，以陈四县封曹植为陈王。'),
 ('review_081_cao_zhi_death', 'cao_zhi', 232, 11, 'Die', NULL, NULL,
  '《明帝纪》载太和六年十一月庚寅，陈思王曹植薨。'),
 ('review_081_cao_xiong_death', 'cao_xiong', 220, 12, 'Die', NULL, NULL,
  '《萧怀王熊传》记曹熊早薨，黄初二年追封萧怀公。游戏约取追封前一年岁末。')
ON CONFLICT DO NOTHING;

DELETE FROM scenario_officer_postings
WHERE officer_id = 'cao_xiong' AND scenario_id IN ('ad190', 'ad200', 'ad208', 'ad220')
  AND (faction_id, source_city_id, city_id) = ('cao_cao', 'xuchang', 'chen');

DELETE FROM scenario_officer_postings
WHERE officer_id = 'cao_zhang' AND scenario_id = 'ad220'
  AND (faction_id, source_city_id, city_id) = ('cao_cao', 'xuchang', 'ye');
