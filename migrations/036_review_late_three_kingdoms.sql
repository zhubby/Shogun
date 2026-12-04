CREATE TEMP TABLE late_officer_review (
    officer_id TEXT PRIMARY KEY,
    old_biography TEXT NOT NULL,
    biography TEXT NOT NULL,
    source_note TEXT NOT NULL
);

INSERT INTO late_officer_review VALUES
('cao_rui',
 '曹叡字元仲，是魏文帝曹丕与甄氏之子。即位后命曹真、司马懿等抵御蜀、吴，令司马懿平辽东，晚年大兴宫室。临终以曹爽、司马懿辅佐养子曹芳。',
 '曹叡字元仲，曹丕与甄氏之子。先封武德侯、齐公，后为平原王。226 年继位，命曹真、司马懿等先后抵御蜀汉北伐，又遣司马懿平辽东。晚年兴建宫室。239 年病重，命曹爽、司马懿辅佐曹芳。',
 '《明帝纪》载受封、继位及临终托付。纪文和裴注对卒时年龄的推算有异，游戏采用裴注所推约 205 年生。'),
('liu_shan',
 '刘禅字公嗣，刘备与甘夫人之子。223年继位，先后以诸葛亮、蒋琬、费祎等处理国政。263年邓艾进入蜀地，他接受谯周意见投降，后迁居洛阳，封安乐公。',
 '刘禅字公嗣，刘备与甘夫人之子。221 年立为太子，223 年在成都继位，先后任用诸葛亮、蒋琬、费祎处理军政。263 年邓艾攻入蜀地，刘禅采纳谯周的主张，遣使请降。次年迁洛阳，受封安乐县公。',
 '《后主传》载立太子与 223 年五月即位。游戏以成年后的本局身份处理君主和武将行动。'),
('cao_shuang',
 '曹爽字昭伯，曹真长子。魏明帝死后与司马懿同受遗诏，他以大将军掌政，任用何晏等人，曾令军进攻汉中而无功。高平陵之变时交权，同年被杀。',
 '曹爽字昭伯，曹真长子。魏明帝即位后，他先历任散骑侍郎、城门校尉等职。239 年任大将军，与司马懿同受遗诏。掌政后任用何晏等。244 年由骆谷攻蜀，因道路和转运困难退兵。249 年高平陵事变中交权，随后被杀。',
 '《曹爽传》载明帝初即位时的任命、正始五年伐蜀及高平陵事变。'),
('xiahou_xuan',
 '夏侯玄字太初，夏侯尚之子。魏时任中护军、征西将军，曾随曹爽进攻汉中。他以议论人物、讨论制度著称。曹爽被杀后失权，后因李丰案被处死。',
 '夏侯玄字太初，夏侯尚之子。弱冠任散骑黄门侍郎，后任中护军，与司马懿讨论选官等制度。曹爽执政时，夏侯玄任征西将军，参加伐蜀。高平陵事变后被召还。254 年因李丰案被杀。',
 '《夏侯尚传》附夏侯玄事迹，载弱冠任职和嘉平六年李丰案。229 年是按年龄推算的出仕排期。'),
('he_yan',
 '何晏字平叔，南阳宛人，何进之孙。幼居曹氏，娶金乡公主。曹爽执政时，何晏任选官事务，参与清谈、撰集《论语集解》。高平陵之变后同曹爽等遇害。',
 '何晏字平叔，南阳宛人，何进之孙。年少随母入曹氏家，后娶公主。明帝时任闲职，曹爽掌政后历任侍中、尚书，参与选官。何晏等编集《论语集解》。249 年高平陵事变后与曹爽等一同被杀。',
 '《曹爽传》及裴注引《魏略》载何晏任职。游戏以明帝即位后的阶段安排其登场，月份缺载。'),
('guanqiu_jian',
 '毌丘俭字仲恭，河东闻喜人。魏明帝时守幽州，后两次出兵高句丽。任镇东将军时，他与文钦在寿春起兵反对司马师，失败后逃亡被杀。',
 '毌丘俭字仲恭，河东闻喜人。曹叡为平原王时任其文学，曹叡即位后历任尚书郎、羽林监。后来领幽州军政，出兵高句丽。255 年与文钦在寿春举兵反对司马师，兵败后被杀。',
 '《毌丘俭传》载其在明帝即位前为平原王文学。游戏在 222 年安排任事，月份为近似。'),
('wen_qin',
 '文钦字仲若，谯郡人，曹魏将领。正元二年与毌丘俭在淮南起兵反司马师，战败后奔吴。后率兵援救诸葛诞，因意见不合被诸葛诞杀死。',
 '文钦字仲若，谯郡人，文稷之子。早年卷入魏讽案，后来在魏任将领。255 年与毌丘俭举兵反对司马师，兵败投吴。诸葛诞举兵后，文钦奉吴命入寿春援助。城被围时，他和诸葛诞意见不合，被诸葛诞杀死。',
 '事见《毌丘俭传》附文钦事迹及《诸葛诞传》。游戏取魏讽案之后的 220 年开局为早期登场。'),
('wen_yang',
 '文鸯名俶，小字阿鸯，是文钦之子。随父参加淮南起兵，曾夜袭司马师大营。父亲被诸葛诞杀后归魏，入晋后曾出击鲜卑，最后在晋廷内乱中被诛。',
 '文鸯名俶，小字阿鸯，文钦之子。255 年随父举兵，曾率军夜间迫近司马师营。文钦兵败后父子投吴，后来一同进入寿春。文钦被诸葛诞杀死后，文鸯出降魏军。入晋后曾出击鲜卑，291 年晋廷政变中被杀。',
 '事见《毌丘俭传》裴注、《诸葛诞传》和《晋书》。游戏从 255 年有明确战事的阶段安排登场。'),
('jiang_wei',
 '姜维字伯约，天水冀人。诸葛亮首出祁山时由魏入蜀，后为蜀汉大将军，多次率兵北伐。蜀亡后他降钟会、试图借钟会起兵恢复蜀汉，成都兵变时遇害。',
 '姜维字伯约，天水冀人。原为天水郡吏、州从事，后参本郡军务。228 年诸葛亮进兵祁山，天水太守怀疑姜维等人响应蜀军，拒绝他们入城，姜维遂投诸葛亮。后来任蜀汉大将军，多次北伐。蜀亡后与钟会共谋起事，264 年在成都兵变中被杀。',
 '《姜维传》载郡吏生涯与建兴六年入蜀。游戏以天水代表早年任事，228 年春转仕的月份为近似。'),
('jiang_wan',
 '蒋琬字公琰，零陵湘乡人，随刘备入蜀，后长期协助诸葛亮掌后方政务。诸葛亮死后主持军政，官至大司马，屯汉中、后来移镇涪。',
 '蒋琬字公琰，零陵湘乡人。以州书佐随刘备入蜀，曾任广都长。诸葛亮北伐时，他在后方办理留府事务，供应军粮。234 年诸葛亮死后，蒋琬接掌军政，后来任大司马，先驻汉中，再移驻涪县。',
 '《蒋琬传》载从刘备入蜀、留府供军及其后驻跸。游戏按 211 年入蜀阶段安排登场。'),
('fei_yi',
 '费祎字文伟，江夏鄳人，少年随族父入蜀，后来奉使孙吴。蒋琬之后任大将军、录尚书事，处理军国政务。延熙十六年宴会上遭降人郭循刺杀。',
 '费祎字文伟，江夏鄳人，少年随族父费伯仁入蜀。刘备平益州后在蜀任职，后来数次奉使孙吴。蒋琬之后任大将军、录尚书事。253 年岁首大会上，降人郭循行刺，费祎被杀。',
 '《费祎传》载入蜀、出使与延熙十六年岁首遇刺。游戏按蜀中任事阶段配置早期登场。'),
('dong_yun',
 '董允字休昭，董和之子，南郡枝江人。先为太子舍人，后任蜀汉侍中，屡次规谏刘禅，限制宦官黄皓干政。晚年兼任尚书令，延熙九年卒。',
 '董允字休昭，董和之子，南郡枝江人。刘备立太子后，董允任太子舍人、洗马。刘禅继位后，他任黄门侍郎，后领宫中宿卫，多次规谏刘禅，约束宦官黄皓。晚年任侍中、守尚书令，246 年卒。',
 '《董允传》载太子时期及宫省任职。214 年登场代表随家居蜀阶段，太子和宫中任职发生在其后。'),
('lu_kang',
 '陆抗字幼节，陆逊之子。继领江陵一线军务，在西陵击败步阐叛军并阻挡晋援。曾与晋将羊祜相持，晚年上疏指出边防兵力不足。',
 '陆抗字幼节，陆逊之子。245 年陆逊去世后，陆抗受任建武校尉，领其父旧部。后来督西陵等处。272 年步阐以西陵降晋，陆抗围城并阻击晋军，夺回西陵。晚年上疏陈述边防兵力之不足，274 年卒。',
 '《陆抗传》载父卒后领兵、凤凰元年西陵战事及凤凰三年卒。游戏以江陵代表西陵防区。'),
('ding_feng',
 '丁奉字承渊，庐江安丰人。早年为诸将部曲，东兴之战中率轻兵先攻魏阵。孙休继位后，他参与诛孙綝，后官至大司马。',
 '丁奉字承渊，庐江安丰人。早年曾在甘宁、陆逊、潘璋等将领麾下作战。252 年东兴之战，丁奉率部先到，冒雪突击魏军。孙休继位后，丁奉与张布等参与诛孙綝。后来任大司马，271 年卒。',
 '《丁奉传》载早年从军、东兴和诛孙綝。初次任军职的年月缺载，游戏以 208 年安排登场。'),
('liao_hua',
 '廖化本名淳，字元俭，襄阳人，曾为关羽主簿。荆州失守后脱离吴方，护送母亲重归刘备。后历任广武督、右车骑将军等，蜀亡后迁洛途中去世。',
 '廖化本名淳，字元俭，襄阳人，曾任关羽主簿。关羽战败后，他一度属吴，随后诈死，携母西行，在秭归与东征的刘备会合。刘备任他为宜都太守。后官至右车骑将军，蜀亡后迁往洛阳途中去世。',
 '《宗预传》附廖化事迹。游戏以江陵表示荆州易手后的吴方驻地，以永安代表西返阶段。'),
('ctk_5f20_608c',
 '张悌字巨先，襄阳人。孙休时任屯骑校尉，吴末官至丞相。西晋伐吴时，与沈莹、诸葛靓渡江迎击王浑部，兵败身亡。',
 '张悌字巨先，襄阳人，孙休时任屯骑校尉，吴末任丞相。280 年晋军南下，张悌与沈莹、诸葛靓率军渡江抵抗王浑部。交战失利，张悌战死。',
 '《孙皓传》记拜相，吴晋交战见《晋书·王浑传》等。游戏由孙休时期的 258 年起安排其在吴任职。');

UPDATE officers AS officer
SET biography = review.biography
FROM late_officer_review AS review
WHERE officer.id = review.officer_id AND officer.biography = review.old_biography;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT review.officer_id, 'service_chronology_036', source.external_id,
       source.source_url, source.confidence, review.source_note
FROM late_officer_review AS review
JOIN officer_external_ids AS source ON source.officer_id = review.officer_id
WHERE source.source = 'biography_review_024'
ON CONFLICT DO NOTHING;

UPDATE officers
SET birth_year = 205, birth_year_estimated = 1
WHERE id = 'cao_rui' AND birth_year IS NULL;

WITH placements(id, old_year, old_faction, old_city, year, month, faction, city, notes) AS (VALUES
 ('expansion_003_start_cao_rui', 190, 'cao_cao', 'xuchang', 220, 1, 'cao_cao', 'ye', '游戏以受封武德侯阶段安排登场，邺为初始驻地。生年从裴注推算。'),
 ('start_liu_shan', 225, 'liu_bei', 'chengdu', 223, 5, 'liu_bei', 'chengdu', '建兴元年五月刘禅在成都继位，游戏按此安排登场。'),
 ('expansion_003_start_xiahou_xuan', 190, 'cao_cao', 'xuchang', 229, 1, 'cao_cao', 'luoyang', '史称弱冠任职，游戏以 229 年代表其早期在朝任职。'),
 ('expansion_003_start_he_yan', 190, 'cao_cao', 'xuchang', 226, 1, 'cao_cao', 'luoyang', '明帝即位后何晏任闲职，年月以 226 年近似。'),
 ('expansion_003_start_guanqiu_jian', 190, 'cao_cao', 'xuchang', 222, 1, 'cao_cao', 'ye', '以曹叡为平原王时的文学任职阶段安排，月份和邺城为玩法部署。'),
 ('expansion_003_start_wen_qin', 190, 'cao_cao', 'xuchang', 220, 1, 'cao_cao', 'qiao', '魏讽案后留于曹氏，游戏以 220 年和谯郡近似部署。'),
 ('expansion_003_start_wen_yang', 190, 'cao_cao', 'xuchang', 255, 1, 'cao_cao', 'shouchun', '以随父参与淮南之争为登场，有明确战事的纪年见《毌丘俭传》及裴注。'),
 ('start_jiang_wei', 220, 'liu_bei', 'chengdu', 220, 1, 'cao_cao', 'tianshui', '姜维早年历任天水郡吏和州从事。游戏以 220 年为近似排期。'),
 ('expansion_003_start_jiang_wan', 209, 'liu_bei', 'xiangyang', 211, 1, 'liu_bei', 'jiangzhou', '以蒋琬随刘备入蜀阶段安排，江州为玩法驻地。'),
 ('expansion_003_start_lu_kang', 190, 'sun_quan', 'jianye', 245, 3, 'sun_quan', 'jiangling', '陆逊卒后陆抗领其旧部，游戏以 245 年春和江陵表示任职。'),
 ('expansion_003_start_ding_feng', 190, 'sun_quan', 'jianye', 208, 1, 'sun_quan', 'lujiang', '以早年在江东诸将军中从军阶段安排，确切年月缺载。'),
 ('expansion_003_start_liao_hua', 219, 'liu_bei', 'xiangyang', 219, 1, 'liu_bei', 'yongan', '廖化先为关羽主簿。219 年开局阶段的势力据史，永安为玩法部署。'),
 ('ctk_start_ctk_5f20_608c', 258, NULL, NULL, 258, 1, 'sun_quan', 'jianye', '孙休时任屯骑校尉。游戏以其即位之年和建业安排，具体月份缺载。')
)
UPDATE officer_life_events AS event
SET event_year = placements.year, event_month = placements.month, faction_id = placements.faction,
    city_id = placements.city, notes = placements.notes
FROM placements
WHERE event.id = placements.id AND event.event_year = placements.old_year AND event.event_month = 1
  AND event.event_kind = 'Appear' AND event.faction_id IS placements.old_faction
  AND event.city_id IS placements.old_city
  AND event.notes IN ('根据第一版历史目录生成的初始登场事件',
                      'expansion_003 扩充人物初始登场事件',
                      'Characters_of_the_Three_Kingdoms 导入人物初始登场事件',
                      'expansion_003 扩充人物初始登场事件；出场校订018：以荆州入蜀阶段的文官班底安排。年份、月份、驻城和归属均为玩法部署，不作确切任官记录。');

WITH stages(id, officer_id, year, month, kind, faction_id, city_id, notes) AS (VALUES
 ('review_036_cao_rui_luoyang', 'cao_rui', 226, 5, 'MoveToCity', 'cao_cao', 'luoyang', '《明帝纪》载黄初七年五月即位。游戏以洛阳代表在朝阶段。'),
 ('review_036_liao_hua_wu', 'liao_hua', 220, 1, 'ServeFaction', 'sun_quan', 'jiangling', '关羽败后廖化一度属吴，取荆州易手后的开局阶段安排。'),
 ('review_036_liao_hua_shu', 'liao_hua', 221, 7, 'ServeFaction', 'liu_bei', 'yongan', '刘备东征时廖化携母返蜀，取该年夏季及永安为近似部署。'),
 ('review_036_jiang_wei_shu', 'jiang_wei', 228, 2, 'ServeFaction', 'liu_bei', 'hanzhong', '《姜维传》载诸葛亮首出祁山时归蜀，月份和汉中驻地为玩法近似。'),
 ('review_036_wen_qin_wu', 'wen_qin', 255, 2, 'ServeFaction', 'sun_quan', 'jianye', '与毌丘俭举兵失利后奔吴，游戏以正元二年初安排。'),
 ('review_036_wen_yang_wu', 'wen_yang', 255, 2, 'ServeFaction', 'sun_quan', 'jianye', '文鸯随父奔吴，月份与驻城为玩法安排。'),
 ('review_036_wen_yang_wei', 'wen_yang', 258, 2, 'ServeFaction', 'cao_cao', 'shouchun', '文钦被杀后，文鸯向围城魏军投降，游戏沿用寿春战事月次。'),
 ('review_036_cao_rui_death', 'cao_rui', 239, 1, 'Die', NULL, NULL, '依据《明帝纪》的纪年。'),
 ('review_036_jiang_wan_death', 'jiang_wan', 246, 11, 'Die', NULL, NULL, '依据《后主传》的纪年。'),
 ('review_036_dong_yun_death', 'dong_yun', 246, 12, 'Die', NULL, NULL, '《董允传》载延熙九年卒，月份缺载。'),
 ('review_036_he_yan_death', 'he_yan', 249, 1, 'Die', NULL, NULL, '高平陵事变后与曹爽同死。'),
 ('review_036_fei_yi_death', 'fei_yi', 253, 1, 'Die', NULL, NULL, '《费祎传》载延熙十六年岁首遇刺。'),
 ('review_036_xiahou_xuan_death', 'xiahou_xuan', 254, 2, 'Die', NULL, NULL, '嘉平六年李丰案。'),
 ('review_036_guanqiu_jian_death', 'guanqiu_jian', 255, 1, 'Die', NULL, NULL, '淮南兵败后身亡。'),
 ('review_036_wen_qin_death', 'wen_qin', 258, 2, 'Die', NULL, NULL, '寿春被围期间被诸葛诞杀死。'),
 ('review_036_liao_hua_death', 'liao_hua', 264, 12, 'Die', NULL, NULL, '迁往洛阳途中卒，月份缺载。'),
 ('review_036_ding_feng_death', 'ding_feng', 271, 12, 'Die', NULL, NULL, '《丁奉传》载建衡三年卒，月份缺载。'),
 ('review_036_lu_kang_death', 'lu_kang', 274, 12, 'Die', NULL, NULL, '《陆抗传》载凤凰三年卒，月份取年末。'),
 ('review_036_wen_yang_death', 'wen_yang', 291, 12, 'Die', NULL, NULL, '入晋后在晋廷政变中遇害，月份取年末。')
)
INSERT INTO officer_life_events
    (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT id, officer_id, year, month, kind, faction_id, city_id, notes
FROM stages
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS old
    WHERE old.officer_id = stages.officer_id AND old.event_kind = stages.kind
      AND (old.event_year, old.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

DROP TABLE late_officer_review;
