UPDATE officer_life_events
SET event_kind = 'ServeFaction'
WHERE id = 'review_066_teng_luoyang' AND officer_id = 'empress_teng_sunhao'
  AND event_kind = 'MoveToCity' AND faction_id = 'cao_cao' AND city_id = 'luoyang'
  AND requires_defeated_faction_id = 'sun_quan';
