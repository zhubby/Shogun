CREATE TEMP TABLE wu_two_palaces_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    old_notes TEXT NOT NULL,
    biography TEXT NOT NULL,
    notes TEXT NOT NULL
);

INSERT INTO wu_two_palaces_review VALUES
 ('sun_he',
  '孙和字子孝，孙权与王夫人之子。孙登死后立为太子，因与鲁王孙霸争由内廷与朝臣卷入的储位斗争而被废，后封南阳王。孙峻掌政后逼其自尽。',
  '史料依据为《三国志》卷五十九，吴书十四　吴主五子传第十四。其子孙皓即位后追尊孙和。生年依史载享年折算。',
  '孙和字子孝，孙权与王夫人之子。少年从阚泽学习，242 年正月被立为太子，由阚泽、薛综辅导。鲁王孙霸受宠，起初两人同居一宫，分设宫府后，争储逐渐牵连朝臣。250 年孙和被废，迁居故鄣。252 年正月，他受封南阳王，居长沙。诸葛恪被杀后，孙峻夺其玺绶，徙往新都，又遣使赐死。其子孙皓即位后追尊他为文皇帝。',
  '224 年生据本传所载赤乌五年立太子时年十九推算。《吴主传》记废立在赤乌十三年秋，游戏以九月排期。被赐死在建兴二年诸葛恪被杀后，确切月份缺载。'),
 ('sun_ba',
  '孙霸字子威，孙权之子，封鲁王。孙和被立为太子后，两府争夺储位，引起朝臣分党。孙权最终废孙和、赐孙霸死。',
  '史料依据为《三国志》卷五十九，吴书十四　吴主五子传第十四。224年是据兄弟年龄推定，本传未明载生年。',
  '孙霸字子威，孙权之子、孙和之弟。242 年八月封鲁王，所受礼遇与太子相近。二人失和后，孙权限其往来，督军使者羊衜上疏请恢复两宫宾客往来。全寄、杨竺等依附孙霸，多次诋毁太子，争储牵连朝臣。250 年孙权废孙和，并赐孙霸死。孙霸有二子孙基、孙壹。',
  '本传未明载生年。游戏保留 224 年的推算值，史载孙霸为孙和之弟。《吴主传》记其八月受封，赤乌十三年秋被赐死，卒月按九月登记。'),
 ('zhu_ju',
  '朱据字子范，吴郡吴人，娶孙权之女孙鲁育，历任左将军、丞相。二宫之争时支持太子孙和，后来被贬，遭孙弘矫诏赐死。',
  '史料依据为《三国志》卷五十七，吴书十二　虞陆张骆陆吾朱传第十二。本传记年龄五十七，生年据卒年折算。',
  '朱据字子范，吴郡吴县人。黄武初年任五官郎中、侍御史，后领兵屯湖孰。229 年孙权迁都建业，朱据娶孙鲁育，任左将军，封云阳侯。典校吕壹曾因部曲钱款失窃指责朱据，后由典军吏刘助查明款项下落。246 年朱据迁骠骑将军，249 年领丞相。孙权拟废孙和时，他与屈晃等连续进谏，后被贬为新都郡丞，未到任即遭中书令孙弘矫诏赐死。',
  '194 年生据本传所载卒时年五十七推算。早年授职年月缺载，游戏取约 222 年，以江夏代表武昌。建业调任按《吴主传》所载迁都月份排期。'),
 ('ctk_5f20_4f11',
  '张休字叔嗣，张昭之子。曾以《汉书》教授吴太子孙登，也上疏劝孙权节制狩猎。孙权末年党争中，他遭流放，后被赐死，史载年四十一。',
  '史料依据为《三国志》卷五十二，吴书七　张顾诸葛步传第七。本传无绝对卒年，通常系于赤乌八年，归为推算。',
  '张休字叔嗣，彭城国人，张昭之子。早年为孙登僚友，用《汉书》讲授典故，后任右弼都尉。他曾上疏劝孙权节制狩猎。241 年他与顾承在芍陂迎击魏军，又在孙登去世后历任侍中、羽林都督和扬武将军。全琮父子指控张休、顾承与典军陈恂私通、虚报战功，张休与顾谭、顾承同被流放交州。孙弘又进谗言，孙权遂赐张休死，张休当时四十一岁。',
  '本传未载确切卒年，按约 245 年遇害及所载享年推算生年约 205 年。游戏以约 223 年江夏表示早年在武昌东宫任事，流放排期与顾谭、顾承一致。');

UPDATE officers AS officer
SET biography = review.biography,
    notes = CASE WHEN officer.notes = review.old_notes THEN review.notes ELSE officer.notes END
FROM wu_two_palaces_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('sun_he', '059', '《三国志》卷五十九，孙和传', '载孙和随阚泽学习、立为太子、被徙故鄣、封南阳王及赐死经过。'),
 ('sun_he', '047', '《三国志》卷四十七，吴主传', '赤乌五年正月立太子，赤乌十三年秋废黜，太元二年正月封南阳王、居长沙。'),
 ('sun_ba', '059', '《三国志》卷五十九，孙霸传', '载孙霸为孙和之弟、封鲁王、羊衜疏请恢复二宫礼遇及鲁王党人构陷太子。'),
 ('sun_ba', '047', '《三国志》卷四十七，吴主传', '赤乌五年八月封鲁王，赤乌十三年秋与废黜太子同段记载被赐死。'),
 ('zhu_ju', '057', '《三国志》卷五十七，朱据传', '本传载黄武初年的任事、尚公主、领兵与进谏，以及孙弘矫诏赐死。'),
 ('zhu_ju', '047', '《三国志》卷四十七，吴主传', '黄龙元年九月迁都建业，赤乌十二年四月以骠骑将军领丞相。'),
 ('ctk_5f20_4f11', '052', '《三国志》卷五十二，张昭传附张休事迹、顾谭传', '载张休从孙登游、上疏谏猎、参与芍陂之战、流放及被赐死。'),
 ('ctk_5f20_4f11', '059', '《三国志》卷五十九，孙登传', '孙登获立太子后，诸葛恪、张休、顾谭、陈表等入东宫。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_065', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('zhu_ju', 'role:general'), ('ctk_5f20_4f11', 'basis:history')
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('sun_he', 'sun_ba', 'Sibling', 'High', '孙霸为孙和之弟。', 'service_chronology_065'),
 ('sun_ba', 'sun_he', 'Sibling', 'High', '孙和为孙霸之兄。', 'service_chronology_065'),
 ('sun_he', 'sun_ba', 'Enemy', 'High', '太子和鲁王两宫争储。', 'service_chronology_065'),
 ('sun_ba', 'sun_he', 'Enemy', 'High', '太子和鲁王两宫争储。', 'service_chronology_065'),
 ('xue_zong', 'sun_he', 'RulerSubject', 'High', '孙和立为太子后，薛综任太子少傅。', 'service_chronology_065'),
 ('zhu_ju', 'sun_he', 'RulerSubject', 'High', '朱据多次上疏支持太子孙和。', 'service_chronology_065'),
 ('ctk_5f20_4f11', 'sun_deng', 'RulerSubject', 'High', '张休为孙登僚友，曾教授《汉书》。', 'service_chronology_065')
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET confidence = 'High', source = 'service_chronology_065'
WHERE relationship_kind = 'ParentChild' AND confidence = 'Medium'
  AND source = 'biography_review_024'
  AND notes = '张休是张昭次子，见《三国志·张昭传》。'
  AND (source_officer_id, target_officer_id) IN
      (('ctk_5f20_4f11', 'zhang_zhao'), ('zhang_zhao', 'ctk_5f20_4f11'));

UPDATE officer_life_events
SET notes = '赤乌五年正月，孙权立孙和为太子。同月编入建业名册。'
WHERE id = 'expansion_003_start_sun_he' AND event_kind = 'Appear'
  AND (event_year, event_month, faction_id, city_id) = (242, 1, 'sun_quan', 'jianye')
  AND notes = 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。';

UPDATE officer_life_events
SET event_month = 8, notes = '赤乌五年八月，孙霸受封鲁王，同月编入建业名册。'
WHERE id = 'expansion_003_start_sun_ba' AND event_kind = 'Appear'
  AND (event_year, event_month, faction_id, city_id) = (242, 1, 'sun_quan', 'jianye')
  AND notes = 'expansion_003 扩充人物初始登场事件；年代校订017：以成年或已知活动安排，部署为玩法近似。';

UPDATE officer_life_events
SET notes = '建兴二年，孙峻杀诸葛恪后夺孙和玺绶，徙新都，遣使赐死。具体月份缺载，按岁末登记。'
WHERE id = 'chronology_016_death_sun_he' AND event_kind = 'Die'
  AND (event_year, event_month) = (253, 12)
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

UPDATE officer_life_events
SET event_month = 9, notes = '《吴主传》将孙霸赐死记于赤乌十三年秋，游戏以九月登记。'
WHERE id = 'chronology_017_death_sun_ba' AND event_kind = 'Die'
  AND (event_year, event_month) = (250, 12)
  AND notes = '资料卒年；年内月份为十二月的游戏约定。';

UPDATE officer_life_events
SET event_year = 222, city_id = 'jiangxia',
    notes = '朱据于黄武初年任五官郎中，游戏取约 222 年，以江夏代表武昌。'
WHERE id = 'expansion_003_start_zhu_ju' AND event_kind = 'Appear'
  AND (event_year, event_month, faction_id, city_id) = (190, 1, 'sun_quan', 'jianye')
  AND notes = 'expansion_003 扩充人物初始登场事件';

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad200', 'ad208', 'ad220') AND officer_id = 'zhu_ju'
  AND faction_id = 'sun_quan' AND source_city_id = 'jianye' AND city_id = 'wu';

UPDATE officer_life_events
SET faction_id = 'sun_quan', city_id = 'jiangxia',
    notes = '张休在孙登东宫任事，具体授职年月缺载，游戏取约 223 年，以江夏代表武昌。'
WHERE id = 'ctk_start_ctk_5f20_4f11' AND event_kind = 'Appear'
  AND (event_year, event_month) = (223, 1) AND faction_id IS NULL AND city_id IS NULL
  AND notes = 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件';

UPDATE officer_life_events
SET event_year = 245, notes = '张休与顾谭、顾承同被流放后赐死，按约 245 年末登记。'
WHERE id = 'chronology_016_death_ctk_5f20_4f11' AND event_kind = 'Die'
  AND (event_year, event_month) = (254, 12)
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_065_sun_he_deposed', 'sun_he', 250, 9, 'BecomeUnavailable', NULL, NULL,
  '赤乌十三年秋，废太子孙和，迁居故鄣。游戏取九月暂离名册。'),
 ('review_065_sun_he_changsha', 'sun_he', 252, 1, 'ServeFaction', 'sun_quan', 'changsha',
  '太元二年正月，孙和受封南阳王，居长沙。游戏同月恢复任事。'),
 ('review_065_sun_he_exiled', 'sun_he', 253, 12, 'BecomeUnavailable', NULL, NULL,
  '建兴二年孙峻夺孙和玺绶，徙往新都，具体月份缺载，游戏取岁末离场。'),
 ('review_065_zhu_ju_jianye', 'zhu_ju', 229, 9, 'MoveToCity', 'sun_quan', 'jianye',
  '黄龙元年迁都后，孙权召朱据尚公主、拜左将军，游戏按九月迁都排期。'),
 ('review_065_zhu_ju_demoted', 'zhu_ju', 250, 9, 'BecomeUnavailable', NULL, NULL,
  '二宫之争中因进谏被贬为新都郡丞，未到任。游戏按废太子阶段离场。'),
 ('review_065_zhu_ju_death', 'zhu_ju', 250, 12, 'Die', NULL, NULL,
  '被贬后遭孙弘矫诏赐死，确切月日缺载，游戏按岁末登记。'),
 ('review_065_zhang_xiu_jianye', 'ctk_5f20_4f11', 241, 6, 'MoveToCity', 'sun_quan', 'jianye',
  '孙登于赤乌四年五月卒，张休后任侍中，游戏取次月移驻建业。'),
 ('review_065_zhang_xiu_exiled', 'ctk_5f20_4f11', 245, 12, 'BecomeUnavailable', NULL, NULL,
  '张休与顾谭、顾承同被流放交州，游戏取约 245 年末。')
ON CONFLICT DO NOTHING;

DROP TABLE wu_two_palaces_review;
