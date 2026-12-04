CREATE TEMP TABLE late_wu_ruler_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    old_notes TEXT NOT NULL,
    biography TEXT NOT NULL,
    notes TEXT NOT NULL,
    source_title TEXT NOT NULL,
    old_appearance_year INTEGER NOT NULL,
    appearance_year INTEGER NOT NULL,
    appearance_month INTEGER NOT NULL,
    appearance_notes TEXT NOT NULL
);

INSERT INTO late_wu_ruler_review VALUES
 ('sun_liang',
  '孙亮字子明，孙权与潘夫人之子，幼年继位。诸葛恪、孙峻、孙綝先后掌权；他与全氏等谋除孙綝未成，被废为会稽王。孙休朝迁封候官侯，途中身亡。',
  '史料依据为《三国志》卷四十八，吴书三　三嗣主传第三。本传作自杀，又记有被鸩杀之异说。',
  '孙亮字子明，是孙权与潘夫人的儿子。250 年孙和被废后，孙亮被立为太子。252 年孙权去世，孙亮继位，诸葛恪、滕胤受命辅政，后来孙峻、孙綝相继执政。257 年孙亮临朝亲政，次年与全尚、刘丞等谋诛孙綝，事泄后被废为会稽王。260 年孙亮被贬为候官侯，赴封地途中去世。',
  '本传记 258 年被废时年十六，按虚岁折算约生于 243 年。游戏保留原估值 244 年。其死事见《孙休传》永安三年秋，正文记自杀，裴注引《吴录》记另有被鸩杀之说。',
  '《三国志》卷四十八，孙亮传',
  262, 252, 4, '太元二年四月，孙权去世，孙亮即位。游戏同月将其编入建业名册。'),
 ('sun_xiu',
  '孙休字子烈，孙权之子，早年封琅邪王。孙亮被废后由孙綝迎立，随后与张布、丁奉等除掉孙綝。在位时设学置官，死后吴臣另迎孙皓。',
  '史料依据为《三国志》卷四十八，吴书三　三嗣主传第三。《吴主五子传》可参其宗室家系。',
  '孙休字子烈，是孙权第六子。252 年封琅邪王，初居虎林，后来先后移居丹杨、会稽。258 年孙亮被废，孙綝迎孙休即位。同年十二月，孙休与张布、丁奉等合谋诛杀孙綝。孙休在位时下诏设置学官与五经博士，考课求学的吏员和将吏子弟。264 年孙休病逝，谥景皇帝。其太子孙𩅦没有继位，濮阳兴与张布迎立孙皓。',
  '235 年生据本传永安七年七月卒、年三十推算。病中托孤事见裴注引《江表传》。',
  '《三国志》卷四十八，孙休传',
  253, 258, 10, '永安元年十月，群臣在永昌亭上玺符，孙休当日御正殿。游戏同月将其编入建业名册。'),
 ('sun_hao',
  '孙皓字元宗，一名彭祖，孙和之子。孙休去世后被拥立，初施赈恤，后来屡用严刑，朝局起伏。280年晋军进入建业，他出城投降，迁洛阳后封归命侯。',
  '史料依据为《三国志》卷四十八，吴书三　三嗣主传第三。入晋后的卒年见《晋书·武帝纪》。',
  '孙皓字元宗，一名彭祖，亦字皓宗，是孙权之孙、孙和之子。孙休在位时封他为乌程侯。264 年孙休去世，濮阳兴、张布等拥立孙皓。甫即位时曾开仓赈济，旋即诛杀濮阳兴和张布，此后屡用严刑。265 年迁都武昌，次年还都建业。280 年晋军攻至石头城，孙皓向王濬投降，后来在洛阳受封归命侯，最终卒于洛阳。',
  '本传记 264 年即位时年二十三，按虚岁推得约 242 年。游戏采用裴注引《吴录》卒时年四十二所推算的约 243 年。卒年据本传采用太康五年，即 284 年。裴注引《吴录》记太康四年十二月，跨入公历 284 年。初立赈恤见裴注引《江表传》。',
  '《三国志》卷四十八，孙皓传',
  261, 264, 7, '永安七年七月孙休卒后，群臣迎立孙皓，八月已见改元元兴后的封拜。游戏于七月将孙皓编入建业名册。');

UPDATE officers AS officer
SET biography = review.biography,
    notes = CASE WHEN officer.notes = review.old_notes THEN review.notes ELSE officer.notes END
FROM late_wu_ruler_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_057', review.source_title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/048.htm',
       'High', review.notes
FROM late_wu_ruler_review AS review
JOIN officers AS officer ON officer.id = review.officer_id
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
VALUES ('sun_hao', 'service_chronology_057', '《晋书》卷三，武帝纪',
        'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html',
        'High', '太康元年三月王濬受降，五月封孙皓为归命侯。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id)
SELECT officer_id, 'role:emperor' FROM late_wu_ruler_review
WHERE TRUE
UNION ALL
SELECT officer_id, 'role:ruler' FROM late_wu_ruler_review
WHERE TRUE
ON CONFLICT DO NOTHING;

DELETE FROM officer_tags
WHERE officer_id IN (SELECT officer_id FROM late_wu_ruler_review)
  AND tag_id = 'role:official';

DELETE FROM officer_relationships
WHERE target_officer_id = 'sun_quan' AND relationship_kind = 'RulerSubject'
  AND source = 'manual_curated'
  AND (source_officer_id, notes) IN (
      ('sun_liang', '孙亮为孙权幼子、吴少帝，受权臣辅政，后被废为会稽王。'),
      ('sun_xiu', '孙休为吴景帝，诛杀孙綝后亲政，重用濮阳兴、张布等人。'),
      ('sun_hao', '孙皓为孙吴末代皇帝，暴虐失政，最终向西晋投降。')
  );

UPDATE officer_life_events AS event
SET event_year = review.appearance_year, event_month = review.appearance_month,
    notes = review.appearance_notes
FROM late_wu_ruler_review AS review
WHERE event.id = 'expansion_003_start_' || review.officer_id
  AND (event.event_year, event.event_month) = (review.old_appearance_year, 1)
  AND event.event_kind = 'Appear' AND event.faction_id = 'sun_quan' AND event.city_id = 'jianye'
  AND event.notes = 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。';

WITH revised_deaths(id, year, month, notes) AS (VALUES
 ('chronology_016_death_sun_liang', 260, 9, '《孙休传》列于永安三年秋，具体月份缺载，游戏以九月登记。'),
 ('chronology_016_death_sun_xiu', 264, 7, '《孙休传》载永安七年七月癸未卒。'),
 ('chronology_016_death_sun_hao', 284, 12, '本传记太康五年卒，具体月份缺载，游戏以岁末登记。裴注引《吴录》另记太康四年十二月。')
)
UPDATE officer_life_events AS event
SET event_month = revised_deaths.month, notes = revised_deaths.notes
FROM revised_deaths
WHERE event.id = revised_deaths.id AND event.event_kind = 'Die'
  AND (event.event_year, event.event_month) = (revised_deaths.year, 12)
  AND event.notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_057_sun_hao_wuchang', 'sun_hao', 265, 9, 'MoveToCity', 'sun_quan', 'jiangxia',
  '甘露元年九月，孙皓从步阐之议迁都武昌。地图以江夏代表武昌。'),
 ('review_057_sun_hao_jianye', 'sun_hao', 266, 12, 'MoveToCity', 'sun_quan', 'jianye',
  '宝鼎元年十二月，孙皓自武昌还都建业。')
ON CONFLICT DO NOTHING;

DROP TABLE late_wu_ruler_review;
