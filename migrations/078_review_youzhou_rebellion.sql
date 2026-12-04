UPDATE officers
SET biography = '张纯是渔阳人，曾任中山相。朝廷征发的乌桓骑兵因军粮不继而归乡，张纯劝说前泰山太守张举与他们合兵。187 年，两人联络丘力居等乌桓首领，在蓟一带与汉军交战，随后屯驻辽西肥如。张纯自号弥天将军、安定王。公孙瓒在石门击败张纯，刘虞到任后又招抚乌桓诸部，悬赏缉捕张纯与张举。张纯逃出塞外，189 年被门客王政杀死。',
    notes = '生年缺载，约 160 年为游戏估值。据《灵帝纪》取 187 年六月起兵、189 年三月遇害。以辽西城代表肥如营地，以在野表示地图中未单列的张纯势力。'
WHERE id = 'ctk_5f20_7eaf'
  AND biography = '张纯是渔阳人，曾任中山相。灵帝末与张举、乌桓丘力居等举兵，自号弥天将军。刘虞率幽州施行招抚后，张纯部众离散，张纯被部下所杀。'
  AND notes = '史料依据为《后汉书》卷七十三，列传第六十三。本传记其首级送还官府。';

UPDATE officers
SET biography = '张举是渔阳人，曾任泰山太守。187 年，他接受同郡张纯的提议，与乌桓首领联合起兵，后来屯驻辽西肥如。张举自称天子，向州郡发文，要求汉灵帝让位。刘虞出任幽州牧后招抚各部，并悬赏缉拿张举、张纯。二人逃出塞外，旧部降散。张举此后的行踪不详。',
    notes = '生年缺载，约 160 年为游戏估值。以辽西城代表肥如，以在野表示未单列的张举势力。出塞年月缺载，游戏约取 189 年三月退出名册。'
WHERE id = 'ctk_5f20_4e3e'
  AND biography = '张举是渔阳人，曾任泰山太守。中平年间与张纯及乌桓势力起兵，僭称天子。刘虞到幽州招抚各部后，其势力瓦解。'
  AND notes = '史料依据为《后汉书》卷七十三，列传第六十三。史书着重记张纯被杀，张举确切死因与日期未定。';

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('ctk_5f20_7eaf', '008', '《后汉书》卷八，孝灵帝纪', '载中平四年六月反于渔阳、中平五年战败于石门、中平六年三月为刘虞购斩。'),
 ('ctk_5f20_7eaf', '073', '《后汉书》卷七十三，刘虞传及公孙瓒传', '载张纯曾任中山相、屯肥如、自号及其客王政杀纯。'),
 ('ctk_5f20_4e3e', '008', '《后汉书》卷八，孝灵帝纪', '记中平四年六月，张举与同郡张纯起兵。'),
 ('ctk_5f20_4e3e', '073', '《后汉书》卷七十三，刘虞传', '载张举曾任泰山太守、自称天子及逃出塞外。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_078', title,
       'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET event_year = 187, event_month = 6, faction_id = 'wild', city_id = 'liaoxi',
    notes = '《灵帝纪》载中平四年六月张纯、张举举兵。以辽西城代表其后屯兵的肥如。'
WHERE id IN ('ctk_start_ctk_5f20_4e3e', 'ctk_start_ctk_5f20_7eaf')
  AND (event_year, event_month, event_kind, loyalty, notes) =
      (190, 1, 'Appear', 76, 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件')
  AND faction_id IS NULL AND city_id IS NULL AND requires_defeated_faction_id IS NULL;

UPDATE officer_life_events
SET event_month = 3,
    notes = '《灵帝纪》载中平六年三月刘虞购斩张纯，《刘虞传》载张纯为门客王政所杀。'
WHERE id = 'chronology_016_death_ctk_5f20_7eaf'
  AND (event_year, event_month, event_kind, notes) =
      (189, 12, 'Die', '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。');

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, notes)
VALUES ('review_078_zhang_ju_flees', 'ctk_5f20_4e3e', 189, 3, 'BecomeUnavailable',
        '《刘虞传》载张举出塞，具体年月缺载。游戏用张纯失败的 189 年三月登记离场。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES ('ctk_5f20_7eaf', 'ctk_5218_865e', 'Enemy', 'High', '张纯在渔阳起兵，刘虞悬赏缉捕他。', 'service_chronology_078'),
       ('ctk_5218_865e', 'ctk_5f20_7eaf', 'Enemy', 'High', '刘虞招抚乌桓诸部，并悬赏缉捕张纯。', 'service_chronology_078'),
       ('ctk_5f20_4e3e', 'ctk_5218_865e', 'Enemy', 'High', '刘虞悬赏缉捕张举，张举逃出塞外。', 'service_chronology_078'),
       ('ctk_5218_865e', 'ctk_5f20_4e3e', 'Enemy', 'High', '刘虞招抚乌桓诸部，并悬赏缉捕张举。', 'service_chronology_078')
ON CONFLICT DO NOTHING;
