UPDATE officers
SET biography = '明成化本《花关索出身传》前集写鲍三娘是鲍凯之女，善使双刀，也能连发数箭。父兄败于关索后，她出鲍家庄迎战，两人以绵索相套。张擒龙射断绳索，关索擒住她。鲍三娘向父亲表明愿与关索成婚，鲍凯随后设宴。'
WHERE id = 'bao_sanniang'
  AND biography = '鲍三娘见于讲唱文学《花关索传》。她善武，在鲍家庄与关索交手，后来与关索成婚。这个形象在不同讲唱和改编作品中的经历有所变化。';

UPDATE officers
SET notes = '事见明成化本《新编全相说唱足本花关索出身传》前集，版本参照上海博物馆藏原刻的 1979 年文物出版社影印本。校点本摘录记作「包〔鲍〕三娘」，并写她当时年方十八。游戏安排她于 225 年正月在江阳以在野身份登场，生卒和籍贯留空。'
WHERE id = 'bao_sanniang'
  AND notes = '游戏以《花关索传》的鲍家庄故事为人物背景，沿用关索故事的时段，于 225 年正月安排鲍三娘在江阳以在野身份登场。江阳为地图部署，生卒和籍贯留空。';

DELETE FROM officer_external_ids
WHERE officer_id = 'bao_sanniang' AND external_id = '讲唱文学《花关索传》'
  AND source_url = '' AND confidence = 'Medium'
  AND (source, notes) IN (
      ('biography_review_024', '民间文学人物，剧情随版本变化。'),
      ('service_chronology_104', '讲唱文学中的鲍家庄、比武和婚配情节是本角色的创作依据。')
  );

WITH sources(title, url, notes) AS (VALUES
    ('《花关索出身传》前集，1979 年影印本版权页',
     'https://www0.kfzimg.com/sw/kfz-cos/kfzimg/cdeaefbb/df4036bbdc909331_b.jpg',
     '版权页注明据上海博物馆藏原刻影印，文物出版社 1979 年 6 月出版。'),
    ('《花关索出身传》前集，鲍三娘出庄比武',
     'https://p3.toutiaoimg.com/tos-cn-i-qvj2lq49k0/6f314b6e85f54708a1bbc57da2ad74fe~tplv-tt-large.image',
     '前集刻本插图。前集正文写她使双刀、放连珠箭，与关索比武。'),
    ('《花关索出身传》前集，鲍三娘与关索成婚',
     'https://p3.toutiaoimg.com/tos-cn-i-qvj2lq49k0/5d16440f040c49b5b1b92ea0134d1be0~tplv-tt-large.image',
     '前集刻本插图。前集正文写鲍三娘自陈婚愿，鲍凯设宴。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer.id, 'service_chronology_122', sources.title, sources.url, 'Medium', sources.notes
FROM officers AS officer CROSS JOIN sources
WHERE officer.id = 'bao_sanniang'
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET notes = '明成化本《花关索出身传》前集写鲍三娘与关索比武后成婚。', source = 'service_chronology_122'
WHERE (source_officer_id, target_officer_id) IN (
    ('bao_sanniang', 'guan_suo'), ('guan_suo', 'bao_sanniang')
) AND (relationship_kind, confidence, notes, source) =
    ('Spouse', 'Low', '花关索讲唱故事中的婚配设定。', 'biography_review_024');
