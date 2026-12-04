CREATE TEMP TABLE wei_commander_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    volume TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO wei_commander_review VALUES
('guo_huai',
 '郭淮字伯济，太原阳曲人。汉中战后与张郃收整退兵，魏朝建立后任雍州刺史等职，先后抵御诸葛亮、姜维的北伐，并招抚关陇诸部。',
 '郭淮字伯济，太原阳曲人。举孝廉后出任平原府丞，后入曹丕幕府，随曹军征汉中。夏侯渊战死时，他收拢散卒，推张郃主持军务。任雍州刺史后，多次在关陇抵御蜀军。234 年劝司马懿先据北原，防止陇道被截断。后来官至车骑将军，255 年卒。',
 '二十六', '《郭淮传》载其汉中经历、北原之议及卒年。《三少帝纪》记其卒于正元二年正月，游戏以长安代表早期关中驻地。'),
('hao_zhao',
 '郝昭字伯道，太原人，长期在河西从军。曹真预判蜀军将攻陈仓，令郝昭守城。诸葛亮来攻时，郝昭以火箭、内墙等应对攻具，守至蜀军退兵。',
 '郝昭字伯道，太原人，年轻时入伍，任部曲督，后在河西镇守十余年。曹真令他修筑陈仓城。228 年冬，诸葛亮围攻陈仓，郝昭拒降，用火箭焚毁云梯，又在城内筑墙，坚持到蜀军撤退。其后病逝。',
 '三', '生平主要见《明帝纪》裴注引《魏略》。游戏据河西镇守十余年的记载，将其安排在约 216 年武威登场，卒年取陈仓战后约 229 年。'),
('cao_zhen',
 '曹真字子丹，曹操族子。早年领虎豹骑，后来统军守关中。诸葛亮初出祁山后，他判断蜀军可能转攻陈仓，事先命郝昭守备。太和五年病卒，谥元侯。',
 '曹真字子丹，曹操族子。幼年丧父，由曹操抚养，后来统领虎豹骑。汉中战事中曾任征蜀护军。曹丕即魏王后，他任镇西将军、督雍凉诸军。诸葛亮初出祁山后，曹真料其可能转攻陈仓，先令郝昭驻守。231 年病卒，谥元侯。',
 '九', '少孤、领虎豹骑及关中军务见《曹真传》。《明帝纪》记其卒于太和五年三月。早期领兵时间缺载，游戏取约 200 年。'),
('cao_xiu',
 '曹休字文烈，曹操族子。早年将虎豹骑，随军击破张飞方面的部队。魏朝建立后屡掌东线，官至大司马。太和二年受周鲂诈降所诱入石亭，兵败，回军后病逝。',
 '曹休字文烈，曹操族子。少年丧父，曾带母亲渡江避乱。曹操起兵后，他经荆州北归，后来领虎豹骑宿卫。随曹洪攻下辩时，判断张飞扬言截断后路是虚张声势，主张趁吴兰立足未稳进攻。入魏后长期执掌东线，官至大司马。228 年因周鲂诈降深入吴境，兵败石亭，不久病卒。',
 '九', '北归、下辩谋划及石亭败绩见《曹休传》，卒月从《明帝纪》太和二年九月。'),
('cao_hong',
 '曹洪字子廉，曹操族弟。荥阳战败时，他把马让给曹操，助其渡河脱身。此后随军攻吕布、袁氏与关中诸部。曹丕时因事下狱，卞太后干预后获免死，曹叡时复封。',
 '曹洪字子廉，曹操从弟。讨董卓时曹军在荥阳失利，曹洪让出坐骑，又找到船只，与曹操渡过汴水。兖州战乱叠加饥荒时，他为曹军筹粮。后来率军攻下辩。曹丕时，他因门客犯法牵连下狱，经卞太后干预免死，曹叡即位后复封，232 年卒。',
 '九', '据《曹洪传》。约 170 年生为游戏年龄估值。游戏以 190 年讨董卓阶段安排登场。'),
('cao_ren',
 '曹仁字子孝，曹操从弟。平定北方时屡领别军，曹操退自赤壁后守江陵，与周瑜相持。关羽围樊城时，曹仁固守，后与徐晃援军配合解除危局。魏初官至大司马。',
 '曹仁字子孝，曹操从弟。早年在淮、泗一带聚众，后率部归曹操，在徐州等地领兵。赤壁之战后与周瑜在江陵相持。关羽围樊城时，汉水上涨，曹仁坚持守城，直至徐晃率援军解围。魏初任大司马，223 年卒。',
 '九', '《曹仁传》裴注引《魏书》载卒时年五十六，约 168 年生据此折算。《文帝纪》记黄初四年三月卒。具体归曹年月缺载，游戏以 190 年安排。'),
('xu_huang',
 '徐晃字公明，河东杨人，先从杨奉，后归曹操。曾随军打击袁氏、征战汉中。关羽围樊城时，他调集援军击破包围阵地，使魏军解围。',
 '徐晃字公明，河东杨人。曾任郡吏，后随杨奉护送汉献帝东归。196 年曹操攻杨奉时，徐晃归曹。此后参与对袁氏和汉中的战事。219 年关羽围樊城，徐晃等援军会合后攻破围军阵地，解除樊城之围。227 年卒，谥壮侯。',
 '十七', '《徐晃传》载护驾、归曹和解樊城。《武帝纪》记建安元年十月曹操讨杨奉。约 169 年生为游戏年龄估值。'),
('zhang_liao',
 '张辽字文远，雁门马邑人。早年先后归丁原、董卓、吕布，吕布败亡后归曹。随军击乌桓、守合肥，曾率选兵突击孙权。入魏任前将军，后病卒。',
 '张辽字文远，雁门马邑人。早年为郡吏，先后随丁原、何进、董卓和吕布领兵。曹操攻破下邳后，他率部归降。此后参与白狼山之战，与乐进、李典等驻守合肥。215 年孙权进攻合肥，张辽挑选八百人出击，又在孙权撤兵时追击。入魏后任前将军，222 年病卒于江都。',
 '十七', '从军次序及合肥战事见《张辽传》。《武帝纪》记建安三年十二月下邳城破。约 169 年生为游戏年龄估值。'),
('yu_jin',
 '于禁字文则，泰山钜平人，跟随曹操征战多年，以治军严整著称。襄樊战中遇汉水暴涨、所部被淹，他向关羽投降。后返魏，曹丕遣其拜谒曹操陵寝，他惭惧而病卒。',
 '于禁字文则，泰山钜平人。黄巾起事后随鲍信募兵，曹操领兖州后投曹从军。随军转战多年，官至左将军。219 年率军救樊城，遇汉水暴涨，所部受淹，向关羽投降。孙权袭取荆州后，于禁又落入孙权之手。221 年被遣返曹魏，后来病卒。',
 '十七', '从鲍信、归曹及襄樊被俘见《于禁传》。《文帝纪》记黄初二年八月吴使遣还于禁。约 159 年生为游戏年龄估值。'),
('zang_ba',
 '臧霸字宣高，泰山华人，曾随陶谦击黄巾，后与数将聚兵于开阳。曹操平吕布后任用他，令其统领青徐方面。入魏后历官镇东将军、执金吾。',
 '臧霸字宣高，泰山华人。曾随陶谦讨黄巾，后来和孙观、吴敦等聚兵开阳。曹操围攻下邳时，臧霸出兵援助吕布。吕布败亡后，臧霸受曹操任用，招来孙观等人，任琅邪相并负责青徐一带。入魏后历任镇东将军、执金吾。',
 '十八', '《臧霸传》记吕布败后任琅邪相，游戏按约 199 年排期。卒年缺载。'),
('sun_li',
 '孙礼字德达，涿郡容城人。曹操平幽州时被擢用，历任郡守、刺史等职。魏明帝朝参与议政，曾在芍陂与吴军交战，后官至司空。',
 '孙礼字德达，涿郡容城人。曹操平定幽州后，召他任司空军谋掾。其后历任郡守、刺史等职，魏明帝病重时任大将军长史。任扬州刺史期间，在芍陂与吴军交战，身边护卫多有伤亡，他坚持作战。后来官至司空，250 年卒。',
 '二十四', '事见《三国志》卷二十四《孙礼传》。游戏在曹操平幽州的 207 年安排孙礼于邺入仕，具体年月与驻地缺载。'),
('wang_shuang',
 '王双为曹魏将领。诸葛亮围攻陈仓受阻后退军，王双率骑兵追击，遭蜀军反击而死。',
 '王双是曹魏将领。《三国志·诸葛亮传》记载，诸葛亮围陈仓，粮尽撤军，王双率骑兵追击，被蜀军击败并斩杀。生年、籍贯和早年经历缺载。',
 '三十五', '《诸葛亮传》把追击及战死系于建兴六年冬。游戏取 228 年排期，以长安代表陈仓战事前的驻地。'),
('ctk_5f20_65e2',
 '张既字德容，冯翊高陵人。任新丰令时以治绩闻名，后参与策动马腾等击破郭援、高干。先后经营京兆、雍州、凉州，处理河西动乱，魏文帝时卒于任上。',
 '张既字德容，冯翊高陵人。十六岁任郡小吏，后任新丰令，以治绩闻名。钟繇派他游说马腾，马腾遣马超会师，击败郭援、高干。张既后来历任京兆尹、雍州刺史，曾建议将一部分汉中居民迁往三辅。任凉州刺史时平定河西动乱，223 年卒。',
 '十五', '《张既传》载新丰任职、游说马腾及黄初四年卒。游戏取约 202 年在长安正式入仕，约 160 年生为游戏年龄估值。');

UPDATE officers AS officer
SET biography = review.biography
FROM wei_commander_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

UPDATE officer_external_ids
SET external_id = '《三国志》卷二十四，孙礼传',
    source_url = replace(source_url, '/027.htm', '/024.htm')
WHERE officer_id = 'sun_li' AND source = 'biography_review_024'
  AND source_url LIKE '%/027.htm';

UPDATE officers
SET notes = '史料依据为《三国志》卷二十四《孙礼传》。本传记嘉平二年卒。'
WHERE id = 'sun_li'
  AND notes = '史料依据为《三国志》卷二十七，魏书二十七　徐胡二王传第二十七。本传记嘉平二年卒。';

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_041',
       '《三国志》卷' || review.volume || '，' || officer.name || '事迹',
       source.source_url, source.confidence, review.source_note
FROM wei_commander_review AS review
JOIN officers AS officer ON officer.id = review.officer_id
JOIN officer_external_ids AS source ON source.officer_id = review.officer_id
WHERE source.source = 'biography_review_024'
ON CONFLICT DO NOTHING;

UPDATE officers
SET death_year = 229, death_year_estimated = 1
WHERE id = 'hao_zhao' AND death_year IS NULL;

WITH placements(id, old_year, old_faction, old_city, year, month, faction, city, notes) AS (VALUES
 ('expansion_003_start_guo_huai', 190, 'cao_cao', 'xuchang', 211, 1, 'cao_cao', 'xuchang', '曹丕任五官中郎将后，郭淮入其幕府。较早任平原府丞的年月缺载。'),
 ('expansion_003_start_hao_zhao', 190, 'cao_cao', 'xuchang', 216, 1, 'cao_cao', 'wuwei', '镇守河西十余年。游戏取约 216 年与武威代表早期河西驻防。'),
 ('expansion_003_start_cao_zhen', 190, 'cao_cao', 'xuchang', 200, 1, 'cao_cao', 'xuchang', '游戏以约 200 年代表进入曹军领兵阶段，具体年月缺载。'),
 ('start_cao_hong', 188, 'cao_cao', 'xuchang', 190, 1, 'cao_cao', 'xuchang', '讨董卓时已在曹操麾下，年份按剧本开局安排。'),
 ('start_cao_ren', 186, 'cao_cao', 'xuchang', 190, 1, 'cao_cao', 'xuchang', '曾在淮、泗聚众，此后归曹操。游戏按约 190 年排期。'),
 ('start_xu_huang', 187, 'cao_cao', 'xuchang', 196, 7, 'han_court', 'luoyang', '随杨奉护送汉献帝东归，取献帝返洛阳的建安元年七月排期。'),
 ('start_zhang_liao', 187, 'han_court', 'luoyang', 189, 4, 'han_court', 'luoyang', '丁原召为从事，遣他领兵入京。游戏按约 189 年春排期。'),
 ('start_yu_jin', 177, 'cao_cao', 'xuchang', 192, 5, 'cao_cao', 'puyang', '早年随鲍信，曹操领兖州后投曹。游戏以濮阳代表兖州驻地，月份取近似。'),
 ('expansion_003_start_zang_ba', 190, 'tao_qian', 'xiapi', 190, 1, 'tao_qian', 'langya', '随陶谦讨黄巾后，曾聚兵于开阳，游戏用琅邪代表。'),
 ('expansion_003_start_sun_li', 190, 'cao_cao', 'xuchang', 207, 12, 'cao_cao', 'ye', '曹操平幽州后召为司空军谋掾。游戏以 207 年末和邺表示此段任事。'),
 ('expansion_003_start_wang_shuang', 190, 'cao_cao', 'xuchang', 228, 1, 'cao_cao', 'changan', '早年经历缺载。游戏按陈仓战事同年年初安排入局。')
)
UPDATE officer_life_events AS event
SET event_year = placements.year, event_month = placements.month, faction_id = placements.faction,
    city_id = placements.city, notes = placements.notes
FROM placements
WHERE event.id = placements.id AND event.event_year = placements.old_year AND event.event_month = 1
  AND event.event_kind = 'Appear' AND event.faction_id = placements.old_faction
  AND event.city_id = placements.old_city
  AND event.notes IN ('根据第一版历史目录生成的初始登场事件', 'expansion_003 扩充人物初始登场事件');

WITH death_months(id, year, month, notes) AS (VALUES
 ('death_cao_ren', 223, 3, '黄初四年三月卒，见《文帝纪》。'),
 ('death_xu_huang', 227, 12, '太和元年卒，具体月份缺载。'),
 ('death_yu_jin', 221, 12, '黄初二年八月返魏，其后病卒，具体月份缺载。')
)
UPDATE officer_life_events AS event
SET event_month = death_months.month, notes = death_months.notes
FROM death_months
WHERE event.id = death_months.id AND event.event_kind = 'Die'
  AND (event.event_year, event.event_month) = (death_months.year, 12)
  AND event.notes = '根据人物死亡年生成的离场事件';

WITH stages(id, officer_id, year, month, kind, faction, city, notes) AS (VALUES
 ('review_041_zhang_liao_dong', 'zhang_liao', 189, 9, 'ServeFaction', 'dong_zhuo', 'luoyang', '何进遇害后，张辽将所募兵马归董卓。'),
 ('review_041_zhang_liao_lu', 'zhang_liao', 192, 4, 'ServeFaction', 'lu_bu', 'changan', '董卓败亡后张辽随吕布，后同赴徐州。'),
 ('review_041_xu_huang_cao', 'xu_huang', 196, 10, 'ServeFaction', 'cao_cao', 'xuchang', '曹操攻破杨奉所守梁屯，徐晃归曹。游戏以许昌代表曹军接收地。'),
 ('review_041_zhang_liao_cao', 'zhang_liao', 198, 12, 'ServeFaction', 'cao_cao', 'xuchang', '下邳破后率部归曹。游戏以许昌代表曹军接收地。'),
 ('review_041_zang_ba_cao', 'zang_ba', 199, 1, 'ServeFaction', 'cao_cao', 'langya', '吕布被俘后受曹操任用，任琅邪相。游戏以次年年初排期。'),
 ('review_041_zhang_ji_cao', 'ctk_5f20_65e2', 202, 1, 'ServeFaction', 'cao_cao', 'changan', '曾任新丰令，受钟繇派遣说马腾同讨郭援。游戏以约 202 年及长安代表该阶段。'),
 ('review_041_yu_jin_capture', 'yu_jin', 219, 8, 'BecomeUnavailable', NULL, NULL, '樊城援军遇汉水暴涨，于禁投降关羽。'),
 ('review_041_guo_huai_guanzhong', 'guo_huai', 219, 7, 'MoveToCity', 'cao_cao', 'changan', '汉中退兵后历任镇西长史、征羌护军等职。游戏以 219 年和长安代表关中驻地。'),
 ('review_041_yu_jin_return', 'yu_jin', 221, 8, 'ServeFaction', 'cao_cao', 'luoyang', '孙权遣使送还于禁等人，游戏以洛阳为回魏落脚处。'),
 ('review_041_cao_xiu_death', 'cao_xiu', 228, 9, 'Die', NULL, NULL, '太和二年九月卒，见《明帝纪》。'),
 ('review_041_wang_shuang_death', 'wang_shuang', 228, 12, 'Die', NULL, NULL, '蜀军自陈仓退兵时追击被杀，月份按冬季排期。'),
 ('review_041_hao_zhao_death', 'hao_zhao', 229, 12, 'Die', NULL, NULL, '陈仓守备后病卒，具体时间缺载，游戏取约 229 年。'),
 ('review_041_cao_zhen_death', 'cao_zhen', 231, 3, 'Die', NULL, NULL, '太和五年三月卒，见《明帝纪》。'),
 ('review_041_sun_li_death', 'sun_li', 250, 12, 'Die', NULL, NULL, '嘉平二年卒，具体月份缺载。'),
 ('review_041_guo_huai_death', 'guo_huai', 255, 1, 'Die', NULL, NULL, '正元二年正月卒，见《三少帝纪》。')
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

UPDATE scenario_officer_postings
SET source_city_id = 'changan'
WHERE scenario_id = 'ad234' AND officer_id = 'guo_huai' AND faction_id = 'cao_cao'
  AND source_city_id = 'xuchang' AND city_id = 'tianshui';

DROP TABLE wei_commander_review;
