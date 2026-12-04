WITH profiles(id, old_biography, old_notes, biography, notes) AS (VALUES
 ('ctk_5f20_82de',
  '张苞是张飞长子，早逝，张飞爵位后来由次子张绍承袭。张苞之子张遵在蜀汉为尚书，蜀亡前死于绵竹。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。演义有北伐、坠涧等扩写。确切生年缺载，采用代际游戏估值。',
  '张苞是张飞长子、张绍之兄。《三国志》记他早夭，张飞的西乡侯爵位由次子张绍承袭。张苞之子张遵后来任蜀汉尚书，263 年随诸葛瞻在绵竹抵御邓艾，战死。',
  '本传缺载张苞的字、生卒年月和任官。档案籍贯沿用张氏家族籍贯，200 年生与 217 年登场属于游戏估值。小说写他随军北伐，坠涧受伤后病逝。'),
 ('ctk_5f20_8fbe',
  '张达与范疆同为张飞帐下。刘备准备东征孙吴时，二人杀张飞，携首级逃往孙权一方。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。本传未写具体行刺因由及二人最后结局，演义另有情节。',
  '张达是张飞部下。221 年六月，张飞即将率军由阆中前往江州与刘备会合，张达与同营将领范疆将他杀害，随后前往孙权一方。《三国志》未交代张达随后在江东的任职和结局。',
  '张达的籍贯、字与生卒年缺载。游戏取《先主传》所载章武元年六月作为首次登场月，以梓潼代表阆中。次月记入奔吴履历，江陵为孙吴西部的地图据点，具体抵达时间和地点缺载。'),
 ('ctk_5f20_9075',
  '张遵为张苞之子、张飞之孙，仕蜀汉为尚书。魏伐蜀时，他随诸葛瞻迎击邓艾，263年死于绵竹一役。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。旧160年不合家系与263年活动年代，采用代际游戏估值。',
  '张遵是张苞之子、张飞之孙，任蜀汉尚书。263 年，邓艾由阴平道入蜀，诸葛瞻退守绵竹。张遵随诸葛瞻迎击邓艾，战死于绵竹。',
  '生年和开始任尚书的年月缺载，225 年生与约 250 年在成都登场属于游戏估值。史书将绵竹之战记于 263 年冬，游戏依同役人物的履历取岁末。籍贯栏沿用张氏家族籍贯。'),
 ('xiahou_ji',
  '史料只称夏侯氏，为夏侯渊从女，少年时离家打柴，为张飞所得并成为其妻。她所生女儿后来成为刘禅皇后；夏侯渊死后，她曾请予安葬。',
  '史料依据为《三国志》卷九，魏书九　诸夏侯曹传第九。事见《夏侯渊传》裴注引《魏略》。夏侯姬是后世通名。 出场校订018：以汉末张飞家族班底安排；不把游戏成年年龄当作史实。游戏出场年200；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '夏侯氏是夏侯渊的从女、夏侯霸的从妹。裴松之注引《魏略》记建安五年，她年约十三四岁，在本郡外出采樵时为张飞所得，随后成为张飞的妻子。她所生的女儿后来成为刘禅皇后。219 年夏侯渊在汉中战死，她请求安葬夏侯渊。',
  '《魏略》只称夏侯氏，夏侯姬为游戏采用的通称。两位张皇后的传记记其父为张飞，《魏略》未指明所生女儿是哪一位。生卒年未详。游戏以 200 年下邳代表张飞家眷的开局部署，月份及驻地为剧本安排。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profiles.old_biography
                     THEN profiles.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profiles.old_notes
                 THEN profiles.notes ELSE officers.notes END
FROM profiles
WHERE officers.id = profiles.id
  AND (officers.biography = profiles.old_biography OR officers.notes = profiles.old_notes);

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('ctk_5f20_82de', '036.htm', '《三国志》卷三十六，张飞传', '载张苞为长子、早夭，张绍继承父爵，以及张苞之子张遵的仕历。'),
 ('ctk_5f20_8fbe', '036.htm', '《三国志》卷三十六，张飞传', '载张达、范疆为张飞部下，张飞准备自阆中赴江州时遇害，二人随后奔孙权。'),
 ('ctk_5f20_8fbe', '032.htm', '《三国志》卷三十二，先主传', '载章武元年六月张飞为左右所害，七月刘备东征。'),
 ('ctk_5f20_9075', '036.htm', '《三国志》卷三十六，张飞传', '载张遵是张苞之子，官为尚书，随诸葛瞻在绵竹战死。'),
 ('ctk_5f20_9075', '028.htm', '《三国志》卷二十八，邓艾传', '载邓艾在绵竹击败诸葛瞻、张遵等人。'),
 ('ctk_5f20_9075', '033.htm', '《三国志》卷三十三，后主传', '载蜀汉末年绵竹战事发生于 263 年冬。'),
 ('xiahou_ji', '009.htm', '《三国志》卷九，夏侯渊传附夏侯霸', '裴注引《魏略》，记夏侯氏在建安五年成为张飞妻子，曾请求安葬夏侯渊。'),
 ('xiahou_ji', '034.htm', '《三国志》卷三十四，敬哀皇后传及张皇后传', '两位张皇后的父系见本卷。《魏略》仅记夏侯氏所生一女后来成为刘禅皇后。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_098', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter,
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officers
SET birth_year = NULL, birth_year_estimated = 0
WHERE id = 'ctk_5f20_8fbe' AND birth_year = 160 AND birth_year_estimated = 1;

UPDATE officer_life_events
SET event_year = 221, event_month = 6, faction_id = 'liu_bei', city_id = 'zitong',
    notes = '《张飞传》载张达原为张飞帐下将。游戏以《先主传》载张飞遇害的月份安排登场，梓潼代表阆中。'
WHERE id = 'ctk_start_ctk_5f20_8fbe' AND officer_id = 'ctk_5f20_8fbe'
  AND (event_year, event_month, event_kind, loyalty, notes) =
      (190, 1, 'Appear', 76, 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件')
  AND faction_id IS NULL AND city_id IS NULL AND requires_defeated_faction_id IS NULL;

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT 'review_098_zhang_da_sun_quan', officer_id, 221, 7, 'ServeFaction', 'sun_quan', 'jiangling',
       '《张飞传》载张达与范疆杀害张飞后奔孙权。抵达年月和地点缺载，游戏取次月及江陵代表奔吴。'
FROM officer_life_events
WHERE id = 'ctk_start_ctk_5f20_8fbe' AND officer_id = 'ctk_5f20_8fbe'
  AND (event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) =
      (221, 6, 'Appear', 'liu_bei', 'zitong', 76,
       '《张飞传》载张达原为张飞帐下将。游戏以《先主传》载张飞遇害的月份安排登场，梓潼代表阆中。')
  AND requires_defeated_faction_id IS NULL
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET faction_id = 'liu_bei', city_id = 'chengdu',
    notes = '《张飞传》记张苞之子张遵在蜀汉任尚书，任官年月缺载。游戏约取 250 年从成都入局。'
WHERE id = 'ctk_start_ctk_5f20_9075' AND officer_id = 'ctk_5f20_9075'
  AND (event_year, event_month, event_kind, loyalty, notes) =
      (250, 1, 'Appear', 76, '人物校订024：按史载活动时期或家族代际设定玩法登场年。')
  AND faction_id IS NULL AND city_id IS NULL AND requires_defeated_faction_id IS NULL;

UPDATE officer_life_events
SET notes = '《张飞传》《邓艾传》均载张遵战死于绵竹。《后主传》系战事于 263 年冬，游戏取岁末登记。'
WHERE id = 'chronology_016_death_ctk_5f20_9075' AND officer_id = 'ctk_5f20_9075'
  AND (event_year, event_month, event_kind, notes) =
      (263, 12, 'Die', '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。')
  AND faction_id IS NULL AND city_id IS NULL AND loyalty IS NULL
  AND requires_defeated_faction_id IS NULL;

UPDATE officer_life_events
SET faction_id = 'liu_bei', city_id = 'zitong',
    notes = '《张飞传》记张苞为张飞长子、早夭，年月缺载。游戏按家族代际于 217 年登场，以梓潼代表巴西驻地。'
WHERE id = 'ctk_start_ctk_5f20_82de' AND officer_id = 'ctk_5f20_82de'
  AND (event_year, event_month, event_kind, loyalty, notes) =
      (217, 1, 'Appear', 76, '人物校订024：按史载活动时期或家族代际设定玩法登场年。')
  AND faction_id IS NULL AND city_id IS NULL AND requires_defeated_faction_id IS NULL;

UPDATE officer_life_events
SET notes = '《夏侯渊传》裴注引《魏略》记夏侯氏于建安五年成为张飞妻子。游戏按当年开局在下邳登记，地点和月份为剧本安排。'
WHERE id = 'expansion_003_start_xiahou_ji' AND officer_id = 'xiahou_ji'
  AND (event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) =
      (200, 1, 'Appear', 'liu_bei', 'xiapi', 76,
       'expansion_003 扩充人物初始登场事件；出场校订018：以汉末张飞家族班底安排；不把游戏成年年龄当作史实。年份、月份、驻城和归属均为玩法部署，不作确切任官记录。')
  AND requires_defeated_faction_id IS NULL;
