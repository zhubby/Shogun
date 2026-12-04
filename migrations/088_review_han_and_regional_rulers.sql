WITH profiles(id, old_biography, biography, notes) AS (VALUES
 ('ctk_5218_5b8f',
  '刘宏是汉灵帝，出身河间王家，以解渎亭侯入继皇位。其朝发生第二次党锢，后因黄巾起义大赦党人。晚年设置西园军，死后何进与宦官的争权迅速激化。',
  '刘宏出自河间王一支，世袭解渎亭侯。汉桓帝无子，窦太后与窦武迎刘宏入京，168 年正月即位。窦武、陈蕃谋诛宦官失败，次年党锢扩大。184 年黄巾起事，刘宏采纳吕强的建议，赦免党人并派军平叛。188 年，他设置西园八校尉，由蹇硕统领。189 年四月，他病逝于南宫嘉德殿，皇子刘辩继位。',
  '《灵帝纪》记即位时年十二、卒时年三十四，两种虚岁折算相差一年。游戏沿用约 156 年生，入京即位与去世的月份从本纪。'),
 ('han_xian_di',
  '刘协字伯和，汉灵帝与王美人之子。董卓废刘辩后立他为帝。他历经迁都长安与东归，后由曹操迎至许。220年禅位曹丕，受封山阳公，青龙二年卒。',
  '刘协字伯和，是汉灵帝与王美人之子。王美人遇害后，刘协由董太后抚养，先封渤海王，后改封陈留王。189 年九月，董卓废少帝刘辩，拥立刘协。次年朝廷迁往长安。李傕、郭汜内斗时，刘协辗转东归，196 年由曹操迎都许县。220 年十月，刘协禅位于曹丕，随后受封山阳公，居河内山阳的浊鹿城。234 年三月去世，八月以汉天子礼葬于禅陵。',
  '山阳公封地在河内郡，游戏地图上的山阳城属山阳郡。剧本以 181 年洛阳为皇子登场安排，朝廷的驻地随剧本城池归属处理。'),
 ('dong_zhuo',
  '董卓字仲颖，陇西临洮人。早年在西北从军，灵帝末被召领兵入洛阳，废少帝而立献帝。关东军起兵后，董卓迫使朝廷迁长安，后来被王允、吕布谋杀。',
  '董卓字仲颖，陇西临洮人。早年为羽林郎，随张奂在并州作战，后在凉州领兵。何进为迫使何太后同意诛除宦官，召董卓率兵入京。何进遇害后，董卓入洛阳，收并何进旧部及丁原部兵，废刘辩而立刘协。关东诸侯起兵后，董卓使朝廷西迁长安，并焚毁洛阳宫室。192 年四月，王允、士孙瑞与吕布等人合谋，董卓在长安宫门被杀。',
  '生年缺载，约 132 年为游戏估值。180 年安定的割据形势及早年驻地属于剧本安排。初平三年四月遇害见《献帝纪》。'),
 ('lu_bu',
  '吕布字奉先，五原九原人。早先受丁原任用，转从董卓后又在王允谋划下诛董。辗转离开长安后，曾与曹操争兖州，又夺徐州。下邳被曹操围破，吕布被处死。',
  '吕布字奉先，五原郡九原人。早年任丁原主簿，随丁原入洛阳。董卓引诱吕布杀丁原，又认吕布为义子。192 年，吕布与王允合谋诛杀董卓。李傕等攻入长安后，他先后依附袁术、袁绍、张杨。张邈和陈宫迎他入兖州，与曹操争夺濮阳。吕布败投刘备，随后夺取下邳。曹操围城，引水灌城，吕布被部下出卖，城破后与陈宫、高顺同被处死。',
  '生年缺载，约 156 年为游戏估值。《献帝纪》记建安三年十二月遇害，折合公历为 199 年初，游戏记为 199 年一月。早年濮阳是剧本部署，入据兖州发生在 194 年。'),
 ('shi_xie',
  '士燮字威彦，苍梧广信人。早年在京师受学，后任交趾太守，在汉末动乱中维系地方秩序。孙权派步骘入交州后，他接受孙权方面节制，仍长期掌交趾。',
  '士燮字威彦，苍梧广信人。早年在京师从刘陶学《左氏春秋》，举孝廉后任尚书郎，又历任巫县令、交趾太守。交州动乱期间，他与兄弟分掌数郡。汉廷授他绥南中郎将，督七郡，他仍遣使进贡。210 年步骘出任交州刺史，士燮率兄弟接受孙权方面节制，继续在交趾任事。226 年去世，交趾随后发生士徽拒绝交接太守之事。',
  '生年由本传所记享年九十折算，卒月缺载。180 年士燮在交趾的辖地和独立开局为剧本配置，后续册封与进贡见《士燮传》。')
)
UPDATE officers
SET biography = profiles.biography, notes = profiles.notes
FROM profiles
WHERE officers.id = profiles.id AND officers.biography = profiles.old_biography
  AND officers.notes LIKE '史料依据为《%';

UPDATE officers SET birth_year_estimated = 1
WHERE id = 'ctk_5218_5b8f' AND birth_year = 156 AND birth_year_estimated = 0;

WITH sources(officer_id, book, chapter, title, note) AS (VALUES
 ('ctk_5218_5b8f', 'houhanshu', '008', '《后汉书》卷八，孝灵帝纪', '载解渎亭侯入继、党锢、赦党人、置西园八校尉及去世年月。'),
 ('ctk_5218_5b8f', 'houhanshu', '078', '《后汉书》卷七十八，吕强传', '载吕强为应对黄巾事变建议赦免党人。'),
 ('han_xian_di', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '载封王、即位、西迁、东归、迁许、逊位及卒葬。'),
 ('han_xian_di', 'houhanshu', '010b', '《后汉书》卷十下，灵思何皇后纪', '载王美人生皇子刘协，死后由董太后抚养刘协。'),
 ('han_xian_di', 'sanguozhi', '002', '《三国志》卷二，文帝纪', '载延康元年十月受禅，十一月奉汉帝为山阳公。'),
 ('dong_zhuo', 'sanguozhi', '006', '《三国志》卷六，董卓传', '载董卓边军官历、入京、废立、迁都及遇害。'),
 ('dong_zhuo', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '载初平元年迁都、三年四月辛巳诛董卓。'),
 ('dong_zhuo', 'houhanshu', '072', '《后汉书》卷七十二，董卓传', '载董卓在长安入宫时被杀与宗族清算。'),
 ('lu_bu', 'sanguozhi', '007', '《三国志》卷七，吕布传', '载师事丁原、归董诛董、转投诸侯、兖徐争夺及下邳兵败。'),
 ('lu_bu', 'houhanshu', '009', '《后汉书》卷九，孝献帝纪', '载建安三年十二月癸酉下邳之败。'),
 ('shi_xie', 'sanguozhi', '049', '《三国志》卷四十九，士燮传', '载学业、官历、交趾治理、接受步骘节制和黄武五年卒。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_088', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
           ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102'
       END || '/OEBPS/Text/' || chapter || '.htm',
       'High', note
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET event_year = 168, faction_id = 'han_court', city_id = 'luoyang',
    notes = '《灵帝纪》记建宁元年正月自河间入京即位。'
WHERE id = 'ctk_start_ctk_5218_5b8f'
  AND (event_year, event_month, event_kind, notes) =
      (174, 1, 'Appear', 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件')
  AND faction_id IS NULL AND city_id IS NULL;

UPDATE officer_life_events
SET event_year = 181,
    notes = '《何皇后纪》记光和四年王美人生刘协。出生月份缺载，游戏用年初洛阳登记。'
WHERE id = 'start_han_xian_di'
  AND (event_year, event_month, event_kind, faction_id, city_id, notes) =
      (199, 1, 'Appear', 'han_court', 'luoyang', '根据第一版历史目录生成的初始登场事件');

WITH dates(id, year, month, note) AS (VALUES
 ('chronology_016_death_ctk_5218_5b8f', 189, 4, '《灵帝纪》记中平六年四月丙辰，帝崩于南宫嘉德殿。'),
 ('death_han_xian_di', 234, 3, '《献帝纪》记青龙二年三月庚寅，山阳公薨。'),
 ('death_dong_zhuo', 192, 4, '《献帝纪》记初平三年四月辛巳，诛董卓。'),
 ('death_lu_bu', 199, 1, '《献帝纪》记建安三年十二月癸酉，折合公历为 199 年初。'),
 ('death_shi_xie', 226, 12, '《士燮传》记黄武五年卒，卒月缺载，游戏取岁末。')
)
UPDATE officer_life_events
SET event_month = dates.month, notes = dates.note
FROM dates
WHERE officer_life_events.id = dates.id
  AND (event_year, event_month, event_kind) = (dates.year, 12, 'Die')
  AND notes IN ('根据人物死亡年生成的离场事件',
                '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。');

UPDATE officer_life_events
SET notes = '《士燮传》记京师求学、入仕及交趾任职。具体赴任年未载，155 年登场及驻地为剧本安排。'
WHERE id = 'start_shi_xie' AND (event_year, event_month, event_kind) = (155, 1, 'Appear')
  AND notes = '根据第一版历史目录生成的初始登场事件';

UPDATE officer_life_events
SET notes = '吕布早年在并州供职。174 年登场及所列驻地为游戏安排。'
WHERE id = 'start_lu_bu' AND (event_year, event_month, event_kind) = (174, 1, 'Appear')
  AND notes = '根据第一版历史目录生成的初始登场事件';
