UPDATE officers
SET biography = '诸葛恪字元逊，琅邪阳都人，诸葛瑾长子。早年与顾谭、张休等侍奉吴太子孙登，从中庶子转任左辅都尉。任丹阳太守时，他出兵控制山中通道，使山民出山，并从中征募兵员。后来屯驻皖、柴桑，陆逊去世后接掌武昌的荆州军务。孙权临终托孤，孙亮即位后由诸葛恪辅政。252 年，他在东兴击退魏军。次年围合肥新城，吴军因疫病撤围。回建业后，孙峻在宫中设宴将他杀害。',
    notes = '203 年生据《吴录》所载卒龄推算。游戏取孙登立为王太子的 221 年安排其入局，以江夏代表武昌，以庐江代表皖口，以豫章代表柴桑。确切任事月份缺载处采用游戏排期。'
WHERE id = 'zhuge_ke'
  AND biography = '诸葛恪字元逊，诸葛瑾长子，早年为孙登僚属，后领兵治理丹杨山地。孙权死后辅佐孙亮，东兴击退魏军，次年围合肥新城失利，被孙峻设谋杀害。'
  AND notes = '史料依据为《三国志》卷六十四，吴书十九　诸葛滕二孙濮阳传第十九。出生据传载年龄折算。';

UPDATE officers
SET leadership = 79, strength = 55, intelligence = 88, politics = 82, charm = 66
WHERE id = 'zhuge_ke'
  AND (leadership, strength, intelligence, politics, charm) = (48, 32, 72, 76, 68);

INSERT INTO officers (
    id, name, courtesy_name, native_place, birth_year, birth_year_estimated, death_year, gender,
    leadership, strength, intelligence, politics, charm, confidence, biography, notes
) VALUES
 ('sun_jun', '孙峻', '子远', '吴郡富春', 219, 1, 256, 'Male', 66, 76, 69, 61, 45, 'High',
  '孙峻字子远，孙静曾孙，孙恭之子。少习弓马，孙权末年任武卫都尉、侍中。孙权临终时，他受命辅佐孙亮，领武卫将军。253 年，他在宫中设宴杀诸葛恪，进任丞相、大将军。255 年，他率吕据、留赞等往寿春，接纳魏将文钦。次年又遣文钦、吕据等出兵淮泗，自己在建业病逝，将军政交给堂弟孙綝。',
  '本传与《孙亮传》载其于 256 年九月卒，时年三十八，219 年生据此推算。籍贯沿用孙氏本贯。早年任武卫都尉的确切年月缺载，游戏从孙权托孤时安排他在建业登场。能力数值为游戏设定。'),
 ('sun_chen', '孙綝', '子通', '吴郡富春', 231, 1, 258, 'Male', 65, 65, 67, 62, 39, 'High',
  '孙綝字子通，孙绰之子，与孙峻为同祖兄弟。早年为偏将军，256 年孙峻去世后接掌军政，先后逼死吕据、杀滕胤。次年吴军援救寿春，孙綝出屯镬里，救援失利，又杀领军的朱异。258 年孙亮谋除孙綝，事泄后被废。孙綝迎立孙休，进为丞相。同年十二月，孙休与张布、丁奉等在腊会中将孙綝诛杀。',
  '《孙綝传》载永安元年十二月死时年二十八，231 年生据此推算。籍贯沿用孙氏本贯。偏将军授任年月缺载，游戏从他接掌军政时安排他在建业登场。能力数值为游戏设定。'),
 ('teng_yin', '滕胤', '承嗣', '北海剧县', NULL, 0, 256, 'Male', 60, 41, 79, 88, 79, 'High',
  '滕胤字承嗣，北海剧县人。孙权为吴王时追念滕氏旧功，封他为都亭侯。滕胤历任丹阳、吴郡、会稽太守。251 年孙权病重，滕胤由会稽入朝为太常，受诏辅佐孙亮。诸葛恪打算再伐魏时，他劝先让军民休养。诸葛恪出征后，滕胤留掌建业事务。孙峻执政时，滕胤仍在朝中任事。256 年孙綝接掌军政，任命他出镇武昌。滕胤留在建业与吕据谋废孙綝，吕据未及赶到，他便兵败被杀。',
  '《滕胤传》载年三十起家任丹阳太守，生年缺载。游戏约取孙权称吴王时在武昌登场，以江夏代表武昌。《孙亮传》载他于 256 年十月遇害。能力数值为游戏设定。')
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('zhuge_ke', 'role:general'),
 ('sun_jun', 'role:general'), ('sun_jun', 'basis:history'), ('sun_jun', 'affiliation:eastern_wu'),
 ('sun_chen', 'role:general'), ('sun_chen', 'basis:history'), ('sun_chen', 'affiliation:eastern_wu'),
 ('teng_yin', 'role:administrator'), ('teng_yin', 'basis:history'), ('teng_yin', 'affiliation:eastern_wu')
ON CONFLICT DO NOTHING;

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('zhuge_ke', '064', '《三国志》卷六十四，诸葛恪传', '本传载太子僚属、任丹阳太守、领荆州事、托孤辅政与东兴之战。裴注引《吴录》载卒年五十一。'),
 ('zhuge_ke', '047', '《三国志》卷四十七，吴主传', '孙权在鄂建都并改名武昌，后立孙登为王太子。赤乌六年，诸葛恪自皖徙柴桑。'),
 ('zhuge_ke', '048', '《三国志》卷四十八，孙亮传', '太元元年冬征为太子太傅，建兴元年十二月破魏军于东兴，次年十月被孙峻所杀。'),
 ('sun_jun', '064', '《三国志》卷六十四，孙峻传', '本传载孙静、孙暠、孙恭至孙峻的家系，以及受诏辅政、讨淮南与病卒经过。'),
 ('sun_jun', '048', '《三国志》卷四十八，孙亮传', '建兴二年十月杀诸葛恪，太平元年九月卒。'),
 ('sun_chen', '064', '《三国志》卷六十四，孙綝传', '本传载孙綝接掌军政、援救寿春、废孙亮以及孙休在腊会中诛杀孙綝。'),
 ('sun_chen', '048', '《三国志》卷四十八，孙亮传、孙休传', '太平元年九月接任，太平二年九月自镬里还建业，永安元年十二月遇害。'),
 ('teng_yin', '064', '《三国志》卷六十四，滕胤传', '本传载封都亭侯，历任丹阳、吴郡与会稽太守，太元元年入朝为太常，辅政及遇害经过。'),
 ('teng_yin', '048', '《三国志》卷四十八，孙亮传', '太元元年冬征为太常，太平元年十月遇害。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_058', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
    (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('zhuge_ke', 'sun_deng', 'RulerSubject', 'High', '诸葛恪早年任中庶子、左辅都尉，侍奉太子孙登。', 'service_chronology_058'),
 ('zhuge_ke', 'sun_liang', 'RulerSubject', 'High', '孙亮继位后，诸葛恪以太傅辅政。', 'service_chronology_058'),
 ('sun_jun', 'sun_quan', 'RulerSubject', 'High', '孙权晚年任孙峻为侍中，临终时命他参与辅政。', 'service_chronology_058'),
 ('sun_jun', 'sun_liang', 'RulerSubject', 'High', '孙亮朝，孙峻领武卫将军，随后任丞相、大将军。', 'service_chronology_058'),
 ('sun_chen', 'sun_liang', 'RulerSubject', 'High', '孙亮朝，孙綝继孙峻掌军政。', 'service_chronology_058'),
 ('sun_chen', 'sun_xiu', 'RulerSubject', 'High', '孙休即位后，以孙綝为丞相、荆州牧。', 'service_chronology_058'),
 ('teng_yin', 'sun_quan', 'RulerSubject', 'High', '孙权征滕胤入朝任太常，令其参与辅政。', 'service_chronology_058'),
 ('teng_yin', 'sun_liang', 'RulerSubject', 'High', '孙亮继位后，滕胤加卫将军，领尚书事。', 'service_chronology_058')
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET event_month = 8, city_id = 'jiangxia',
    notes = '孙登于 221 年立为王太子，诸葛恪早年入其幕府。授官月份缺载，游戏取八月，以江夏代表武昌。'
WHERE id = 'expansion_003_start_zhuge_ke'
  AND (event_year, event_month) = (221, 1)
  AND event_kind = 'Appear' AND faction_id = 'sun_quan' AND city_id = 'jianye'
  AND notes = 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。';

UPDATE officer_life_events
SET event_month = 10, notes = '建兴二年十月，诸葛恪在建业被杀。'
WHERE id = 'chronology_016_death_zhuge_ke'
  AND (event_year, event_month) = (253, 12) AND event_kind = 'Die'
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
VALUES
 ('review_058_zhuge_ke_danyang', 'zhuge_ke', 234, 2, 'MoveToCity', 'sun_quan', 'danyang', NULL,
  '任丹阳太守、抚越将军，搜括山民、征募兵员。任官年月依传载年龄估算，二月为游戏排期。'),
 ('review_058_zhuge_ke_lujiang', 'zhuge_ke', 237, 12, 'MoveToCity', 'sun_quan', 'lujiang', NULL,
  '任威北将军后，请率部屯田于庐江、皖口。游戏以庐江代表皖口，年月为近似。'),
 ('review_058_zhuge_ke_yuzhang', 'zhuge_ke', 243, 12, 'MoveToCity', 'sun_quan', 'yuzhang', NULL,
  '赤乌六年，魏军入舒，诸葛恪从皖徙柴桑。以豫章代表柴桑，月份为游戏排期。'),
 ('review_058_zhuge_ke_wuchang', 'zhuge_ke', 245, 3, 'MoveToCity', 'sun_quan', 'jiangxia', NULL,
  '陆逊卒后，诸葛恪驻武昌，代领荆州军务。以江夏代表武昌，月份为游戏排期。'),
 ('review_058_zhuge_ke_taifu', 'zhuge_ke', 251, 10, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '太元元年冬召为太子太傅，游戏取十月回建业。'),
 ('review_058_sun_jun_appear', 'sun_jun', 252, 4, 'Appear', 'sun_quan', 'jianye', 76,
  '太元二年四月，孙权临终托孤，孙峻由侍中领武卫将军。'),
 ('review_058_sun_jun_death', 'sun_jun', 256, 9, 'Die', NULL, NULL, NULL,
  '太平元年九月病卒。'),
 ('review_058_sun_chen_appear', 'sun_chen', 256, 9, 'Appear', 'sun_quan', 'jianye', 76,
  '太平元年九月，孙綝接替病卒的孙峻掌军政。'),
 ('review_058_sun_chen_death', 'sun_chen', 258, 12, 'Die', NULL, NULL, NULL,
  '永安元年十二月，孙休在建业腊会中处死孙綝。'),
 ('review_058_teng_yin_appear', 'teng_yin', 221, 8, 'Appear', 'sun_quan', 'jiangxia', 82,
  '本传载孙权为吴王时封滕胤为都亭侯。封侯确切年月缺载，游戏取约 221 年八月，以江夏代表武昌。'),
 ('review_058_teng_yin_danyang', 'teng_yin', 234, 3, 'MoveToCity', 'sun_quan', 'danyang', NULL,
  '年三十起家任丹阳太守，具体年月缺载，游戏取约 234 年。'),
 ('review_058_teng_yin_jianye', 'teng_yin', 251, 10, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '太元元年冬，滕胤由会稽入朝为太常，游戏取十月赴建业。'),
 ('review_058_teng_yin_death', 'teng_yin', 256, 10, 'Die', NULL, NULL, NULL,
  '太平元年十月，滕胤兵败，被孙綝一方杀害。')
ON CONFLICT DO NOTHING;
