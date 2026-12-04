-- Fund the expanded starting rosters through the first campaign season.
UPDATE scenario_city_states
SET gold = 920
WHERE (scenario_id, city_id, faction_id, gold) = ('ad200', 'xiapi', 'liu_bei', 640);

UPDATE scenario_city_states
SET commerce = 224
WHERE (scenario_id, city_id, faction_id, commerce) = ('ad208', 'jiangxia', 'liu_bei', 160);

UPDATE scenario_city_states
SET gold = 1180
WHERE (scenario_id, city_id, faction_id, gold) = ('ad220', 'chengdu', 'liu_bei', 780);
