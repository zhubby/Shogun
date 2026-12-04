WITH profiles(id, old_biography, biography, notes) AS (VALUES
 ('chen_wu',
  '陈武字子烈，庐江松滋人。早年从孙策渡江，在江东战事中领兵有功；孙权继位后任偏将军。建安二十年随孙权攻合肥，交战中身亡。',
  '陈武字子烈，庐江松滋人。他十八岁时在寿春拜见孙策，跟随孙策渡江，以战功获任别部司马。孙策击败刘勋后，从新附的庐江人中挑选精兵，由陈武率领。孙权接掌江东，命他统领五校，后升偏将军。215 年陈武随孙权进攻合肥，奋战而死。孙权亲临葬礼。',
  '生年缺载。180 年合肥是剧本部署。游戏约取 195 年为早期追随孙策的排期，200 年和 208 年开局沿用庐江驻地。215 年合肥战事的确切卒月缺载，游戏取岁末。'),
 ('dong_xi',
  '董袭字元代，会稽余姚人。随孙策平江东，孙权时期随军讨黄祖，曾斩断拦江大索。濡须军中遇暴风，他坚持留守所在大船，船覆而死。',
  '董袭字元代，会稽余姚人。孙策进入会稽时，董袭在高迁亭迎接，受任门下贼曹。他随孙策平定山阴的黄龙罗、周勃，后来参与攻皖城和江夏。孙策死后，吴夫人忧虑江东局势，董袭向她陈说江东的形势与人事，劝她安心。208 年，董袭随军讨黄祖，破开沔口的船障。曹操后来进攻濡须，董袭率船守口，大风中船覆而死。',
  '生年缺载。180 年丹阳为剧本驻地，归孙策的 196 年为游戏排期。传中仅记死于濡须战事，游戏参照建安二十一年冬至二十二年春曹操进兵的记载，将卒年估为 217 年，月份排在二月。'),
 ('yan_jun',
  '严畯字曼才，彭城人，避乱江东后被孙权任用。鲁肃死后，孙权一度拟令他统其兵，他自陈不擅军事而辞。后来曾任卫尉、尚书令，以经学和文辞见长。',
  '严畯字曼才，彭城人，熟悉《诗》《书》《三礼》，也喜好文字学。他避乱江东，与诸葛瑾、步骘交好，经张昭举荐，任骑都尉、从事中郎。鲁肃去世后，孙权想让严畯接领其部，镇守陆口。严畯自陈不熟悉军务，反复推辞，孙权最终同意。严畯后来任卫尉，出使蜀汉，受到诸葛亮礼遇。他因向友人刘颖通报孙权追捕的消息而被免职，此后复任尚书令。裴注引《吴书》载他去世时年七十八。著有《孝经传》《潮水论》。',
  '确切生卒年和最初任官时间缺载。游戏约取 200 年正月登场，200 年至 220 年剧本以豫章作为分配的驻地。陆口督任在他推辞后取消，档案记其拒领一事。'),
 ('ctk_5f20_5f25',
  '张弥为孙权所任太常。嘉禾二年，他与许晏奉九锡、使节入辽东，拟封公孙渊为燕王。公孙渊转而向魏示好，杀张弥、许晏并送其首级给魏。',
  '张弥在孙吴任太常。233 年三月，孙权派他与执金吾许晏、将军贺达等渡海赴辽东，携封册、九锡和礼物，准备册封公孙渊为燕王。张弥、许晏抵达襄平后，公孙渊先拆散使团，随后杀害张弥等人，扣留物资，将首级献给曹魏。魏明帝于同年十二月加授公孙渊官爵。',
  '字、籍贯、生年和任太常时间缺载。游戏以 233 年三月奉命出使为登场节点，建业为出发编组驻地。《明帝纪》在十二月记首级送魏，游戏以该月登记卒事。'),
 ('ctk_5f20_627f_32',
  '张承字仲嗣，张昭长子。早年与诸葛瑾、步骘、严畯相交，孙权征为西曹掾。任长沙西部都尉，后任濡须都督、奋威将军，封都乡侯。',
  '张承字仲嗣，彭城人，是张昭长子。少时与诸葛瑾、步骘、严畯相交。孙权任骠骑将军后，辟张承为西曹掾，后任他为长沙西部都尉。张承平定当地叛乱，招募兵士，后来出任濡须都督、奋威将军，封都乡侯。他举荐蔡款、谢景等人。234 年随孙韶出兵广陵、淮阳。张承后来娶诸葛瑾之女，两人的女儿嫁给孙和。244 年去世，年六十七，谥定侯。',
  '按本传所载享年及裴松之所述与诸葛瑾相差四岁推算，生年约 178 年。220 年长沙为游戏排期，234 年丹阳代表濡须江防驻地。卒月缺载，游戏取岁末。'),
 ('ctk_5f20_7ea6',
  '张约任吴散骑常侍。孙峻计划在宫中杀诸葛恪时，他与朱恩先行传警。诸葛恪遇袭之际，张约持刀反击孙峻，自己也受重伤。',
  '张约是孙吴的散骑常侍。253 年，孙峻准备在宫宴上杀死诸葛恪，张约与朱恩等人秘密写信，提醒诸葛恪宴席布置异常。诸葛恪仍然赴宴。孙峻袭击诸葛恪时，张约从旁出手阻拦，伤及孙峻左手，自己也被孙峻砍断右臂。张约后来的行踪缺载。',
  '字、籍贯和生卒年缺载。220 年生为游戏估值，253 年十月依宫宴事见于本传的月份安排在建业登场。'),
 ('ctk_5f20_8c61',
  '张象在孙吴末年任游击将军。西晋灭吴时，孙皓命他率水军拦截东下的王濬，张象部见晋军势盛而降。',
  '张象在孙吴末年任游击将军。280 年，晋将王濬率水军沿江东下，进抵建业附近的三山。吴主孙皓遣张象率舟师迎战，张象部见到晋军旗号便投降。王濬随后到达石头城，孙皓出降。张象此后的任事与结局缺载。',
  '字、籍贯和生卒年缺载。235 年生为原有游戏估值。游戏取 280 年三月的战事排期，以建业代表三山。'),
 ('da_qiao',
  '大乔是桥公长女。孙策和周瑜攻取皖城后，孙策纳大乔，周瑜纳小乔。史书在周瑜传中合记二女，未记大乔此后的经历。',
  '大乔是桥公二女中的姐姐。199 年，孙策与周瑜攻下皖城，孙策纳大乔，周瑜纳小乔。《江表传》还记下孙策与周瑜谈及二女战乱中流离的故事。史籍关于大乔的记载到此为止。后来的《三国演义》借二乔写诸葛亮游说周瑜抗曹。',
  '《周瑜传》写作大桥，游戏沿用通称大乔。本人名字、籍贯及生卒年缺载。游戏于攻皖之年岁末登记，建业为剧本驻地。'),
 ('xiao_qiao',
  '小乔是桥公次女。孙策和周瑜攻取皖城后，周瑜纳小乔，孙策纳大乔。在周瑜本传之外，她的后续个人经历缺乏直接记载。',
  '小乔是桥公二女中的妹妹。199 年皖城被孙策和周瑜攻取后，周瑜纳小乔，孙策纳其姐大乔。《周瑜传》只简述她的这段经历。《三国演义》另写诸葛亮以铜雀台和二乔的话激周瑜决意抗曹，小乔是这段说辞中提到的周瑜妻子。',
  '《周瑜传》写作小桥，游戏沿用通称小乔。本人名字、籍贯及生卒年缺载。游戏于攻皖之年岁末登记，庐江是 200 年至 220 年剧本的驻地。'),
 ('quan_huijie',
  '全惠解是全尚之女，嫁吴主孙亮。孙亮即位后立她为皇后，全氏家族一度显贵。孙亮被废后她随之迁居，吴亡后才得返回。',
  '全惠解是全尚之女。孙鲁班劝孙权为孙亮聘全氏，250 年孙亮立为太子时纳她为妃。孙亮即位后，在 253 年正月立全氏为皇后，她的父族一时显贵。258 年孙綝废孙亮为会稽王，孙亮后来被贬为候官侯，全氏随之赴候官。裴注引《吴录》记全氏在吴亡后方才返回，卒于西晋永宁年间。',
  '名字见裴注引《吴录》。生年、卒年及吴亡后所归之地缺载。游戏按 250 年十一月立太子时安排登场。会稽城也作为候官阶段的地图驻地。'),
 ('lady_wu_guotai',
  '吴国太见于《三国演义》。小说写她在甘露寺相看刘备，认可孙夫人与刘备的婚事，由此介入孙刘联姻。',
  '吴国太是《三国演义》中孙氏家族的长辈，小说写她为吴夫人的妹妹、孙夫人的母亲。孙权为是否迎降曹操而迟疑时，她转述姐姐的遗言，劝孙权请周瑜商议。孙刘联姻一节中，她在甘露寺会见刘备，斥责孙权等私设伏兵，主张将女儿许配给刘备。',
  '此人物取自《三国演义》第四十四、五十四至五十五回。游戏按赤壁议事的小说情节约取 208 年正月登场，以建业表示孙氏驻地。小说未记其生卒年月。')
)
UPDATE officers
SET biography = profiles.biography, notes = profiles.notes
FROM profiles
WHERE officers.id = profiles.id AND officers.biography = profiles.old_biography
  AND (officers.notes LIKE '史料依据为《三国志》卷%'
       OR officers.notes LIKE '史料依据为《晋书》卷%'
       OR officers.notes LIKE '演义依据为《三国演义》第五十四回%');

UPDATE officers
SET death_year = 217, death_year_estimated = 1
WHERE id = 'dong_xi' AND death_year IS NULL AND death_year_estimated = 0;

UPDATE officers
SET birth_year = 178, native_place = '彭城'
WHERE id = 'ctk_5f20_627f_32' AND birth_year = 177 AND birth_year_estimated = 1
  AND native_place = '徐州彭城郡彭城县';

WITH sources(officer_id, chapter, title, note) AS (VALUES
 ('chen_wu', '055', '《三国志》卷五十五，陈武传', '载寿春谒孙策、渡江任别部司马、统领五校及合肥战殁。'),
 ('chen_wu', '047', '《三国志》卷四十七，吴主传', '载建安二十年孙权从陆口出兵合肥。'),
 ('dong_xi', '055', '《三国志》卷五十五，董袭传', '载从孙策入会稽、助吴夫人安定人心、攻黄祖与濡须船覆。'),
 ('dong_xi', '047', '《三国志》卷四十七，吴主传', '载建安二十一年冬至二十二年春濡须战事，游戏据此估算卒年。'),
 ('yan_jun', '053', '《三国志》卷五十三，严畯传', '载学业、张昭荐举、辞代鲁肃、出使蜀汉以及所著书名。'),
 ('ctk_5f20_5f25', '047', '《三国志》卷四十七，吴主传', '载嘉禾二年三月张弥等奉命入辽东及被公孙渊杀害。'),
 ('ctk_5f20_5f25', '008', '《三国志》卷八，公孙渊传', '载公孙渊杀吴使，裴注引《魏略》存其上表。'),
 ('ctk_5f20_5f25', '003', '《三国志》卷三，明帝纪', '载青龙元年十二月公孙渊送张弥、许晏首级至魏。'),
 ('ctk_5f20_627f_32', '052', '《三国志》卷五十二，张昭传附张承', '载历任官职、荐举、婚配及卒时年龄。裴注比较张承与诸葛瑾的年龄。'),
 ('ctk_5f20_627f_32', '047', '《三国志》卷四十七，吴主传', '载嘉禾三年孙韶与张承出兵广陵、淮阳。'),
 ('ctk_5f20_7ea6', '064', '《三国志》卷六十四，诸葛恪传', '载建兴二年宫宴之变中张约与朱恩密告诸葛恪及张约受伤。'),
 ('ctk_5f20_7ea6', '048', '《三国志》卷四十八，孙亮传', '载建兴二年冬十月孙峻杀诸葛恪。'),
 ('da_qiao', '054', '《三国志》卷五十四，周瑜传', '载攻皖后孙策纳大桥、周瑜纳小桥。'),
 ('xiao_qiao', '054', '《三国志》卷五十四，周瑜传', '载周瑜在攻取皖城后纳小桥。'),
 ('quan_huijie', '050', '《三国志》卷五十，孙亮全夫人传', '载其为全尚女，随孙亮迁候官，惠解之名与永宁年间去世见裴注《吴录》。'),
 ('quan_huijie', '048', '《三国志》卷四十八，孙亮传', '载孙权为太子孙亮纳全氏为妃，孙亮即位后于建兴二年正月立她为皇后，后来被废为会稽王。'),
 ('quan_huijie', '047', '《三国志》卷四十七，吴主传', '载赤乌十三年十一月立孙亮为太子。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_109', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH sources(officer_id, chapter, title, note) AS (VALUES
 ('da_qiao', '420', '《三国演义》第四十四回', '诸葛亮以大乔、小乔为激周瑜的说辞。'),
 ('xiao_qiao', '420', '《三国演义》第四十四回', '小说中周瑜在孔明谈到二乔后自陈小乔为妻。'),
 ('lady_wu_guotai', '420', '《三国演义》第四十四回', '吴国太转述姐姐的遗言，劝孙权征询周瑜。'),
 ('lady_wu_guotai', '430', '《三国演义》第五十四回', '吴国太在甘露寺相看刘备，责问伏兵，许下婚事。'),
 ('lady_wu_guotai', '431', '《三国演义》第五十五回', '孙权向周瑜称婚事由母亲力主，叙刘备在孙氏居留。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_109', title,
       'https://github.com/Ancient-China-Books/sanguoyanyi/blob/761813427eb5685c395804493f9fbd7ad8dc7d8d/OEBPS/Text/' || chapter || '.html',
       'Low', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
VALUES
 ('ctk_5f20_8c61', 'service_chronology_109', '《晋书》卷四十二，王濬传',
  'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1172.html',
  'High', '载张象为游击将军，奉命率舟军抵御王濬，其部在三山投降。'),
 ('ctk_5f20_8c61', 'service_chronology_109', '《晋书》卷三，武帝纪',
  'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html',
  'High', '载太康元年三月王濬率水军抵达建业石头城。')
ON CONFLICT DO NOTHING;

WITH openings(id, year, month, city_id, note) AS (VALUES
 ('chen_wu', 195, 1, 'jianye', '本传载陈武在寿春谒孙策，随军东渡。游戏取 195 年正月为排期，建业代表江东驻地。'),
 ('dong_xi', 196, 1, 'kuaiji', '本传载董袭在高迁亭迎孙策，拜门下贼曹。游戏约取 196 年正月，以会稽为驻地。'),
 ('yan_jun', 200, 1, 'jianye', '本传载张昭举荐给孙权，年月缺载。游戏约取 200 年正月。'),
 ('da_qiao', 199, 12, 'jianye', '《周瑜传》载孙策攻皖后纳大桥。游戏取岁末，以建业为驻地。'),
 ('xiao_qiao', 199, 12, 'jianye', '《周瑜传》载周瑜攻皖后纳小桥。游戏取岁末，随后按剧本分配驻地。'),
 ('lady_wu_guotai', 208, 1, 'jianye', '《三国演义》第四十四回写吴国太劝孙权召周瑜议事。游戏在 208 年开局安排登场。'),
 ('quan_huijie', 250, 11, 'jianye', '《吴主传》记赤乌十三年十一月立孙亮为太子。《孙亮传》载同次立全氏为妃。')
)
UPDATE officer_life_events AS event
SET event_year = openings.year, event_month = openings.month,
    city_id = openings.city_id, notes = openings.note
FROM openings
WHERE event.id = 'expansion_003_start_' || openings.id AND event.officer_id = openings.id
  AND (event.event_year, event.event_month, event.event_kind, event.faction_id, event.city_id, event.notes) =
      (190, 1, 'Appear', 'sun_quan', 'jianye', 'expansion_003 扩充人物初始登场事件');

WITH openings(id, old_year, year, month, city_id, note) AS (VALUES
 ('ctk_5f20_5f25', 190, 233, 3, 'jianye', '嘉禾二年三月，太常张弥奉孙权命出使辽东，游戏以建业为编组地。'),
 ('ctk_5f20_627f_32', 195, 220, 1, 'changsha', '《张昭传》载张承先为孙权西曹掾，后任长沙西部都尉。游戏约取 220 年正月。'),
 ('ctk_5f20_7ea6', 253, 253, 10, 'jianye', '建兴二年十月，散骑常侍张约在建业宴变中护卫诸葛恪。'),
 ('ctk_5f20_8c61', 270, 280, 3, 'jianye', '太康元年三月，张象在吴末迎击王濬。游戏用建业代表三山。')
)
UPDATE officer_life_events AS event
SET event_year = openings.year, event_month = openings.month,
    faction_id = 'sun_quan', city_id = openings.city_id, notes = openings.note
FROM openings
WHERE event.id = 'ctk_start_' || openings.id AND event.officer_id = openings.id
  AND (event.event_year, event.event_month, event.event_kind) = (openings.old_year, 1, 'Appear')
  AND event.faction_id IS NULL AND event.city_id IS NULL
  AND event.notes IN ('Characters_of_the_Three_Kingdoms 导入人物初始登场事件',
                      '人物校订024：按史载活动时期或家族代际设定玩法登场年。');

DELETE FROM scenario_officer_postings
WHERE scenario_id IN ('ad200', 'ad208', 'ad220')
  AND faction_id = 'sun_quan' AND source_city_id = 'jianye'
  AND ((officer_id, city_id) IN (('dong_xi', 'kuaiji'), ('quan_huijie', 'wu'))
       OR (officer_id = 'chen_wu' AND city_id = 'lujiang' AND scenario_id = 'ad220'));

WITH deaths(id, year, note) AS (VALUES
 ('ctk_5f20_5f25', 233, '《明帝纪》青龙元年十二月载公孙渊送张弥等首级至魏，游戏取该月登记。'),
 ('ctk_5f20_627f_32', 244, '《张昭传》载张承赤乌七年卒，具体月份缺载，游戏取岁末。')
)
UPDATE officer_life_events AS event
SET notes = deaths.note
FROM deaths
WHERE event.id = 'chronology_016_death_' || deaths.id AND event.officer_id = deaths.id
  AND (event.event_year, event.event_month, event.event_kind, event.notes) =
      (deaths.year, 12, 'Die', '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。');

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
VALUES
 ('review_109_chen_wu_death', 'chen_wu', 215, 12, 'Die', NULL, NULL,
  '《陈武传》载陈武于建安二十年合肥战死，具体月份缺载，游戏取岁末。'),
 ('review_109_dong_xi_death', 'dong_xi', 217, 2, 'Die', NULL, NULL,
  '《董袭传》载濡须船覆而死，游戏参照 216 年冬至 217 年春战事，约取 217 年二月。'),
 ('review_109_zhang_cheng_ruxu', 'ctk_5f20_627f_32', 229, 9, 'MoveToCity', 'sun_quan', 'danyang',
  '《张昭传》记张承后为濡须都督，年月缺载。游戏取迁都建业时段，以丹阳代表濡须江防驻地。'),
 ('review_109_quan_kuaiji', 'quan_huijie', 258, 9, 'MoveToCity', 'sun_quan', 'kuaiji',
  '《孙亮传》记太平三年九月孙亮被废为会稽王，游戏以会稽表示全氏随迁及后续候官驻地。')
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET confidence = 'High', notes = '《周瑜传》载攻皖后孙策纳大桥，周瑜纳小桥。', source = 'service_chronology_109'
WHERE relationship_kind = 'Spouse' AND source = 'manual_curated' AND confidence = 'Medium'
  AND (source_officer_id, target_officer_id) IN (
      ('da_qiao', 'sun_ce'), ('sun_ce', 'da_qiao'), ('xiao_qiao', 'zhou_yu'), ('zhou_yu', 'xiao_qiao'));

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('da_qiao', 'xiao_qiao', 'Sibling', 'High', '《周瑜传》合载桥公二女。', 'service_chronology_109'),
 ('xiao_qiao', 'da_qiao', 'Sibling', 'High', '《周瑜传》合载桥公二女。', 'service_chronology_109'),
 ('lady_wu_guotai', 'lady_sun', 'ParentChild', 'Low', '《三国演义》第五十四回以孙夫人为吴国太之女。', 'service_chronology_109'),
 ('lady_sun', 'lady_wu_guotai', 'ParentChild', 'Low', '《三国演义》第五十四回以吴国太为孙夫人之母。', 'service_chronology_109'),
 ('ctk_5f20_627f_32', 'zhang_zhao', 'ParentChild', 'High', '《张昭传》载张承为张昭长子。', 'service_chronology_109')
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET confidence = 'High', notes = '《张昭传》载张承为张昭长子。', source = 'service_chronology_109'
WHERE (source_officer_id, target_officer_id, relationship_kind, source, confidence) =
      ('zhang_zhao', 'ctk_5f20_627f_32', 'ParentChild', 'characters_of_the_three_kingdoms', 'Medium');

INSERT INTO officer_tags (officer_id, tag_id)
VALUES ('chen_wu', 'role:general'), ('dong_xi', 'role:general'), ('yan_jun', 'role:scholar'),
       ('ctk_5f20_627f_32', 'role:general'), ('ctk_5f20_8c61', 'role:general')
ON CONFLICT DO NOTHING;
