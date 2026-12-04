UPDATE officers
SET biography = '杨赐字伯献，弘农华阴人，父亲是杨秉，祖父是杨震。他早年授徒，后入朝为侍中。汉灵帝初年，三公推举他到华光殿讲授《尚书》。他历任司空、司徒、太尉，屡次上疏劝灵帝裁抑近幸。太平道势力扩张时，他与属官刘陶商议，主张先让百姓各归本郡，待信众散去再诛首领。黄巾起事后，他在朝议中直谏，触怒灵帝，被免去太尉。185 年回任司空，同年去世。',
    notes = '生年缺载，120 年为游戏年龄估值。《杨赐传》记中平二年九月任司空，同月卒。《灵帝纪》记九月任司空，十月庚寅卒，游戏从本纪。180 年开局在弘农为剧本布防。'
WHERE id = 'yang_ci_han'
  AND biography = '杨赐字伯献，弘农华阴人，杨震之孙。汉灵帝时历任司空、司徒、太尉，曾在灾异、地方治理及宦官问题上上疏进谏。'
  AND notes = '史料依据为《后汉书》卷五十四，列传第四十四。本传载中平二年卒，120年作旧游戏估值。';

UPDATE officers
SET biography = '杨彪字文先，弘农华阴人，杨赐之子。早年任议郎，在东观参与校书。任京兆尹时，他查出王甫门客侵占官物，向司隶校尉阳球揭发。189 年先后任司空、司徒。董卓议迁都长安时，他当廷反对。献帝在长安时，杨彪又历任司空、太尉，曾奉诏调停李傕与郭汜的争斗，遭郭汜扣押。献帝迁许后，曹操借杨彪与袁术的姻亲关系将他下狱，经孔融力争才获释。他后来以足疾谢客十年。曹丕代汉后欲授他太尉，他固辞，魏廷随后授他光禄大夫，以宾客礼相待。225 年卒于家中。',
    notes = '生年据黄初六年卒、享年八十四折算。确切卒月缺载，游戏取岁末。后期军政地图将汉室单列为可用势力，人物生平另记献帝迁都后的实际任职。'
WHERE id = 'yang_biao_han'
  AND biography = '杨彪字文先，弘农华阴人，杨赐之子。汉末历任司徒、太尉，随献帝迁徙。曹操曾因袁术婚亲关系治其罪，后获释；魏代汉后辞谢魏廷官职。'
  AND notes = '史料依据为《后汉书》卷五十四，列传第四十四。本传记黄初六年卒，出生据史载年龄折算。';

UPDATE officers
SET biography = '卢植字子干，涿郡涿县人，少年时与郑玄同从马融受学，刘备、公孙瓒后来也曾向他问学。他先后任九江、庐江太守，回朝后与蔡邕、杨彪等在东观校订五经记传。184 年任北中郎将，率军围张角于广宗。他拒绝向小黄门左丰行贿，被左丰诬告，遭囚车召还。皇甫嵩平黄巾后为卢植请功，他复任尚书。189 年董卓议废少帝刘辩，卢植当廷反对，经蔡邕、彭伯援救，免官后逃离洛阳，隐居上谷。后来袁绍请他任军师。192 年卢植去世，遗命薄葬。',
    notes = '生年与卒月缺载。游戏取 192 年末登记卒年。《卢植传》称袁绍任冀州牧后请卢植为军师，确切年月和治所缺载，游戏约取 191 年秋邺城。180 年开局在涿为剧本布防。能力数值为游戏设定。'
WHERE id = 'lu_zhi'
  AND biography = '卢植字子干，涿郡涿人，早年从马融受学，参与校书及经学著述。黄巾起事后领军围张角，因拒向宦官送礼获罪，后获释。董卓议废刘辩时，他当面反对。'
  AND notes = '史料依据为《后汉书》卷六十四，列传第五十四。刘备曾从其受学，见《先主传》。';

UPDATE officers
SET biography = '皇甫嵩字义真，安定朝那人，父亲是雁门太守皇甫节，伯父是度辽将军皇甫规。他先任北地太守，184 年任左中郎将，与朱儁出兵颍川，在长社击破波才。随后转战东郡、广宗、下曲阳，平定黄巾主力，出任左车骑将军、领冀州牧，请免冀州一年田租以赈饥。185 年奉诏镇守长安。王国围陈仓时，他判断守城尚能支撑，等对方引兵退走后进击，于 189 年击破王国。董卓当政后征他入朝并下狱，经其子皇甫坚寿求情才获释。董卓死后，他历任车骑将军、太尉等职，后病卒。',
    notes = '生年缺载。本传记李傕作乱时病卒，卒年沿用 195 年估值，游戏以岁末登记。颍川代表长社方向，邺代表平黄巾后在冀州任事的阶段。180 年开局在长安为剧本布防。能力数值为游戏设定。',
    death_year_estimated = 1
WHERE id = 'huangfu_song'
  AND biography = '皇甫嵩字义真，安定朝那人。黄巾起事后任左中郎将，与朱儁等出兵，先解长社之围，再攻广宗、下曲阳。后出兵关中，董卓入朝后曾受其征召并遭排挤。'
  AND notes = '史料依据为《后汉书》卷七十一，列传第六十一。父为皇甫节，伯父为皇甫规。'
  AND death_year = 195;

-- The original expansion assigned both officers the generic civil official values.
UPDATE officers
SET leadership = 81, strength = 55, intelligence = 88, politics = 82, charm = 80
WHERE id = 'lu_zhi' AND (leadership, strength, intelligence, politics, charm) = (48, 32, 72, 76, 68);

UPDATE officers
SET leadership = 92, strength = 65, intelligence = 85, politics = 74, charm = 83
WHERE id = 'huangfu_song' AND (leadership, strength, intelligence, politics, charm) = (48, 32, 72, 76, 68);

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('yang_ci_han', 'role:scholar'),
 ('yang_biao_han', 'role:administrator'),
 ('lu_zhi', 'role:general'), ('lu_zhi', 'role:scholar'), ('lu_zhi', 'affiliation:yuan_shao'),
 ('huangfu_song', 'role:general'), ('huangfu_song', 'region:liangzhou')
ON CONFLICT DO NOTHING;

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('yang_ci_han', '054', '《后汉书》卷五十四，杨震传附杨赐',
  '载杨秉、杨赐父子关系，华光殿侍讲、三公任职、议处太平道及中平二年卒。'),
 ('yang_ci_han', '008', '《后汉书》卷八，孝灵帝纪',
  '记中平元年四月免太尉，中平二年九月任司空，十月庚寅卒。卒月与本传有异。'),
 ('yang_biao_han', '054', '《后汉书》卷五十四，杨震传附杨彪',
  '载东观任事、揭发王甫门客、反对迁都、狱案、魏初辞太尉及黄初六年享年八十四。'),
 ('yang_biao_han', '009', '《后汉书》卷九，孝献帝纪',
  '初平元年记反对迁都后免司徒。初平三年任司空，建安元年献帝迁许后免太尉。'),
 ('lu_zhi', '064', '《后汉书》卷六十四，卢植传',
  '载校书、围攻广宗、左丰诬告、反对废立、隐居上谷、袁绍延为军师及初平三年卒。'),
 ('lu_zhi', '008', '《后汉书》卷八，孝灵帝纪',
  '光和七年三月遣北中郎将卢植讨张角，同年围广宗后召还。'),
 ('huangfu_song', '071', '《后汉书》卷七十一，皇甫嵩传',
  '载籍贯、历官、赈济冀州、镇守长安、解陈仓之围、入狱获释及病卒。'),
 ('huangfu_song', '008', '《后汉书》卷八，孝灵帝纪',
  '记讨黄巾的出兵、长社、广宗、下曲阳与出讨三辅，及中平六年二月破王国。'),
 ('huangfu_song', '009', '《后汉书》卷九，孝献帝纪',
  '记初平三年任车骑将军、太尉，兴平二年李傕与郭汜交兵。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_070', title,
       'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
VALUES
 ('lu_zhi', 'service_chronology_070', '《三国志》卷三十二，先主传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/032.htm',
  'High', '刘备与公孙瓒、刘德然同受业于卢植。')
ON CONFLICT DO NOTHING;

DELETE FROM officer_relationships
WHERE (source_officer_id, target_officer_id, relationship_kind, source) =
      ('lu_zhi', 'han_xian_di', 'RulerSubject', 'manual_curated')
  AND notes = '卢植为经学名臣和讨黄巾将领，刘备曾受业于其门下。';

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('yang_ci_han', 'yang_biao_han', 'ParentChild', 'High', '《后汉书》记杨彪为杨赐之子。', 'service_chronology_070'),
 ('yang_biao_han', 'han_xian_di', 'RulerSubject', 'High', '杨彪在献帝朝历任司徒、司空和太尉。', 'service_chronology_070'),
 ('lu_zhi', 'ctk_5218_5b8f', 'RulerSubject', 'High', '灵帝时任议郎、尚书、北中郎将。', 'service_chronology_070'),
 ('lu_zhi', 'liu_bian', 'RulerSubject', 'High', '卢植为汉少帝刘辩朝臣，在朝议中反对董卓废少帝。', 'service_chronology_070'),
 ('lu_zhi', 'yuan_shao', 'RulerSubject', 'High', '袁绍任冀州牧后，请卢植为军师。', 'service_chronology_070'),
 ('huangfu_song', 'ctk_5218_5b8f', 'RulerSubject', 'High', '灵帝征皇甫嵩入仕，后任命其讨黄巾与镇守长安。', 'service_chronology_070')
ON CONFLICT DO NOTHING;

-- Their 180 service events already put both officers into the campaign.
DELETE FROM officer_life_events
WHERE event_kind = 'Appear' AND faction_id = 'han_court' AND city_id = 'luoyang' AND loyalty = 76
  AND (id, officer_id, event_year, event_month, notes) IN (
    ('expansion_003_start_huangfu_song', 'huangfu_song', 184, 1,
     'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。'),
    ('expansion_003_start_lu_zhi', 'lu_zhi', 190, 1, 'expansion_003 扩充人物初始登场事件')
  );

UPDATE officer_life_events
SET event_month = 10, notes = '《灵帝纪》记中平二年十月庚寅司空杨赐卒。《杨赐传》系其卒于同年九月。'
WHERE id = 'ad185_die_yang_ci' AND officer_id = 'yang_ci_han'
  AND (event_year, event_month, event_kind) = (185, 12, 'Die') AND notes = 'ad180 补充人物离场';

UPDATE officer_life_events
SET notes = '《杨彪传》载黄初六年卒于家，享年八十四。卒月缺载，游戏取岁末。'
WHERE id = 'ad225_die_yang_biao' AND officer_id = 'yang_biao_han'
  AND (event_year, event_month, event_kind) = (225, 12, 'Die') AND notes = 'ad180 补充人物离场';

UPDATE officer_life_events
SET notes = '《皇甫嵩传》记其在李傕作乱时病卒，游戏沿用约 195 年岁末登记。'
WHERE id = 'chronology_016_death_huangfu_song' AND officer_id = 'huangfu_song'
  AND (event_year, event_month, event_kind) = (195, 12, 'Die')
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_070_huangfu_song_yingchuan', 'huangfu_song', 184, 3, 'MoveToCity', 'han_court', 'yingchuan',
  '光和七年三月奉诏讨颍川黄巾。地图以颍川代表长社方向。'),
 ('review_070_huangfu_song_ye', 'huangfu_song', 184, 11, 'MoveToCity', 'han_court', 'ye',
  '平广宗、下曲阳后领冀州牧。地图以邺代表冀州驻地，月份按下曲阳战后的阶段安排。'),
 ('review_070_huangfu_song_changan', 'huangfu_song', 185, 3, 'MoveToCity', 'han_court', 'changan',
  '中平二年春奉诏镇守长安、护卫园陵。游戏以三月登记。'),
 ('review_070_lu_zhi_yuan_shao', 'lu_zhi', 191, 9, 'ServeFaction', 'yuan_shao', 'ye',
  '袁绍领冀州后请卢植为军师。确切年月和治所缺载，游戏取 191 年秋邺城。'),
 ('review_070_lu_zhi_death', 'lu_zhi', 192, 12, 'Die', NULL, NULL,
  '《卢植传》记初平三年卒。卒月缺载，游戏取岁末。')
ON CONFLICT DO NOTHING;
