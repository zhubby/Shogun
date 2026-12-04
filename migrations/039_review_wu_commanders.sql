CREATE TEMP TABLE wu_commander_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO wu_commander_review VALUES
('cheng_pu',
 '程普字德谋，右北平土垠人。先从孙坚讨黄巾、董卓，再随孙策经营江东。赤壁时与周瑜分任左右都督。周瑜亡后领南郡太守，后来还镇江夏。',
 '程普字德谋，右北平土垠人。早年任州郡吏，先从孙坚在宛、邓讨黄巾，又参与阳人之战。孙坚死后，随孙策渡江，曾任吴郡、丹杨都尉。赤壁时与周瑜任左右督。周瑜死后代领南郡太守，后来还领江夏，拜荡寇将军。',
 '《程普传》载早年任职和赤壁以后的调任。确切卒年缺载，游戏沿用约 215 年的旧估值。'),
('huang_gai',
 '黄盖字公覆，零陵泉陵人。先后事孙坚、孙策、孙权，赤壁时向周瑜建议火攻，以诈降船只接近曹军并纵火。后领武陵太守等职。',
 '黄盖字公覆，零陵泉陵人，早年任郡吏，后随孙坚起兵。孙坚死后，他随孙策、孙权征战。赤壁时见曹军船舰相连，向周瑜建议用火船，奉命诈降进攻。后来任武陵太守，也曾到长沙益阳平乱，任上病卒。',
 '火攻见《周瑜传》，任职和赴武陵见《黄盖传》。卒年缺载，游戏沿用约 215 年的旧估值。'),
('ling_cao',
 '凌操是吴郡余杭人，随孙策征战，常带头突击。孙权时进攻黄祖，他率轻舟深入，中了流矢而死。',
 '凌操是吴郡余杭人，随孙策征战，曾任永平长、破贼校尉。后来随孙权攻江夏，在夏口乘轻舟率先突进，中箭身亡。其子凌统接领旧部。《甘宁传》裴注引《吴书》，另记凌操为甘宁所射。',
 '《凌统传》记凌操先登、中箭及凌统接领旧部。游戏将卒年系于 203 年孙权攻黄祖，具体年份为近似。'),
('ling_tong',
 '凌统字公绩，吴郡余杭人，少年时接领父亲凌操旧部。孙权在合肥撤退遇袭，凌统率近卫力战掩护，负伤后逃归。此后仍受孙权重用。',
 '凌统字公绩，吴郡余杭人。父亲凌操在江夏战死后，凌统约十五岁接领旧部。215 年从孙权攻合肥，撤军到逍遥津遇张辽追击。凌统率近卫掩护孙权过桥，负伤后归队。此后仍领兵，病卒。',
 '见《凌统传》。游戏从约 203 年父亲战死及本传所记年龄推算生年。卒年缺载。'),
('jiang_qin',
 '蒋钦字公奕，九江寿春人。随孙策平江东，孙权时讨山越、镇江洲。吕蒙曾因部下旧怨担心蒋钦，蒋钦仍荐其才。取荆州后蒋钦在返回途中病逝。',
 '蒋钦字公奕，九江寿春人。随孙策渡江，后任西部都尉，与贺齐等作战。215 年从攻合肥，撤军时力战，后任濡须督。徐盛担心蒋钦因旧事记恨自己，蒋钦仍称赞徐盛有将才。后来督水军入沔水，返回途中病卒。',
 '《蒋钦传》记徐盛担心蒋钦追究旧事，也记蒋钦赴荆州后归途病死。实际卒年常系 219 或 220 年，游戏取约 220 年。'),
('zhou_tai',
 '周泰字幼平，九江下蔡人。先随孙策，后转事孙权。孙权在宣城遇袭时，他冒险护卫，伤痕累累。后来任濡须督，孙权向诸将展示其战伤以表彰其功。',
 '周泰字幼平，九江下蔡人。早年与蒋钦随孙策，后受孙权倚重。孙权在宣城遇袭时，周泰护卫孙权，身受多处创伤。周泰督濡须后，孙权到营中宴请诸将，询问周泰各处旧伤的来历。周泰后来受封陵阳侯，黄武年间卒。',
 '《周泰传》载宣城护卫与孙权宴请诸将之事。游戏以 195 年代表随孙策东渡，具体任职及卒年缺载。'),
('xu_sheng',
 '徐盛字文向，琅邪莒人，避乱江东后投孙权，早年守柴桑。孙吴与魏相持时，他曾在江边虚设施工、布列围障，以显示沿江防御的规模。',
 '徐盛字文向，琅邪莒人。避乱至吴，孙权掌事后任他为别部司马，守柴桑，抵御黄祖之子黄射。曹丕到广陵时，徐盛沿江设围障、布置假楼，又把船列在江面，显示守备规模。徐盛在黄武年间去世。',
 '《徐盛传》载守柴桑和沿江布防。游戏以豫章代表柴桑，卒年取黄武末期约 229 年。'),
('pan_zhang',
 '潘璋字文珪，东郡发干人。少从孙权，曾领军驻公安等地。袭荆州时其部下马忠擒获关羽，后随陆逊等迎击刘备。',
 '潘璋字文珪，东郡发干人。孙权任阳羡长时，潘璋开始追随他。后来任豫章西安长。215 年合肥撤军遇袭时，潘璋参与整顿退兵。219 年与朱然拦截关羽，其部下马忠擒获关羽。又参加夷陵之战，234 年卒。',
 '《潘璋传》载从孙权于阳羡、马忠擒关羽及卒年。游戏将早期任事安排在 199 年，月份取近似。'),
('zhu_ran',
 '朱然字义封，本姓施，过继给舅父朱治。早年与孙权交好，参加取荆州与夷陵之战。魏军围江陵时，他长期固守，终于等到魏军退兵。',
 '朱然字义封，原姓施，十三岁过继给舅父朱治。孙权掌事后，任余姚长、山阴令。夺取荆州时与潘璋等拦截关羽，吕蒙病重时举荐朱然守江陵。魏军围攻江陵，朱然坚守数月，魏军退走。249 年卒。',
 '《朱然传》载孙权掌事后任余姚长，年十九。游戏以 200 年和会稽代表早年任事。'),
('zhu_huan',
 '朱桓字休穆，吴郡吴人，早年受孙权任用进兵山越，后任濡须督。曹仁进攻濡须时，他击破魏军先头部队。后来曾与陆逊等参与石亭之战。',
 '朱桓字休穆，吴郡吴人。入孙权幕府后任余姚长，遇疫病与谷价上涨，组织施药给粥。后接替周泰督濡须，在曹仁来攻时守住阵地。228 年随陆逊参与石亭之战，238 年卒。',
 '《朱桓传》载早年赈恤、濡须守备与卒年。游戏安排 200 年入幕，具体月份缺载。'),
('quan_cong',
 '全琮字子璜，吴郡钱唐人。早年散发家粮赈济，后任孙权将领，统军抵御魏军并讨山越。娶孙鲁班，官至右大司马，晚年时吴廷二宫争端渐起。',
 '全琮字子璜，吴郡钱唐人。父全柔曾命他载米交易，全琮将米散给缺粮的人。孙权任他为将，令其征讨山越。后来抵御魏军，官至右大司马，娶孙鲁班。晚年卷入吴廷太子与鲁王的争端。',
 '《全琮传》载散粮、任将及后期任职。游戏以 218 年表示袭取荆州前的任事阶段，入仕年月缺载。'),
('he_qi',
 '贺齐字公苗，会稽山阴人。早年为郡吏，受孙策任用，率兵平定会稽、建安等地的反抗。孙权时期还参与对魏作战，官至后将军。',
 '贺齐字公苗，会稽山阴人。早年任郡吏、守剡长。孙策任会稽太守时，以贺齐接领南部军务。孙权时，贺齐先后在建安、丹杨等地领兵，后来参加对魏作战，官至后将军，227 年卒。',
 '《贺齐传》载孙策任会稽太守后授任。游戏以约 196 年会稽排期，180 年沿用早期剧本部署。');

UPDATE officers AS officer
SET biography = review.biography
FROM wu_commander_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_039', source.external_id,
       source.source_url, source.confidence, review.source_note
FROM wu_commander_review AS review
JOIN officer_external_ids AS source ON source.officer_id = review.officer_id
WHERE source.source = 'biography_review_024'
ON CONFLICT DO NOTHING;

UPDATE officers
SET birth_year = 189, birth_year_estimated = 1
WHERE id = 'ling_tong' AND birth_year IS NULL;

WITH dates(officer_id, year) AS (VALUES
 ('ling_cao', 203),
 ('jiang_qin', 220),
 ('xu_sheng', 229)
)
UPDATE officers AS officer
SET death_year = dates.year, death_year_estimated = 1
FROM dates
WHERE officer.id = dates.officer_id AND officer.death_year IS NULL;

WITH placements(id, old_year, year, city_id, notes) AS (VALUES
 ('expansion_003_start_ling_cao', 190, 195, 'danyang', '随孙策征江东。游戏以约 195 年和丹杨表示早期从军。'),
 ('expansion_003_start_ling_tong', 190, 204, 'danyang', '父亲战死后接领旧部，游戏按约 203 年攻江夏的次年安排。'),
 ('expansion_003_start_jiang_qin', 190, 195, 'jianye', '以随孙策渡江为登场阶段，月份和驻地为剧本安排。'),
 ('start_zhou_tai', 188, 195, 'jianye', '与蒋钦同从孙策渡江，月份和驻城为游戏安排。'),
 ('expansion_003_start_xu_sheng', 190, 200, 'yuzhang', '孙权掌事后守柴桑，游戏以豫章代表驻地。'),
 ('expansion_003_start_pan_zhang', 190, 199, 'wu', '孙权任阳羡长时来投。游戏以吴县代表该阶段。'),
 ('expansion_003_start_zhu_ran', 190, 200, 'kuaiji', '孙权掌事后任余姚长。游戏用会稽代表早期任事。'),
 ('expansion_003_start_zhu_huan', 190, 200, 'kuaiji', '孙权为将军时辟入幕府，后任余姚长。游戏用会稽代表。'),
 ('expansion_003_start_quan_cong', 190, 218, 'jianye', '早期任事年月缺载。游戏以 218 年表示袭荆州前的从军阶段。'),
 ('expansion_003_start_he_qi', 190, 196, 'kuaiji', '孙策任会稽太守后委以南部军务，年份和月次为近似。')
)
UPDATE officer_life_events AS event
SET event_year = placements.year, city_id = placements.city_id, notes = placements.notes
FROM placements
WHERE event.id = placements.id AND event.event_year = placements.old_year
  AND event.event_month = 1 AND event.event_kind = 'Appear'
  AND event.faction_id = 'sun_quan' AND event.city_id = 'jianye'
  AND event.notes IN ('根据第一版历史目录生成的初始登场事件', 'expansion_003 扩充人物初始登场事件');

UPDATE scenario_officer_postings
SET source_city_id = 'kuaiji'
WHERE scenario_id = 'ad234' AND officer_id = 'zhu_ran' AND faction_id = 'sun_quan'
  AND source_city_id = 'jianye' AND city_id = 'jiangling';

INSERT INTO officers
    (id, name, courtesy_name, native_place, death_year, death_year_estimated, gender,
     leadership, strength, intelligence, politics, charm, confidence, biography, notes)
VALUES ('han_dang', '韩当', '义公', '辽西令支', 226, 1, 'Male',
  79, 83, 60, 51, 65, 'High',
  '韩当字义公，辽西令支人。早年从孙坚任别部司马，随后参加孙策东渡、破刘勋等战事。孙权时从周瑜拒曹，与吕蒙袭取南郡，又在夷陵参与抵御刘备。晚年升任昭武将军、冠军太守，病卒。',
  '见《韩当传》。生年缺载。卒年以其子韩宗降魏前约 226 年安排，能力值为游戏设定。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
VALUES ('han_dang', 'service_chronology_039', '《三国志》卷五十五，韩当传',
 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/055.htm',
 'High', '本传载从孙氏三代、军功及病卒。《吴主传》可参韩宗降魏的年份。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('han_dang', 'role:general'), ('han_dang', 'basis:history'), ('han_dang', 'affiliation:eastern_wu')
ON CONFLICT DO NOTHING;

WITH stages(id, officer_id, year, month, kind, faction, city, notes) AS (VALUES
 ('review_039_han_dang_start', 'han_dang', 184, 1, 'Appear', 'sun_quan', 'wu', '韩当早年从孙坚。游戏以起兵阶段及吴县表示，具体年月缺载。'),
 ('review_039_ling_cao_death', 'ling_cao', 203, 12, 'Die', NULL, NULL, '攻江夏中箭而死，游戏系于约 203 年。'),
 ('review_039_jiang_qin_death', 'jiang_qin', 220, 12, 'Die', NULL, NULL, '讨关羽后回师途中病卒，约 220 年。'),
 ('review_039_han_dang_death', 'han_dang', 226, 12, 'Die', NULL, NULL, '本传载病卒，游戏据其子韩宗降魏前的阶段取约 226 年。'),
 ('review_039_he_qi_death', 'he_qi', 227, 12, 'Die', NULL, NULL, '黄武六年卒，具体月份缺载。'),
 ('review_039_xu_sheng_death', 'xu_sheng', 229, 12, 'Die', NULL, NULL, '黄武年间卒，游戏取约 229 年。'),
 ('review_039_pan_zhang_death', 'pan_zhang', 234, 12, 'Die', NULL, NULL, '嘉禾三年卒，月份缺载。'),
 ('review_039_zhu_huan_death', 'zhu_huan', 238, 12, 'Die', NULL, NULL, '赤乌元年卒，月份缺载。'),
 ('review_039_zhu_ran_death', 'zhu_ran', 249, 12, 'Die', NULL, NULL, '赤乌十二年卒，月份缺载。'),
 ('review_039_quan_cong_death', 'quan_cong', 249, 12, 'Die', NULL, NULL, '《全琮传》作赤乌十二年，具体月份缺载。')
)
INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction, city, notes
FROM stages
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS old
    WHERE old.officer_id = stages.officer_id AND old.event_kind = stages.kind
      AND (old.event_year, old.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

DROP TABLE wu_commander_review;
