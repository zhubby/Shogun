WITH profiles(id, old_biography, biography, old_notes, notes) AS (VALUES
 ('bao_xin',
  '鲍信是泰山平阳人，历任骑都尉、济北相。董卓入洛阳时，他劝袁绍早作处置，后与曹操起兵。刘岱死后，他迎曹操领兖州，在寿张迎击黄巾军时战死。',
  '鲍信是泰山平阳人，早年受何进任为骑都尉，奉命东归募兵。何进遇害后，他劝袁绍趁董卓初到洛阳时发兵，袁绍没有采纳。曹操起兵讨董后，鲍信与弟鲍韬率兵响应。汴水之战中鲍信负伤，鲍韬战死。曹操领东郡后表鲍信为济北相。192 年，鲍信劝刘岱先行固守，刘岱出战阵亡。鲍信与州吏迎曹操领兖州，随后在寿张东随曹操迎击黄巾军，力战而死。曹军找不到遗体，便刻木为像祭奠。',
  '史料依据为《三国志》卷十二，魏书十二　崔毛徐何邢鲍司马传第十二。《三国志》记其死时三十九岁。',
  '《鲍勋传》裴注引《魏书》记鲍信战死时年四十一，游戏按虚岁倒推约 152 年生。籍贯从《鲍勋传》的泰山平阳，《后汉书·袁绍传》注作泰山阳平。开局以陈留代表响应曹操起兵的驻地，卒月据寿张战事排定。'),
 ('ctk_5218_5cb1',
  '刘岱字公山，东莱牟平人，刘繇之兄。他任兖州刺史时参加讨董卓，后与东郡太守桥瑁交恶并杀桥瑁。青州黄巾进入兖州时，他出战阵亡。',
  '刘岱字公山，东莱郡牟平县人，刘繇的兄长。曾任侍中，后出任兖州刺史。190 年，他与陈留太守张邈、东郡太守桥瑁等参加讨董，驻兵酸枣。刘岱后来与桥瑁交恶，杀桥瑁，以王肱领东郡。192 年，青州黄巾军进入兖州，转战东平。济北相鲍信劝刘岱先行固守，等对方粮尽离散再出击。刘岱仍出兵迎战，阵亡于东平。',
  '史料依据为《三国志》卷四十九，吴书四　刘繇太史慈士燮传第四。《三国志·武帝纪》亦记其败亡；攻徐州的曹军刘岱为同名另一人。',
  '160 年为游戏估值。游戏以东平为兖州剧本驻地，并按《献帝纪》初平三年四月条登记战死。曹操派往徐州的沛国刘岱另见《武帝纪》裴注引《魏武故事》。'),
 ('ctk_5f20_8d85',
  '张超是张邈之弟，曾任广陵太守，任用臧洪。讨董时与诸侯会盟，后来与张邈迎吕布入兖州。曹操围雍丘，张超请求臧洪援救未果，城破后遇害。',
  '张超是张邈之弟，曾任广陵太守，任臧洪为功曹。190 年，他采纳臧洪的建议，与兄长和其他州郡合兵讨董。诸军在酸枣会盟，由臧洪登坛主誓。194 年，张超与陈宫等谋迎吕布入兖州。次年吕布败走，张邈让张超带家属守雍丘。曹操围城，臧洪向袁绍请求发兵援救未获准。雍丘于兴平二年十二月陷落，张超随之身亡。',
  '史料依据为《三国志》卷七，魏书七　吕布张邈臧洪传第七。《三国志·臧洪传》亦记其守雍丘；城破系于195年末，另有公历196年初纪法。',
  '字号待考，160 年为游戏估值。《武帝纪》记张超自杀，《张邈传》记其被斩。游戏沿用 195 年岁末排期。190 年以广陵为驻地，并用陶谦军承载徐州郡县部署。'),
 ('ctk_5f20_9088',
  '张邈字孟卓，东平寿张人，任陈留太守，起兵讨董卓并曾与曹操相善。曹操征徐州时，张邈与陈宫迎吕布入兖州。兵败后往求袁术，途中被部下杀害。',
  '张邈字孟卓，东平国寿张县人，年轻时乐于周济他人。曾受公府征辟，任骑都尉，后任陈留太守。190 年，他与曹操起兵讨董，派卫兹率兵随曹操至汴水。张邈责备盟主袁绍的做法，袁绍一度要求曹操杀他，曹操拒绝。后来张邈与吕布交好，担心曹操会迫于袁绍而对付自己。194 年曹操征徐州，张邈听从陈宫的建议，与弟张超等迎吕布入兖州。次年吕布败走，张邈留下张超守雍丘，自己赴寿春向袁术求救，途中被部下杀害。',
  '史料依据为《三国志》卷七，魏书七　吕布张邈臧洪传第七。本传与《武帝纪》记其由联曹转而迎吕布。',
  '160 年为游戏估值。190 年陈留以曹操阵营统合讨董诸军。遇害月份缺载，游戏跟随雍丘战事取 195 年岁末。裴注引《献帝春秋》所记劝袁术勿称帝一事，与本传记他未抵达袁术处便被杀的经过有出入。'),
 ('qiao_mao',
  '桥瑁字元伟，汉末任东郡太守。讨董诸军并起时，裴注记他伪作三公檄书，号召州郡救汉。后来兖州刺史刘岱与他交恶并将他杀害。',
  '桥瑁字元伟，桥玄的族子。曾任兖州刺史，后任东郡太守。董卓把持朝政时，桥瑁假托京师三公之名向州郡发文，列举董卓罪状，请各地起兵救援。韩馥收到文书后允许袁绍举兵。190 年，桥瑁与刘岱、张邈等屯兵酸枣。刘岱后来与他交恶，将他杀害，命王肱接掌东郡。',
  '史料依据为《三国志》卷一，魏书一　武帝纪第一。本传引文作桥名，一作乔；死年常系初平元年。',
  '字号用《武帝纪》裴注所载元伟，《后汉书·袁绍传》注作元玮。籍贯与生年缺载。游戏以濮阳代表东郡，并按《武帝纪》的叙事顺序约取 190 年岁末离场。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profiles.old_biography THEN profiles.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profiles.old_notes THEN profiles.notes ELSE officers.notes END
FROM profiles
WHERE officers.id = profiles.id;

UPDATE officers SET birth_year = 152
WHERE id = 'bao_xin' AND birth_year = 154 AND birth_year_estimated = 1;

UPDATE officers SET courtesy_name = NULL
WHERE id = 'ctk_5f20_8d85' AND courtesy_name = '孟高'
  AND notes = '字号待考，160 年为游戏估值。《武帝纪》记张超自杀，《张邈传》记其被斩。游戏沿用 195 年岁末排期。190 年以广陵为驻地，并用陶谦军承载徐州郡县部署。';

WITH sources(officer_id, book, chapter, title, note) AS (VALUES
 ('bao_xin', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载鲍信讨董、劝刘岱固守、迎曹操领兖州、战死寿张及曹军刻木祭奠。'),
 ('bao_xin', 'sanguozhi', '012', '《三国志》卷十二，鲍勋传', '裴注引《魏书》详载父祖、官历、与曹操共讨董卓及力战身亡，卒年四十一。'),
 ('bao_xin', 'houhanshu', '074', '《后汉书》卷七十四上，袁绍传', '载鲍信劝袁绍趁董卓初至时发兵，注引《魏书》作泰山阳平。'),
 ('ctk_5218_5cb1', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载刘岱屯酸枣、杀桥瑁、败于青州黄巾，裴注另载攻徐州的同名将领。'),
 ('ctk_5218_5cb1', 'sanguozhi', '049', '《三国志》卷四十九，刘繇传', '载刘岱字公山、历任侍中及兖州刺史，为刘繇之兄。'),
 ('ctk_5218_5cb1', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '于初平三年四月条记刘岱被青州黄巾击杀于东平。'),
 ('ctk_5f20_8d85', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载兴平二年八月围雍丘、十二月城破及张超自杀。'),
 ('ctk_5f20_8d85', 'sanguozhi', '007', '《三国志》卷七，张邈传', '载张超参与迎吕布，率家属守雍丘，城破后被斩。'),
 ('ctk_5f20_8d85', 'sanguozhi', '007', '《三国志》卷七，臧洪传', '记张超任用臧洪、臧洪主会盟誓及其请求袁绍援救张超。'),
 ('ctk_5f20_8d85', 'houhanshu', '074', '《后汉书》卷七十四上，袁绍传', '载广陵太守张超参与关东讨董会盟。'),
 ('ctk_5f20_9088', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载张邈遣卫兹参加汴水之战，与陈宫叛迎吕布，求援袁术时遭杀。'),
 ('ctk_5f20_9088', 'sanguozhi', '007', '《三国志》卷七，张邈传', '载字、籍贯、官历、与曹操交好，及迎吕布、往寿春求援遇害经过。'),
 ('ctk_5f20_9088', 'houhanshu', '075', '《后汉书》卷七十五，吕布传', '载陈留太守张邈讨董、迎吕布及未抵寿春即遭杀。'),
 ('qiao_mao', 'sanguozhi', '001', '《三国志》卷一，武帝纪', '载桥瑁参与讨董、屯酸枣及被刘岱杀害，裴注引《英雄记》载字号、旧职和伪作三公移书。'),
 ('qiao_mao', 'houhanshu', '074', '《后汉书》卷七十四上，袁绍传', '载桥瑁伪作三公移书，韩馥允许袁绍举兵，注作字元玮。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_107', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
           ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102'
       END || '/OEBPS/Text/' || chapter || '.htm',
       'High', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_external_ids
SET notes = '《鲍勋传》裴注引《魏书》记鲍信战死时年四十一。'
WHERE officer_id = 'bao_xin' AND source = 'biography_review_024'
  AND notes = '《三国志》记其死时三十九岁。';

WITH openings(id, officer_id, old_faction_id, old_city_id, old_note, faction_id, city_id, note) AS (VALUES
 ('expansion_003_start_bao_xin', 'bao_xin', 'han_court', 'luoyang', 'expansion_003 扩充人物初始登场事件',
  'cao_cao', 'chenliu', '鲍信与鲍韬率兵响应曹操讨董。剧本以陈留代表会兵的驻地。'),
 ('ctk_start_ctk_5218_5cb1', 'ctk_5218_5cb1', NULL, NULL, 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件',
  'cao_cao', 'dongping', '刘岱以兖州刺史参与讨董。游戏用曹操军的东平城代表其兖州驻地。'),
 ('ctk_start_ctk_5f20_8d85', 'ctk_5f20_8d85', NULL, NULL, 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件',
  'tao_qian', 'guangling', '广陵太守张超参与讨董。开局按广陵所在的徐州阵营部署。'),
 ('ctk_start_ctk_5f20_9088', 'ctk_5f20_9088', NULL, NULL, 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件',
  'cao_cao', 'chenliu', '陈留太守张邈与曹操合兵讨董，开局以陈留部署。'),
 ('expansion_003_start_qiao_mao', 'qiao_mao', 'han_court', 'luoyang', 'expansion_003 扩充人物初始登场事件',
  'cao_cao', 'puyang', '桥瑁以东郡太守响应讨董。游戏用曹操军的濮阳代表东郡驻地。')
)
UPDATE officer_life_events
SET faction_id = openings.faction_id, city_id = openings.city_id, notes = openings.note
FROM openings
WHERE officer_life_events.id = openings.id AND officer_life_events.officer_id = openings.officer_id
  AND (event_year, event_month, event_kind, loyalty, notes) = (190, 1, 'Appear', 76, openings.old_note)
  AND officer_life_events.faction_id IS openings.old_faction_id
  AND officer_life_events.city_id IS openings.old_city_id
  AND requires_defeated_faction_id IS NULL;

WITH dates(officer_id, year, month, note) AS (VALUES
 ('ctk_5218_5cb1', 192, 4, '《献帝纪》在初平三年四月条记青州黄巾军在东平击杀刘岱。'),
 ('ctk_5f20_8d85', 195, 12, '《武帝纪》载兴平二年十二月雍丘陷落，当月登记离场。'),
 ('ctk_5f20_9088', 195, 12, '《张邈传》载赴袁术处求援途中被杀。卒月缺载，游戏随雍丘战事约取当年岁末。')
)
UPDATE officer_life_events
SET event_month = dates.month, notes = dates.note
FROM dates
WHERE officer_life_events.id = 'chronology_016_death_' || dates.officer_id
  AND officer_life_events.officer_id = dates.officer_id
  AND (event_year, event_month, event_kind, notes) =
      (dates.year, 12, 'Die', '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。')
  AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_107_qiao_mao_death', 'qiao_mao', 190, 12, 'Die', NULL, NULL,
  '《武帝纪》在初平元年诸事中记刘岱杀桥瑁。月份缺载，游戏取岁末。'),
 ('review_107_bao_xin_dongping', 'bao_xin', 191, 7, 'MoveToCity', 'cao_cao', 'dongping',
  '曹操领东郡后表鲍信为济北相。游戏约取当年七月，以东平代表济北驻地。'),
 ('review_107_bao_xin_death', 'bao_xin', 192, 4, 'Die', NULL, NULL,
  '《武帝纪》载鲍信随曹操在寿张力战而死。游戏以《献帝纪》所记寿张战事的月份登记。'),
 ('review_107_zhang_chao_lu_bu', 'ctk_5f20_8d85', 194, 6, 'ServeFaction', 'lu_bu', 'puyang',
  '兴平元年夏张超与陈宫等迎吕布，据濮阳。游戏约取六月。'),
 ('review_107_zhang_miao_lu_bu', 'ctk_5f20_9088', 194, 6, 'ServeFaction', 'lu_bu', 'puyang',
  '兴平元年夏张邈与陈宫等迎吕布，据濮阳。游戏约取六月。')
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET confidence = 'High', notes = '《张邈传》载张超为张邈之弟，两人共迎吕布入兖州。',
    source = 'service_chronology_107'
WHERE (source_officer_id, target_officer_id) IN (
        ('ctk_5f20_8d85', 'ctk_5f20_9088'), ('ctk_5f20_9088', 'ctk_5f20_8d85')
      )
  AND (relationship_kind, confidence, source, notes) =
      ('Sibling', 'Medium', 'characters_of_the_three_kingdoms', '兄弟: 张超之兄');

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('bao_xin', 'cao_cao', 'RulerSubject', 'High', '鲍信迎曹操领兖州，随曹操迎击黄巾军，在寿张战死。', 'service_chronology_107'),
 ('ctk_5f20_8d85', 'lu_bu', 'RulerSubject', 'High', '张超与陈宫等迎吕布为兖州牧。', 'service_chronology_107'),
 ('ctk_5f20_9088', 'lu_bu', 'RulerSubject', 'High', '张邈听从陈宫建议，迎吕布入兖州，继而随吕布东走。', 'service_chronology_107'),
 ('ctk_5218_5cb1', 'qiao_mao', 'Enemy', 'High', '刘岱与桥瑁先在酸枣会兵，后来两人交恶，刘岱杀桥瑁。', 'service_chronology_107'),
 ('qiao_mao', 'ctk_5218_5cb1', 'Enemy', 'High', '桥瑁与刘岱先在酸枣会兵，后来两人交恶，桥瑁为刘岱所杀。', 'service_chronology_107')
ON CONFLICT DO NOTHING;
