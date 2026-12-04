-- 同一名东汉郎中的两条资料合并到太平道将兴剧本使用的编号。
UPDATE officers AS canonical
SET name = CASE WHEN canonical.name = '张钧' THEN imported.name ELSE canonical.name END,
    courtesy_name = COALESCE(canonical.courtesy_name, imported.courtesy_name),
    native_place = CASE WHEN canonical.native_place IS '中山' THEN imported.native_place ELSE canonical.native_place END,
    birth_year = CASE WHEN canonical.birth_year IS 150 AND canonical.birth_year_estimated = 1
                           AND (imported.birth_year IS NOT 160 OR imported.birth_year_estimated <> 1)
                      THEN imported.birth_year ELSE canonical.birth_year END,
    birth_year_estimated = CASE WHEN canonical.birth_year IS 150 AND canonical.birth_year_estimated = 1
                                     AND (imported.birth_year IS NOT 160 OR imported.birth_year_estimated <> 1)
                                THEN imported.birth_year_estimated ELSE canonical.birth_year_estimated END,
    death_year = CASE WHEN canonical.death_year IS 184 AND canonical.death_year_estimated = 1
                      THEN imported.death_year ELSE canonical.death_year END,
    death_year_estimated = CASE
        WHEN canonical.death_year IS 184 AND canonical.death_year_estimated = 1 AND imported.death_year IS 184
        THEN 0
        WHEN canonical.death_year IS 184 AND canonical.death_year_estimated = 1 THEN imported.death_year_estimated
        ELSE canonical.death_year_estimated END,
    gender = CASE WHEN canonical.gender = 'Male' THEN imported.gender ELSE canonical.gender END,
    leadership = CASE WHEN canonical.leadership = 30 AND imported.leadership <> 61 THEN imported.leadership ELSE canonical.leadership END,
    strength = CASE WHEN canonical.strength = 22 AND imported.strength <> 50 THEN imported.strength ELSE canonical.strength END,
    intelligence = CASE WHEN canonical.intelligence = 72 AND imported.intelligence <> 59 THEN imported.intelligence ELSE canonical.intelligence END,
    politics = CASE WHEN canonical.politics = 76 AND imported.politics <> 87 THEN imported.politics ELSE canonical.politics END,
    charm = CASE WHEN canonical.charm = 62 AND imported.charm <> 73 THEN imported.charm ELSE canonical.charm END,
    confidence = CASE WHEN canonical.confidence = 'Medium' THEN imported.confidence ELSE canonical.confidence END,
    biography = CASE
        WHEN canonical.biography <> '张钧任汉灵帝朝郎中，黄巾起事后上书指责宦官亲党侵害地方，并主张处置十常侍。张让等随后诬称他与黄巾有关，他被拷讯，死在狱中。'
        THEN canonical.biography
        WHEN imported.biography <> '张钧任汉灵帝朝郎中。黄巾起事后，他上书将民变归因于宦官及其亲党侵害地方，要求惩办十常侍。后来被诬为与张角有联系，死于狱中。'
        THEN imported.biography
        ELSE '张钧是中山人，任汉灵帝朝郎中。184 年黄巾起事后，他上书指出十常侍的亲属和门客把持州郡、侵害百姓，主张惩办十常侍并公告天下。灵帝将奏章交给张让等人看，仍让他们照常任事。张钧再次上书，奏章被搁置。御史奉张让等人的意旨，诬告张钧信奉黄巾之道。中平元年四月，张钧在狱中受拷讯而死。' END,
    notes = CASE
        WHEN canonical.notes <> '史料依据为《后汉书》卷七十八，宦者列传第六十八。《后汉书》称他是中山人。同名导入编号也指向这位郎中，角色名册继续保留原有两个编号。'
        THEN canonical.notes
        WHEN imported.notes <> '史料依据为《后汉书》卷七十八，宦者列传第六十八。《后汉书·宦者列传》称他是中山人。同名的另一个游戏编号也指向这位郎中。'
        THEN imported.notes
        ELSE '籍贯、官职和两次上书见《后汉书·宦者列传》，卒月见《孝灵帝纪》。生年无考，游戏按 150 年估算。180 年于洛阳任事是开局安排，确切任官年月无考。' END
FROM officers AS imported
WHERE canonical.id = 'zhang_jun_han' AND imported.id = 'ctk_5f20_94a7';

INSERT INTO officer_tags (officer_id, tag_id)
SELECT 'zhang_jun_han', tag_id FROM officer_tags
WHERE officer_id = 'ctk_5f20_94a7'
  AND tag_id NOT IN ('affiliation:han_court', 'source:ctk_import', 'source:source_backed')
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT 'zhang_jun_han', source, external_id, source_url, confidence, notes
FROM officer_external_ids WHERE officer_id = 'ctk_5f20_94a7'
ON CONFLICT DO NOTHING;

UPDATE officer_external_ids
SET confidence = 'High', notes = '载张钧为中山人、任郎中、两次上书及受诬死于狱中。'
WHERE officer_id = 'zhang_jun_han' AND source = 'biography_review_024'
  AND external_id = '《后汉书》卷七十八，宦者列传第六十八'
  AND notes = '同名合并依据。《后汉书》称他是中山人。同名导入编号也指向这位郎中，角色名册继续保留原有两个编号。';

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
VALUES ('zhang_jun_han', 'service_chronology_069', '《后汉书》卷八，孝灵帝纪第八',
        'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/008.htm',
        'High', '中平元年夏四月载张钧因议论宦官下狱死。');

UPDATE officer_relationships
SET confidence = 'High', source = 'service_chronology_069'
WHERE source_officer_id = 'zhang_jun_han' AND target_officer_id = 'ctk_5218_5b8f'
  AND relationship_kind = 'RulerSubject' AND source = 'manual_curated' AND confidence = 'Medium'
  AND notes = '张钧为汉灵帝时郎中。';

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
SELECT CASE source_officer_id WHEN 'ctk_5f20_94a7' THEN 'zhang_jun_han' ELSE source_officer_id END,
       CASE target_officer_id WHEN 'ctk_5f20_94a7' THEN 'zhang_jun_han' ELSE target_officer_id END,
       relationship_kind, confidence, notes, source
FROM officer_relationships
WHERE (source_officer_id = 'ctk_5f20_94a7' AND target_officer_id <> 'zhang_jun_han')
   OR (target_officer_id = 'ctk_5f20_94a7' AND source_officer_id <> 'zhang_jun_han')
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET notes = '游戏安排张钧于 180 年在洛阳为汉廷任事，确切任官年月无考。'
WHERE id = 'ad180_zhang_jun_luoyang' AND officer_id = 'zhang_jun_han'
  AND (event_year, event_month, event_kind, faction_id, city_id, loyalty) = (180, 1, 'ServeFaction', 'han_court', 'luoyang', 76)
  AND notes = '太平道将兴剧本灵帝朝初始归属';

UPDATE officer_life_events
SET event_month = 4, notes = '《后汉书·孝灵帝纪》载中平元年夏四月，张钧因议论宦官下狱死。'
WHERE id = 'ad184_die_zhang_jun' AND officer_id = 'zhang_jun_han'
  AND (event_year, event_month, event_kind) = (184, 12, 'Die') AND notes = 'ad180 补充人物离场';

DELETE FROM officer_life_events
WHERE officer_id = 'ctk_5f20_94a7' AND (
    (id = 'ctk_start_ctk_5f20_94a7' AND (event_year, event_month, event_kind, loyalty) = (190, 1, 'Appear', 76)
     AND faction_id IS NULL AND city_id IS NULL AND requires_defeated_faction_id IS NULL
     AND notes = 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件')
    OR
    (id = 'chronology_016_death_ctk_5f20_94a7' AND (event_year, event_month, event_kind) = (184, 12, 'Die')
     AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL AND requires_defeated_faction_id IS NULL
     AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。')
);
UPDATE officer_life_events SET officer_id = 'zhang_jun_han' WHERE officer_id = 'ctk_5f20_94a7';

UPDATE factions SET default_ruler_id = 'zhang_jun_han' WHERE default_ruler_id = 'ctk_5f20_94a7';
UPDATE scenario_faction_states SET ruler_id = 'zhang_jun_han' WHERE ruler_id = 'ctk_5f20_94a7';
UPDATE scenario_city_states SET governor_id = 'zhang_jun_han' WHERE governor_id = 'ctk_5f20_94a7';
UPDATE event_stories SET subject_officer_id = 'zhang_jun_han' WHERE subject_officer_id = 'ctk_5f20_94a7';

INSERT INTO scenario_officer_postings (scenario_id, officer_id, faction_id, source_city_id, city_id)
SELECT scenario_id, 'zhang_jun_han', faction_id, source_city_id, city_id
FROM scenario_officer_postings WHERE officer_id = 'ctk_5f20_94a7'
ON CONFLICT DO NOTHING;
DELETE FROM scenario_officer_postings WHERE officer_id = 'ctk_5f20_94a7';

DELETE FROM officers WHERE id = 'ctk_5f20_94a7';
