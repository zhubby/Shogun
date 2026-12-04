WITH profiles(id, old_biography, biography, notes) AS (VALUES
 ('empress_song_ling',
  '宋氏是扶风平陵人，入宫后立为汉灵帝皇后。她失宠后遭王甫等诬以巫蛊，熹平以后被废，死于幽禁，其父兄也受牵连。',
  '宋氏是扶风平陵人，父亲宋酆任执金吾。170 年，她被选入宫为贵人，次年七月立为皇后。中常侍王甫曾构陷她的姑母，担心宋后追究，便与程阿诬告她以巫术诅咒皇帝。178 年十月，灵帝收去她的玺绶。宋氏入暴室后忧死，父兄也被诛。宫中宦官凑钱把她和家人葬在宋氏旧墓地。',
  '生年、个人名和确切卒月缺载。游戏按《灵帝纪》所记废后月份登记离场。宋氏在 180 年前去世，可在人物档案查阅。'),
 ('empress_he',
  '何氏是南阳宛人、何进之妹，入汉宫后生刘辩并立为灵帝皇后。刘辩即位，她临朝称制。董卓废少帝后，将她迁往永安宫并杀害。',
  '何氏是南阳宛人，何进的异母妹。她入宫为贵人，生皇子刘辩。180 年十二月，灵帝立何氏为皇后。次年王美人生刘协，何氏以毒酒将她杀害，经宦官求情，灵帝没有废后。189 年刘辩即位，何太后临朝。何进谋诛宦官失败，董卓入洛阳，废刘辩为弘农王，将何太后迁入永安宫，九月杀害她。',
  '个人名和生年缺载。180 年正月洛阳安排及人物称谓按剧本处理，立后年月据《灵帝纪》，卒月据《献帝纪》。'),
 ('liu_bian',
  '刘辩是汉灵帝与何皇后之子。灵帝去世后继位，由何太后与何进辅政。董卓入洛阳后废他为弘农王，次年董卓遣人逼他饮鸩。',
  '刘辩是汉灵帝与何氏之子。幼时寄养在史道人家中，因而称史侯。189 年四月，灵帝死后，刘辩即位，何太后临朝，何进与袁隗同掌尚书事务。何进遇害后，宦官将刘辩和刘协带出宫，随后两人被迎回。九月，董卓改立刘协，废刘辩为弘农王。190 年正月，董卓命人逼刘辩饮毒酒。临别时，刘辩与唐姬相对悲歌。',
  '《灵帝纪》记即位年十七，《皇后纪》记遇害年十八。游戏按虚岁约取 173 年生，将幼年的刘辩列入 180 年洛阳名册。'),
 ('lady_wang_lingdi',
  '王美人为赵国邯郸人，祖父是五官中郎将王苞。入汉宫后生刘协，刘协出生不久她便遭何皇后鸩杀。汉献帝后追尊她为灵怀皇后。',
  '王美人为赵国人，祖父王苞任五官中郎将。她被选入宫，善书写和算计。181 年，她生下刘协，随后遭何皇后毒杀。董太后亲自抚养刘协。刘协即位后追尊生母为灵怀皇后，改葬文昭陵。',
  '《皇后纪》只记赵国籍，个人名和生年缺载。游戏约取 160 年生，180 年洛阳开局按宫中身份部署，卒月沿用 181 年末的排期。'),
 ('lady_tang_hongnong',
  '唐姬是少帝刘辩的妃。刘辩被废为弘农王、饮鸩前，她为其起舞作别；此后归家，没有遵从再婚安排。汉献帝后来下诏，以弘农王妃礼相待。',
  '唐姬是颍川人，会稽太守唐瑁之女。190 年，弘农王刘辩遇害前命她起舞，两人以歌作别。刘辩死后，唐姬回乡，拒绝父亲再嫁的安排。李傕据长安后，她被李傕所部掳走，又拒绝李傕求婚。贾诩得知她的身份，将此事报告汉献帝。献帝下诏迎回唐姬，命使者册拜她为弘农王妃。',
  '生卒年及册拜月份缺载。游戏以颍川城代表她回乡后所居之地，约取 190 年二月在野登场。'),
 ('empress_fu_shou',
  '伏氏是伏完之女，随汉献帝西迁，兴平二年立为皇后。董承案后她曾写信给父亲，表达对曹操的忧惧。书信事发，建安十九年被废并死于幽禁。',
  '伏寿是琅邪东武人、伏完之女。190 年她跟随汉献帝西迁长安，入宫为贵人，195 年四月立为皇后。她又随献帝东归，途中屡遭兵乱。董承案后，伏后写信给父亲，诉说曹操逼迫朝廷，请父亲暗中设法，伏完未敢行动。214 年十一月，书信事发，伏后被废，死于幽禁。',
  '生年缺载。长安和许昌驻地随宫廷西迁与迁许排定，游戏用董卓、曹操势力表示当时控制都城的军政力量。'),
 ('consort_dong_han',
  '董贵人是汉献帝的妃嫔、董承之女。董承事败后，曹操要求杀董贵人。献帝以她身怀有孕求缓，未能保全。',
  '董氏是车骑将军董承之女，入宫为汉献帝贵人。200 年正月，董承奉密诏谋诛曹操，事泄后被杀。曹操随后索取董贵人。献帝以她有孕反复求情，仍未能保全她。',
  '个人名、生年及入宫年月缺载。游戏约在 196 年迁许后安排登场，遇害月份随 200 年董承案登记，以曹操势力表示许都宫廷的驻地。')
)
UPDATE officers
SET biography = profiles.biography, notes = profiles.notes
FROM profiles
WHERE officers.id = profiles.id AND officers.biography = profiles.old_biography
  AND officers.notes LIKE '史料依据为《后汉书》%';

UPDATE officers SET birth_year = 173
WHERE id = 'liu_bian' AND birth_year = 176 AND birth_year_estimated = 1;

UPDATE officers SET native_place = '赵国'
WHERE id = 'lady_wang_lingdi' AND native_place = '赵国邯郸';

WITH references_to_add(officer_id, chapter, title, note) AS (VALUES
 ('empress_song_ling', '008', '《后汉书》卷八，孝灵帝纪', '载建宁四年七月立宋后，光和元年十月废后。'),
 ('empress_song_ling', '010b', '《后汉书》卷十下，孝灵宋皇后纪', '载宋氏入宫、遭诬、忧死和葬事。'),
 ('empress_he', '008', '《后汉书》卷八，孝灵帝纪', '载光和三年十二月立何后、中平六年四月尊为皇太后。'),
 ('empress_he', '009', '《后汉书》卷九，孝献帝纪', '载中平六年九月董卓杀何太后。'),
 ('empress_he', '010b', '《后汉书》卷十下，灵思何皇后纪', '载何氏家世、刘辩出生、王美人遇害与何氏临朝。'),
 ('liu_bian', '008', '《后汉书》卷八，孝灵帝纪', '载刘辩十七岁即位、何太后临朝、何进袁隗辅政。'),
 ('liu_bian', '009', '《后汉书》卷九，孝献帝纪', '载董卓在初平元年正月杀弘农王。'),
 ('liu_bian', '010b', '《后汉书》卷十下，灵思何皇后纪附弘农王', '载史侯之称及与唐姬诀别，卒年十八。'),
 ('lady_wang_lingdi', '010b', '《后汉书》卷十下，灵思何皇后纪附王美人', '载王美人为赵国人，能书会计，生刘协后遭鸩杀，后获追尊。'),
 ('lady_tang_hongnong', '010b', '《后汉书》卷十下，灵思何皇后纪附唐姬', '载诀别、归乡、被掳及贾诩报告献帝后受册。'),
 ('empress_fu_shou', '009', '《后汉书》卷九，孝献帝纪', '载车驾入长安、都许、兴平二年四月立伏后及建安十九年十一月伏后遇害。'),
 ('empress_fu_shou', '010b', '《后汉书》卷十下，献帝伏皇后纪', '载伏后随帝西迁东归、写信给伏完及幽闭而死。'),
 ('consort_dong_han', '009', '《后汉书》卷九，孝献帝纪', '载建安五年正月董承密诏事泄及被杀。'),
 ('consort_dong_han', '010b', '《后汉书》卷十下，献帝伏皇后纪附董贵人', '载董氏为董承女、怀孕时被杀。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_083', title,
       'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/' || chapter || '.htm',
       'High', note
FROM references_to_add
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH openings(officer_id, year, month, faction_id, city_id, note) AS (VALUES
 ('empress_song_ling', 171, 7, 'han_court', 'luoyang', '《灵帝纪》载建宁四年七月，立贵人宋氏为皇后。'),
 ('empress_he', 180, 1, 'han_court', 'luoyang', '180 年开局以贵人在洛阳登场。该年十二月立后。'),
 ('liu_bian', 180, 1, 'han_court', 'luoyang', '开局以汉灵帝在世的幼年皇子身份登场。'),
 ('lady_tang_hongnong', 190, 2, 'wild', 'yingchuan', '刘辩遇害后，唐姬归颍川。游戏约取次月登场。'),
 ('empress_fu_shou', 190, 3, 'dong_zhuo', 'changan', '伏氏随车驾西迁，三月入长安的月份见《献帝纪》。'),
 ('consort_dong_han', 196, 9, 'cao_cao', 'xuchang', '入宫年月缺载，游戏自献帝迁许时安排董贵人在宫中登场。')
)
UPDATE officer_life_events
SET event_year = openings.year, event_month = openings.month,
    faction_id = openings.faction_id, city_id = openings.city_id, notes = openings.note
FROM openings
WHERE officer_life_events.id = 'expansion_003_start_' || openings.officer_id
  AND (event_year, event_month, event_kind, officer_life_events.faction_id, officer_life_events.city_id, loyalty, notes) =
      (190, 1, 'Appear', 'han_court', 'luoyang', 76, 'expansion_003 扩充人物初始登场事件')
  AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_083_song_death', 'empress_song_ling', 178, 10, 'Die', NULL, NULL,
  '《灵帝纪》记光和元年十月废后。本传载宋氏入暴室后忧死，游戏取废后月份。'),
 ('review_083_he_death', 'empress_he', 189, 9, 'Die', NULL, NULL,
  '《献帝纪》载中平六年九月丙子，董卓杀何太后。'),
 ('review_083_liu_bian_death', 'liu_bian', 190, 1, 'Die', NULL, NULL,
  '《献帝纪》载初平元年正月癸酉，董卓杀弘农王。'),
 ('review_083_fu_xuchang', 'empress_fu_shou', 196, 9, 'ServeFaction', 'cao_cao', 'xuchang',
  '以献帝迁许的月份登记伏后抵许，游戏用曹操军表示许都驻地。'),
 ('review_083_fu_death', 'empress_fu_shou', 214, 11, 'Die', NULL, NULL,
  '《献帝纪》载建安十九年十一月丁卯杀伏后。'),
 ('review_083_dong_death', 'consort_dong_han', 200, 1, 'Die', NULL, NULL,
  '本传记董承被杀后董贵人遇害，游戏随董承案登记在建安五年正月。')
ON CONFLICT DO NOTHING;

DELETE FROM officer_relationships
WHERE (source_officer_id, target_officer_id, relationship_kind, source, notes) =
      ('liu_bian', 'han_xian_di', 'RulerSubject', 'manual_curated',
       '刘辩即汉少帝，董卓入洛阳后被废为弘农王，随后被李儒奉命毒杀。');
