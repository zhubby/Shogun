-- Scenario layouts take precedence over facilities derived from the city profile.
CREATE TABLE scenario_city_facilities (
    scenario_id TEXT NOT NULL,
    city_id TEXT NOT NULL,
    kind TEXT NOT NULL,
    level INTEGER NOT NULL CHECK (level BETWEEN 1 AND 5),
    PRIMARY KEY (scenario_id, city_id, kind),
    FOREIGN KEY (scenario_id, city_id) REFERENCES scenario_city_states(scenario_id, city_id) ON DELETE CASCADE
);

-- Jiangxia must pay a whole faction's roster from one port at this start.
-- Match stock settings so privately edited treasuries and commerce are preserved.
UPDATE scenario_city_states
SET gold = CASE WHEN gold = 580 THEN 2400 ELSE gold END,
    commerce = CASE WHEN commerce = 224 THEN 560 ELSE commerce END
WHERE (scenario_id, city_id, faction_id) = ('ad208', 'jiangxia', 'liu_bei');

WITH facilities(kind, level) AS (VALUES
    ('Farmland', 2), ('Market', 4), ('TradeDepot', 4), ('Administration', 2)
)
INSERT INTO scenario_city_facilities (scenario_id, city_id, kind, level)
SELECT city.scenario_id, city.city_id, facilities.kind, facilities.level
FROM scenario_city_states AS city CROSS JOIN facilities
WHERE (city.scenario_id, city.city_id, city.faction_id) = ('ad208', 'jiangxia', 'liu_bei');
