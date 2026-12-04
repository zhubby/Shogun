UPDATE officers
SET birth_year = NULL, birth_year_estimated = 0,
    biography = '曹节字汉丰，南阳新野人，家族原籍魏郡。顺帝初由西园骑升小黄门，桓帝时任中常侍、奉车都尉。168 年，他参与迎接刘宏入京，因参与拥立获封长安乡侯。同年窦武、陈蕃谋诛宦官，曹节与朱瑀等假传诏命，任王甫为黄门令，调兵诛杀窦武、陈蕃，随后改封育阳侯。后来他与王甫诬告勃海王刘悝谋反，刘悝因此遇害。179 年王甫被阳球惩办后，曹节仍领尚书令。181 年卒，获赠车骑将军。',
    notes = '生年和卒月缺载。曹节在顺帝初年已经任职，原生年估值 130 年与此不合。游戏在 180 年开局将他编入洛阳，取 181 年岁末登记卒年。汉献帝曹皇后另有其人。'
WHERE id = 'cao_jie_eunuch';

UPDATE officers
SET native_place = '颍川',
    biography = '张让是颍川人，少年时在宫中供职，桓帝时任小黄门，灵帝时迁中常侍、封列侯。扶风人孟佗以财物结交张让的管事，最终经张让获得凉州刺史之职。184 年黄巾起事，郎中张钧弹劾十常侍，御史承张让等人之意，诬告张钧信奉黄巾之道，张钧死在狱中。次年南宫失火，张让与赵忠等劝灵帝加征田税以修宫室。189 年，他与段珪等假传太后诏命召何进入宫，将其杀害。袁绍领兵攻宫后，张让挟少帝与陈留王逃往小平津，最终投河而死。',
    notes = '字、生年和籍贯的具体县缺载。135 年为游戏年龄估值。《灵帝纪》与《何进传》均把河上事变系于中平六年八月。'
WHERE id = 'ctk_5f20_8ba9';

UPDATE officers
SET biography = '赵忠是安平人，早年入宫，桓帝时任小黄门，因参与诛梁冀封都乡侯，后降为关内侯。灵帝时，他迁中常侍、封列侯。181 年曹节死后，他领大长秋。黄巾起事后，他与夏恽等诬陷主张赦免党人的吕强。南宫失火后，他与张让等主张加征田税修宫。186 年他短暂任车骑将军，六月罢职。189 年，何进被杀后，赵忠在洛阳朱雀阙一带被何苗和袁绍的军队捕杀。',
    notes = '生年和字缺载，137 年为游戏年龄估值。《何进传》记何苗、袁绍在朱雀阙捕得赵忠等并杀之，《宦者列传》侧重袁绍领兵。离场采用宫变发生的中平六年八月。'
WHERE id = 'zhao_zhong_eunuch';

UPDATE officers
SET birth_year = 140, birth_year_estimated = 1,
    biography = '段珪早年任小黄门，家在济阴。他与侯览在济北边界附近置田，仆从和门客侵扰百姓。济北相滕延收捕多人，段珪和侯览上告，滕延因多杀无辜获罪免官。灵帝朝，段珪迁中常侍。189 年他与张让等设伏杀何进，宫门起火后挟持何太后、少帝和陈留王。卢植在阁道下斥责段珪等，何太后得以脱身。随后段珪与张让等挟少帝和陈留王出奔小平津，死于河上事变。',
    notes = '字、生年和籍贯缺载。《侯览传》记段珪家在济阴。侯览卒于 172 年，游戏按段珪此前已任小黄门估作约 140 年生。《灵帝纪》和《何进传》都把河上事变系于中平六年八月，段珪个人的死法未单独列明。'
WHERE id = 'duan_gui_eunuch';

UPDATE officers
SET biography = '吕强字汉盛，河南成皋人，早年任小黄门，后迁中常侍。灵帝循例欲封他为都乡侯，他坚持辞让。吕强上疏批评宦官封侯、宫廷奢费和地方进贡的额外摊派，又请召回因直言获罪的蔡邕。184 年黄巾起事，他建议惩办左右贪官、赦免党人并考察地方长官，灵帝先下诏解除党禁。赵忠、夏恽等随后诬告吕强与党人议政、图谋废立。灵帝派使者召他，吕强自尽，宗亲被捕，家产没入。',
    notes = '生年缺载，145 年为游戏年龄估值。《灵帝纪》记中平元年三月依吕强建议赦免党人。《吕强传》记他于赦令后遭诬自尽，卒月缺载，游戏在 184 年岁末登记。'
WHERE id = 'lv_qiang_eunuch';

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('cao_jie_eunuch', '078', '《后汉书》卷七十八，曹节传', '载字汉丰、南阳新野及世籍魏郡、顺帝朝入仕、迎灵帝、拥立封侯、窦武案及光和四年卒。'),
 ('cao_jie_eunuch', '008', '《后汉书》卷八，孝灵帝纪', '记建宁元年九月矫诏诛窦武、陈蕃，建宁二年短任车骑将军。'),
 ('cao_jie_eunuch', '069', '《后汉书》卷六十九，窦武传', '载曹节与朱瑀等矫作诏书，以王甫为黄门令并征兵。'),
 ('ctk_5f20_8ba9', '078', '《后汉书》卷七十八，张让传', '载颍川籍贯、孟佗事、张钧狱案及宫室田税。'),
 ('ctk_5f20_8ba9', '008', '《后汉书》卷八，孝灵帝纪', '载中平六年八月杀何进、劫持少帝和陈留王、走小平津后投河。'),
 ('ctk_5f20_8ba9', '069', '《后汉书》卷六十九，何进传', '详记张让等返回宫中、诈传诏命、与段珪出谷门经过。'),
 ('zhao_zhong_eunuch', '078', '《后汉书》卷七十八，张让传附赵忠', '载安平籍贯、桓帝时封侯和降爵、领大长秋、修宫摊派及被袁绍军诛杀。'),
 ('zhao_zhong_eunuch', '008', '《后汉书》卷八，孝灵帝纪', '载中平三年任车骑将军，同年六月罢。'),
 ('zhao_zhong_eunuch', '069', '《后汉书》卷六十九，何进传附赵忠', '载何苗、袁绍屯朱雀阙捕杀赵忠。'),
 ('duan_gui_eunuch', '078', '《后汉书》卷七十八，侯览传附段珪', '载其家在济阴，与侯览在近济北处置田及滕延案。'),
 ('duan_gui_eunuch', '008', '《后汉书》卷八，孝灵帝纪', '记中平六年八月杀何进、挟持少帝与陈留王走小平津。'),
 ('duan_gui_eunuch', '069', '《后汉书》卷六十九，何进传附段珪', '载卢植斥责段珪等，何太后脱身及小平津事变。'),
 ('lv_qiang_eunuch', '078', '《后汉书》卷七十八，吕强传', '载河南成皋籍贯、辞封、数次进谏、赦党建议、受诬及自尽。'),
 ('lv_qiang_eunuch', '008', '《后汉书》卷八，孝灵帝纪', '记中平元年三月从吕强之议，大赦党人。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_074', title,
       'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('ctk_5f20_8ba9', 'ctk_5218_5b8f', 'RulerSubject', 'High', '灵帝时迁中常侍、封列侯。', 'service_chronology_074'),
 ('ctk_5f20_8ba9', 'zhang_jun_han', 'Enemy', 'High', '张钧弹劾十常侍，御史承张让等人之意诬奏张钧。', 'service_chronology_074'),
 ('ctk_5f20_8ba9', 'he_jin', 'Enemy', 'High', '张让等假传何太后诏命，召何进入宫后杀害。', 'service_chronology_074'),
 ('duan_gui_eunuch', 'he_jin', 'Enemy', 'High', '段珪与张让等在宫中设伏，合谋杀何进。', 'service_chronology_074'),
 ('zhao_zhong_eunuch', 'lv_qiang_eunuch', 'Enemy', 'High', '赵忠与夏恽等诬告吕强，吕强被召后自尽。', 'service_chronology_074'),
 ('zhang_jun_han', 'ctk_5f20_8ba9', 'Enemy', 'High', '张钧上疏弹劾张让等十常侍，后来遭诬下狱。', 'service_chronology_074'),
 ('he_jin', 'ctk_5f20_8ba9', 'Enemy', 'High', '何进与袁绍商议诛除宦官，张让等设伏杀害何进。', 'service_chronology_074'),
 ('he_jin', 'duan_gui_eunuch', 'Enemy', 'High', '段珪与张让等合谋杀害何进。', 'service_chronology_074'),
 ('lv_qiang_eunuch', 'zhao_zhong_eunuch', 'Enemy', 'High', '吕强遭赵忠与夏恽等诬告，被召后自尽。', 'service_chronology_074')
ON CONFLICT DO NOTHING;

DELETE FROM officer_life_events
WHERE id = 'ctk_start_ctk_5f20_8ba9' AND officer_id = 'ctk_5f20_8ba9'
  AND (event_year, event_month, event_kind) = (153, 1, 'Appear')
  AND faction_id IS NULL AND city_id IS NULL;

WITH deaths(id, month, notes) AS (VALUES
 ('ad181_die_cao_jie_eunuch', 12, '《曹节传》记光和四年卒，卒月缺载，游戏取岁末。'),
 ('ad189_die_zhang_rang', 8, '《灵帝纪》《何进传》记中平六年八月小平津事变，张让投河而死。'),
 ('ad189_die_zhao_zhong', 8, '《何进传》记八月宫变时何苗、袁绍领兵至朱雀阙，捕杀赵忠。'),
 ('ad189_die_duan_gui', 8, '《灵帝纪》《何进传》记中平六年八月段珪等挟天子至小平津，死于河上事变。'),
 ('ad184_die_lv_qiang', 12, '《吕强传》记中平元年赦党后遭诬自尽，卒月缺载，游戏取岁末。')
)
UPDATE officer_life_events
SET event_month = (SELECT month FROM deaths WHERE deaths.id = officer_life_events.id),
    notes = (SELECT notes FROM deaths WHERE deaths.id = officer_life_events.id)
WHERE event_kind = 'Die' AND id IN (SELECT id FROM deaths);
