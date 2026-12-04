WITH profiles(id, old_biography, old_notes, biography, notes) AS (VALUES
 ('liu_yong',
  '刘永字公寿，是刘备之子。初封鲁王，后改封甘陵王。刘禅晚年因黄皓等排斥，刘永长时间不得入朝；蜀亡后迁洛阳。',
  '史料依据为《三国志》卷三十四，蜀书四　二主妃子传第四。本传只记其入魏后任奉车都尉，确切生卒未详。 出场校订018：刘备之子，以蜀汉建国阶段安排，不反推生年。游戏出场年221；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '刘永字公寿，是刘备之子、刘禅的异母弟。221 年六月，刘备命司徒许靖册立他为鲁王。230 年，刘永改封甘陵王。黄皓掌权后向刘禅进谗，刘永因此十余年未能朝见。蜀汉灭亡后，刘永于 264 年迁居洛阳，在魏廷任奉车都尉，封乡侯。',
  '《三国志·刘永传》记封爵、受黄皓排挤及迁居洛阳。生卒年缺载。游戏按册封月安排他在成都登场。迁洛月份依当年蜀汉宗室东迁的时段取三月，须蜀汉在本局失去所有城池后才会发生。'),
 ('liu_li',
  '刘理是刘备之子、刘禅异母弟，章武元年封梁王，后因梁地不在蜀汉控制范围内改封安平王。延熙七年去世，谥悼。',
  '史料依据为《三国志》卷三十四，蜀书四　二主妃子传第四。本传未载其母姓名与确切生年。 出场校订018：刘备之子，以蜀汉建国阶段安排，不反推生年。游戏出场年221；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '刘理字奉孝，刘备之子，与刘禅、刘永异母。221 年六月，刘备命司徒许靖册立他为梁王。230 年，因鲁、梁在吴方的分界内，蜀廷将刘理改封安平王，刘永同时改封甘陵王。刘理于 244 年去世，谥悼，先由儿子刘胤承袭。',
  '《三国志·刘理传》记字奉孝及两次封爵，《后主传》记改封缘由。其母姓名、生年及卒月缺载。游戏按册封月安排他在成都登场，卒月取岁末。'),
 ('liu_yan_shu',
  '刘琰字威硕，鲁国人，早在刘备领豫州时已随从。蜀汉时官至车骑将军。后来他怀疑妻胡氏入宫之事，命人殴辱，胡氏告官，刘琰被处死。',
  '史料依据为《三国志》卷四十，蜀书十　刘彭廖李刘魏杨传第十。本传记建兴十二年事。与益州牧刘焉同音，身份有别。 出场校订018：以刘备领豫州前后的旧臣班底安排。游戏出场年194；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '刘琰字威硕，鲁国人。刘备任职豫州时征他为从事，平定益州后任他为固陵太守。刘禅继位后，刘琰封都乡侯，历任卫尉、中军师、后将军，迁车骑将军。他随诸葛亮参与军中议事。232 年，刘琰与魏延不和，受到诸葛亮责问，此后返回成都，保留官位。234 年，他猜疑赴宫中朝贺的妻子胡氏与刘禅有私，命士卒殴打她并将她逐出。胡氏告官，刘琰下狱后被处死。',
  '刘琰受辟月份缺载。游戏按刘备领豫州的阶段于 194 年末在下邳登场，以永安代表固陵。胡氏入宫见于建兴十二年正月，出宫已在一月之后，处刑月份缺载，游戏约取三月。'),
 ('feng_xi',
  '冯习字休元，南郡人，随刘备从荆州入蜀。夷陵战役任领军，蜀军在陆逊反击下战败，冯习亦死。',
  '史料依据为《三国志》卷四十五，蜀书十五　邓张宗杨传第十五。本传附见《杨戏传》，战事另见《先主传》《陆逊传》。 出场校订018：以夷陵战争阶段的将领班底安排。游戏出场年221；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '冯习字休元，南郡人，随刘备从荆州入蜀。刘备在 221 年出兵伐吴，冯习与吴班从巫县进兵，随后随军抵达秭归。刘备任冯习为领军、统督诸军，张南领前部。222 年六月，陆逊在猇亭反击，冯习与张南都在此战中身亡。',
  '《杨戏传》附记其字、乡里及随军入蜀，《先主传》与《陆逊传》载伐吴战事。生年与首次随军的月日缺载。游戏约取 211 年的江夏代表荆州起点，以江州代表入蜀后驻地，东征时以永安代表巫峡西侧部署。'),
 ('gao_xiang',
  '高翔是蜀汉将领。诸葛亮第一次北伐时，他屯柳城，与街亭蜀军相呼应。后来北伐祁山时，与魏延、吴班迎击魏军的记载见裴注引《汉晋春秋》。',
  '史料依据为《三国志》卷三十五，蜀书五　诸葛亮传第五。部分史料写作高详，未见确切生卒。 出场校订018：以汉中战争阶段的将领班底安排。游戏出场年217；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '高翔是蜀汉将领，《三国志》个别篇章作高详。219 年汉中战事中，他在阳平被曹真所督魏军击破。228 年诸葛亮初次北伐，高翔屯列柳城，被郭淮攻破。231 年再出祁山，裴松之注引《汉晋春秋》记他和魏延、吴班奉诸葛亮之命迎战司马懿。同年蜀廷议免李严官爵的奏表列高翔为督前部右将军、玄乡侯。',
  '阳平、列柳城两处记载分别见《曹真传》《郭淮传》，作高详。《诸葛亮传》裴注和《李严传》裴注所录奏表作高翔。字、里籍、生卒年月缺载。游戏约取 219 年二月在汉中登场。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profiles.old_biography
                     THEN profiles.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profiles.old_notes
                 THEN profiles.notes ELSE officers.notes END
FROM profiles
WHERE officers.id = profiles.id
  AND (officers.biography = profiles.old_biography OR officers.notes = profiles.old_notes);

UPDATE officers SET courtesy_name = '奉孝'
WHERE id = 'liu_li' AND courtesy_name IS NULL;

WITH sources(officer_id, chapter, title, notes) AS (VALUES
 ('liu_yong', '034', '《三国志》卷三十四，刘永传', '载字公寿、亲属、封鲁王、改封甘陵王、与黄皓不和以及迁洛阳为奉车都尉。'),
 ('liu_yong', '033', '《三国志》卷三十三，后主传', '载刘永改封甘陵王的原因及蜀汉宗室在 264 年春到洛阳的年代背景。'),
 ('liu_li', '034', '《三国志》卷三十四，刘理传', '载字奉孝、与刘永异母、两次封爵、卒年及后嗣。'),
 ('liu_li', '033', '《三国志》卷三十三，后主传', '载建兴八年因梁在吴方分界内改封刘理为安平王。'),
 ('liu_yan_shu', '040', '《三国志》卷四十，刘琰传', '载鲁国籍贯、受刘备征辟、任固陵太守及车骑将军、离开军中和胡氏告官案。'),
 ('liu_yan_shu', '032', '《三国志》卷三十二，先主传', '载陶谦表刘备为豫州刺史，刘备随后领徐州及定益州，为履历排期提供年代背景。'),
 ('feng_xi', '045', '《三国志》卷四十五，杨戏传附季汉辅臣赞', '载冯习字休元、南郡人，随刘备入蜀，为领军督诸军。'),
 ('feng_xi', '032', '《三国志》卷三十二，先主传', '载冯习与吴班自巫进兵及章武二年六月在猇亭战死。'),
 ('feng_xi', '058', '《三国志》卷五十八，陆逊传', '载冯习在蜀军任大督、张南领前部，以及两人在夷陵战败遇害。'),
 ('gao_xiang', '009', '《三国志》卷九，曹真传', '记作高详，为刘备别将，在汉中战事中于阳平被曹真所督魏军击败。'),
 ('gao_xiang', '026', '《三国志》卷二十六，郭淮传', '记作高详，太和二年当诸葛亮出祁山时屯列柳城，被郭淮攻破。'),
 ('gao_xiang', '035', '《三国志》卷三十五，诸葛亮传', '裴注引《汉晋春秋》，记高翔与魏延、吴班奉命迎击司马懿。'),
 ('gao_xiang', '040', '《三国志》卷四十，李严传', '裴注引诸葛亮公文，列高翔为督前部右将军、玄乡侯。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_110', title,
       'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH entries(officer_id, old_year, old_city, old_note, year, month, city, notes) AS (VALUES
 ('liu_yong', 221, 'chengdu', '刘备之子，以蜀汉建国阶段安排，不反推生年。', 221, 6, 'chengdu',
  '《刘永传》载章武元年六月许靖奉刘备命立刘永为鲁王，游戏以成都代表册封部署。'),
 ('liu_li', 221, 'chengdu', '刘备之子，以蜀汉建国阶段安排，不反推生年。', 221, 6, 'chengdu',
  '《刘理传》载章武元年六月许靖奉刘备命立刘理为梁王，游戏以成都代表册封部署。'),
 ('liu_yan_shu', 194, 'xiapi', '以刘备领豫州前后的旧臣班底安排。', 194, 12, 'xiapi',
  '《刘琰传》载刘备在豫州辟为从事，确切任事年月缺载。游戏约取刘备领徐州前后的 194 年末，以游戏地图上的下邳代表早期驻地。'),
 ('feng_xi', 221, 'jiangzhou', '以夷陵战争阶段的将领班底安排。', 211, 1, 'jiangxia',
  '《杨戏传》附记冯习随刘备入蜀。游戏约取入蜀当年的正月在江夏登场，代表荆州随军阶段。'),
 ('gao_xiang', 217, 'hanzhong', '以汉中战争阶段的将领班底安排。', 219, 2, 'hanzhong',
  '《曹真传》将阳平之战系在夏侯渊死后、曹操退兵前，游戏以 219 年二月和汉中代表该役。')
)
UPDATE officer_life_events AS event
SET event_year = entries.year, event_month = entries.month,
    city_id = entries.city, notes = entries.notes
FROM entries
WHERE event.id = 'expansion_003_start_' || entries.officer_id
  AND event.officer_id = entries.officer_id
  AND (event.event_year, event.event_month, event.event_kind, event.faction_id, event.city_id, event.loyalty) =
      (entries.old_year, 1, 'Appear', 'liu_bei', entries.old_city, 76)
  AND event.notes = 'expansion_003 扩充人物初始登场事件；出场校订018：' || entries.old_note ||
      '年份、月份、驻城和归属均为玩法部署，不作确切任官记录。'
  AND event.requires_defeated_faction_id IS NULL;

WITH stages(id, officer_id, year, month, kind, faction, city, required_defeat, notes) AS (VALUES
 ('review_110_liu_yong_moves_east', 'liu_yong', 264, 3, 'ServeFaction', 'cao_cao', 'luoyang', 'liu_bei',
  '咸熙元年刘永迁至洛阳，拜奉车都尉、封乡侯。游戏以蜀汉宗室东迁当年春季排期。'),
 ('review_110_liu_li_death', 'liu_li', 244, 12, 'Die', NULL, NULL, NULL,
  '《刘理传》载延熙七年卒、谥悼王。确切月份缺载，游戏取岁末。'),
 ('review_110_liu_yan_yongan', 'liu_yan_shu', 214, 7, 'MoveToCity', 'liu_bei', 'yongan', NULL,
  '《刘琰传》记刘备定益州后任刘琰为固陵太守，游戏约取 214 年夏、以永安代表固陵。'),
 ('review_110_liu_yan_chengdu', 'liu_yan_shu', 232, 12, 'MoveToCity', 'liu_bei', 'chengdu', NULL,
  '《刘琰传》载建兴十年因与魏延不和被诸葛亮遣回成都。月份缺载，游戏取岁末。'),
 ('review_110_liu_yan_death', 'liu_yan_shu', 234, 3, 'Die', NULL, NULL, NULL,
  '《刘琰传》载建兴十二年胡氏入宫朝贺，留一月才出。刘琰之后获罪被处死，具体月份缺载，游戏约取三月。'),
 ('review_110_feng_xi_jiangzhou', 'feng_xi', 214, 7, 'MoveToCity', 'liu_bei', 'jiangzhou', NULL,
  '冯习随刘备入蜀，蜀地具体驻防缺载，游戏以益州平定后的江州代表部署。'),
 ('review_110_feng_xi_yongan', 'feng_xi', 221, 7, 'MoveToCity', 'liu_bei', 'yongan', NULL,
  '《先主传》载刘备秋七月出兵，冯习由巫县进兵。游戏以永安代表蜀军在巫峡西侧的部署。'),
 ('review_110_feng_xi_death', 'feng_xi', 222, 6, 'Die', NULL, NULL, NULL,
  '《先主传》系冯习战死于章武二年六月，《陆逊传》记其与张南等同在夷陵失利。')
)
INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, requires_defeated_faction_id, notes)
SELECT id, officer_id, year, month, kind, faction, city, required_defeat, notes
FROM stages
WHERE NOT EXISTS (
  SELECT 1 FROM officer_life_events AS existing
  WHERE existing.officer_id = stages.officer_id
    AND existing.event_kind = stages.kind
    AND (stages.kind = 'Die' OR (existing.event_year, existing.event_month) = (stages.year, stages.month))
)
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('liu_yong', 'liu_li', 'Sibling', 'High', '《刘理传》记刘永与刘理异母。', 'service_chronology_110'),
 ('liu_li', 'liu_yong', 'Sibling', 'High', '《刘理传》记刘永与刘理异母。', 'service_chronology_110'),
 ('gao_xiang', 'zhuge_liang', 'RulerSubject', 'High', '裴注引《汉晋春秋》，记诸葛亮命高翔与魏延、吴班迎击魏军。', 'service_chronology_110')
ON CONFLICT DO NOTHING;
