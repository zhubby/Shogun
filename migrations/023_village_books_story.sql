-- Extend the reward whitelist without rewriting previously applied migrations.
CREATE TABLE event_choice_equipment_next (
    template_id TEXT NOT NULL,
    choice_id TEXT NOT NULL,
    equipment_id TEXT NOT NULL CHECK (equipment_id IN (
        'command-banner', 'fine-sword', 'strategy-notes', 'administrative-ledger',
        'envoy-jade', 'healer-kit', 'farming-manual', 'defense-plans'
    )),
    count INTEGER NOT NULL CHECK (count BETWEEN 1 AND 9),
    PRIMARY KEY (template_id, choice_id, equipment_id),
    FOREIGN KEY (template_id, choice_id) REFERENCES dynamic_event_choices(template_id, choice_id) ON DELETE CASCADE
);
INSERT INTO event_choice_equipment_next SELECT * FROM event_choice_equipment;
DROP TABLE event_choice_equipment;
ALTER TABLE event_choice_equipment_next RENAME TO event_choice_equipment;

INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('village_books', '乡里两册', NULL);

INSERT INTO dynamic_event_templates
(id, event_kind, polarity, severity, event_scope, target_scope, base_weight, target_cooldown_turns, deadline_turns, enabled, title, summary, detail) VALUES
('village_books_offer', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 6, 0, 2, 1, '府前的两份旧稿', '{city} · 府前的两份旧稿', '抄书人许禾抱着一册磨损的田作笔记，老匠郑伯带来画着门闩榫眼的木片，一同来到{city}府前。许禾说：“农时水土，不能只凭记性。”郑伯接道：“城门巡守，也不能只靠一句当心。”{governor}只能先支持一项整理工作，也可以将旧稿归还，不再续办。此为本局虚构见闻，许禾、郑伯及其经历不对应特定史实。'),
('village_books_fields', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 6, 0, 2, 1, '田埂上的校订', '{city} · 田埂上的校订', '许禾按约带回{city}各处田作记录，却发现同一节气在旱田与低地应对不同。他请老农逐条校正，郑伯则帮忙裁好护封。许禾说：“写成一本能用的册子，比写得厚更要紧。”府中可以付费誊成农事抄本，也可只请他们在乡里讲解，或就此交还原稿。此为本局虚构见闻，人物与情节不对应特定史实。'),
('village_books_gates', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 6, 0, 2, 1, '门楼下的比对', '{city} · 门楼下的比对', '郑伯在{city}门楼下逐一比对旧图，发现几个门闩的记号已经混淆；许禾在旁记录巡守交接的说法。郑伯说：“图上标清一处，临事便少猜一处。”府中可以付费誊成守城图册，也可只组织一次讲解，或保留现有记录结束此事。整理不会改变大地图道路，也不新增兵员。此为本局虚构见闻，人物与情节不对应特定史实。'),
('village_books_archive', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 6, 0, 2, 1, '留给后来的人', '{city} · 留给后来的人', '先前由府中支持的整理已经交代清楚。许禾和郑伯又在{city}碰面，把未采用的旧稿各自收好。许禾想请乡人共同核对留存的记录，郑伯则提醒不要再给府库添负担。{governor}可以出资召集乡议、拿出粮食接济参与者，或只将本次经过存档；这次收尾不会再发放器具。此为本局虚构见闻，人物与情节不对应特定史实。');

INSERT INTO event_story_chapters (template_id, story_id, chapter) VALUES
('village_books_offer', 'village_books', 1),
('village_books_fields', 'village_books', 2),
('village_books_gates', 'village_books', 2),
('village_books_archive', 'village_books', 3);

INSERT INTO dynamic_event_choices
(template_id, choice_id, label, description, is_default, sort_order, outcome_text) VALUES
('village_books_offer', 'fields', '先校田作旧稿', '金 -80、建材 -20、农业 +2；两个月后查看田作校订。', 0, 1, '{city}拨付整理工钱和护封用料，许禾约好逐处询问老农，郑伯协助裁封。钱料已付，农业改善 2；两个月后回报校订结果。'),
('village_books_offer', 'gates', '先校门楼旧图', '金 -80、建材 -20、城防 +2；两个月后查看门楼校订。', 0, 2, '{city}拨付工钱和记号用料，郑伯核对门闩位置，许禾记录交接说法。钱料已付，城防改善 2；两个月后回报校订结果。'),
('village_books_offer', 'return', '归还旧稿', '治安 +1，免费结束故事，不再追加府库投入。', 1, 3, '{governor}听取两人的建议，将旧稿妥善归还。许禾与郑伯各自保留记录，本次见闻到此结束；治安改善 1，没有支付钱料，也未获得器具。'),
('village_books_fields', 'copy', '誊成农事抄本', '金 -260、建材 -20；农事抄本 1 件入库，另发装备军令后才生效；一个月后收尾。', 0, 1, '许禾把核定的农时水土写明，郑伯装好护封。{city}支付 260 金、20 建材，农事抄本 1 件收入府库，尚未配发；一个月后处理留档事宜。'),
('village_books_fields', 'teach', '只请乡里讲解', '金 -80、农业 +8，不获得器具；一个月后收尾。', 0, 2, '{city}支付 80 金安排田间讲解，老农与许禾共同说明做法，农业改善 8。府中没有誊制器具；一个月后处理留档事宜。'),
('village_books_fields', 'finish', '保留各家原稿', '治安 +1，免费结束故事，不获得器具。', 1, 3, '许禾将记录还给各家，郑伯收起未用的护封。{city}治安改善 1，本次整理到此结束；没有再支付钱料，也没有器具入库。'),
('village_books_gates', 'copy', '誊成守城图册', '金 -240、建材 -20；守城图册 1 件入库，另发装备军令后才生效；一个月后收尾。', 0, 1, '郑伯核清门闩和巡守记号，许禾把图说誊录齐整。{city}支付 240 金、20 建材，守城图册 1 件收入府库，尚未配发；一个月后处理留档事宜。'),
('village_books_gates', 'teach', '只作门楼讲解', '金 -80、城防 +8，不获得器具；一个月后收尾。', 0, 2, '{city}支付 80 金安排郑伯现场讲解，守卒重新核对门闩与交接次序，城防改善 8。府中没有誊制器具；一个月后处理留档事宜。'),
('village_books_gates', 'finish', '保留现有记录', '治安 +1，免费结束故事，不获得器具。', 1, 3, '郑伯留下已经核对的简记，许禾收回其余底稿。{city}治安改善 1，本次整理到此结束；没有再支付钱料，也没有器具入库。'),
('village_books_archive', 'meeting', '出资召集乡议', '金 -120、治安 +6，故事完结，不再发放器具。', 0, 1, '{city}支付 120 金召集乡人核对留存记录。许禾将异议逐条记下，郑伯把改动说明清楚，治安改善 6。两人各自归去，这段见闻已经完结，没有新的器具奖励。'),
('village_books_archive', 'grain', '接济参与乡人', '粮 -200、人口 +300、治安 +6，故事完结，不再发放器具。', 0, 2, '{city}拨出 200 粮接济参与整理的乡人；其中一些外来人家决定落籍，人口增加 300，治安改善 6。许禾与郑伯交清记录，这段见闻已经完结，没有新的器具奖励。'),
('village_books_archive', 'file', '只存经过', '治安 +2，免费完结故事，不再发放器具。', 1, 3, '{governor}将本次经过存入{city}府中，许禾与郑伯各自保管原稿。治安改善 2，没有追加开支，也没有新的器具奖励；这段见闻已经完结。');

INSERT INTO dynamic_event_choice_effects (template_id, choice_id, effect_kind, amount, sort_order) VALUES
('village_books_offer', 'fields', 'CityGold', -80, 1), ('village_books_offer', 'fields', 'CityMaterials', -20, 2), ('village_books_offer', 'fields', 'CityAgriculture', 2, 3),
('village_books_offer', 'gates', 'CityGold', -80, 1), ('village_books_offer', 'gates', 'CityMaterials', -20, 2), ('village_books_offer', 'gates', 'CityDefense', 2, 3),
('village_books_offer', 'return', 'CityOrder', 1, 1),
('village_books_fields', 'copy', 'CityGold', -260, 1), ('village_books_fields', 'copy', 'CityMaterials', -20, 2),
('village_books_fields', 'teach', 'CityGold', -80, 1), ('village_books_fields', 'teach', 'CityAgriculture', 8, 2), ('village_books_fields', 'finish', 'CityOrder', 1, 1),
('village_books_gates', 'copy', 'CityGold', -240, 1), ('village_books_gates', 'copy', 'CityMaterials', -20, 2),
('village_books_gates', 'teach', 'CityGold', -80, 1), ('village_books_gates', 'teach', 'CityDefense', 8, 2), ('village_books_gates', 'finish', 'CityOrder', 1, 1),
('village_books_archive', 'meeting', 'CityGold', -120, 1), ('village_books_archive', 'meeting', 'CityOrder', 6, 2),
('village_books_archive', 'grain', 'CityFood', -200, 1), ('village_books_archive', 'grain', 'CityPopulation', 300, 2), ('village_books_archive', 'grain', 'CityOrder', 6, 3),
('village_books_archive', 'file', 'CityOrder', 2, 1);

INSERT INTO dynamic_event_choice_requirements (template_id, choice_id, requirement_kind, amount, sort_order) VALUES
('village_books_offer', 'fields', 'CityGold', 80, 1), ('village_books_offer', 'fields', 'CityMaterials', 20, 2),
('village_books_offer', 'gates', 'CityGold', 80, 1), ('village_books_offer', 'gates', 'CityMaterials', 20, 2),
('village_books_fields', 'copy', 'CityGold', 260, 1), ('village_books_fields', 'copy', 'CityMaterials', 20, 2),
('village_books_fields', 'teach', 'CityGold', 80, 1),
('village_books_gates', 'copy', 'CityGold', 240, 1), ('village_books_gates', 'copy', 'CityMaterials', 20, 2),
('village_books_gates', 'teach', 'CityGold', 80, 1),
('village_books_archive', 'meeting', 'CityGold', 120, 1), ('village_books_archive', 'grain', 'CityFood', 200, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns) VALUES
('village_books_offer', 'fields', 'village_books_fields', 2),
('village_books_offer', 'gates', 'village_books_gates', 2),
('village_books_fields', 'copy', 'village_books_archive', 1),
('village_books_fields', 'teach', 'village_books_archive', 1),
('village_books_gates', 'copy', 'village_books_archive', 1),
('village_books_gates', 'teach', 'village_books_archive', 1);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count) VALUES
('village_books_fields', 'copy', 'farming-manual', 1),
('village_books_gates', 'copy', 'defense-plans', 1);

INSERT INTO dynamic_event_conditions (template_id, condition_kind, min_value, max_value, sort_order)
VALUES ('village_books_offer', 'CityPopulationAtLeast', 50000, NULL, 1);
