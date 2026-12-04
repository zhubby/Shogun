WITH profiles(id, previous_biography, previous_notes, biography, notes) AS (VALUES
 ('cao_cao',
  '曹操字孟德，沛国谯人。起兵讨董卓，后迎汉献帝至许，在官渡击败袁绍，并平定河北。南征至赤壁受挫，随后经营关中与北方。先后受封魏公、魏王，死后由曹丕追尊为魏武帝。其屯田措施另见《任峻传》。',
  '史料依据为《三国志》卷一，魏书一　武帝纪第一。155年为据史书记载年龄推算。魏九品官人法另见《陈群传》。',
  '曹操字孟德，沛国谯县人。年二十举孝廉，任洛阳北部尉，黄巾起事时任骑都尉，随后任济南相。189 年冬，他在陈留己吾募兵讨董卓。192 年领兖州，收降青州黄巾。196 年迎汉献帝迁都许，采纳枣祗、韩浩等人的屯田建议，命任峻掌屯田。200 年在官渡击败袁绍，后来攻下邺城、北征乌桓。208 年任汉丞相，南征在赤壁失利。此后用兵关中、汉中，213 年封魏公，216 年进爵魏王。220 年正月卒于洛阳，曹丕称帝后追尊他为武皇帝。',
  '155 年据《武帝纪》所载卒年与享年六十六折算。举孝廉的确切年月缺载，游戏依虚岁约取 174 年初，以洛阳代表早期任职。地图以陈留代表己吾、许昌代表当时的许县。履历月份沿用史书月序。'),
 ('cao_pi',
  '曹丕字子桓，曹操与卞氏之子。建安末为魏王太子，220年承袭魏王，受汉献帝禅让称帝。他在位时沿用陈群所议九品官人法，著有《典论》，并以诗赋见称。',
  '史料依据为《三国志》卷二，魏书二　文帝纪第二。籍贯与字见《文帝纪》。',
  '曹丕字子桓，沛国谯县人，是曹操与卞氏所生的长子。204 年曹操攻下邺城后，他在邺纳甄氏。211 年任五官中郎将、副丞相，217 年立为魏太子。220 年接任汉丞相、魏王，随后受汉献帝禅让，在繁阳称帝，改元黄初，年底到洛阳。陈群在他为魏王期间提出九品官人法。曹丕著有《典论》，品评建安文人，也留下多篇诗赋。称帝后数次对孙吴用兵。226 年五月在洛阳病重，命曹真、陈群、曹休、司马懿辅佐继位的曹叡，同月去世。',
  '《文帝纪》明载中平四年冬生于谯。游戏以 204 年八月邺城陷落为登场时间，甄氏入府的具体日期缺载。220 年剧本以曹丕继承魏王后的局势开局，洛阳的调任事件按《文帝纪》十二月记载安排。'),
 ('liu_bei',
  '刘备字玄德，涿郡涿人，曾向卢植求学。黄巾起事后从军，先后经营徐州、荆州，赤壁时与孙权联合，随后取得益州、汉中。221年称帝，夷陵失利后退至永安，临终托付诸葛亮和李严辅佐刘禅。',
  '史料依据为《三国志》卷三十二，蜀书二　先主传第二。本传自述出自中山靖王刘胜一系，具体族谱缺少连续文献。',
  '刘备字玄德，涿郡涿县人。少年与公孙瓒同从卢植受学。黄巾起事后从邹靖出战，因功任安喜县尉，后因鞭打督邮弃官。投公孙瓒后领平原相，陶谦死后领徐州。吕布夺下邳，刘备辗转依曹操、袁绍和刘表，曾屯新野。208 年在当阳战败，退至夏口，遣诸葛亮结好孙权，随后与孙权联军在赤壁击退曹操。214 年围成都，刘璋投降。刘备夺取汉中后于 219 年称汉中王，221 年在成都称帝。222 年兵败夷陵，退保永安，与孙权通好。病重时托诸葛亮与李严辅佐刘禅，223 年四月卒于永安宫。',
  '161 年据《先主传》所载卒年与享年六十三折算。本传称出自中山靖王刘胜一支，裴注所引《典略》另说出自临邑侯，世系缺乏连续记载。180 年剧本按成年估计在故乡涿县登场。平原相任年缺载，190 年剧本将此段履历提前用于开局，200 年剧本也以平原为初始指挥驻地。游戏以江夏代表夏口，以永安代表鱼复改名后的驻地。')
)
UPDATE officers
SET biography = profiles.biography, notes = profiles.notes
FROM profiles
WHERE officers.id = profiles.id
  AND officers.biography = profiles.previous_biography
  AND officers.notes = profiles.previous_notes;

UPDATE officers SET birth_year_estimated = 0
WHERE id = 'cao_pi' AND birth_year = 187 AND birth_year_estimated = 1;

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('cao_cao', '001.htm', '《三国志》卷一，武帝纪', '载举孝廉、洛阳北部尉、起兵、迎帝迁许、官渡与河北战事、封魏公及魏王、建安二十五年正月卒于洛阳。'),
 ('cao_cao', '016.htm', '《三国志》卷十六，任峻传', '载枣祗建议设屯田、任峻出任典农中郎将，以及官渡军资转运。'),
 ('cao_cao', '002.htm', '《三国志》卷二，文帝纪', '载曹丕承袭魏王、受禅后追尊曹操为武皇帝。'),
 ('cao_pi', '002.htm', '《三国志》卷二，文帝纪', '明载中平四年冬生于谯，建安十六年任五官中郎将及副丞相，后继魏王并受禅。黄初七年五月卒。'),
 ('cao_pi', '005.htm', '《三国志》卷五，文昭甄皇后传', '载曹丕于邺纳甄氏及其子女。'),
 ('cao_pi', '021.htm', '《三国志》卷二十一，王粲传', '载曹丕写信评论文人，裴注引《典论》述及建安诸子。'),
 ('cao_pi', '022.htm', '《三国志》卷二十二，陈群传', '载曹丕即魏王位后封陈群为昌武亭侯，九品官人法由陈群提出。'),
 ('liu_bei', '032.htm', '《三国志》卷三十二，先主传', '载里籍与不同世系说法、早年受学与起兵、徐州及荆州经历、入蜀取汉中、成都即位和章武三年四月卒于永安宫。'),
 ('liu_bei', '054.htm', '《三国志》卷五十四，周瑜传及鲁肃传', '载鲁肃在当阳与刘备相会、刘备遣诸葛亮出使，以及孙刘联合迎战曹操。'),
 ('liu_bei', '040.htm', '《三国志》卷四十，李严传', '载李严和诸葛亮同受刘备遗诏，李严留镇永安。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_085', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter,
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('cao_cao', 'affiliation:cao_wei'), ('cao_pi', 'affiliation:cao_wei'),
       ('cao_pi', 'role:emperor'), ('cao_pi', 'role:poet'),
       ('liu_bei', 'affiliation:shu_han'), ('liu_bei', 'role:emperor')
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('cao_cao', 'han_xian_di', 'RulerSubject', 'High', '建安元年，曹操迎汉献帝迁都许，后受汉廷封为魏公、魏王。', 'service_chronology_085'),
 ('chen_qun', 'cao_pi', 'RulerSubject', 'High', '曹丕任魏王时任陈群为尚书，九品官人法由陈群提出。', 'service_chronology_085'),
 ('liu_bei', 'gongsun_zan', 'RulerSubject', 'High', '两人曾同从卢植受学，刘备投公孙瓒后受其举荐为别部司马。', 'service_chronology_085')
ON CONFLICT DO NOTHING;

WITH entries(id, faction, previous_year, previous_city, year, month, city, notes) AS (VALUES
 ('cao_cao', 'cao_cao', 173, 'xuchang', 174, 1, 'luoyang', '《武帝纪》记年二十举孝廉，除洛阳北部尉。游戏约取 174 年在洛阳登场，确切任官年月缺载。'),
 ('cao_pi', 'cao_cao', 205, 'xuchang', 204, 8, 'ye', '《文昭甄皇后传》记曹丕在邺纳甄氏，游戏取《武帝纪》载曹操克邺之月。'),
 ('liu_bei', 'liu_bei', 179, 'pingyuan', 179, 1, 'zhuo', '游戏取满十八岁的年份在故乡涿县登场。《先主传》载少年从卢植受学，参与黄巾之战的任官日期未详。')
)
UPDATE officer_life_events
SET event_year = entries.year, event_month = entries.month,
    city_id = entries.city, notes = entries.notes
FROM entries
WHERE officer_life_events.id = 'start_' || entries.id
  AND officer_life_events.officer_id = entries.id
  AND (event_year, event_month, event_kind, faction_id, city_id, officer_life_events.notes) =
      (entries.previous_year, 1, 'Appear', entries.faction, entries.previous_city, '根据第一版历史目录生成的初始登场事件')
  AND loyalty IS NULL AND requires_defeated_faction_id IS NULL;

WITH deaths(officer_id, year, month, notes) AS (VALUES
 ('cao_cao', 220, 1, '《武帝纪》载建安二十五年正月曹操卒于洛阳。'),
 ('cao_pi', 226, 5, '《文帝纪》载黄初七年五月曹丕卒于洛阳嘉福殿。'),
 ('liu_bei', 223, 4, '《先主传》载章武三年四月刘备卒于永安宫。')
)
UPDATE officer_life_events
SET event_month = deaths.month, notes = deaths.notes
FROM deaths
WHERE officer_life_events.id = 'death_' || deaths.officer_id
  AND officer_life_events.officer_id = deaths.officer_id
  AND (event_year, event_month, event_kind, officer_life_events.notes) =
      (deaths.year, 12, 'Die', '根据人物死亡年生成的离场事件')
  AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL
  AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_085_cao_cao_chenliu', 'cao_cao', 189, 12, 'MoveToCity', 'cao_cao', 'chenliu',
  '《武帝纪》载中平六年十二月曹操在己吾起兵，游戏地图以陈留代表。'),
 ('review_085_cao_cao_xuchang', 'cao_cao', 196, 9, 'MoveToCity', 'cao_cao', 'xuchang',
  '《武帝纪》载建安元年九月汉献帝自洛阳东迁，曹操任大将军，游戏以许昌表示许县。'),
 ('review_085_cao_cao_ye', 'cao_cao', 204, 8, 'MoveToCity', 'cao_cao', 'ye',
  '《武帝纪》载建安九年八月曹操取邺。建安十三年正月，他还邺训练舟师。'),
 ('review_085_cao_pi_luoyang', 'cao_pi', 220, 12, 'MoveToCity', 'cao_cao', 'luoyang',
  '《文帝纪》载黄初元年十二月开始经营洛阳宫，曹丕当月到洛阳。'),
 ('review_085_liu_bei_pingyuan', 'liu_bei', 190, 1, 'MoveToCity', 'liu_bei', 'pingyuan',
  '《先主传》记刘备先后任平原令、平原相，任年缺载。190 年剧本将这段履历用作开局部署。'),
 ('review_085_liu_bei_jiangxia', 'liu_bei', 208, 9, 'MoveToCity', 'liu_bei', 'jiangxia',
  '《先主传》载刘备与刘琦合兵到夏口，游戏以江夏代表夏口，并取建安十三年秋曹操进兵荆州时段。'),
 ('review_085_liu_bei_chengdu', 'liu_bei', 214, 6, 'MoveToCity', 'liu_bei', 'chengdu',
  '《先主传》载建安十九年夏雒城陷落，继而刘备攻下成都，游戏取当年六月。'),
 ('review_085_liu_bei_yongan', 'liu_bei', 222, 6, 'MoveToCity', 'liu_bei', 'yongan',
  '《先主传》载章武二年六月夷陵失利，刘备退至鱼复，并将鱼复改名永安。')
ON CONFLICT DO NOTHING;
