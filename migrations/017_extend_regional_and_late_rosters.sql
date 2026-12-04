-- Follow-up data after the chronology review; preserve migration 016's checksum.
INSERT INTO officers
(id, name, courtesy_name, native_place, birth_year, death_year, gender,
 leadership, strength, intelligence, politics, charm, confidence, biography, notes)
VALUES
('xu_jing', '许靖', '文休', '汝南郡平舆县', NULL, 222, 'Male',
 40, 25, 82, 88, 91, 'High',
 '许靖为东汉末至蜀汉官员，以品评人物著称，战乱中辗转江南、交州，后来入益州，受刘备礼遇。',
 '参考《三国志·许靖传》；生年不详，222年卒。能力为游戏设计，早期编入士燮势力属于区域玩法部署，不代表180年真实政治归属。');
INSERT INTO officer_tags (officer_id, tag_id) VALUES
('xu_jing', 'role:administrator'), ('xu_jing', 'basis:history');
INSERT INTO officer_life_events
(id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) VALUES
('chronology_017_start_xu_jing', 'xu_jing', 180, 1, 'Appear', 'shi_xie', 'cangwu', 80, '区域文官班底；编入士燮势力为玩法近似，不代表180年真实政治归属。'),
('chronology_017_death_xu_jing', 'xu_jing', 222, 12, 'Die', NULL, NULL, NULL, '资料卒年；年内月份为十二月的游戏约定。');
INSERT INTO officer_external_ids
(officer_id, source, external_id, source_url, confidence, notes) VALUES
('xu_jing', 'chronology_review_017', 'xu_jing', 'https://zh.wikisource.org/wiki/三國志/卷38', 'High', '参考《三国志·许靖传》；生年不详，222年卒。');

CREATE TEMP TABLE chronology_review_017 (
    id TEXT PRIMARY KEY, birth_year INTEGER, death_year INTEGER, birth_estimated INTEGER,
    first_year INTEGER, source_url TEXT, notes TEXT
);
INSERT INTO chronology_review_017 VALUES
('sun_ba', 224, 250, 1, 242, 'https://zh.wikipedia.org/wiki/孫霸', '生年约在224至235年之间，游戏取224年推算，250年卒。'),
('cao_shuang', NULL, 249, 0, 226, 'https://en.wikipedia.org/wiki/Cao_Shuang', '生年不详，249年卒；226年登场依据曹叡时期任职作玩法估计。'),
('sun_luban', NULL, NULL, 0, 229, 'https://en.wikipedia.org/wiki/Sun_Luban', '生卒年不详，以229年起有记载的活动安排登场，不反推确定生年。'),
('lady_hu_fen', NULL, NULL, 0, 273, 'https://zh.wikipedia.org/wiki/胡芳', '生卒年不详，以273年入晋宫的活动安排登场，不反推确定生年。');
UPDATE officers SET
    birth_year = (SELECT birth_year FROM chronology_review_017 r WHERE r.id = officers.id),
    death_year = (SELECT death_year FROM chronology_review_017 r WHERE r.id = officers.id),
    birth_year_estimated = (SELECT birth_estimated FROM chronology_review_017 r WHERE r.id = officers.id),
    death_year_estimated = 0,
    notes = notes || '；年代校订017：' || (SELECT notes FROM chronology_review_017 r WHERE r.id = officers.id)
WHERE id IN (SELECT id FROM chronology_review_017);
UPDATE officer_life_events SET
    event_year = (SELECT first_year FROM chronology_review_017 r WHERE r.id = officer_life_events.officer_id),
    notes = notes || '；年代校订017：以成年或已知活动安排，部署为玩法近似。'
WHERE id LIKE 'expansion_003_start_%' AND officer_id IN (SELECT id FROM chronology_review_017);
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT id, 'chronology_review_017', id, source_url, 'Medium', notes FROM chronology_review_017;
INSERT INTO officer_life_events
(id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
SELECT 'chronology_017_death_' || id, id, death_year, 12, 'Die', NULL, NULL, NULL,
       '资料卒年；年内月份为十二月的游戏约定。'
FROM chronology_review_017 r WHERE death_year IS NOT NULL AND NOT EXISTS (
    SELECT 1 FROM officer_life_events e WHERE e.officer_id = r.id AND e.event_kind = 'Die'
);
DROP TABLE chronology_review_017;
