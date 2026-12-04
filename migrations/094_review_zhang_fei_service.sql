WITH profile(old_biography, old_notes, biography, notes) AS (VALUES
 (
  '张飞字益德，涿郡人，早年从刘备起兵。长坂撤退时断后，入蜀时从荆州溯江而进，后在宕渠击败张郃。刘备准备伐吴时，他在阆中被部下范疆、张达杀害。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。本传作益德，演义通作翼德。167年为游戏年龄估值。',
  '张飞字益德，涿郡人，早年追随刘备，与关羽同任别部司马。刘备领徐州时，张飞曾守下邳，吕布乘隙夺城。随刘备和曹操击败吕布后，曹操任张飞为中郎将。208 年曹军追至当阳长坂，张飞率二十骑断后。刘备平定江南数郡后，张飞任宜都太守。入蜀时，他攻取江州并擒获严颜，随后领巴西太守，在宕渠击败张郃。219 年刘备称汉中王，拜张飞为右将军。221 年刘备称帝，张飞迁车骑将军、领司隶校尉。六月，张飞准备从阆中率军赴江州会合，被部下张达、范疆杀害，后谥桓侯。',
  '《三国志》本传作益德，《三国演义》作翼德。167 年为游戏年龄估值，早年从军的确切年月缺载。游戏按成年年在涿登场，以江夏代表荆州驻地，以梓潼代表巴西驻地。200 年剧本延用张飞此前守下邳的部署。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profile.old_biography
                     THEN profile.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profile.old_notes
                 THEN profile.notes ELSE officers.notes END
FROM profile
WHERE officers.id = 'zhang_fei'
  AND (officers.biography = profile.old_biography OR officers.notes = profile.old_notes);

WITH sources(chapter, title, notes) AS (VALUES
 ('036.htm', '《三国志》卷三十六，张飞传', '载早年追随刘备、出任别部司马、长坂断后、入蜀擒严颜、领巴西太守和遇害经过。'),
 ('032.htm', '《三国志》卷三十二，先主传', '正文与裴注载下邳失守、宕渠战事，并于章武元年六月记张飞遇害。'),
 ('009.htm', '《三国志》卷九，夏侯渊传附夏侯霸', '裴注引《魏略》，载张飞在建安五年娶夏侯霸从妹为妻，其女成为刘禅皇后。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT 'zhang_fei', 'service_chronology_094', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter,
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET city_id = 'zhuo',
    notes = '《张飞传》记涿郡人，少与关羽同随刘备。游戏以 185 年成年时在涿登场。'
WHERE id = 'start_zhang_fei' AND officer_id = 'zhang_fei'
  AND (event_year, event_month, event_kind, faction_id, city_id, notes) =
      (185, 1, 'Appear', 'liu_bei', 'xiapi', '根据第一版历史目录生成的初始登场事件')
  AND loyalty IS NULL AND requires_defeated_faction_id IS NULL;

UPDATE officer_life_events
SET event_month = 6,
    notes = '《先主传》于章武元年六月记张飞被左右杀害。《张飞传》载其准备自阆中赴江州时遇害。'
WHERE id = 'death_zhang_fei' AND officer_id = 'zhang_fei'
  AND (event_year, event_month, event_kind, notes) =
      (221, 12, 'Die', '根据人物死亡年生成的离场事件')
  AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL
  AND requires_defeated_faction_id IS NULL;

WITH postings(id, year, month, city_id, notes) AS (VALUES
 ('review_094_zhang_fei_xiapi', 196, 1, 'xiapi',
  '《先主传》裴注引《英雄记》记张飞在刘备与袁术相持时守下邳。游戏取建安元年正月表示守城阶段。'),
 ('review_094_zhang_fei_jiangxia', 208, 9, 'jiangxia',
  '《张飞传》记张飞在当阳长坂为刘备断后，后来任宜都太守。游戏以建安十三年秋的江夏代表荆州驻地。'),
 ('review_094_zhang_fei_jiangzhou', 214, 6, 'jiangzhou',
  '《张飞传》记入蜀攻取江州，擒巴郡太守严颜。江州攻取的月日缺载，游戏按益州易手的 214 年夏排期。'),
 ('review_094_zhang_fei_zitong', 215, 12, 'zitong',
  '《张飞传》记刘备平益州后以张飞领巴西太守，后在宕渠拒张郃。游戏以 215 年末及梓潼代表巴西驻防阶段。')
)
INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, 'zhang_fei', year, month, 'MoveToCity', 'liu_bei', city_id, notes
FROM postings
WHERE EXISTS (
  SELECT 1
  FROM officer_life_events
  WHERE id = 'start_zhang_fei' AND officer_id = 'zhang_fei'
    AND (event_year, event_month, event_kind, faction_id, city_id, notes) =
        (185, 1, 'Appear', 'liu_bei', 'zhuo', '《张飞传》记涿郡人，少与关羽同随刘备。游戏以 185 年成年时在涿登场。')
    AND loyalty IS NULL AND requires_defeated_faction_id IS NULL
)
ON CONFLICT DO NOTHING;

UPDATE scenario_city_states
SET governor_id = NULL
WHERE (scenario_id, city_id, faction_id, governor_id) IN (
 ('ad190', 'xiapi', 'tao_qian', 'zhang_fei'),
 ('ad208', 'xiapi', 'cao_cao', 'zhang_fei'),
 ('ad220', 'xiapi', 'cao_cao', 'zhang_fei')
);
