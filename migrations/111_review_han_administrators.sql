WITH profiles(id, old_biography, old_notes, biography, notes) AS (VALUES
 ('wang_yun',
  '王允字子师，太原祁人，曾任豫州刺史、司徒。董卓迁都长安后，他与吕布等合谋诛董。随后李傕等攻入长安，王允拒绝离开献帝，最终遇害。',
  '史料依据为《后汉书》卷六十六，列传第五十六。王允本传记长安政变经过。貂蝉连环计取自演义。',
  '王允字子师，太原祁县人，十九岁任郡吏。184 年，他出任豫州刺史，征辟荀爽、孔融等为从事，平定境内黄巾别部，并查获中常侍张让的宾客私通黄巾的书信。张让设法使他两度下狱。获释后，王允一度改名避居河内、陈留一带。189 年灵帝死后，他回到洛阳，受何进征辟，后来任河南尹、太仆、尚书令。190 年升任司徒，随汉献帝西迁，携带朝廷收藏的经籍档案到长安。192 年春，他和士孙瑞、杨瓒再议诛董，联络吕布为内应。四月，董卓被诛，王允总理朝政，议解凉州诸军兵权。李傕、郭汜等于六月攻陷长安。吕布邀王允同逃，他留守献帝，随后被李傕所杀。',
  '《后汉书·王允传》载享年五十六，生年按传统计岁倒推。《献帝纪》载长安陷落及王允遇害的月份。貂蝉连环计见《三国演义》。游戏以颍川代表豫州任所，186 年获释后至 189 年回朝前仍处于离场状态。西迁时，若长安属于汉室，王允才随朝廷调任。'),
 ('zhu_jun',
  '朱儁字公伟，会稽上虞人。早年在交州平定梁龙，黄巾起事后与皇甫嵩率军作战，又攻取宛城。汉末曾任太尉，李傕、郭汜内斗时在被扣押期间病卒。',
  '史料依据为《后汉书》卷七十一，列传第六十一。本传记兴平二年卒，生年无确证。',
  '朱儁字公伟，会稽上虞人，曾任郡主簿、兰陵令。178 年出任交趾刺史，击败梁龙，封都亭侯。184 年受命任右中郎将，与皇甫嵩出兵颍川，先败于波才，随后在长社等地反击。他又与徐璆、秦颉合兵，围攻南阳黄巾，于十一月攻下宛城。次年升右车骑将军，回朝后封钱塘侯。董卓议迁长安时，朱儁力谏。董卓留他守洛阳，他联络关东诸将，后屯中牟，获陶谦等支援。董卓死后，朱儁奉诏入朝，193 年升任太尉，录尚书事。195 年，他奉汉献帝之命劝李傕、郭汜和解，被郭汜扣留，当天发病去世。他的儿子朱皓曾任豫章太守。',
  '《后汉书》作朱俊，游戏沿用朱儁。其生年缺载。《朱儁传》载光和元年任交趾刺史，《灵帝纪》记光和四年四月朱儁讨平交趾、合浦的乌浒部众。180 年剧本以洛阳代表其早期汉廷班底。朱儁遇扣的确切月日缺载，游戏从李傕挟持献帝的三月排期。'),
 ('fu_xie_han',
  '傅燮字南容，北地灵州人。随皇甫嵩讨黄巾时上疏论宦官之弊，后来任汉阳太守。王国等围汉阳，旧部劝他出走，他拒绝，最终在守城战中死去。',
  '史料依据为《后汉书》卷五十八，列传第四十八。生年据本传记载年龄折算。',
  '傅燮字南容，原字幼起，北地灵州人，少时从太尉刘宽受学。184 年，他任护军司马，随皇甫嵩讨黄巾，出兵后上疏斥责宦官擅权。战后因中常侍赵忠谗毁，傅燮未获封侯，出任安定都尉。任议郎时，他反对司徒崔烈放弃凉州，灵帝采纳其议。出任汉阳太守后，他安抚归附的羌人，开辟屯田四十余营。187 年，凉州刺史耿鄙出兵讨伐韩遂等人，部下哗变，耿鄙被杀。叛军围汉阳，北地胡骑因感念傅燮，愿护送他归乡，儿子傅干也劝他离城。他留守拒降，出兵迎战时阵亡，谥壮节侯。',
  '《后汉书·傅燮传》作傅爕，载其改字、任官与汉阳战死经过。《灵帝纪》记战死在中平四年四月。生年按游戏既有估年记为 143 年。180 年长安是开局部署，游戏以天水代表汉阳郡。'),
 ('liu_yao',
  '刘繇字正礼，东莱牟平人。任扬州刺史，因袁术占寿春而据曲阿等地。他与孙策交战失利后转入豫章，在当地去世，太史慈、华歆等处理其余众。',
  '史料依据为《三国志》卷四十九，吴书四　刘繇太史慈士燮传第四。旧资料生卒纪年因卒年推算口径有出入。',
  '刘繇字正礼，东莱牟平人，父亲刘舆曾任山阳太守，伯父刘宠曾任太尉，兄长刘岱曾任兖州刺史。刘繇十九岁时救出被劫的从父刘韪，后来举孝廉，历任郎中、下邑长等职。他避乱淮浦时，奉诏任扬州刺史。袁术占据寿春，吴景、孙贲迎他渡江治曲阿。刘繇派樊能、张英等驻守江边，抵御袁术，又因吴景、孙贲为袁术所用而驱逐二人。汉廷加任刘繇为扬州牧、振武将军。孙策渡江攻破防线后，刘繇先退往丹徒，再听从许劭的建议，沿江转入豫章，驻彭泽。他起兵讨伐杀害豫章太守朱皓的笮融，初战失利，随后召集属县人马击败笮融，自己不久病逝，享年四十二。其长子是刘基。孙策后来收殓刘繇，并命太史慈安抚旧部。',
  '《后汉书·献帝纪》将刘繇败于孙策记在兴平元年，《三国志·孙策传》裴注引《江表传》记孙策于兴平二年渡江进攻刘繇，游戏依后者排期。《刘繇传》载卒时四十二岁，未记生卒年月。游戏约取 197 年末病逝，按传统计岁估生于 156 年。东莱表示早年乡里，建业、豫章分别代表曲阿、彭泽。游戏中的扬州任职履历沿用汉廷归属，驻地由战局决定。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profiles.old_biography
                     THEN profiles.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profiles.old_notes
                 THEN profiles.notes ELSE officers.notes END
FROM profiles
WHERE officers.id = profiles.id
  AND (officers.biography = profiles.old_biography OR officers.notes = profiles.old_notes);

UPDATE officers
SET birth_year = 156
WHERE id = 'liu_yao' AND birth_year = 157 AND birth_year_estimated = 1
  AND death_year = 197 AND death_year_estimated = 1;

WITH sources(officer_id, book, chapter, title, notes) AS (VALUES
 ('wang_yun', 'houhanshu', '066', '《后汉书》卷六十六，王允传', '载太原祁县籍贯、豫州政事、受张让构陷、护送经籍西迁、谋诛董卓及遇害时年龄。'),
 ('wang_yun', 'houhanshu', '009', '《后汉书》卷九，献帝纪', '载王允任司徒、献帝初平元年三月入长安及初平三年四月诛董、六月王允被杀。'),
 ('wang_yun', 'houhanshu', '075', '《后汉书》卷七十五，吕布传', '载王允和士孙瑞谋诛董卓，招揽吕布为内应，事后任吕布为奋威将军。'),
 ('zhu_jun', 'houhanshu', '071', '《后汉书》卷七十一，朱儁传', '载其早年任官、讨梁龙、平黄巾、屯中牟、任太尉以及在郭汜营中病卒。'),
 ('zhu_jun', 'houhanshu', '008', '《后汉书》卷八，灵帝纪', '载朱儁任交趾刺史时讨交趾、合浦乌浒部众，以及中平元年三月受命讨黄巾、十一月攻取宛城。'),
 ('zhu_jun', 'houhanshu', '009', '《后汉书》卷九，献帝纪', '载初平四年六月任太尉、兴平元年七月免太尉，以及兴平二年李傕、郭汜相攻的年月。'),
 ('zhu_jun', 'sanguozhi', '046', '《三国志》卷四十六，孙坚传及裴注', '载朱儁表孙坚为佐军司马、并力讨黄巾。裴注引《续汉书》亦记朱儁被扣押后发病去世。'),
 ('fu_xie_han', 'houhanshu', '058', '《后汉书》卷五十八，傅燮传', '载原字幼起、讨黄巾时进谏、主张保全凉州、在汉阳屯田及战殁经过。'),
 ('fu_xie_han', 'houhanshu', '008', '《后汉书》卷八，灵帝纪', '载赵忠任车骑将军在中平三年二月，傅燮在中平四年四月战殁汉阳。'),
 ('liu_yao', 'sanguozhi', '049', '《三国志》卷四十九，刘繇传、太史慈传及裴注', '记刘繇的父兄和伯父、早年任官、扬州任职、退守豫章、享年四十二及孙策遣太史慈安抚其旧部。'),
 ('liu_yao', 'sanguozhi', '046', '《三国志》卷四十六，孙策传裴注引《江表传》《吴录》', '《江表传》记孙策兴平二年渡江攻刘繇的牛渚营。《吴录》所引孙策谢表载同年十二月已经抵达曲阿。'),
 ('liu_yao', 'houhanshu', '009', '《后汉书》卷九，献帝纪', '将孙策在曲阿击败刘繇记在兴平元年，可与《江表传》对读。'),
 ('liu_yao', 'sanguozhi', '013', '《三国志》卷十三，华歆传裴注引《魏略》', '载刘繇病逝后，其部众曾想奉华歆为主，华歆谢绝。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_111', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
           ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102'
       END || '/OEBPS/Text/' || chapter || '.htm',
       'High', notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH revised(id, officer_id, year, old_month, kind, faction, city, loyalty, old_notes, month, notes) AS (VALUES
 ('ad180_wang_yun_luoyang', 'wang_yun', 180, 1, 'ServeFaction', 'han_court', 'luoyang', 80,
  '太平道将兴剧本灵帝朝初始归属', 1,
  '《王允传》载其早年在太原任郡吏，后来受邓盛征辟并任侍御史，年月缺载。180 年洛阳为剧本部署。'),
 ('ad180_zhu_jun_luoyang', 'zhu_jun', 180, 1, 'ServeFaction', 'han_court', 'luoyang', 86,
  '太平道将兴剧本讨黄巾将领初始归属', 1,
  '180 年剧本将朱儁部署在洛阳。史载他于光和元年出任交趾刺史，光和四年仍见在南方领兵。'),
 ('ad180_fu_xie_luoyang', 'fu_xie_han', 180, 1, 'ServeFaction', 'han_court', 'luoyang', 84,
  '太平道将兴剧本讨黄巾将领初始归属', 1,
  '《傅燮传》载其早年受刘宽指教、举孝廉。具体任官年月缺载，180 年剧本部署至长安。'),
 ('ad187_die_fu_xie', 'fu_xie_han', 187, 12, 'Die', NULL, NULL, NULL,
  'ad180 补充人物离场', 4,
  '《后汉书·灵帝纪》载中平四年四月，傅燮在汉阳战死。'),
 ('start_liu_yao', 'liu_yao', 175, 1, 'Appear', 'han_court', 'luoyang', NULL,
  '根据第一版历史目录生成的初始登场事件', 1,
  '《刘繇传》载其十九岁救出从父，后来举孝廉、任郎中。仕宦始年缺载，游戏约取 175 年，180 年剧本将他布置在乡里东莱。'),
 ('death_liu_yao', 'liu_yao', 197, 12, 'Die', NULL, NULL, NULL,
  '根据人物死亡年生成的离场事件', 12,
  '《刘繇传》载败笮融后不久病卒，时年四十二。卒年、卒月缺载，游戏约取 197 年末。')
)
UPDATE officer_life_events AS event
SET event_month = revised.month, notes = revised.notes
FROM revised
WHERE (event.id, event.officer_id, event.event_year, event.event_month, event.event_kind,
       event.faction_id, event.city_id, event.loyalty, event.notes) IS
      (revised.id, revised.officer_id, revised.year, revised.old_month, revised.kind,
       revised.faction, revised.city, revised.loyalty, revised.old_notes)
  AND event.requires_defeated_faction_id IS NULL;

DELETE FROM officer_life_events
WHERE (id, officer_id) IN (
 ('expansion_003_start_wang_yun', 'wang_yun'),
 ('expansion_003_start_zhu_jun', 'zhu_jun')
)
  AND (event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) =
      (190, 1, 'Appear', 'han_court', 'luoyang', 76, 'expansion_003 扩充人物初始登场事件')
  AND requires_defeated_faction_id IS NULL;

WITH stages(id, officer_id, year, month, kind, faction, city, notes) AS (VALUES
 ('review_111_wang_yun_yingchuan', 'wang_yun', 184, 3, 'MoveToCity', 'han_court', 'yingchuan',
  '《王允传》载中平元年黄巾起事后任豫州刺史。任命月份缺载，游戏从汉廷当年三月遣军讨黄巾排期，以颍川代表豫州任所。'),
 ('review_111_wang_yun_unavailable', 'wang_yun', 185, 12, 'BecomeUnavailable', 'han_court', NULL,
  '《王允传》载中平二年两次下狱，翌年获释后为避祸改名寓居。游戏从 185 年末离场，直到灵帝死后回朝。'),
 ('review_111_wang_yun_returns', 'wang_yun', 189, 4, 'Appear', 'han_court', 'luoyang',
  '《王允传》载灵帝死后王允奔丧回京，受何进征辟。四月为灵帝卒月，受辟日期缺载。'),
 ('review_111_wang_yun_changan', 'wang_yun', 190, 3, 'MoveToCity', 'han_court', 'changan',
  '《王允传》载司徒王允携朝廷档案西迁，《献帝纪》载天子于三月入长安。游戏按同势力城池调任。'),
 ('review_111_wang_yun_death', 'wang_yun', 192, 6, 'Die', NULL, NULL,
  '《后汉书·献帝纪》载初平三年六月长安陷落，李傕同月杀司徒王允。'),
 ('review_111_zhu_jun_yingchuan', 'zhu_jun', 184, 3, 'MoveToCity', 'han_court', 'yingchuan',
  '《灵帝纪》载三月遣右中郎将朱儁与左中郎将皇甫嵩讨颍川黄巾。'),
 ('review_111_zhu_jun_nanyang', 'zhu_jun', 184, 6, 'MoveToCity', 'han_court', 'nanyang',
  '《朱儁传》载六月起与徐璆、秦颉合兵围赵弘于宛城。'),
 ('review_111_zhu_jun_luoyang', 'zhu_jun', 185, 3, 'MoveToCity', 'han_court', 'luoyang',
  '《朱儁传》载中平二年春升右车骑将军，振旅还京。游戏取三月。'),
 ('review_111_zhu_jun_changan', 'zhu_jun', 193, 6, 'MoveToCity', 'han_court', 'changan',
  '《献帝纪》载初平四年六月由太仆升太尉。入长安年月缺载，玩法以升任太尉时的长安为部署。'),
 ('review_111_zhu_jun_death', 'zhu_jun', 195, 3, 'Die', NULL, NULL,
  '《朱儁传》载兴平二年朱儁奉诏劝和，被郭汜扣留后当日病卒。《献帝纪》记同年三月李傕劫持天子，游戏据此约取三月。'),
 ('review_111_fu_xie_yingchuan', 'fu_xie_han', 184, 3, 'MoveToCity', 'han_court', 'yingchuan',
  '《傅燮传》载以护军司马随皇甫嵩出兵至颍川。《灵帝纪》记皇甫嵩领兵讨颍川黄巾在三月。'),
 ('review_111_fu_xie_anding', 'fu_xie_han', 184, 12, 'MoveToCity', 'han_court', 'anding',
  '《傅燮传》载讨黄巾后任安定都尉。任命月份缺载，游戏取 184 年末。'),
 ('review_111_fu_xie_luoyang', 'fu_xie_han', 185, 3, 'MoveToCity', 'han_court', 'luoyang',
  '《傅燮传》载任议郎时反对司徒崔烈弃凉州，朝议月份缺载，游戏从崔烈任司徒的 185 年三月排期。'),
 ('review_111_fu_xie_tianshui', 'fu_xie_han', 186, 12, 'MoveToCity', 'han_court', 'tianshui',
  '《傅燮传》载赵忠任车骑将军后傅燮出任汉阳太守，游戏约取 186 年末，以天水代表汉阳郡。'),
 ('review_111_liu_yao_qua', 'liu_yao', 194, 1, 'MoveToCity', 'han_court', 'jianye',
  '《刘繇传》载避乱淮浦时奉诏任扬州刺史，渡江治曲阿。具体任命年月缺载，游戏约取 194 年初，以建业代表曲阿。'),
 ('review_111_liu_yao_yuzhang', 'liu_yao', 195, 12, 'MoveToCity', 'han_court', 'yuzhang',
  '《刘繇传》载孙策破曲阿后，刘繇奔丹徒，再赴豫章驻彭泽。游戏参照《江表传》系于 195 年末，以豫章代表彭泽。')
)
INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction, city, notes
FROM stages
WHERE NOT EXISTS (
  SELECT 1 FROM officer_life_events AS existing
  WHERE existing.officer_id = stages.officer_id
    AND existing.event_kind = stages.kind
    AND (stages.kind = 'Die' OR (existing.event_year, existing.event_month) = (stages.year, stages.month))
)
ON CONFLICT DO NOTHING;

WITH relatives(source_id, target_id, old_notes, notes) AS (VALUES
 ('ctk_5218_8206', 'liu_yao', '亲子: 扬州牧，刘岱弟。', '《刘繇传》裴注引《续汉书》，记刘舆一名刘方，曾任山阳太守，是刘繇的父亲。'),
 ('liu_yao', 'ctk_5218_8206', '父子/父女: 又作刘方，东汉山阳太守。', '《刘繇传》裴注引《续汉书》，记刘繇的父亲是山阳太守刘舆。')
)
UPDATE officer_relationships AS relation
SET confidence = 'High', notes = relatives.notes, source = 'service_chronology_111'
FROM relatives
WHERE (relation.source_officer_id, relation.target_officer_id) = (relatives.source_id, relatives.target_id)
  AND (relation.relationship_kind, relation.confidence, relation.source, relation.notes) =
      ('ParentChild', 'Medium', 'characters_of_the_three_kingdoms', relatives.old_notes);

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('wang_yun', 'ctk_5218_5b8f', 'RulerSubject', 'High', '灵帝擢王允任豫州刺史，讨黄巾。', 'service_chronology_111'),
 ('wang_yun', 'dong_zhuo', 'Enemy', 'High', '《王允传》载王允与士孙瑞等谋诛董卓。', 'service_chronology_111'),
 ('dong_zhuo', 'wang_yun', 'Enemy', 'High', '《王允传》载王允与士孙瑞等谋诛董卓。', 'service_chronology_111'),
 ('wang_yun', 'li_jue', 'Enemy', 'High', '《献帝纪》载李傕攻陷长安，在六月杀王允。', 'service_chronology_111'),
 ('li_jue', 'wang_yun', 'Enemy', 'High', '《献帝纪》载李傕攻陷长安，在六月杀王允。', 'service_chronology_111'),
 ('lu_bu', 'wang_yun', 'RulerSubject', 'High', '《吕布传》载吕布应王允之谋诛董卓，王允遂以吕布为奋威将军。', 'service_chronology_111'),
 ('sun_jian', 'zhu_jun', 'RulerSubject', 'High', '《三国志·孙坚传》载朱儁表孙坚为佐军司马，率军协战。', 'service_chronology_111'),
 ('zhu_jun', 'guo_si', 'Enemy', 'High', '《朱儁传》载郭汜曾与李傕击破朱儁，后来又劫持奉诏劝和的朱儁。', 'service_chronology_111'),
 ('guo_si', 'zhu_jun', 'Enemy', 'High', '《朱儁传》载郭汜曾与李傕击破朱儁，后来又劫持奉诏劝和的朱儁。', 'service_chronology_111'),
 ('fu_xie_han', 'han_sui', 'Enemy', 'High', '《灵帝纪》载韩遂进围汉阳，汉阳太守傅燮战殁。', 'service_chronology_111'),
 ('han_sui', 'fu_xie_han', 'Enemy', 'High', '《灵帝纪》载韩遂进围汉阳，汉阳太守傅燮战殁。', 'service_chronology_111'),
 ('ctk_5f20_82f1', 'liu_yao', 'RulerSubject', 'High', '《刘繇传》载刘繇命张英驻守江边，抵御袁术。', 'service_chronology_111'),
 ('taishi_ci', 'liu_yao', 'RulerSubject', 'High', '《太史慈传》载太史慈至曲阿见刘繇，奉命探察孙策兵势。', 'service_chronology_111'),
 ('liu_yao', 'sun_ce', 'Enemy', 'High', '《刘繇传》与《孙策传》均载孙策渡江破刘繇的军队。', 'service_chronology_111'),
 ('sun_ce', 'liu_yao', 'Enemy', 'High', '《刘繇传》与《孙策传》均载孙策渡江破刘繇的军队。', 'service_chronology_111')
ON CONFLICT DO NOTHING;
