ALTER TABLE officer_life_events
ADD COLUMN requires_defeated_faction_id TEXT REFERENCES factions(id);

UPDATE officer_life_events
SET requires_defeated_faction_id = 'liu_bei'
WHERE event_kind = 'ServeFaction' AND faction_id = 'cao_cao'
  AND id IN (
    'review_051_luo_xian_wei', 'review_051_huo_yi_wei', 'review_051_xi_zheng_wei',
    'review_051_zhang_shao_wei', 'review_052_dong_jue_wei', 'review_052_qiao_zhou_luoyang'
  );
