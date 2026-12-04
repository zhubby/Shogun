-- Keep documentary dates separate from gameplay estimates. Unknown dates stay NULL.
ALTER TABLE officers ADD COLUMN birth_year_estimated INTEGER NOT NULL DEFAULT 0
    CHECK (birth_year_estimated IN (0, 1));
ALTER TABLE officers ADD COLUMN death_year_estimated INTEGER NOT NULL DEFAULT 0
    CHECK (death_year_estimated IN (0, 1));

-- Migration 002 supplied 160 for these originally undated profiles. Keep the
-- gameplay age, but do not present the placeholder as a documented birth year.
UPDATE officers SET birth_year_estimated = 1,
    notes = notes || '；生年160为旧版游戏推算，并非确定史料。'
WHERE birth_year = 160 AND id IN (
    'ctk_5218_5ba0', 'ctk_5218_5cb1', 'ctk_5218_7109', 'ctk_5218_7426',
    'ctk_5218_8206', 'ctk_5218_865e', 'ctk_5218_9676', 'ctk_5f20_2b5ae',
    'ctk_5f20_4e16_5e73', 'ctk_5f20_4e3e', 'ctk_5f20_5141', 'ctk_5f20_52cb',
    'ctk_5f20_5357_31', 'ctk_5f20_5357_32', 'ctk_5f20_536b', 'ctk_5f20_5b9d',
    'ctk_5f20_5cfb', 'ctk_5f20_5e03', 'ctk_5f20_5f25', 'ctk_5f20_5f53',
    'ctk_5f20_608c', 'ctk_5f20_627f_31', 'ctk_5f20_65e2', 'ctk_5f20_6768',
    'ctk_5f20_6881', 'ctk_5f20_6a2a', 'ctk_5f20_6b66', 'ctk_5f20_6d25',
    'ctk_5f20_6d4e', 'ctk_5f20_6e29_31', 'ctk_5f20_71d5', 'ctk_5f20_723d',
    'ctk_5f20_7279', 'ctk_5f20_7ea6', 'ctk_5f20_7eaf', 'ctk_5f20_7ecd',
    'ctk_5f20_7edf', 'ctk_5f20_7ee3', 'ctk_5f20_7f09', 'ctk_5f20_7ffc',
    'ctk_5f20_8083', 'ctk_5f20_82de', 'ctk_5f20_82f1', 'ctk_5f20_8302',
    'ctk_5f20_8457', 'ctk_5f20_864e', 'ctk_5f20_89d2', 'ctk_5f20_8c61',
    'ctk_5f20_8d85', 'ctk_5f20_8fbe', 'ctk_5f20_9075', 'ctk_5f20_9088',
    'ctk_5f20_94a7', 'ctk_5f20_95ff', 'ctk_5f20_97f3',
    'empress_mu', 'lady_gan', 'lady_mi', 'lady_sun', 'zhang_song'
);
UPDATE officers SET birth_year_estimated = 1
WHERE birth_year IS NOT NULL AND (notes LIKE '%生年%估算%' OR notes LIKE '%生卒年%估算%');
UPDATE officers SET death_year_estimated = 1
WHERE death_year IS NOT NULL AND notes LIKE '%生卒年%估算%';

-- Original short biographies; attributes and age-18 entry are game estimates.
INSERT INTO officers
(id, name, courtesy_name, native_place, birth_year, death_year, gender,
 leadership, strength, intelligence, politics, charm, confidence, biography, notes)
VALUES
('yang_hu', '羊祜', '叔子', '泰山郡南城县', 221, 278, 'Male',
 88, 64, 90, 85, 86, 'High',
 '羊祜为曹魏、西晋将领，出镇荆州，重视屯田与军民休养，筹划伐吴。与陆抗隔江对峙，兼以威信和谋略经营边境。',
 '参考《晋书·羊祜传》及公开人物年表；生卒年有记载，能力为游戏设计，239年成年登场不代表实际授官年月。'),
('du_yu', '杜预', '元凯', '京兆郡杜陵县', 222, 285, 'Male',
 87, 52, 94, 82, 78, 'High',
 '杜预为曹魏、西晋学者与将领，博通经籍，接掌荆州军务后参与灭吴。其治学与军政才能并著，留下《春秋经传集解》。',
 '参考《晋书·杜预传》及公开人物年表；生卒年有记载，能力为游戏设计，240年成年登场不代表实际授官年月。'),
('gai_xun', '盖勋', '元固', '敦煌郡广至县', 141, 191, 'Male',
 77, 64, 80, 88, 83, 'High',
 '盖勋为东汉官员，曾任汉阳长史、汉阳太守与京兆尹。凉州动荡时整顿军务、救护百姓，后不附董卓。',
 '参考《后汉书》盖勋传及公开人物年表；生卒年141—191。能力为游戏设计，编入马腾势力为区域玩法部署，不代表180年真实政治归属。');

CREATE TEMP TABLE chronology_review_016 (
    id TEXT PRIMARY KEY, birth_year INTEGER, death_year INTEGER,
    birth_estimated INTEGER NOT NULL DEFAULT 0, first_year INTEGER, source_url TEXT NOT NULL,
    date_note TEXT NOT NULL
);
INSERT INTO chronology_review_016 VALUES
('huangfu_song', NULL, 195, 0, 184, 'https://zh.wikipedia.org/wiki/皇甫嵩', '生年不详，195年卒；以184年平黄巾时的活动安排登场。'),
('sima_shi', 208, 255, 0, NULL, 'https://zh.wikipedia.org/wiki/司馬師', '生卒年208—255。'),
('sima_zhao', 211, 265, 0, NULL, 'https://zh.wikipedia.org/wiki/司马昭', '生卒年211—265。'),
('sima_yan', 236, 290, 0, NULL, 'https://zh.wikipedia.org/wiki/司馬炎', '生卒年236—290。'),
('sun_deng', 209, 241, 0, NULL, 'https://zh.wikipedia.org/wiki/孫登_(東吳)', '生卒年209—241。'),
('sun_he', 224, 253, 0, NULL, 'https://zh.wikipedia.org/wiki/孫和', '生卒年224—253。'),
('sun_liang', 244, 260, 0, NULL, 'https://zh.wikipedia.org/wiki/孫亮', '生卒年244—260。'),
('sun_xiu', 235, 264, 0, NULL, 'https://zh.wikipedia.org/wiki/孫休', '生卒年235—264。'),
('sun_hao', 243, 284, 0, NULL, 'https://zh.wikipedia.org/wiki/孙皓', '生卒年243—284。'),
('zhong_hui', 225, 264, 0, NULL, 'https://zh.wikipedia.org/wiki/鍾會', '生卒年225—264。'),
('deng_ai', 197, 264, 1, NULL, 'https://en.wikipedia.org/wiki/Deng_Ai', '约197年生，264年卒，生年为推算。'),
('cao_fang', 232, 274, 0, NULL, 'https://zh.wikipedia.org/wiki/曹芳', '生卒年232—274。'),
('cao_mao', 241, 260, 0, NULL, 'https://zh.wikipedia.org/wiki/曹髦', '生卒年241—260。'),
('cao_huan', 246, NULL, 0, NULL, 'https://en.wikipedia.org/wiki/Cao_Huan', '246年生；卒年有302、303年两说，不填确定卒年。'),
('wang_yuanji', 217, 268, 0, NULL, 'https://zh.wikipedia.org/wiki/王元姬', '生卒年217—268。'),
('xiahou_hui', 211, 234, 0, NULL, 'https://zh.wikipedia.org/wiki/夏侯徽', '生卒年211—234，勿与夏侯惠混同。'),
('yang_huiyu', 214, 278, 0, NULL, 'https://zh.wikipedia.org/wiki/羊徽瑜', '生卒年214—278。'),
('empress_yang_yan', 238, 274, 0, NULL, 'https://zh.wikipedia.org/wiki/楊艷', '生卒年238—274。'),
('empress_yang_zhi', 259, 292, 0, NULL, 'https://zh.wikipedia.org/wiki/楊芷', '生卒年259—292。'),
('zuo_fen', 253, 300, 1, NULL, 'https://zh.wikipedia.org/wiki/左棻', '约253年生，300年卒，生年为推算。'),
('xun_guan', 303, NULL, 0, NULL, 'https://zh.wikipedia.org/wiki/荀灌', '303年生，卒年不详；315年幼年突围事迹不等于成年任职。'),
('zhuge_ke', 203, 253, 0, NULL, 'https://en.wikipedia.org/wiki/Zhuge_Ke', '生卒年203—253。'),
('zhuge_zhan', 227, 263, 0, NULL, 'https://en.wikipedia.org/wiki/Zhuge_Zhan', '生卒年227—263。'),
('yang_hu', 221, 278, 0, NULL, 'https://zh.wikipedia.org/wiki/羊祜', '生卒年221—278。'),
('du_yu', 222, 285, 0, NULL, 'https://en.wikipedia.org/wiki/Du_Yu', '生卒年222—285。'),
('gai_xun', 141, 191, 0, 180, 'https://zh.wikipedia.org/wiki/蓋勳', '生卒年141—191；早期区域班底的势力与驻城为玩法近似。');

UPDATE officers SET
    birth_year = (SELECT birth_year FROM chronology_review_016 r WHERE r.id = officers.id),
    death_year = (SELECT death_year FROM chronology_review_016 r WHERE r.id = officers.id),
    birth_year_estimated = (SELECT birth_estimated FROM chronology_review_016 r WHERE r.id = officers.id),
    death_year_estimated = 0,
    notes = notes || '；年代校订016：' || (SELECT date_note FROM chronology_review_016 r WHERE r.id = officers.id)
WHERE id IN (SELECT id FROM chronology_review_016);
UPDATE officers SET courtesy_name = '义真' WHERE id = 'huangfu_song';

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT id, 'chronology_review_016', id, source_url,
       CASE WHEN birth_estimated = 1 OR id = 'cao_huan' THEN 'Medium' ELSE 'High' END,
       '公开人物年表核对；仅采用日期事实，生平摘要为原创。' || date_note
FROM chronology_review_016;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
('yang_hu', 'role:general'), ('yang_hu', 'affiliation:cao_wei'), ('yang_hu', 'basis:history'),
('du_yu', 'role:general'), ('du_yu', 'affiliation:cao_wei'), ('du_yu', 'basis:history'),
('gai_xun', 'role:administrator'), ('gai_xun', 'basis:history');
INSERT INTO officer_relationships
(source_officer_id, target_officer_id, relationship_kind, confidence, notes, source) VALUES
('yang_hu', 'yang_huiyu', 'Sibling', 'High', '羊祜与羊徽瑜为姐弟。', 'chronology_review_016'),
('yang_huiyu', 'yang_hu', 'Sibling', 'High', '羊徽瑜为羊祜之姊。', 'chronology_review_016');
INSERT INTO officer_life_events
(id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) VALUES
('chronology_016_start_yang_hu', 'yang_hu', 239, 1, 'Appear', 'cao_cao', 'xuchang', 80, '成年登场；曹氏势力与许昌为玩法部署，并非确切任官地点。'),
('chronology_016_start_du_yu', 'du_yu', 240, 1, 'Appear', 'cao_cao', 'xuchang', 80, '成年登场；曹氏势力与许昌为玩法部署，并非确切任官地点。'),
('chronology_016_start_gai_xun', 'gai_xun', 180, 1, 'Appear', 'ma_teng', 'dunhuang', 80, '区域文官班底；编入马腾势力为玩法近似，不代表180年真实政治归属。');

-- The 003 batch used 190 for everyone. Stage known later figures at adulthood.
UPDATE officer_life_events SET
    event_year = (SELECT COALESCE(r.first_year, r.birth_year + 18)
                  FROM chronology_review_016 r WHERE r.id = officer_id),
    notes = notes || '；年代校订016：成年或已知活动年登场，任职部署为玩法近似。'
WHERE id LIKE 'expansion_003_start_%' AND officer_id IN (SELECT id FROM chronology_review_016);

-- A year-only death is placed at December for the initial historical snapshot.
-- During an existing campaign the normal lifecycle still allows alternate history.
INSERT INTO officer_life_events
(id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
SELECT 'chronology_016_death_' || o.id, o.id, o.death_year, 12, 'Die', NULL, NULL, NULL,
       '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。'
FROM officers o WHERE o.death_year IS NOT NULL AND NOT EXISTS (
    SELECT 1 FROM officer_life_events e WHERE e.officer_id = o.id AND e.event_kind = 'Die'
);
UPDATE officers SET biography = '张星彩为现代三国题材创作中的张飞之女形象，并非史书记载的人名；与张飞两位女儿的历史身份有别。',
    confidence = 'Low', notes = notes || '；人物性质校订016：现代创作形象，姓名和个人事迹不作史实。'
WHERE id = 'zhang_xingcai';
UPDATE officers SET biography = '柏灵筠为现代三国题材影视中的虚构人物，在本作作为创作角色保留，不代表司马懿真实家属的史料记录。',
    confidence = 'Low', notes = notes || '；人物性质校订016：影视创作形象，不作史实。'
WHERE id = 'bai_lingyun';
INSERT INTO officer_tag_definitions
(id, category, label_zh, label_en, description, sort_order) VALUES
('basis:fiction', 'Basis', '现代创作', 'Modern fiction', 'Modern fictional characters, separate from historical records and traditional tales', 405);
INSERT INTO officer_tag_aliases (alias, tag_id) VALUES ('modern_fiction', 'basis:fiction');
DELETE FROM officer_tags WHERE officer_id IN ('zhang_xingcai', 'bai_lingyun')
    AND tag_id = 'basis:tradition';
INSERT INTO officer_tags (officer_id, tag_id) VALUES
('zhang_xingcai', 'basis:fiction'), ('bai_lingyun', 'basis:fiction');
UPDATE officer_relationships SET confidence = 'Low',
    notes = '现代创作角色关系，用于本作玩法，不作史实家属记录。'
WHERE source_officer_id IN ('zhang_xingcai', 'bai_lingyun')
   OR target_officer_id IN ('zhang_xingcai', 'bai_lingyun');
DROP TABLE chronology_review_016;
