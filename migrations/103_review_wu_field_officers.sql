WITH profiles(id, old_biography, biography, notes) AS (VALUES
 ('lv_fan',
  '吕范字子衡，汝南细阳人。早年领客从孙策，随军渡江，后受孙权重用，领扬州牧、守洞口等地。晚年拜大司马，印绶尚未授下便病卒。',
  '吕范字子衡，汝南细阳人，少时任县吏。避乱到寿春后，带着百余宾客归附孙策。渡江后，他随孙策攻取湖熟、秣陵等地，先后领湖熟相、宛陵令，后任都督整顿军纪。孙权接掌江东后，吕范参与赤壁之战，领彭泽太守。219 年，孙权攻关羽时命他留守建业。222 年，吕范督徐盛、全琮、孙韶等抵御曹休于洞口，后任扬州牧。228 年，他迁任大司马，印绶尚未颁下便病逝。',
  '生年缺载。180 年吴郡是剧本驻地，200 年建业代表吕范随孙策在江东任事。220 年开局按留守建业安排。卒月采用《吴主传》八月条下的记法。'),
 ('lv_ju',
  '吕据字世议，吕范之子。随孙吴诸军征战，东兴之战有功。孙綝执政时，吕据与滕胤等谋阻止他掌权，失败后自杀。',
  '吕据字世议，汝南细阳人，是吕范次子。他凭父亲的官职入仕为郎，吕范病重时任副军校尉，协助统兵。继领部曲后，吕据曾随潘濬讨五溪，又与朱异参与攻樊城。孙亮即位后，他任右将军，参加东兴之战。255 年随孙峻出兵淮南，在高亭击破魏将曹珍。256 年，孙峻去世，孙綝接掌军政。吕据闻讯引军而返，意图阻止孙綝掌权。孙綝发兵追捕，吕据拒绝降魏，自杀。',
  '生年及初任郎官的年月缺载。游戏以 228 年吕范去世前后登记登场，建业为剧本驻地。《吕据传》载自杀，卒月取《孙亮传》记其在新州被擒的月份。'),
 ('bu_zhi',
  '步骘字子山，临淮淮阴人。任交州刺史时，他率军南下，并与士燮等建立统辖关系。后来驻西陵、都督荆州军务，继陆逊为吴丞相。',
  '步骘字子山，临淮淮阴人，避乱江东时曾与卫旌种瓜自给。孙权任讨虏将军后，任命步骘为主记。210 年，步骘领鄱阳太守，同年改任交州刺史。他到交州后诛杀苍梧太守吴巨，士燮兄弟遂听命于孙权。220 年，吕岱接任交州，步骘领兵出长沙，后驻益阳。229 年，步骘受命都督西陵，接替陆逊防守吴蜀边境，曾应孙登之询举荐荆州人才。246 年九月拜丞相，次年五月去世。',
  '生年缺载。200 年为进入孙权幕府的剧本排期。南下阶段以苍梧代表交州任所，西陵在地图上以江陵表示。《吴主传》记卒于赤乌十年五月，《步骘传》作十一年，游戏采用《吴主传》。'),
 ('bu_xie',
  '步协是步骘之子。步骘死后，步协继承临湘侯爵，接领部曲，官至抚军将军。蜀亡后吴军进攻永安时，他曾率军攻罗宪。',
  '步协是步骘之子。步骘去世后，步协袭临湘侯，继领其部，任抚军将军。蜀汉灭亡后，孙吴想取得巴东。264 年二月，步协与陆抗、留平、盛曼等围攻罗宪据守的永安。魏将胡烈出兵西陵，吴军随后撤退。步协去世后，儿子步玑承袭爵位，其弟步阐接任西陵督。',
  '生卒年月缺载。游戏取 247 年步骘卒后承袭为登场，驻江陵代表西陵。吴军围永安的确月据《孙休传》。'),
 ('lu_shu',
  '鲁淑是鲁肃遗腹子。成年后任濡须督，后屯夏口，官至昭武将军、都亭侯。死后由儿子鲁睦接领部队。',
  '鲁淑是鲁肃的遗腹子，家族出自临淮东城。他成年后，时任濡须督的张承看重他的才能，认为他日后能有成就。孙休在位时，鲁淑任昭武将军、武昌督，封都亭侯。孙皓建衡年间，鲁淑迁夏口督，获授假节，治军严整。274 年去世，儿子鲁睦承袭爵位，接领部众。',
  '生年按鲁肃于 217 年去世及本传遗腹子记载约取 217 年。游戏取孙休即位后的 259 年正月代表武昌任职，以江夏表示武昌、夏口。卒月取岁末排期。'),
 ('zhuge_rong',
  '诸葛融字叔长，诸葛瑾之子。父亲死后袭爵，后来受命接孙伦的驻军，留镇公安。诸葛恪被孙峻诛杀后，吴军进逼公安，诸葛融自杀。',
  '诸葛融字叔长，琅邪阳都人，是诸葛瑾之子、诸葛恪弟弟。初任骑都尉，陈表病死后，接领他在毗陵屯田的部众。241 年诸葛瑾去世，诸葛融承袭父爵并接领军队，驻公安。孙权去世后，他迁奋威将军。诸葛恪征淮南时，授诸葛融节，命他率兵进军沔水。253 年孙峻杀诸葛恪后，命施绩、孙壹等攻公安，诸葛融在城中饮药自尽，其三子被杀。',
  '生年和初次任官确月缺载。游戏以陈表在赤乌年间去世后的 239 年代表接领屯田部众。241 年接管父亲驻军，公安以江陵表示。253 年去世的确月缺载，游戏取岁末。'),
 ('quan_yi',
  '全怿是吴将全琮之子。吴军援救寿春时，他与全端等领兵赴魏境。钟会利用全氏族人书信劝降，全怿等率众降魏。',
  '全怿是吴将全琮之子。249 年全琮去世后，全怿承袭爵位，后来领兵。257 年诸葛诞据寿春，孙吴派全怿、全端、唐咨等入城增援。钟会借已经归魏的全氏族人名义作书，诳称吴廷将问罪全氏。十二月，全怿等开城降魏。魏授全怿平东将军，封临湘侯。此后事迹缺载。',
  '生卒年及初次领兵时间缺载。游戏在 249 年全琮去世后安排全怿登场，以吴城为驻地。降魏年月据《高贵乡公纪》《孙亮传》，寿春为转仕驻地。'),
 ('yu_fan',
  '虞翻字仲翔，会稽余姚人。早年为王朗功曹，后事孙策、孙权。随吕蒙袭荆州时曾致书劝降士仁，亦以经学见长。屡次直言触忤孙权，晚年被徙交州。',
  '虞翻字仲翔，会稽余姚人。初为会稽太守王朗的功曹，王朗战败后护送他南下，归乡后受孙策任用。孙权任虞翻为骑都尉，虞翻因屡次直言被迁丹阳泾县。219 年，吕蒙请虞翻随军取荆州。虞翻致书劝降士仁，又劝吕蒙在糜芳投降后马上接管江陵城门。虞翻后来被徙往交州，仍讲学并注释《周易》《老子》《论语》《国语》等书。在南方十余年后去世，时年七十。',
  '生卒确年缺载。200 年会稽为游戏参照虞翻归孙策后历任功曹与富春长安排。赴江陵取荆州的岁末为战役排期，约 222 年外放，游戏以苍梧代表交州末期的猛陵驻地。')
)
UPDATE officers
SET biography = profiles.biography, notes = profiles.notes
FROM profiles
WHERE officers.id = profiles.id AND officers.biography = profiles.old_biography
  AND officers.notes LIKE '史料依据为《三国志》卷%';

UPDATE officers
SET birth_year = 217, birth_year_estimated = 1
WHERE id = 'lu_shu' AND birth_year IS NULL AND birth_year_estimated = 0;

WITH sources(officer_id, chapter, title, note) AS (VALUES
 ('lv_fan', '056', '《三国志》卷五十六，吕范传', '载早年归孙策、渡江所历官职、参与赤壁、留守建业及洞口御魏。'),
 ('lv_fan', '047', '《三国志》卷四十七，吴主传', '黄武七年八月条载大司马吕范卒。'),
 ('lv_ju', '056', '《三国志》卷五十六，吕范传附吕据', '载以父任为郎、继领部曲、东兴及高亭战事，末年拒降自杀。'),
 ('lv_ju', '048', '《三国志》卷四十八，孙亮传', '载太平元年十月吕据于新州被擒。'),
 ('bu_zhi', '052', '《三国志》卷五十二，步骘传', '载辟主记、赴交州、转镇西陵及其举荐荆州人才。'),
 ('bu_zhi', '047', '《三国志》卷四十七，吴主传', '载赤乌九年九月步骘拜丞相，次年五月卒。'),
 ('bu_xie', '052', '《三国志》卷五十二，步骘传附步协', '载步协袭爵、统父部曲、任抚军将军，其子步玑袭爵。'),
 ('bu_xie', '048', '《三国志》卷四十八，孙休传', '载永安七年二月步协等围攻罗宪，魏派胡烈救援后吴军引退。'),
 ('lu_shu', '054', '《三国志》卷五十四，鲁肃传附鲁淑', '载鲁淑为遗腹子、任武昌督及夏口督，凤凰三年卒。'),
 ('zhuge_rong', '052', '《三国志》卷五十二，诸葛瑾传附诸葛融', '载诸葛融接领屯田部众、驻公安、升奋威将军及死事。'),
 ('zhuge_rong', '047', '《三国志》卷四十七，吴主传', '赤乌四年闰月记大将军诸葛瑾卒。'),
 ('quan_yi', '060', '《三国志》卷六十，全琮传附全怿', '载全怿为全琮之子、袭爵领兵、降魏后封临湘侯。'),
 ('quan_yi', '028', '《三国志》卷二十八，诸葛诞传、钟会传', '载孙吴援兵入寿春，钟会以全氏族人书信劝降。'),
 ('quan_yi', '004', '《三国志》卷四，高贵乡公纪', '甘露二年十二月载全端、全怿等降魏。'),
 ('yu_fan', '057', '《三国志》卷五十七，虞翻传', '载先事王朗、后归孙策，随吕蒙取荆州、交州讲学及卒年记法。'),
 ('yu_fan', '054', '《三国志》卷五十四，吕蒙传', '载吕蒙遣虞翻致书说降士仁。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_103', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH openings(id, year, month, city_id, note) AS (VALUES
 ('lv_fan', 195, 1, 'jianye', '吕范在寿春归孙策、后随其渡江。游戏约取 195 年正月，以建业代表孙氏江东军的驻地。'),
 ('lv_ju', 228, 8, 'jianye', '《吕范传》记吕据在父亲病重时协助统兵，父亲去世后继领部曲。游戏依 228 年八月排期。'),
 ('bu_zhi', 200, 1, 'jianye', '孙权执掌江东后以步骘为主记，游戏约取 200 年正月。'),
 ('bu_xie', 247, 5, 'jiangling', '步协在父亲步骘去世后承袭爵位、接领部曲，游戏以江陵代表西陵。'),
 ('lu_shu', 259, 1, 'jiangxia', '《鲁肃传》载孙休在位时鲁淑任武昌督，具体年月缺载。游戏约取 259 年正月，以江夏表示武昌。'),
 ('zhuge_rong', 239, 1, 'jianye', '赤乌中陈表病卒后，诸葛融接领毗陵屯田部众。游戏约取 239 年正月，以建业代表毗陵。'),
 ('quan_yi', 249, 12, 'wu', '《全琮传》载全怿在父亲去世后袭爵，游戏取该年末，以吴城为驻地。'),
 ('yu_fan', 196, 1, 'kuaiji', '王朗离开会稽后，虞翻返乡受孙策任用。游戏约取 196 年正月，以会稽表示早期任所。')
)
UPDATE officer_life_events AS event
SET event_year = openings.year, event_month = openings.month,
    city_id = openings.city_id, notes = openings.note
FROM openings
WHERE event.id = 'expansion_003_start_' || openings.id
  AND event.officer_id = openings.id
  AND (event.event_year, event.event_month, event.event_kind, event.faction_id, event.city_id, event.notes) =
      (190, 1, 'Appear', 'sun_quan', 'jianye', 'expansion_003 扩充人物初始登场事件');

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad200', 'ad208', 'ad220')
  AND faction_id = 'sun_quan' AND source_city_id = 'jianye'
  AND (officer_id, city_id) IN (
      ('bu_xie', 'jiangxia'), ('bu_zhi', 'cangwu'), ('lu_shu', 'shouchun'),
      ('lv_fan', 'jiangxia'), ('lv_ju', 'lujiang'), ('quan_yi', 'wu'),
      ('yu_fan', 'kuaiji'), ('zhuge_rong', 'jiangling')
  );

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_103_lv_fan_death', 'lv_fan', 228, 8, 'Die', NULL, NULL,
  '《吴主传》黄武七年八月条载吕范卒。'),
 ('review_103_lv_ju_death', 'lv_ju', 256, 10, 'Die', NULL, NULL,
  '《吕据传》载拒绝降魏后自杀，游戏以《孙亮传》记其在新州被擒的十月登记。'),
 ('review_103_bu_zhi_cangwu', 'bu_zhi', 210, 7, 'MoveToCity', 'sun_quan', 'cangwu',
  '建安十五年改任交州刺史，具体月份缺载，游戏取年中，以苍梧代表交州任所。'),
 ('review_103_bu_zhi_changsha', 'bu_zhi', 220, 7, 'MoveToCity', 'sun_quan', 'changsha',
  '延康元年吕岱接领交州，步骘领兵出长沙。游戏取年中。'),
 ('review_103_bu_zhi_xiling', 'bu_zhi', 229, 9, 'MoveToCity', 'sun_quan', 'jiangling',
  '孙权称帝之年，以步骘都督西陵。游戏取迁都的九月，以江陵代表西陵。'),
 ('review_103_bu_zhi_death', 'bu_zhi', 247, 5, 'Die', NULL, NULL,
  '《吴主传》载赤乌十年五月步骘卒，《步骘传》作十一年。'),
 ('review_103_lu_shu_death', 'lu_shu', 274, 12, 'Die', NULL, NULL,
  '《鲁肃传》载鲁淑凤凰三年卒，具体月份缺载，游戏取岁末。'),
 ('review_103_zhuge_rong_gongan', 'zhuge_rong', 241, 7, 'MoveToCity', 'sun_quan', 'jiangling',
  '诸葛瑾去世后，诸葛融承袭父爵并接领公安驻军。游戏以七月登记闰月，用江陵代表公安。'),
 ('review_103_zhuge_rong_death', 'zhuge_rong', 253, 12, 'Die', NULL, NULL,
  '诸葛恪在建兴二年遇害后，诸葛融在公安自尽。具体月份缺载，游戏取岁末。'),
 ('review_103_quan_yi_wei', 'quan_yi', 257, 12, 'ServeFaction', 'cao_cao', 'shouchun',
  '《高贵乡公纪》《孙亮传》均记当年十二月全怿从寿春出降，魏军沿用曹氏势力表示。'),
 ('review_103_yu_fan_jiangling', 'yu_fan', 219, 12, 'MoveToCity', 'sun_quan', 'jiangling',
  '虞翻随吕蒙攻取荆州，游戏以岁末代表进驻江陵。'),
 ('review_103_yu_fan_cangwu', 'yu_fan', 222, 12, 'MoveToCity', 'sun_quan', 'cangwu',
  '虞翻于孙权称吴王后徙交州，游戏约取 222 年岁末，以苍梧代表晚年驻地。')
ON CONFLICT DO NOTHING;

WITH parents(parent_id, child_id, note) AS (VALUES
 ('lv_fan', 'lv_ju', '《吕范传》记吕据为吕范次子。'),
 ('bu_zhi', 'bu_xie', '《步骘传》记步协袭步骘爵、统所领部众。'),
 ('lu_su', 'lu_shu', '《鲁肃传》记鲁淑是鲁肃的遗腹子。'),
 ('zhuge_jin', 'zhuge_rong', '《诸葛瑾传》载诸葛融为诸葛瑾之子。')
), directions(source_id, target_id, note) AS (
 SELECT parent_id, child_id, note FROM parents
 UNION ALL
 SELECT child_id, parent_id, note FROM parents
)
INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
SELECT source_id, target_id, 'ParentChild', 'High', note, 'service_chronology_103'
FROM directions
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET notes = '《全琮传》载全怿为全琮之子，继承其爵位。', source = 'service_chronology_103'
WHERE (source_officer_id, target_officer_id) IN (('quan_cong', 'quan_yi'), ('quan_yi', 'quan_cong'))
  AND relationship_kind = 'ParentChild' AND source = 'biography_review_024'
  AND notes = '全怿为全琮之子，见《三国志·毌丘俭诸葛诞传》。';

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('lv_fan', 'role:general'), ('lv_ju', 'role:general'), ('bu_zhi', 'role:general'),
       ('bu_xie', 'role:general'), ('lu_shu', 'role:general'), ('zhuge_rong', 'role:general'),
       ('quan_yi', 'role:general'), ('yu_fan', 'role:scholar')
ON CONFLICT DO NOTHING;
