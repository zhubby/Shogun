INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('hua_he_archive', '华核·异本留校', 'hua_he');

INSERT INTO dynamic_event_templates
 (id, event_kind, polarity, severity, event_scope, target_scope, base_weight,
  target_cooldown_turns, deadline_turns, enabled, title, summary, detail)
VALUES
 ('hua_he_archive', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '异本留校', '{city}发现两份记载有出入的旧簿',
  '两份旧簿写的是同一年水患，一份记了开仓的粮额，另一份附有受灾人户的名单。两册都缺了几页。{officer}请军府决定先召经手的吏员核对账目，还是先誊副册，再请各里核认。此事取材于《三国志》所记华核领右国史、校订典籍的经历，具体情节为本局虚构。'),
 ('hua_he_archive_ledger', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '旧账勘合', '{city}的吏员查出两册所记月份不同',
  '经手的仓吏记得，开仓和补登人户隔了一个月。{officer}已按月份重新编排，在查不到凭据的几笔旁留下疑注。军府可以装订入库，也可直接将新式账页交给仓吏使用。此为本局虚构见闻。'),
 ('hua_he_archive_relief', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1,
  '乡里补录', '{city}的乡吏交回核认过的副册',
  '回送的副册补上了迁居人户的去向，也列出几户往年运粮误了农时的人家。{officer}建议把核对过的名单留在库中，供往后调粮和发放赈济物资时查用。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter)
VALUES ('hua_he_archive', 'hua_he_archive', 1),
       ('hua_he_archive_ledger', 'hua_he_archive', 2),
       ('hua_he_archive_relief', 'hua_he_archive', 2);

INSERT INTO dynamic_event_choices
 (template_id, choice_id, label, description, is_default, sort_order, outcome_text)
VALUES
 ('hua_he_archive', 'audit', '召仓吏逐月核对旧账',
  '金 −110，治安 +4。一个月后查看勘合结果。', 0, 1,
  '军府支出 110 金，请经手的仓吏回来逐笔核对。补清出入库日期后，争执减少，治安提高 4。'),
 ('hua_he_archive', 'copy', '誊副册，请各里核认',
  '建材 −120，治安 +2。两个月后收回副册。', 0, 2,
  '{city}拨出 120 建材制简抄册，各里可在原簿副本旁补记迁居人户，治安提高 2。'),
 ('hua_he_archive', 'retain', '两册并存，记下疑处',
  '治安 +1，本次故事结束。', 1, 3,
  '{officer}在两册封面记下来源和疑处，再交吏员按原次序收存。往后查册有据，治安提高 1。'),
 ('hua_he_archive_ledger', 'bind', '装订核清的账页入库',
  '建材 −80，政务簿 1 件入库。须有库容且未被围城。', 0, 1,
  '{city}拨出 80 建材装订账页，把查证经过和异文一并收入政务簿。'),
 ('hua_he_archive_ledger', 'share', '将账页新式交给仓吏',
  '治安 +2，本次故事结束。', 1, 2,
  '{officer}将新式账页交给仓吏，往后过月补登时另记日期。治安提高 2。'),
 ('hua_he_archive_relief', 'stock', '照核认名单筹备赈济物资',
  '粮 −160，赈济物资 1 份入库。须有库容且未被围城。', 0, 1,
  '{city}拨出 160 粮，将粮食和原存的布衣打包，备成一份赈济物资入库。'),
 ('hua_he_archive_relief', 'file', '把补录名单附在原册之后',
  '治安 +2，本次故事结束。', 1, 2,
  '{officer}把各里的核认名单附在原册之后，乡吏可以据此查证迁居和领粮记录。治安提高 2。');

INSERT INTO dynamic_event_choice_requirements
 (template_id, choice_id, requirement_kind, amount, sort_order)
VALUES
 ('hua_he_archive', 'audit', 'CityGold', 110, 1),
 ('hua_he_archive', 'copy', 'CityMaterials', 120, 1),
 ('hua_he_archive_ledger', 'bind', 'CityMaterials', 80, 1),
 ('hua_he_archive_relief', 'stock', 'CityFood', 160, 1);

INSERT INTO dynamic_event_choice_effects
 (template_id, choice_id, effect_kind, amount, sort_order)
VALUES
 ('hua_he_archive', 'audit', 'CityGold', -110, 1),
 ('hua_he_archive', 'audit', 'CityOrder', 4, 2),
 ('hua_he_archive', 'copy', 'CityMaterials', -120, 1),
 ('hua_he_archive', 'copy', 'CityOrder', 2, 2),
 ('hua_he_archive', 'retain', 'CityOrder', 1, 1),
 ('hua_he_archive_ledger', 'bind', 'CityMaterials', -80, 1),
 ('hua_he_archive_ledger', 'share', 'CityOrder', 2, 1),
 ('hua_he_archive_relief', 'stock', 'CityFood', -160, 1),
 ('hua_he_archive_relief', 'file', 'CityOrder', 2, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns)
VALUES ('hua_he_archive', 'audit', 'hua_he_archive_ledger', 1),
       ('hua_he_archive', 'copy', 'hua_he_archive_relief', 2);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('hua_he_archive_ledger', 'bind', 'administrative-ledger', 1);

INSERT INTO dynamic_event_choice_items (template_id, choice_id, item_id, required_count, change_amount)
VALUES ('hua_he_archive_relief', 'stock', 'relief-supplies', 0, 1);
