ALTER TABLE officer_life_events ADD COLUMN requires_target_city_control INTEGER NOT NULL DEFAULT 0
CHECK (requires_target_city_control = 0 OR (requires_target_city_control = 1
    AND event_kind = 'ServeFaction' AND faction_id IS NOT NULL AND city_id IS NOT NULL));

UPDATE officer_life_events
SET requires_target_city_control = 1,
    notes = '《黄忠传》记刘备南定荆州诸郡后黄忠归附。归附的确切月份缺载。连续战役中，自 209 年起，刘备取得长沙后触发。'
WHERE (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes) =
      ('start_huang_zhong', 'huang_zhong', 209, 1, 'ServeFaction', 'liu_bei', 'changsha',
       '《黄忠传》记刘备南定荆州诸郡后黄忠归附。游戏月份为近似。');
