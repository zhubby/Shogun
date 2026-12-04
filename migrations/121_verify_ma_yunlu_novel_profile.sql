UPDATE officers
SET name = '马云騄'
WHERE id = 'ma_yunlu' AND name = '马云禄';

UPDATE officers
SET biography = '周大荒《反三国演义》中的马云騄是马腾之女、马超之妹。马岱赶到凉州告知马腾父子遇害后，马超起兵，她受命驻守长安。随军入蜀时，她在成都城外生擒刘璝，与前来截住刘璝的赵云相见。益州平定后，刘备主婚，诸葛亮和法正作媒，两人在成都成婚。她后来率西凉骑兵随赵云作战，小说结尾获封敦煌公主，授扬威将军。'
WHERE id = 'ma_yunlu'
  AND biography = '马云禄是周大荒《反三国演义》中的女将。她是马超的妹妹，擅长骑射，小说为她与赵云安排了婚配。游戏在 211 年关中战事前将她安排在武威，随马氏势力登场。';

UPDATE officers
SET notes = '回次按国学导航转录本标注，与 QQ 阅读的《反三国志演义》正文互校。QQ 阅读将楔子计为第一章，章号比回次大一。小说第八回写她登场时二十二岁。游戏采用 211 年正月随马氏势力在武威登场的设定，生卒年留空。'
WHERE id = 'ma_yunlu'
  AND notes = '角色姓名、亲属、婚配沿用周大荒小说设定。当前出处记录到书名，具体底本和回目待核。人物生卒栏留空。';

DELETE FROM officer_external_ids
WHERE officer_id = 'ma_yunlu' AND external_id = '周大荒《反三国演义》'
  AND source_url = '' AND confidence = 'Low'
  AND (source, notes) IN (
      ('biography_review_024', '角色姓名与婚配依据现代小说。'),
      ('service_chronology_116', '小说中的姓名、家系及婚配，具体底本和回目待核。')
  );

WITH chapters(title, chapter, notes) AS (VALUES
    ('周大荒《反三国演义》第八回', '9',
     '马云騄在凉州登场。小说写她是马腾的女儿，马超、马铁和马休的妹妹，随后受命镇守长安。'),
    ('周大荒《反三国演义》第十回', '11',
     '在成都城外生擒刘璝并与赵云相见。益州平定后，刘备主婚，诸葛亮、法正为媒。'),
    ('周大荒《反三国演义》第四十六回', '47',
     '随赵云作战。赵云陷入危急时，她收起银枪，开弓射中张郃。'),
    ('周大荒《反三国演义》第五十八回', '59',
     '小说结局论功行赏，封马云騄为敦煌公主，授扬威将军。'),
    ('周大荒《反三国演义》第六十回', '61',
     '作者自述为马超创作妹妹、安排她嫁给赵云，并将她定名为「马云騄」。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer.id, 'service_chronology_121', chapters.title,
       'https://ubook.reader.qq.com/book-read/784956/' || chapters.chapter, 'Low', chapters.notes
FROM officers AS officer CROSS JOIN chapters
WHERE officer.id = 'ma_yunlu'
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET notes = '周大荒《反三国演义》第十回写二人在成都成婚。', source = 'service_chronology_121'
WHERE (source_officer_id, target_officer_id) IN (('ma_yunlu', 'zhao_yun'), ('zhao_yun', 'ma_yunlu'))
  AND (relationship_kind, confidence, notes, source) =
      ('Spouse', 'Low', '现代小说人物关系，用于本作玩法，不作史实婚配。', 'manual_curated');

WITH family(relative_id, kind, notes) AS (VALUES
    ('ma_teng', 'ParentChild', '周大荒《反三国演义》第八回写马云騄是马腾之女。'),
    ('ma_chao', 'Sibling', '周大荒《反三国演义》第八回写马云騄是马超之妹。')
),
relationships(source_id, target_id, kind, notes) AS (
    SELECT 'ma_yunlu', relative_id, kind, notes FROM family
    UNION ALL
    SELECT relative_id, 'ma_yunlu', kind, notes FROM family
)
INSERT INTO officer_relationships (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
SELECT source_officer.id, target_officer.id, relationships.kind, 'Low', relationships.notes, 'service_chronology_121'
FROM relationships
JOIN officers AS source_officer ON source_officer.id = relationships.source_id
JOIN officers AS target_officer ON target_officer.id = relationships.target_id
WHERE TRUE
ON CONFLICT DO NOTHING;
