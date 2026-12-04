CREATE TABLE scenario_faction_names (
    scenario_id TEXT NOT NULL,
    faction_id TEXT NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    PRIMARY KEY (scenario_id, faction_id),
    FOREIGN KEY (scenario_id, faction_id)
        REFERENCES scenario_faction_states(scenario_id, faction_id)
);

INSERT INTO scenarios (id, name, year, month, era_name, background_zh)
VALUES ('ad234', '五丈原前夜', 234, 1, '青龙二年',
 '诸葛亮筹备从斜谷北出，司马懿在关中设守，孙权可从江淮对曹魏施压。蜀汉的北伐依赖汉中补给，孙吴可在江陵和江淮间调度，辽东公孙渊独守襄平。开局兵力、设施和驻城按地图配置。');

INSERT INTO scenario_faction_states
    (scenario_id, faction_id, exists_in_scenario, selectable, ruler_id)
VALUES ('ad234', 'cao_cao', 1, 1, 'cao_rui'),
       ('ad234', 'liu_bei', 1, 1, 'liu_shan'),
       ('ad234', 'sun_quan', 1, 1, 'sun_quan'),
       ('ad234', 'liaodong', 1, 1, 'gongsun_yuan');

INSERT INTO scenario_faction_names (scenario_id, faction_id, name)
VALUES ('ad234', 'cao_cao', '曹魏'), ('ad234', 'liu_bei', '蜀汉'),
       ('ad234', 'sun_quan', '孙吴');

INSERT INTO scenario_city_states
    (scenario_id, city_id, faction_id, population, gold, food, troops,
     training, agriculture, commerce, defense, city_order)
SELECT 'ad234', city_id,
    CASE WHEN city_id IN ('hefei', 'shouchun', 'lujiang') THEN 'cao_cao' ELSE faction_id END,
    population, gold, food, troops, training, agriculture, commerce, defense, city_order
FROM scenario_city_states WHERE scenario_id = 'ad220';

-- Opening reserves support distinct northern and eastern fronts with ordinary city orders.
WITH garrisons(city_id, gold, food, troops, training, defense, governor) AS (VALUES
 ('luoyang', 1400, 2500, 9500, 74, 255, 'cao_rui'),
 ('changan', 1150, 2950, 11300, 76, 270, NULL),
 ('tianshui', 870, 2450, 7900, 71, 245, NULL),
 ('hefei', 1120, 2750, 9300, 76, 280, NULL),
 ('shouchun', 1000, 2350, 7900, 71, 250, NULL),
 ('chengdu', 1500, 4100, 8500, 75, 250, 'liu_shan'),
 ('hanzhong', 1450, 4150, 12000, 78, 270, NULL),
 ('zitong', 950, 2950, 7300, 70, 210, NULL),
 ('jianye', 1500, 3200, 11000, 77, 250, 'sun_quan'),
 ('jiangling', 1210, 3050, 9600, 76, 265, NULL),
 ('danyang', 1190, 2850, 9700, 77, 235, NULL),
 ('xiangping', 950, 2300, 6500, 68, 235, 'gongsun_yuan')
)
UPDATE scenario_city_states AS city
SET gold = garrisons.gold, food = garrisons.food, troops = garrisons.troops,
    training = garrisons.training, defense = garrisons.defense, governor_id = garrisons.governor
FROM garrisons
WHERE city.scenario_id = 'ad234' AND city.city_id = garrisons.city_id;

INSERT INTO scenario_officer_postings (scenario_id, officer_id, faction_id, source_city_id, city_id)
VALUES
 ('ad234', 'sima_yi', 'cao_cao', 'ye', 'changan'),
 ('ad234', 'guo_huai', 'cao_cao', 'xuchang', 'tianshui'),
 ('ad234', 'man_chong', 'cao_cao', 'puyang', 'hefei'),
 ('ad234', 'wen_qin', 'cao_cao', 'qiao', 'shouchun'),
 ('ad234', 'zhuge_liang', 'liu_bei', 'chengdu', 'hanzhong'),
 ('ad234', 'wei_yan', 'liu_bei', 'chengdu', 'hanzhong'),
 ('ad234', 'lu_xun', 'sun_quan', 'jianye', 'jiangling'),
 ('ad234', 'zhu_ran', 'sun_quan', 'jianye', 'jiangling'),
 ('ad234', 'quan_cong', 'sun_quan', 'jianye', 'danyang');

INSERT INTO scenario_diplomacy (scenario_id, faction_a, faction_b, score, truce_until_turn)
VALUES
 ('ad234', 'cao_cao', 'liu_bei', -65, NULL),
 ('ad234', 'cao_cao', 'sun_quan', -55, NULL),
 ('ad234', 'cao_cao', 'liaodong', 25, NULL),
 ('ad234', 'liu_bei', 'sun_quan', 50, 12);
