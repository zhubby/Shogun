WITH profiles(id, old_biography, biography, old_notes, notes) AS (VALUES
 ('zhang_mancheng',
  '张曼成是南阳黄巾军首领，自称神上使。中平元年率军攻杀南阳太守褚贡，随后驻宛地。新任太守秦颉反攻，张曼成被杀，余部另推赵弘。',
  '张曼成是南阳黄巾军首领，自称神上使。184 年三月，他率众攻杀南阳太守褚贡，在宛城附近驻扎百余日。六月，新任太守秦颉率军反击，张曼成战死，余部推赵弘接掌。',
  '史料依据为《后汉书》卷七十一，列传第六十一。南阳为活动地，个人籍贯和确切生年无载。',
  '《灵帝纪》记起兵和遇害的月份，《朱儁传》记驻军和继任。籍贯和生年缺载，151 年为游戏估值，180 年汝南驻地为开局配置。'),
 ('zhao_hong_yellow',
  '赵弘是南阳黄巾首领。张曼成被秦颉所杀之后，赵弘被其部众拥为主，继续占据宛城。朱儁受命率军攻城，赵弘最终战死。',
  '赵弘在张曼成死后被推为南阳黄巾军首领，率部占据宛城。朱儁与荆州刺史徐璆、南阳太守秦颉合兵围攻，自六月至八月未能攻下。朝廷一度议召朱儁回京，最终准其继续进攻。朱儁急攻宛城，赵弘战死，余部推韩忠继续抵抗。',
  '史料依据为《后汉书》卷七十一，列传第六十一。南阳为活动地，出生154系旧游戏估值。',
  '《朱儁传》记围攻延续至八月，赵弘战死的确月缺载。游戏取 184 年八月登记，154 年生和 180 年汝南驻地均为剧本安排。'),
 ('han_zhong_yellow',
  '韩忠是南阳黄巾军首领，张曼成、赵弘相继败亡后继续据宛城。朱儁再攻，韩忠出降，后来被南阳太守秦颉所杀。',
  '韩忠在赵弘死后率南阳黄巾余部据守宛城。朱儁佯攻西南，从东北登城，韩忠退守城内小城。朱儁撤开包围，诱使韩忠出战，继而追击。韩忠再败后率部投降，仍被南阳太守秦颉杀害。残部因恐惧再度起事，推孙夏为首。',
  '史料依据为《后汉书》卷七十一，列传第六十一。南阳为活动地，籍贯无直接记载。',
  '《朱儁传》记韩忠死于孙夏接掌之前。确月缺载，游戏约取 184 年十月；154 年生和 180 年汝南驻地均为剧本安排。'),
 ('sun_xia_yellow',
  '孙夏是南阳黄巾军首领，韩忠被杀后由余部推举，继续据宛城。朱儁攻破宛城，在西鄂精山追上其部，黄巾军败散。',
  '孙夏是南阳黄巾军首领。韩忠投降后被秦颉杀害，余部恐惧，推孙夏为首，重新进入宛城。朱儁急攻，孙夏撤走，所部在西鄂精山再次战败。《灵帝纪》在朱儁攻克宛城的条目中记载孙夏被斩。',
  '史料依据为《后汉书》卷七十一，列传第六十一。南阳为活动地；本传以所部败亡为主，个人确切生死难考。',
  '卒年和月取《灵帝纪》的中平元年十一月。西鄂精山追击经过见《朱儁传》。籍贯和生年缺载，156 年为游戏估值，180 年汝南驻地为开局配置。'),
 ('bu_ji',
  '卜己是东郡黄巾一方的首领。中平元年，皇甫嵩在苍亭击破其部，俘获卜己。',
  '卜己是东郡黄巾军的首领。184 年八月，皇甫嵩在颍川、汝南等地平定黄巾后转兵东郡，在仓亭击溃卜己所部，生擒卜己。卜己被俘后的下落缺载。',
  '史料依据为《后汉书》卷七十一，列传第六十一。东郡为活动地区，确切籍贯与死因未详。',
  '《灵帝纪》《皇甫嵩传》作仓亭。东郡为活动地，籍贯、生卒年月无载。153 年为游戏估值，180 年甘陵为剧本驻地。战役自仓亭战事所在的八月起，在黄巾失去全部城池时处理其被俘离场。'),
 ('guan_hai',
  '管亥是黄巾军首领，曾率部围困驻于都昌的北海相孔融。太史慈突围向刘备求援，援军到达后围困解除。',
  '管亥率黄巾军围攻北海郡都昌，北海相孔融被困城中。太史慈突围向平原相刘备求援，刘备派三千兵马驰援，管亥所部闻讯解围散走，此后行踪缺载。《三国演义》另写管亥在阵前被关羽斩杀。',
  '史料依据为《三国志》卷五十三，吴书八　张严程阚薛传第八。被关羽斩杀属于演义，北海为活动地，籍贯未详。',
  '围困都昌见《太史慈传》和《孔融传》，交战确月及生卒年月缺载。156 年为游戏估值；180 年中山为剧本驻地。'),
 ('huang_shao',
  '黄邵是汝南、颍川一带黄巾首领之一。建安元年，他与何仪等活动于当地，曹操进军时黄邵败亡，其余部众多降。',
  '黄邵在汝南、颍川一带率领黄巾军，与何仪、刘辟、何曼各领部众。《武帝纪》记这些部队先响应袁术，又依附孙坚。196 年二月，曹操进军击破黄巾，黄邵被杀，何仪率众投降。《三国演义》另写黄劭被李典生擒。',
  '史料依据为《三国志》卷一，魏书一　武帝纪第一。活动地与籍贯分列，旧出生仅是游戏估值。',
  '游戏沿用黄邵姓名，小说作黄劭。卒月取《武帝纪》；籍贯和生年缺载，156 年为游戏估值，180 年汝南为剧本驻地。'),
 ('he_man',
  '何曼是《三国演义》汝南黄巾情节中的人物，自号截天夜叉。小说写他与曹洪交战，最终被曹洪斩杀。',
  '《武帝纪》将何曼列为汝南、颍川一带的黄巾将领，与何仪、刘辟、黄邵等同时见载。196 年二月，曹操击破当地黄巾，史书未交代何曼个人的结局。《三国演义》中，何曼自称截天夜叉，在黄劭阵前与曹洪交战，被曹洪斩杀。',
  '演义依据为《三国演义》第十二回　陶恭祖三让徐州　曹孟德大战吕布。该条角色事迹依小说，确切生卒与籍贯缺载。',
  '籍贯与生卒年月缺载，157 年生和 180 年汝南驻地是剧本安排。游戏按 196 年二月曹操击破黄巾的时间登记离场，结局取演义。'),
 ('pei_yuanshao',
  '裴元绍在《三国演义》中是离散的黄巾人物，曾与周仓同聚山中，欲夺来将坐骑，后遭赵云杀死。',
  '《三国演义》中的裴元绍原是黄巾军，败散后与周仓盘踞卧牛山。他曾拦路索取关羽坐骑，认出关羽后请罪。周仓离寨追随关羽，裴元绍留守山寨。赵云路经卧牛山时，裴元绍又下山夺马，被赵云杀死。',
  '演义依据为《三国演义》第二十八回　斩蔡阳兄弟释疑　会古城主臣聚义。小说人物，汝南为故事区域，旧出生年份是玩法估值。',
  '经历取《三国演义》第二十八回。158 年为游戏估值，180 年中山驻地为开局配置。'),
 ('ctk_5f20_71d5',
  '张燕原姓褚，常山真定人。汉末聚众，与张牛角合兵，张牛角死后继领其众并改姓张。所部号黑山军，后来率众归曹操，封安国亭侯。',
  '张燕本姓褚，常山郡真定人，军中号飞燕。黄巾起事后，他在常山聚众，与博陵张牛角合兵攻瘿陶。张牛角中箭身亡，遗命部众奉张燕为首，张燕遂改姓张。他联络河北诸郡山谷间的武装，部众号黑山军。汉灵帝曾任他为平难中郎将。袁绍与公孙瓒争冀州时，他遣杜长等助公孙瓒。205 年，他率众归曹操，拜平北将军，封安国亭侯。',
  '史料依据为《三国志》卷八，魏书八　二公孙陶四张传第八。确切生卒未详。',
  '生卒年月缺载，160 年为游戏估值。180 年编入中山的黄巾开局，190 年起在中山以在野身份代表黑山部众，205 年四月归曹后驻邺。')
)
UPDATE officers AS officer
SET biography = CASE WHEN officer.biography = profiles.old_biography
                     THEN profiles.biography ELSE officer.biography END,
    notes = CASE WHEN officer.notes = profiles.old_notes THEN profiles.notes ELSE officer.notes END
FROM profiles
WHERE officer.id = profiles.id
  AND (officer.biography = profiles.old_biography OR officer.notes = profiles.old_notes);

WITH sources(officer_id, book, chapter, title, confidence, note) AS (VALUES
 ('zhang_mancheng', 'houhanshu', '008.htm', '《后汉书》卷八，孝灵帝纪', 'High', '载中平元年三月杀褚贡、六月为秦颉所杀。'),
 ('zhang_mancheng', 'houhanshu', '071.htm', '《后汉书》卷七十一，朱儁传', 'High', '载神上使称号及驻宛百余日。'),
 ('zhao_hong_yellow', 'houhanshu', '071.htm', '《后汉书》卷七十一，朱儁传', 'High', '载继任、守宛及六月至八月的围攻。'),
 ('han_zhong_yellow', 'houhanshu', '071.htm', '《后汉书》卷七十一，朱儁传', 'High', '载守宛、兵败、投降及秦颉杀韩忠。'),
 ('sun_xia_yellow', 'houhanshu', '008.htm', '《后汉书》卷八，孝灵帝纪', 'High', '载中平元年十一月癸巳，朱儁拔宛、斩孙夏。'),
 ('sun_xia_yellow', 'houhanshu', '071.htm', '《后汉书》卷七十一，朱儁传', 'High', '载自宛城撤退及西鄂精山败散。'),
 ('bu_ji', 'houhanshu', '008.htm', '《后汉书》卷八，孝灵帝纪', 'High', '载中平元年八月仓亭战事，注释记东郡与卜己。'),
 ('bu_ji', 'houhanshu', '071.htm', '《后汉书》卷七十一，皇甫嵩传', 'High', '载东郡黄巾卜己于仓亭被生擒。'),
 ('guan_hai', 'sanguozhi', '049.htm', '《三国志》卷四十九，太史慈传', 'High', '载管亥围孔融于都昌，援军来到后解围。'),
 ('guan_hai', 'houhanshu', '070.htm', '《后汉书》卷七十，孔融传', 'High', '载管亥围都昌及刘备援救。'),
 ('guan_hai', 'sanguoyanyi', '387.html', '《三国演义》第十一回', 'Low', '小说中关羽阵斩管亥的出处。'),
 ('huang_shao', 'sanguozhi', '001.htm', '《三国志》卷一，武帝纪', 'High', '载汝南、颍川黄巾的归附与建安元年二月黄邵被杀。'),
 ('he_man', 'sanguozhi', '001.htm', '《三国志》卷一，武帝纪', 'High', '载黄巾将领何曼与何仪、刘辟、黄邵等一同活动于汝南、颍川。'),
 ('he_man', 'sanguoyanyi', '388.html', '《三国演义》第十二回', 'Low', '小说中何曼自称截天夜叉，被曹洪杀死。'),
 ('pei_yuanshao', 'sanguoyanyi', '404.html', '《三国演义》第二十八回', 'Low', '载卧牛山遇关羽、与周仓分别及为赵云所杀。'),
 ('ctk_5f20_71d5', 'sanguozhi', '008.htm', '《三国志》卷八，张燕传', 'High', '载本姓、起兵、黑山军、与袁绍交战和归曹。'),
 ('ctk_5f20_71d5', 'sanguozhi', '001.htm', '《三国志》卷一，武帝纪', 'High', '载建安十年夏四月张燕率众归降。'),
 ('ctk_5f20_71d5', 'houhanshu', '071.htm', '《后汉书》卷七十一，皇甫嵩传', 'High', '载张燕绰号飞燕与河北各部的联合。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_100', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
                 WHEN 'sanguoyanyi' THEN '761813427eb5685c395804493f9fbd7ad8dc7d8d'
                 ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102' END ||
       '/OEBPS/Text/' || chapter, confidence, note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_external_ids
SET external_id = '《三国志》卷四十九，太史慈传',
    source_url = 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/049.htm'
WHERE (officer_id, source, external_id, source_url) =
      ('guan_hai', 'biography_review_024', '《三国志》卷五十三，吴书八　张严程阚薛传第八',
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/053.htm');

INSERT INTO officer_tags (officer_id, tag_id)
SELECT id, 'basis:history' FROM officers
WHERE (id = 'guan_hai' AND biography LIKE '管亥率黄巾军围攻北海郡都昌%')
   OR (id = 'he_man' AND biography LIKE '《武帝纪》将何曼列为%')
ON CONFLICT DO NOTHING;

WITH departures(officer_id, year, month, note) AS (VALUES
 ('zhang_mancheng', 184, 6, '《灵帝纪》载中平元年六月秦颉斩张曼成。'),
 ('zhao_hong_yellow', 184, 8, '《朱儁传》记围攻延续至八月，赵弘战死的确月缺载，游戏约取八月。'),
 ('han_zhong_yellow', 184, 10, '《朱儁传》记秦颉在孙夏接掌余部前杀韩忠，游戏约取十月。'),
 ('sun_xia_yellow', 184, 11, '《灵帝纪》载中平元年十一月癸巳，朱儁拔宛城，斩孙夏。'),
 ('huang_shao', 196, 2, '《武帝纪》载建安元年二月曹操击破汝南、颍川黄巾，斩黄邵。'),
 ('he_man', 196, 2, '《武帝纪》载建安元年二月曹操击破黄巾，游戏采用演义中何曼在此役被杀的结局。')
)
UPDATE officer_life_events AS event
SET event_month = departures.month, notes = departures.note
FROM departures
WHERE event.id = 'chronology_016_death_' || departures.officer_id
  AND (event.officer_id, event.event_year, event.event_month, event.event_kind, event.notes) =
      (departures.officer_id, departures.year, 12, 'Die',
       '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。')
  AND event.faction_id IS NULL AND event.city_id IS NULL AND event.loyalty IS NULL
  AND event.requires_defeated_faction_id IS NULL;

UPDATE officers SET death_year = 184
WHERE id = 'sun_xia_yellow' AND death_year IS NULL
  AND EXISTS (SELECT 1 FROM officer_life_events WHERE id = 'chronology_016_death_sun_xia_yellow'
              AND event_year = 184 AND event_month = 11 AND event_kind = 'Die');

UPDATE officer_life_events
SET event_month = 8, event_kind = 'BecomeUnavailable',
    faction_id = 'yellow_turban', requires_defeated_faction_id = 'yellow_turban',
    notes = '《皇甫嵩传》记卜己被生擒。游戏从仓亭之战所在的八月起，在黄巾失去全部城池后登记离场。'
WHERE (id, officer_id, event_year, event_month, event_kind, notes) =
      ('chronology_016_death_bu_ji', 'bu_ji', 184, 12, 'Die',
       '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。')
  AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL
  AND requires_defeated_faction_id IS NULL;

UPDATE officer_life_events
SET faction_id = 'wild', city_id = 'zhongshan',
    notes = '《张燕传》载黑山诸部活跃于常山和中山等地。190 年讨董剧本以中山在野身份表示黑山驻地。'
WHERE (id, officer_id, event_year, event_month, event_kind, loyalty, notes) =
      ('ctk_start_ctk_5f20_71d5', 'ctk_5f20_71d5', 190, 1, 'Appear', 76,
       'Characters_of_the_Three_Kingdoms 导入人物初始登场事件')
  AND faction_id IS NULL AND city_id IS NULL AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id,
  requires_defeated_faction_id, notes)
SELECT 'review_100_zhang_yan_serves_cao', 'ctk_5f20_71d5', 205, 4, 'ServeFaction',
       'cao_cao', 'ye', 'yellow_turban', '《武帝纪》载建安十年四月张燕率众归曹。游戏在黄巾失去全部城池后安排他赴邺。'
WHERE EXISTS (
    SELECT 1 FROM officer_life_events WHERE id = 'ctk_start_ctk_5f20_71d5'
      AND faction_id = 'wild' AND city_id = 'zhongshan' AND event_year = 190
)
ON CONFLICT DO NOTHING;
