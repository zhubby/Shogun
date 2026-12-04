-- A fictional campaign episode for Lu Xun.
INSERT INTO event_stories (id, title, subject_officer_id)
VALUES ('lu_xun_ferry_register', '陆逊·渡簿验符', 'lu_xun');

INSERT INTO dynamic_event_templates
(id, event_kind, polarity, severity, event_scope, target_scope, base_weight, target_cooldown_turns, deadline_turns, enabled, title, summary, detail) VALUES
('lu_xun_ferry_register', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '渡簿验符', '{city}渡口的船簿与仓簿对不上', '{city}渡口的船簿记了三船粮，仓簿却只收了两船。守卒认定少了一船，船主坚持第三条船载的是旧篷布。{officer}翻看两簿，发现记录上只写了船主姓名，同一人名下几条船很难分辨。他让仓吏先封存原簿，等船主和守卒都在场时再核对。钱粮有限，可以先跟船过秤，也可以从夜班交接查起。此为本局虚构见闻。'),
('lu_xun_ferry_cargo', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '过秤留据', '{city}仓吏找到了簿上多出一船的缘由', '仓吏跟船查了一个月，翻到渡口原先的卸货回据。第三艘船那日运的确是旧篷布。早班只把船主抄进簿里，晚班顺着前两笔误填成了粮船。船主愿意以后同仓吏各签一份回据，只求被扣下的船早些复航。{officer}提议先贴出核验结果。若府中肯垫一批周转粮，几家船户也愿意一起约定日后如何当面点收。此为本局虚构见闻。'),
('lu_xun_ferry_watch', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '更簿复核', '{city}夜班已试过新的渡口交接法', '老卒带着新卒试了两个月。每条船靠岸时都留下可以辨认的记号，交更时再当面核簿。有新卒按船户在木牌上留的船号，对上了那日运旧篷布的第三条船。守卒请船主核过旧簿，当面销了错记的一笔。{officer}问起别的岗亭能否照办，老卒说有人带着练便会，一换人就容易忘。可以把这几次演练整理成册，也可以只把记号和交接簿留给渡口。此为本局虚构见闻。'),
('lu_xun_ferry_public', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '渡亭公约', '{city}船户和守卒在渡亭重读新规', '渡口旧案已经结清，船户和守卒各留下一份核对过的记录。按约过了一个月，{officer}请两边到{city}渡亭，把认船、点货和交接的办法逐条念给接班的人。有船主提出把约定交给每家船行，轮班的守卒则想给清早赶渡的人备些口粮。府中也可以将现有记录存入渡亭，照约通行。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter) VALUES
('lu_xun_ferry_register', 'lu_xun_ferry_register', 1),
('lu_xun_ferry_cargo', 'lu_xun_ferry_register', 2),
('lu_xun_ferry_watch', 'lu_xun_ferry_register', 2),
('lu_xun_ferry_public', 'lu_xun_ferry_register', 3);

INSERT INTO dynamic_event_choices
(template_id, choice_id, label, description, is_default, sort_order, outcome_text) VALUES
('lu_xun_ferry_register', 'cargo', '拨粮供人跟船过秤', '粮 −100，商业 +3。一个月后看过秤回据。', 0, 1, '{city}拨粮 100 给跟船的秤工和渡口的仓吏，请他们与船主当面核货。等候的货船先按核过的回据通行，商业改善 3。仓吏下月带回双方核过的回据。'),
('lu_xun_ferry_register', 'watch', '办木牌试行交更', '建材 −65，城防 +4。两个月后查夜班更簿。', 0, 2, '{city}拨出 65 建材，为岗亭备好木牌与簿架。老卒接手带练，城防改善 4，约两个月后带新旧两班的交接簿回来。'),
('lu_xun_ferry_register', 'review', '请两方当面认船', '治安 +1，免费结束故事。', 1, 3, '{officer}请船主与守卒逐船相认。仓吏看见旧篷布还在船上，便划去错记的一笔，解除扣船。这个月的争执就地结清，治安改善 1。'),
('lu_xun_ferry_cargo', 'advance', '垫粮让船户复航', '粮 −260，粮券 1 份入库。入库受库容与围城限制。一个月后到渡亭议约。', 0, 1, '{city}解了扣船，又拨出 260 粮助船户周转。几家船户合签了一份可在船行兑粮的凭据，府库收入粮券 1 份。双方约好下月到渡亭，当面核定今后交接与点收的办法。'),
('lu_xun_ferry_cargo', 'receipts', '备好简牍，各留一份回据', '建材 −55，商业 +7，治安 +2。故事结束。', 0, 2, '{city}拨出 55 建材备办简牍。船主和仓吏核货后各留一份回据。被扣的船已复航，商业改善 7，治安改善 2。渡口按新办法办完了第一次交割。'),
('lu_xun_ferry_cargo', 'post', '贴出核验结果', '商业 +2，免费结清。', 1, 3, '渡亭贴出了查簿经过，被扣的船也还给船主。后来的船户可查阅这次核验，商业改善 2。旧案结清。'),
('lu_xun_ferry_watch', 'handbook', '誊写渡口操练簿', '建材 −150，兵法抄本 1 件入库。入库受库容与围城限制。一个月后到渡亭议约。', 0, 1, '{city}拨出 150 建材制简，请两班守卒共同校订操练簿，兵法抄本 1 件收入府库。渡口另留一份交接记录，约下月请船户一起核定。'),
('lu_xun_ferry_watch', 'drill', '让两班守卒轮流演练', '粮 −150，训练 +10，城防 +3。故事结束。', 0, 2, '{city}拨粮 150 供两班换岗操练。老卒看着新卒轮流核对船簿与木牌，训练改善 10，城防改善 3。渡口把校过的登记簿留给下一班。'),
('lu_xun_ferry_watch', 'keep', '留存木牌和更簿', '城防 +2，免费结清。', 1, 3, '老卒按试行的做法留好木牌和更簿，仓吏收存销账的回据。夜班有了可查的交接记录，城防改善 2。'),
('lu_xun_ferry_public', 'copies', '誊给各家船行', '建材 −40，商业 +6。故事结束。', 0, 1, '{city}用 40 建材备办简牍，将约定誊给来往船行。各家发船前便能讲明所需回据，商业改善 6。渡亭收下各方签过的末稿。'),
('lu_xun_ferry_public', 'rations', '给清早候渡者备粮', '粮 −130，治安 +6。故事结束。', 0, 2, '{city}拨粮 130，由船户和当值守卒一同点发。清早候渡的人领完口粮便按名登船，治安改善 6。渡亭将新约与此次领粮记录归档。'),
('lu_xun_ferry_public', 'archive', '将约定存入渡亭', '治安 +2，免费结清。', 1, 3, '渡亭收好两边核过的记录。往后换班或更换船主，到亭里便可查对规条，治安改善 2。双方各自照约办事。');

INSERT INTO dynamic_event_choice_effects (template_id, choice_id, effect_kind, amount, sort_order) VALUES
('lu_xun_ferry_register', 'cargo', 'CityFood', -100, 1),
('lu_xun_ferry_register', 'cargo', 'CityCommerce', 3, 2),
('lu_xun_ferry_register', 'watch', 'CityMaterials', -65, 1),
('lu_xun_ferry_register', 'watch', 'CityDefense', 4, 2),
('lu_xun_ferry_register', 'review', 'CityOrder', 1, 1),
('lu_xun_ferry_cargo', 'advance', 'CityFood', -260, 1),
('lu_xun_ferry_cargo', 'receipts', 'CityMaterials', -55, 1),
('lu_xun_ferry_cargo', 'receipts', 'CityCommerce', 7, 2),
('lu_xun_ferry_cargo', 'receipts', 'CityOrder', 2, 3),
('lu_xun_ferry_cargo', 'post', 'CityCommerce', 2, 1),
('lu_xun_ferry_watch', 'handbook', 'CityMaterials', -150, 1),
('lu_xun_ferry_watch', 'drill', 'CityFood', -150, 1),
('lu_xun_ferry_watch', 'drill', 'CityTraining', 10, 2),
('lu_xun_ferry_watch', 'drill', 'CityDefense', 3, 3),
('lu_xun_ferry_watch', 'keep', 'CityDefense', 2, 1),
('lu_xun_ferry_public', 'copies', 'CityMaterials', -40, 1),
('lu_xun_ferry_public', 'copies', 'CityCommerce', 6, 2),
('lu_xun_ferry_public', 'rations', 'CityFood', -130, 1),
('lu_xun_ferry_public', 'rations', 'CityOrder', 6, 2),
('lu_xun_ferry_public', 'archive', 'CityOrder', 2, 1);

INSERT INTO dynamic_event_choice_requirements (template_id, choice_id, requirement_kind, amount, sort_order) VALUES
('lu_xun_ferry_register', 'cargo', 'CityFood', 100, 1),
('lu_xun_ferry_register', 'watch', 'CityMaterials', 65, 1),
('lu_xun_ferry_cargo', 'advance', 'CityFood', 260, 1),
('lu_xun_ferry_cargo', 'receipts', 'CityMaterials', 55, 1),
('lu_xun_ferry_watch', 'handbook', 'CityMaterials', 150, 1),
('lu_xun_ferry_watch', 'drill', 'CityFood', 150, 1),
('lu_xun_ferry_public', 'copies', 'CityMaterials', 40, 1),
('lu_xun_ferry_public', 'rations', 'CityFood', 130, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns) VALUES
('lu_xun_ferry_register', 'cargo', 'lu_xun_ferry_cargo', 1),
('lu_xun_ferry_register', 'watch', 'lu_xun_ferry_watch', 2),
('lu_xun_ferry_cargo', 'advance', 'lu_xun_ferry_public', 1),
('lu_xun_ferry_watch', 'handbook', 'lu_xun_ferry_public', 1);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count)
VALUES ('lu_xun_ferry_watch', 'handbook', 'strategy-notes', 1);

INSERT INTO dynamic_event_choice_items
(template_id, choice_id, item_id, required_count, change_amount)
VALUES ('lu_xun_ferry_cargo', 'advance', 'grain-voucher', 0, 1);
