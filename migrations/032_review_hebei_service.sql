CREATE TEMP TABLE reviewed_hebei_service (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO reviewed_hebei_service VALUES
('zhang_he',
 '张郃字儁乂，河间鄚人。先事袁绍，官渡败局中降曹操，后历任征西方面将领，曾在街亭击败马谡。太和五年追击蜀军，在木门道中箭而死。',
 '张郃字儁乂，河间鄚人。应募讨黄巾后属韩馥。韩馥失去冀州，张郃率部归袁绍，因击公孙瓒有功升任宁国中郎将。官渡时主张救乌巢，后归曹操。此后参与平河北、战汉中，228 年在街亭击败马谡。231 年追击蜀军至木门，中箭去世。',
 '《三国志》卷十七记张郃归曹和袁军溃散先后，与卷一、卷六叙述有异。游戏依据《武帝纪》的月次安排转仕。'),
('gao_lan',
 '高览为袁绍将领。官渡战局逆转时，他与张郃相继归曹；二人归降后，袁绍军溃散。',
 '高览是袁绍部将。官渡相持时，他与张郃奉命攻打由曹洪留守的曹营。《武帝纪》记二人闻乌巢失守后投降曹操。正史没有记录高览此后的生平和卒年。《三国演义》另写他被赵云杀死。',
 '《三国志》卷一、卷六均记与张郃同降。旧目录中的 210 年离场为无史料依据的预设，现取消该卒年事件。'),
('xu_you',
 '许攸字子远，南阳人，早年与袁绍、曹操相识。官渡对峙时由袁绍处转投曹操，告知乌巢军粮情况，曹操据此袭击袁军。后来许攸因言行得罪曹操，被杀。',
 '许攸字子远，南阳人。汉末曾参与冀州刺史王芬所谋废立，后追随袁绍。官渡相持时投曹，指出袁军粮队所在，曹操因而袭击乌巢。史书对他转投曹操的缘由记载不同。后来他因言行得罪曹操，被杀的确切年份缺载。',
 '《三国志》卷一记袁绍不能满足许攸求财，卷六记审配收其家人，官渡转仕按《武帝纪》月次。'),
('xin_pi',
 '辛毗字佐治，家族迁居颍川阳翟，先事袁绍一方。袁谭派他向曹操求援，他转向曹操效力。入魏历任侍中等职，曾奉诏约束司马懿勿与诸葛亮轻战。',
 '辛毗字佐治，颍川阳翟人，先随兄辛评事袁绍。曹操任司空时征辟他，他未能应命。203 年袁尚进攻袁谭，辛毗受袁谭派遣向曹操求援。曹操次年攻下邺城，任辛毗为议郎。入魏后任侍中、卫尉，234 年持节约束诸军，避免在诸葛亮驻军时擅自进攻。',
 '《三国志》卷二十五记出使在建安八年，拜议郎在次年。游戏取出使后开始为曹方效力的阶段。'),
('xin_ping',
 '辛评字仲治，辛毗之兄，早年为韩馥部属，后事袁绍。袁绍死后，他与郭图等支持袁谭，卷入袁氏诸子的继承争斗。',
 '辛评字仲治，颍川阳翟人，辛毗之兄。曾为韩馥部属，后事袁绍。袁绍死后，他与郭图支持长子袁谭，审配和逢纪则拥立袁尚。其后辛毗奉袁谭之命出使曹操。辛评本人的卒年无确载。',
 '《三国志》卷六记辛评在袁氏继承争执中的立场，卷二十五记辛毗与他的兄弟关系。'),
('ju_shou',
 '沮授是广平人，曾仕韩馥，后为袁绍监军。曾建议迎奉天子，官渡对峙时又劝缓战、加强乌巢粮防。袁绍战败后他被曹操俘获，谋求离去时被杀。',
 '沮授是广平人，先事韩馥。袁绍接掌冀州后，他建议先定河北，再迎天子。官渡前主张休养百姓、积粮持久。袁绍遣淳于琼督运时，他又建议遣蒋奇在外围策应。袁军败退，他未能随军渡河，被曹操俘获，后来因谋归袁氏被杀。',
 '《三国志》卷六及裴注载接掌冀州后的献策、官渡策应和被俘经过，游戏以 191 年排入袁绍幕府。'),
('tian_feng',
 '田丰字元皓，巨鹿人。任袁绍别驾，曾主张迎奉天子。曹操攻刘备时他力劝袁绍乘机出兵，官渡决战前又劝缓战，遭囚禁。袁绍败归后杀了他。',
 '田丰字元皓，巨鹿人，曾任袁绍别驾。曹操东征刘备时，他建议袁绍乘机进攻。后来袁绍亲自南下，他转而建议积蓄粮力，凭借河北疆土与曹军持久周旋。袁绍以扰乱军心将他拘押，官渡败归后杀了他。',
 '《三国志》卷六及裴注记田丰前后两次进言，所据局势不同。具体受辟时间未详，游戏取 191 年。'),
('shen_pei',
 '审配字正南，魏郡阴安人。跟随袁绍掌军中事务，袁绍死后拥立袁尚。曹操围邺时坚守，城破被俘，拒降而死。',
 '审配字正南，魏郡阴安人。袁绍南攻曹操时，与逢纪统军中事务。袁绍死后，他与逢纪支持袁尚继位，同辛评、郭图所支持的袁谭形成对立。204 年曹操围邺，审配守城，城破后被俘，拒绝归降而被杀。',
 '《三国志》卷六记审配参与袁氏继承及邺城之战。确切入仕时间缺载，游戏在 191 年安排登场。'),
('guo_tu',
 '郭图是袁绍谋士，官渡时主张攻曹操大营。袁绍死后他支持袁谭，参与袁氏兄弟争斗，建安十年南皮陷落时，随袁谭一方败亡。',
 '郭图是颍川人，任袁绍谋臣。汉献帝东归时，袁绍曾遣他出使行在。官渡之战中，曹操攻乌巢，郭图主张袭击曹营以迫曹操回救。袁绍死后他支持袁谭，又建议袁谭向曹操求援。205 年曹操攻下南皮，郭图与袁谭同被杀。',
 '《三国志》卷六记出使和南皮之死。迎奉天子的主张在正文与裴注中归属有异。'),
('gao_gan',
 '高干字元才，袁绍外甥。袁绍使他领并州，高干曾在袁氏式微时降曹，继而起兵反叛。壶关被曹操攻破后，他南逃时被杀。',
 '高干字元才，袁绍外甥。曾与荀谌等游说韩馥交出冀州，后来领并州。邺城失守后，他一度投降曹操，随后再据壶口关起兵。206 年曹操攻并州，高干向匈奴求援未果，南逃途中被上洛都尉擒杀。',
 '《三国志》卷六记说韩馥、降曹及再起兵，206 年见同卷及《武帝纪》。'),
('yan_liang',
 '颜良是袁绍部将。袁绍进兵黎阳时，他奉命攻白马。曹操采用荀攸的调兵建议，以张辽、关羽为前锋援白马，颜良被关羽斩杀。',
 '颜良是袁绍部将。200 年袁绍进军黎阳，派他攻刘延所守的白马。沮授曾提醒袁绍慎让颜良独自领军。曹操依荀攸的建议佯渡延津，轻兵回救白马，使张辽和关羽为前锋。颜良在白马被关羽斩杀。',
 '《三国志》卷一、卷六及《关羽传》互见。颜良的籍贯、生年和起仕年月缺载。'),
('wen_chou',
 '文丑是袁绍部将。曹操救白马后引兵转至延津一带，袁绍方面派文丑率骑兵追击，曹军乘机反攻，文丑战死。',
 '文丑是袁绍部将。200 年曹操解白马之围，迁民沿河西行。文丑与刘备所部骑兵追至延津一带，曹军以辎重诱使追兵分散，然后反击，文丑战死。《三国演义》写文丑为关羽所斩，正史未载杀他的具体将领。',
 '《三国志》卷一、卷十记延津交战。籍贯、生年和起仕年月缺载。'),
('chunyu_qiong',
 '淳于琼在灵帝末年任西园校尉，后从袁绍。官渡对峙时奉命与数名将领护送粮车，屯于乌巢。曹操据许攸消息率军夜袭，击破守军，淳于琼被杀。',
 '淳于琼字仲简。灵帝末在西园任校尉，后事袁绍。200 年官渡相持，袁绍命他等人护送军粮，驻乌巢。许攸投曹后，曹操亲率军队夜袭，淳于琼所部败亡。',
 '西园任职见《后汉书·何进传》，字及被杀的传述见《武帝纪》及裴注。'),
('han_meng',
 '韩猛是袁绍部将，曾领数千兵截扰曹军西侧，官渡阶段又与河北军运粮有关。荀攸建议派徐晃等截断粮车，曹军焚毁辎重。',
 '韩猛是袁绍军中的将领。《荀攸传》载官渡相持时，荀攸建议徐晃和史涣拦击他所率的运粮队，曹军焚毁辎重。《曹仁传》另载韩荀被曹仁击破。诸书用字不一，确切关系缺少定论。',
 '《荀攸传》裴注辨韩𦳣、韩猛、韩若等记法，游戏沿用通行称呼韩猛。');

WITH starts(event_id, old_year, old_faction, old_city, year, month, city_id, notes) AS (VALUES
 ('start_zhang_he', 185, 'cao_cao', 'xuchang', 191, 7, 'hejian', '张郃在韩馥失去冀州后率部归袁绍。游戏以 191 年七月、河间代表这段经历。'),
 ('start_gao_lan', 183, 'yuan_shao', 'ye', 190, 1, 'ye', '高览早期受任年月不详。游戏在袁绍讨董阶段安排登场。'),
 ('expansion_003_start_xin_ping', 190, 'cao_cao', 'xuchang', 191, 7, 'ye', '以韩馥交出冀州后的 191 年为辛评归袁绍的近似排期。'),
 ('expansion_003_start_xin_pi', 190, 'cao_cao', 'xuchang', 191, 7, 'ye', '《辛毗传》载他随兄辛评从袁绍。游戏与辛评同月安排。'),
 ('start_ju_shou', 168, 'yuan_shao', 'ye', 191, 7, 'ye', '《袁绍传》记沮授在袁绍领冀州后进策。游戏按次序安排年份和月份。'),
 ('start_tian_feng', 168, 'yuan_shao', 'ye', 191, 7, 'ye', '田丰为袁绍别驾。受辟年月不详，游戏在接掌冀州后近似安排。'),
 ('start_shen_pei', 173, 'yuan_shao', 'ye', 191, 7, 'ye', '《袁绍传》记审配负责军中事务。入仕时间缺载，游戏安排为 191 年七月。'),
 ('start_yan_liang', 178, 'yuan_shao', 'ye', 190, 1, 'ye', '史料未载颜良正式入仕时间。游戏在袁绍讨董阶段安排登场。'),
 ('start_wen_chou', 178, 'yuan_shao', 'ye', 190, 1, 'ye', '史料未载文丑正式入仕时间。游戏在袁绍讨董阶段安排登场。')
)
UPDATE officer_life_events AS event
SET event_year = starts.year,
    event_month = starts.month,
    faction_id = 'yuan_shao',
    city_id = starts.city_id,
    notes = starts.notes
FROM starts
WHERE event.id = starts.event_id AND event.event_year = starts.old_year
  AND event.event_month = 1 AND event.event_kind = 'Appear'
  AND event.faction_id = starts.old_faction AND event.city_id = starts.old_city
  AND event.notes IN ('根据第一版历史目录生成的初始登场事件', 'expansion_003 扩充人物初始登场事件');

WITH transfers(id, officer_id, year, month, notes) AS (VALUES
 ('review_032_xu_you_cao', 'xu_you', 200, 10, '《武帝纪》系乌巢之战于建安五年十月。许攸投曹后告知袁军粮队所在。'),
 ('review_032_zhang_he_cao', 'zhang_he', 200, 10, '张郃在官渡战局逆转时归曹。《武帝纪》系该战于建安五年十月。'),
 ('review_032_gao_lan_cao', 'gao_lan', 200, 10, '高览与张郃一同投曹。游戏沿用《武帝纪》的月次。'),
 ('review_032_xin_pi_cao', 'xin_pi', 203, 9, '辛毗受袁谭派遣向曹操求援，后入曹方。游戏以建安八年九月为近似。')
)
INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT transfers.id, transfers.officer_id, transfers.year, transfers.month,
       'ServeFaction', 'cao_cao', 'xuchang', transfers.notes
FROM transfers
WHERE EXISTS (
    SELECT 1 FROM officer_life_events AS past
    WHERE past.officer_id = transfers.officer_id AND past.faction_id = 'yuan_shao'
      AND (past.event_year, past.event_month) < (transfers.year, transfers.month)
)
AND NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE existing.officer_id = transfers.officer_id AND existing.faction_id = 'cao_cao'
)
ON CONFLICT(id) DO NOTHING;

DELETE FROM officer_life_events
WHERE id = 'death_gao_lan' AND officer_id = 'gao_lan' AND event_kind = 'Die'
  AND event_year = 210 AND event_month = 12
  AND notes = '根据人物死亡年生成的离场事件'
  AND EXISTS (SELECT 1 FROM officers WHERE id = 'gao_lan' AND death_year IS NULL);

UPDATE officer_relationships
SET target_officer_id = 'yuan_shao',
    notes = '辛评后来事袁绍。袁绍死后与郭图支持袁谭。',
    source = 'service_chronology_032'
WHERE source_officer_id = 'xin_ping' AND target_officer_id = 'cao_cao'
  AND relationship_kind = 'RulerSubject' AND source = 'manual_curated'
  AND notes = '辛评为袁绍谋士，辛毗之兄，卷入袁谭、袁尚继承纷争。'
  AND NOT EXISTS (
    SELECT 1 FROM officer_relationships
    WHERE source_officer_id = 'xin_ping' AND target_officer_id = 'yuan_shao'
      AND relationship_kind = 'RulerSubject'
);

UPDATE officers AS officer
SET biography = review.biography
FROM reviewed_hebei_service AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_032',
       CASE WHEN review.officer_id = 'han_meng' THEN '《三国志》卷十，荀攸传'
            ELSE source.external_id END,
       CASE WHEN review.officer_id = 'han_meng'
            THEN 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/010.htm'
            ELSE source.source_url END,
       source.confidence, review.source_note
FROM reviewed_hebei_service AS review
JOIN officer_external_ids AS source ON source.officer_id = review.officer_id
WHERE source.source = 'biography_review_024'
ON CONFLICT DO NOTHING;

DROP TABLE reviewed_hebei_service;
