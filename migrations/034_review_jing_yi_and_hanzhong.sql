CREATE TEMP TABLE jing_yi_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO jing_yi_review VALUES
('ctk_5218_7109',
 '刘焉字君郎，江夏竟陵人。建议改授州牧后自请外任，领益州牧，接收黄巾起事后的益州。入蜀后利用地方豪强与东州士民建立统治，死后刘璋接掌益州。',
 '刘焉字君郎，江夏竟陵人，汉宗室。早年历任洛阳令、冀州刺史、南阳太守。灵帝末建议选重臣出任州牧，自己受命入益州。后来遣张鲁、张修攻汉中。194 年刘焉病卒，州中推其子刘璋继任。',
 '《刘二牧传》载早期官历、入蜀和父子相继。180 年由剧本提前安排领益州，190 年与刘璋同属成都的益州阵营。'),
('liu_zhang',
 '刘璋字季玉，刘焉去世后接掌益州。他曾与张鲁交恶，邀请刘备入蜀对付张鲁，双方最终决裂。成都被围后出降，改居荆州公安。',
 '刘璋字季玉。194 年父亲刘焉去世，益州官吏推他领州事。他与据守汉中的张鲁交恶。听闻曹操可能进攻张鲁后，刘璋采纳张松建议，邀刘备入蜀。双方后来交兵，214 年刘璋在成都出降，迁居公安。孙权取荆州后曾授他益州牧，驻秭归。',
 '《刘二牧传》载继任、降刘备以及晚年在秭归的事迹，确切卒年未载。190 年剧本沿用益州阵营的刘璋军名称。'),
('liu_biao',
 '刘表字景升，山阳高平人，早年以名士著称。任荆州刺史后依靠蒯氏、蔡氏等地方势力平定州内，继为荆州牧。曹操南下前刘表病卒，刘琮继任后降曹。',
 '刘表字景升，山阳高平人，早年以名士著称。汉末出任荆州刺史，单骑赴宜城，与蒯良、蒯越、蔡瑁商议平定州内，后来任荆州牧。208 年八月病卒。次子刘琮接掌荆州，长子刘琦当时在江夏。',
 '《三国志·刘表传》载入荆州后与蒯氏等商议，《武帝纪》系其卒于建安十三年八月。180 年剧本提前安排领荆州。'),
('ctk_5218_7426',
 '刘琦是刘表长子。刘表晚年，他采纳诸葛亮以申生、重耳为喻的间接建议，出任江夏太守。刘表死后，他与刘备合作抵抗曹操，赤壁战后不久病逝。',
 '刘琦是刘表长子。诸葛亮以申生、重耳为喻，劝他避开州府继承争斗。黄祖战死后，刘琦出任江夏太守。刘琮降曹后，他与刘备会合。赤壁战后，刘备表请他领荆州刺史，刘琦不久病卒。',
 '出任江夏见《诸葛亮传》及裴注。赤壁战后见《先主传》。游戏用 208 年九月的刘备军归属表示两家合兵。'),
('zhang_lu',
 '张鲁字公祺，沛国丰人，祖父张陵、父张衡皆传道。刘焉任其攻取汉中，他在当地以祭酒、义舍等组织教众与地方事务。曹操取阳平关后，张鲁率家属归降，受封阆中侯。',
 '张鲁字公祺，沛国丰人。刘焉派他和张修攻汉中太守苏固，张鲁随后杀张修并其部众。刘璋继任后与张鲁决裂，张鲁据汉中，设祭酒管理教众，在道路旁设置义舍。阎圃劝他暂缓称王。215 年阳平关失守，张鲁先退巴中，后率部归曹，封阆中侯。',
 '《张鲁传》记其治汉中、阎圃进谏及归曹。《武帝纪》记其于 215 年十一月率余部投降。具体生卒年缺载。'),
('ctk_5f20_536b',
 '张卫字公则，张鲁之弟。曹操攻汉中时，他拒绝径自归降，与杨昂等驻守阳平关，依山连筑防垒。阵地失守后张鲁退出南郑，张卫后随其归曹。',
 '张卫字公则，张鲁之弟。215 年曹操进攻汉中，张鲁有意投降，张卫与杨昂等据阳平关抵抗。曹军攻破关防，张鲁退往巴中。裴注所引材料对攻关经过有不同叙述，张卫此后的行迹缺载。',
 '见《张鲁传》及裴注。字见《典略》。早期入仕年月缺载，游戏让他在汉中开局领兵。'),
('yang_song',
 '杨松是《三国演义》中张鲁的谋士。小说里他收受财物，参与离间张鲁与马超、庞德等人，张鲁后来因其背叛将他处死。',
 '杨松是《三国演义》中的张鲁谋士。小说写他收受财物，先后卷入马超出走和庞德归曹，后来张鲁降曹时，曹操以卖主之罪将杨松处死。',
 '《三国演义》第六十五回写马超出走，第六十七回写庞德归曹及杨松的结局。生卒年是游戏设定。'),
('zhang_ren',
 '张任是刘璋麾下将领。刘备与刘璋决裂后，他与刘璝等抵抗，在雒城攻防中被俘。刘备希望招降，张任不肯，最终被杀。',
 '张任是刘璋部将。刘备南下时，他与刘璝、冷苞、邓贤等在涪迎战，失利后退守雒城。《益部耆旧杂记》记张任出战时被俘，拒绝再事他主，随后被杀。',
 '战事与被俘见《刘二牧传》及裴注引《益部耆旧杂记》。具体生卒年缺载，游戏保留 213 年的离场估值。'),
('wu_yi',
 '吴懿是陈留人，早年随刘焉家入蜀，后归刘备，妹妹吴氏成为刘备皇后。蜀汉时与魏延入羌中作战，诸葛亮死后督汉中。',
 '吴懿字子远，陈留人，早年随刘焉入蜀。刘璋命他在与刘备交战时守御，后来吴懿归刘备。其妹吴氏后来成为刘备皇后。230 年他与魏延入羌中作战，诸葛亮去世后任车骑将军，督汉中。',
 '家世见《穆皇后传》，在刘璋军中及归附见《刘二牧传》。史书多写吴壹。入蜀和转仕的具体月次为游戏排期。'),
('meng_da',
 '孟达早年与法正入蜀，后随刘备取房陵、上庸。与刘封交恶后降魏，受封并领新城。魏明帝时与诸葛亮重新通信，谋变未成，司马懿率军迅速攻破其城。',
 '孟达字子度，扶风郿人。三辅饥荒时，他与法正入蜀，受刘璋任用。刘璋令两人领兵迎刘备，刘备后来留孟达守江陵。219 年孟达攻房陵，继与刘封取上庸。两人不和，孟达投魏，领新城。后来他与诸葛亮联络，司马懿攻破新城，孟达被杀。',
 '见《刘封传》及裴注。降魏年内月份缺载，游戏置于 220 年下半年。地图用襄阳代表上庸邻近的魏方驻地。'),
('liu_ba',
 '刘巴字子初，零陵烝阳人。先避刘备而走，又经交州进入益州，刘备取蜀后起用。他曾提出以直百钱等措施缓解资用短缺，后来任尚书令，参与起草国书。',
 '刘巴字子初，零陵烝阳人。曹操南下荆州时任他为掾，遣他招抚荆南三郡。三郡归刘备后，刘巴南入交州，再经牂柯入益州。成都降刘备后他被任用，后来接任尚书令。裴注引《零陵先贤传》记他提出铸直百钱、由官府平抑物价。',
 '见《刘巴传》及裴注。自交州入蜀的日期缺载，210 年是游戏排期。'),
('kuai_yue',
 '蒯越字异度，南郡中庐人。何进曾辟他为东曹掾，后辅刘表进入荆州，通过召集渠帅等方式稳定秩序。刘表死后支持刘琮降曹，入朝为光禄勋。',
 '蒯越字异度，南郡中庐人。何进曾辟他为东曹掾。刘表到荆州后，他建议招来各地宗族武装的首领，诛其为害者，安抚并收用余众。208 年他参与劝说刘琮迎降曹操，后任光禄勋。',
 '见《刘表传》及裴注。曹操受降的月份据《武帝纪》，许昌为玩法部署。'),
('kuai_liang',
 '蒯良字子柔，南郡中庐人。刘表单骑赴荆州时，与蒯越、蔡瑁等共议立足之策。蒯良强调仁义与礼法，帮助刘表考虑如何收服当地人心。',
 '蒯良字子柔，南郡中庐人。刘表单骑赴宜城时，曾请蒯良、蒯越、蔡瑁共商荆州局势。蒯良主张以仁义招徕民众，取信后再治理。确切生卒和后期任职缺载。',
 '进言见《刘表传》正文。早期入局时间沿用剧本排期。'),
('wen_pin',
 '文聘字仲业，南阳宛人，曾为刘表大将。曹操南下后转任江夏太守，长期负责魏国江夏防务，曾与孙吴军对抗。',
 '文聘字仲业，南阳宛人，曾替刘表防御北境。刘琮归曹时，他没有立即同行，等曹操渡过汉水才去拜见。曹操任他为江夏太守，掌北部边防。文聘后来与乐进交战于寻口，抵挡过孙权对石阳的围攻。',
 '《文聘传》记刘表委其守北境及归曹经过，《武帝纪》记曹操于 208 年九月在新野受刘琮降。地图以襄阳代表曹方江夏边区的配置。'),
('huang_zu',
 '黄祖是刘表部将，长期经营江夏。孙坚攻刘表时在与黄祖军交战中身亡，孙权后来多次攻黄祖。建安十三年孙权再攻江夏，黄祖败逃被杀。',
 '黄祖是刘表部将，驻守江夏。孙坚攻刘表时，在与黄祖一方交战中身亡。孙策、孙权先后出兵攻打江夏。208 年春孙权再次进兵，黄祖水军失利，黄祖弃城逃走，被孙权部下冯则追斩。',
 '孙坚之死见《孙破虏传》及异说，黄祖兵败和卒年见《吴主传》。游戏以三月为春季近似排期。');

UPDATE officers AS officer
SET biography = review.biography
FROM jing_yi_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_034', source.external_id,
       source.source_url, source.confidence, review.source_note
FROM jing_yi_review AS review
JOIN officer_external_ids AS source ON source.officer_id = review.officer_id
WHERE source.source = 'biography_review_024'
ON CONFLICT DO NOTHING;

UPDATE officers
SET death_year = NULL, death_year_estimated = 0,
    notes = CASE WHEN notes = '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。字见裴注所录资料，确切生卒未详，旧日期标为游戏估值。'
        THEN '事见《刘表传》。生年为游戏估值，卒年缺载。' ELSE notes END
WHERE id = 'kuai_liang' AND death_year = 210 AND death_year_estimated = 1;

DELETE FROM officer_life_events
WHERE id = 'death_kuai_liang' AND event_year = 210 AND event_month = 12 AND event_kind = 'Die'
  AND notes = '根据人物死亡年生成的离场事件'
  AND EXISTS (SELECT 1 FROM officers WHERE id = 'kuai_liang' AND death_year IS NULL);

-- 汉中在刘焉派兵入汉中之前仍归益州，后两次开局由张鲁坐镇。
UPDATE scenario_faction_states
SET selectable = 1
WHERE scenario_id IN ('ad200', 'ad208') AND faction_id = 'zhang_lu'
  AND exists_in_scenario = 1 AND selectable = 0
  AND EXISTS (
      SELECT 1 FROM scenario_city_states AS city
      WHERE city.scenario_id = scenario_faction_states.scenario_id AND city.city_id = 'hanzhong'
        AND city.faction_id IN ('liu_zhang', 'zhang_lu') AND city.governor_id = 'zhang_lu'
  );

UPDATE scenario_city_states
SET faction_id = 'zhang_lu'
WHERE scenario_id IN ('ad200', 'ad208') AND city_id = 'hanzhong'
  AND faction_id = 'liu_zhang' AND governor_id = 'zhang_lu';

UPDATE scenario_city_states
SET governor_id = NULL
WHERE scenario_id IN ('ad190', 'ad220') AND city_id = 'hanzhong' AND governor_id = 'zhang_lu';

UPDATE scenario_city_states
SET governor_id = 'huang_zu'
WHERE scenario_id IN ('ad190', 'ad200') AND city_id = 'jiangxia'
  AND faction_id = 'liu_biao' AND governor_id = 'lu_su';

UPDATE scenarios
SET background_zh = background_zh || ' 张鲁据守汉中，与刘璋分立。可选张鲁开局，从一城经营关口和邻邦关系。'
WHERE id IN ('ad200', 'ad208');

INSERT INTO scenario_diplomacy (scenario_id, faction_a, faction_b, score, truce_until_turn)
VALUES ('ad200', 'liu_zhang', 'zhang_lu', -30, NULL),
       ('ad208', 'liu_zhang', 'zhang_lu', -30, NULL)
ON CONFLICT DO NOTHING;

WITH revised(id, old_faction, old_year, year, month, faction, city, notes) AS (VALUES
 ('ctk_start_ctk_5218_7109', NULL, 190, 190, 1, 'liu_zhang', 'chengdu', '刘焉在成都代表益州牧时期。游戏以刘璋军作为这一剧本的益州势力名称。'),
 ('ctk_start_ctk_5218_7426', NULL, 190, 190, 1, 'liu_biao', 'xiangyang', '刘表长子。开局入局和驻城为游戏安排。'),
 ('start_zhang_lu', 'zhang_lu', 178, 191, 1, 'liu_zhang', 'hanzhong', '刘焉遣张鲁、张修取汉中。游戏以 191 年代表这次差遣，月份为近似。'),
 ('ctk_start_ctk_5f20_536b', NULL, 190, 194, 1, 'zhang_lu', 'hanzhong', '张鲁与刘璋决裂的阶段安排张卫登场。确切入仕时间缺载。'),
 ('start_yang_song', 'zhang_lu', 183, 194, 1, 'zhang_lu', 'hanzhong', '演义人物。游戏在张鲁独据汉中后安排登场。'),
 ('expansion_003_start_wen_pin', 'cao_cao', 190, 190, 1, 'liu_biao', 'nanyang', '《文聘传》载他曾为刘表备守北方。游戏在荆州开局时安排驻南阳。')
)
UPDATE officer_life_events AS event
SET event_year = revised.year, event_month = revised.month, faction_id = revised.faction,
    city_id = revised.city, notes = revised.notes
FROM revised
WHERE event.id = revised.id AND event.event_year = revised.old_year AND event.event_month = 1
  AND event.event_kind = 'Appear' AND event.faction_id IS revised.old_faction
  AND event.notes IN ('根据第一版历史目录生成的初始登场事件',
                      'expansion_003 扩充人物初始登场事件',
                      'Characters_of_the_Three_Kingdoms 导入人物初始登场事件');

UPDATE officer_life_events
SET city_id = 'jiangxia', notes = '黄祖在刘表治下驻守江夏，起任年月缺载。游戏沿用早期登场排期。'
WHERE id = 'start_huang_zu' AND city_id = 'xiangyang'
  AND notes = '根据第一版历史目录生成的初始登场事件';

WITH endings(id, month, notes) AS (VALUES
 ('death_liu_biao', 8, '《武帝纪》系刘表卒于 208 年八月。'),
 ('death_huang_zu', 3, '《吴主传》记 208 年春黄祖败亡。游戏以三月表示。')
)
UPDATE officer_life_events AS event
SET event_month = endings.month, notes = endings.notes
FROM endings WHERE event.id = endings.id AND event.event_year = 208 AND event.event_month = 12
  AND event.event_kind = 'Die' AND event.notes = '根据人物死亡年生成的离场事件';

UPDATE officer_life_events
SET event_year = 211, event_month = 11, faction_id = 'liu_zhang',
    notes = '吴懿在刘璋麾下作战，随后归刘备。游戏以 211 年末安排在成都军中。'
WHERE id = 'expansion_003_start_wu_yi' AND event_year = 214 AND event_month = 1 AND event_kind = 'Appear'
  AND faction_id = 'liu_bei' AND city_id = 'chengdu'
  AND notes LIKE 'expansion_003 扩充人物初始登场事件；出场校订018：%';

UPDATE officer_life_events
SET event_kind = 'ServeFaction', notes = '刘璋曾命孟达与法正迎刘备。游戏以 211 年正月和江州代表转事刘备的阶段。'
WHERE id = 'expansion_003_start_meng_da' AND event_year = 211 AND event_month = 1
  AND event_kind = 'Appear' AND faction_id = 'liu_bei' AND city_id = 'jiangzhou'
  AND notes LIKE 'expansion_003 扩充人物初始登场事件；出场校订018：%';

UPDATE officer_life_events
SET event_month = 6, event_kind = 'ServeFaction', notes = '刘备取成都后起用刘巴。游戏以该年夏季作为转仕排期。'
WHERE id = 'expansion_003_start_liu_ba' AND event_year = 214 AND event_month = 1
  AND event_kind = 'Appear' AND faction_id = 'liu_bei' AND city_id = 'chengdu'
  AND notes LIKE 'expansion_003 扩充人物初始登场事件；出场校订018：%';

INSERT INTO officers
    (id, name, native_place, gender, leadership, strength, intelligence, politics, charm,
     confidence, biography, notes)
VALUES
 ('yan_pu', '阎圃', '巴西', 'Male', 54, 29, 83, 85, 76, 'High',
  '阎圃是巴西人，任张鲁功曹。他劝张鲁暂缓称王。曹操攻破阳平关后，他又劝张鲁先退巴中，与杜濩、朴胡等呼应，再归附曹操。张鲁听从建议，阎圃后来受封列侯。',
  '事见《三国志·张鲁传》及裴注。生卒年缺载，能力值为游戏设定。'),
 ('liu_cong', '刘琮', '山阳高平', 'Male', 47, 36, 61, 65, 62, 'High',
  '刘琮是刘表次子。208 年刘表病卒，荆州官吏拥刘琮继任。曹操军到新野时，刘琮接受蒯越等人的建议率众归降，随后被任命为青州刺史，封列侯。',
  '见《三国志·刘表传》和《武帝纪》。籍贯沿用父族籍贯，生卒年缺载，能力值为游戏设定。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids
    (officer_id, source, external_id, source_url, confidence, notes)
VALUES
 ('yan_pu', 'service_chronology_034', '《三国志》卷八，张鲁传及裴注',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/008.htm',
  'High', '本传记劝阻称王、建议退巴中及受封。入幕年月和生卒缺载。'),
 ('liu_cong', 'service_chronology_034', '《三国志》卷六，刘表传及裴注',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/006.htm',
  'High', '本传记继任与封爵。《武帝纪》记 208 年九月归曹。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('yan_pu', 'role:official'), ('yan_pu', 'basis:history'),
       ('liu_cong', 'role:official'), ('liu_cong', 'basis:history')
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
    (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('yan_pu', 'zhang_lu', 'RulerSubject', 'High', '曾任张鲁功曹。', 'service_chronology_034'),
 ('liu_biao', 'liu_cong', 'ParentChild', 'High', '刘琮为刘表次子。', 'service_chronology_034'),
 ('liu_cong', 'liu_biao', 'ParentChild', 'High', '刘表为刘琮之父。', 'service_chronology_034'),
 ('liu_cong', 'ctk_5218_7426', 'Sibling', 'High', '刘琦为刘琮之兄。', 'service_chronology_034'),
 ('ctk_5218_7426', 'liu_cong', 'Sibling', 'High', '刘琮为刘琦之弟。', 'service_chronology_034')
ON CONFLICT DO NOTHING;

WITH stages(id, officer_id, year, month, kind, faction_id, city_id, notes) AS (VALUES
 ('review_034_zhang_lu_independent', 'zhang_lu', 194, 12, 'ServeFaction', 'zhang_lu', 'hanzhong', '刘焉死后张鲁与刘璋决裂。游戏以 194 年末表示汉中独立的阶段。'),
 ('review_034_yan_pu_hanzhong', 'yan_pu', 195, 1, 'Appear', 'zhang_lu', 'hanzhong', '阎圃任张鲁功曹，确切时间缺载。游戏以汉中独立后安排登场。'),
 ('review_034_meng_da_yizhou', 'meng_da', 200, 1, 'Appear', 'liu_zhang', 'chengdu', '孟达与法正入蜀依刘璋。游戏以 200 年开局代表早期任职。'),
 ('review_034_liu_cong_jingzhou', 'liu_cong', 208, 1, 'Appear', 'liu_biao', 'xiangyang', '刘琮在父亲刘表幕府阶段登场。史载八月继任，正月为开局配置。'),
 ('review_034_liu_cong_cao', 'liu_cong', 208, 9, 'ServeFaction', 'cao_cao', 'linzi', '《武帝纪》记九月受降。《刘表传》载刘琮获任青州刺史，游戏以临淄代表。'),
 ('review_034_liu_qi_liu_bei', 'ctk_5218_7426', 208, 9, 'ServeFaction', 'liu_bei', 'jiangxia', '刘琦与刘备会合。游戏按荆州易手阶段排期，以刘备军驻江夏表示联合。'),
 ('review_034_kuai_yue_cao', 'kuai_yue', 208, 9, 'ServeFaction', 'cao_cao', 'xuchang', '蒯越随刘琮归附曹操一方，许昌为玩法部署。'),
 ('review_034_wen_pin_cao', 'wen_pin', 208, 9, 'ServeFaction', 'cao_cao', 'xiangyang', '文聘在曹操渡汉水后归附，游戏按九月排期，襄阳代表曹方江夏边区。'),
 ('review_034_liu_ba_yizhou', 'liu_ba', 210, 1, 'Appear', 'liu_zhang', 'chengdu', '刘巴由交州辗转入蜀。日期为玩法估值。'),
 ('review_034_wu_yi_liu_bei', 'wu_yi', 213, 1, 'ServeFaction', 'liu_bei', 'chengdu', '吴懿于刘备与刘璋交兵后归刘备。月份与驻地为游戏安排。'),
 ('review_034_yan_pu_cao', 'yan_pu', 215, 11, 'ServeFaction', 'cao_cao', 'hanzhong', '阎圃随张鲁归曹。游戏用《武帝纪》张鲁受降的月份。'),
 ('review_034_meng_da_cao', 'meng_da', 220, 7, 'ServeFaction', 'cao_cao', 'xiangyang', '孟达降魏为建安二十五年事，月份与襄阳驻地为玩法近似。')
)
INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction_id, city_id, notes
FROM stages
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS old
    WHERE old.officer_id = stages.officer_id AND old.event_kind = stages.kind
      AND (old.event_year, old.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

DROP TABLE jing_yi_review;
