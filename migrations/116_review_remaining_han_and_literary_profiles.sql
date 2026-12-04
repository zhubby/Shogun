-- Review the remaining Han court, family, and literary profiles.
-- Match stock fields individually so existing catalog edits remain intact.
WITH profiles(id, old_biography, old_notes, biography, notes) AS (VALUES
    ('ctk_5218_8206', '刘舆又名刘方，曾任山阳太守。其二子刘岱、刘繇在汉末分别以兖州和扬州任职见于史书。', '史料依据为《三国志》卷四十九，吴书四　刘繇太史慈士燮传第四。父子关系见《刘繇传》裴注引《续汉书》，未载确切生卒。', '刘舆又名刘方，东莱牟平人，曾任山阳太守。他的两个儿子刘岱、刘繇在汉末各领一州，刘岱任兖州刺史，刘繇后来受诏为扬州刺史。', '《刘繇传》裴注引《续汉书》记刘舆的异名和官职，任职年月、生卒未详。旧录 160 年为估值，晚于刘繇的推定生年。取消无史据的 190 年登场和 192 年离场，列入资料名册。'),
    ('ctk_5218_9676_32', '刘陶字季冶，刘晔之子。曹爽掌政时任选部郎，善辩、喜品评人物，与夏侯玄有思想论辩。其言行主要见《刘晔传》裴注引《傅子》。', '史料依据为《三国志》卷十四，魏书十四　程郭董刘蒋刘传第十四。原录255年生与249年前已任职冲突。生卒暂缺，游戏按曹爽辅政时期安排登场。', '刘陶字季冶，淮南成德刘氏，刘晔的幼子。曹爽辅政时，他任选部郎，与夏侯玄辩论孔子是否为圣人。曹爽败后，他退居乡里。干宝《晋纪》说，毌丘俭起兵后，大将军问计，因他答得含混，外放他任平原太守，后来又派人追杀他。', '《刘晔传》正文记官至平原太守。曹爽时事见裴注引《傅子》，结局见裴注引干宝《晋纪》。生年无载，游戏取 240 年在洛阳登记任事，离场取 255 年岁末。本人与灵帝朝进谏的颍川刘陶同名。'),
    ('ctk_5f20_8861', '张衡为张陵之子、张鲁之父。史书在张鲁本传中以一句记其继承张陵的宗教活动，道教文献后来尊其为嗣师。', '史料依据为《三国志》卷八，魏书八　二公孙陶四张传第八。旧录字平子、籍贯和78至139年属于同名天文学家。张鲁父亲的生卒缺载，资料名册可查。', '张衡是张陵的儿子、张鲁的父亲。张陵在蜀地传道，死后由张衡承继。张衡去世后，张鲁继续传习，后来进入汉中。', '《张鲁传》用数语交代三代传承，张衡的字号、籍贯、驻地和生卒无传。东汉天文学家张衡字平子，是另一位同名人物。本档留作张氏谱系资料。'),
    ('ctk_5f20_9053_9675', '张道陵初名张陵，曾客居蜀地学道。张鲁传将张氏教团追溯到他，入道者曾输米。他的儿子张衡承习，孙张鲁后来据汉中。', '史料依据为《三国志》卷八，魏书八　二公孙陶四张传第八。生卒及字主要出于较晚的道教传记，正史只简记家系和传道。', '张陵后世称张道陵。东汉时，他客居蜀地，在鹄鸣山一带学道，传授道书。从他受道的人交纳五斗米。张陵死后，儿子张衡和孙子张鲁先后承继。', '《张鲁传》记张陵客蜀、传道及家系，沛国丰人的记载直接指张鲁。籍贯栏沿用张氏族里。34 至 156 年来自后世道教传统，均为旧档估值，52 年是游戏为年表安排的登场。'),
    ('gai_xun', '盖勋字元固，敦煌广至人。曾任汉阳长史，凉州叛乱时组织守备，兵败被俘，因声望获释。后来任京兆尹，与董卓意见相左，病卒前仍拒受其馈问。', '史料依据为《后汉书》卷五十八，列传第四十八。生年据卒年和史载享年折算。', '盖勋字元固，敦煌广至人，举孝廉后任汉阳长史。凉州乱起，他参与救援和守城，兵败后获释。他后来任汉阳太守、讨虏校尉、京兆尹，曾追究长安县令杨党的贪赃。董卓掌权后，盖勋病卒，遗命拒受董卓的丧礼赠物。', '据《盖勋传》五十一岁卒推算生年。游戏沿用 191 年卒、十二月离场的排期。180 年敦煌登场属于西凉开局部署，以家乡代表早年驻地。'),
    ('lady_feng', '冯方之女避乱扬州时为袁术所见，后入其后宫。裴注所引《九州春秋》记她因受袁术宠爱而遭其他妇人嫉害。', '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。事迹仅见裴注引《九州春秋》，姓名、生卒未详。', '《九州春秋》记，司隶冯方的女儿避乱到扬州。袁术登城看见她，把她纳入后宫。其他妇人嫉妒她受宠，后来将她杀害，谎称她因不得志而自尽。袁术信以为真，厚葬了她。', '姓名、籍贯及生卒年月缺载。故事见《袁术传》裴注。游戏取袁术移据淮南的 193 年，以寿春代表她的扬州活动地。'),
    ('lady_li_machao', '游戏以李氏称呼这名与马超家室相关的角色。裴注所引《典略》记马超入蜀时将妾董氏及子马秋留在汉中，董氏是史料另载的人物。', '创作依据为《三国志》卷二十五，魏书二十五　辛毗杨阜高堂隆传第二十五。李氏的身份与婚配缺乏直接史证，作游戏设定。 出场校订018：马超妻李氏的家族部署，编入马腾势力为玩法近似。游戏出场年195；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。', '李氏是游戏设定中的马超家室角色。马超从汉中转投刘备时，其家眷的史事另见《典略》。该书记马超的庶妻董氏与儿子马秋留在汉中依附张鲁，张鲁兵败后，董氏被曹操转给阎圃。', '李氏的婚配、籍贯和生卒均无直接史证。董氏是史籍另载的人物，出处为《马超传》裴注。195 年在武威随马腾势力登场为游戏安排。'),
    ('lady_yan_yuanshao', '刘夫人是袁绍后妻。袁绍偏爱幼子袁尚，死后刘夫人与袁尚一方在袁氏家内势力较强。史书又记她在袁绍死后处置曾受袁绍宠爱的妇人。', '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。相关记载亦见《后汉书·袁绍传》。个人名、生卒未详。', '刘夫人是袁绍的妻子。裴注引《典论》记她偏爱袁尚，多次称述其才。袁绍生前属意袁尚，尚未公开定下继承人。袁绍死后，审配、逢纪奉袁尚继位，同袁谭一方争权。《典论》还记刘氏在袁绍未下葬时杀死了五名受宠的妾室。', '袁氏家事见《袁绍传》及裴注。《后汉书》也引《典论》记妾室遇害。刘氏本名、生卒及与袁尚的生母关系缺少可确定的记载。游戏用邺城代表袁氏家眷驻地。'),
    ('ma_yunlu', '马云禄是《反三国演义》创作的人物，以马超之妹、能骑射的女将身份登场，并在该小说中与赵云成婚。', '创作依据为周大荒《反三国演义》。角色姓名与婚配依据现代小说。 出场校订018：现代小说《反三国演义》人物，按马氏故事班底安排。游戏出场年211；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。', '马云禄是周大荒《反三国演义》中的女将。她是马超的妹妹，擅长骑射，小说为她与赵云安排了婚配。游戏在 211 年关中战事前将她安排在武威，随马氏势力登场。', '角色姓名、亲属、婚配沿用周大荒小说设定。当前出处记录到书名，具体底本和回目待核。人物生卒栏留空。'),
    ('qiao_xuan_han', '桥玄字公祖，梁国睢阳人。东汉先后任度辽将军、司徒、太尉等职，曾领兵整治边境。他以刚直见称，亦曾赏识年轻的曹操。', '史料依据为《后汉书》卷五十一，列传第四十一。《武帝纪》作桥玄与曹操相识，年龄依本传。', '桥玄字公祖，梁国睢阳人。早年在郡县任职，桓帝时任度辽将军，参与守御北边。灵帝初，他入朝，先后为司空、司徒、太尉。他曾见尚未显名的曹操，认为曹操能在乱世中有所作为。', '《桥玄传》记他在光和六年（183 年）去世，年七十五，游戏按虚岁推定约 109 年生。卒月缺载，游戏取岁末。180 年开局陈留部署属于剧本分驻，籍贯为梁国睢阳。'),
    ('queen_zhang_lu', '史书记载，张鲁母亲来往于刘焉家，刘焉因而信任张鲁；刘璋继任后，张鲁母家遭诛。通俗故事中张鲁家庭另有不同的角色设置。', '创作依据为《三国志》卷八，魏书八　二公孙陶四张传第八。现有卢夫人用于本作角色设定。正史未载张鲁配偶姓名或此人的独立事迹。', '卢夫人是游戏为汉中剧情设定的张鲁家眷，随张鲁势力在汉中登场。她的称呼与婚配用于游戏中的人物关系。', '《张鲁传》所记因往来刘焉家而受其信任的妇人是张鲁之母，刘璋继任后杀了她与张鲁的家属。史籍未给出卢夫人的姓名、婚配或生卒。汉中登场属于游戏部署。'),
    ('yu_ji', '于吉是汉末方士。裴注引《江表传》说他在吴、会一带以符水行医，一些人加以敬奉，孙策对此不满，命人将其杀死。', '传说依据为《三国志》卷四十六，吴书一　孙破虏讨逆传第一。另有称干吉、联系《太平清领书》的材料，传承与时代有异说。', '于吉是汉末方术记载中的琅邪人。《江表传》说他在吴、会一带建精舍，以符水治病，被孙策下令处死。《搜神记》又称军中旱时孙策命他祈雨，随后仍杀了他。两书记述各异。', '裴松之并引两说，未定孰是。《后汉书·襄楷传》另载琅邪宫崇在顺帝时上呈其师干吉所得《太平清领书》，注文说明干为姓、吉为名。游戏取 199 年在吴郡在野登场，离场年月留空。'),
    ('zuo_ci', '左慈字元放，庐江人，传为东汉末方士。《后汉书》与《三国志》裴注都保存他与曹操相关的方术轶事。', '传说依据为《后汉书》卷八十二下，方术列传第七十二下。这些故事属于方术传记的叙述，神异细节无法按史实坐实。', '左慈字元放，庐江人。《魏略》说他以补导之术闻名，与甘始等方士同为军吏。《后汉书》另记他在曹操宴席上所行方术及脱身的传闻。', '籍贯和字有文献记载，神异轶事属于方术传叙事，生卒无确年。游戏约取 208 年在许昌以在野身份登场，表现他在曹操身边活动的时代。')
)
UPDATE officers AS officer
SET biography = CASE WHEN officer.biography = profiles.old_biography THEN profiles.biography ELSE officer.biography END,
    notes = CASE WHEN officer.notes = profiles.old_notes THEN profiles.notes ELSE officer.notes END
FROM profiles
WHERE officer.id = profiles.id
  AND (officer.biography = profiles.old_biography OR officer.notes = profiles.old_notes);

WITH sources(officer_id, title, url, confidence, notes) AS (VALUES
    ('ctk_5218_8206', '《三国志》卷四十九，刘繇传裴注引《续汉书》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/049.htm', 'High', '载刘繇父名舆，一名方，任山阳太守。'),
    ('ctk_5218_9676_32', '《三国志》卷十四，刘晔传裴注引《傅子》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/014.htm', 'High', '载字季冶、任选部郎及与夏侯玄的辩论。'),
    ('ctk_5218_9676_32', '《三国志》卷十四，刘晔传裴注引干宝《晋纪》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/014.htm', 'Medium', '记毌丘俭起兵后，刘陶被任命为平原太守，随后遭追杀。'),
    ('ctk_5218_9676_32', '《三国志》卷四，高贵乡公纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm', 'High', '毌丘俭起兵在正元二年正月。'),
    ('ctk_5f20_8861', '《三国志》卷八，张鲁传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/008.htm', 'High', '载张陵死后张衡行其道，张衡死后张鲁承继。'),
    ('ctk_5f20_9053_9675', '《三国志》卷八，张鲁传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/008.htm', 'High', '称张鲁祖父为陵，记录客居蜀地及五斗米传承。'),
    ('ctk_5f20_9053_9675', '《后汉书》卷七十五，刘焉传附张鲁', 'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/075.htm', 'High', '记张鲁随刘焉任事，进入汉中的经历。'),
    ('gai_xun', '《后汉书》卷五十八，盖勋传', 'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/058.htm', 'High', '载出仕、凉州守战、京兆任职和五十一岁病卒。'),
    ('lady_feng', '《三国志》卷六，袁术传裴注引《九州春秋》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/006.htm', 'Medium', '载冯方女避乱扬州、入袁术后宫、被害与下葬。'),
    ('lady_li_machao', '《三国志》卷三十六，马超传裴注引《典略》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/036.htm', 'High', '正文对应的裴注所载家眷为董氏与马秋。'),
    ('lady_yan_yuanshao', '《三国志》卷六，袁绍传裴注引《典论》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/006.htm', 'Medium', '记刘氏称许袁尚及袁绍死后的家内事件。'),
    ('lady_yan_yuanshao', '《后汉书》卷七十四上，袁绍传', 'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/074.htm', 'High', '载袁绍身后继承之争，注文引《典论》载刘氏事。'),
    ('ma_yunlu', '周大荒《反三国演义》', '', 'Low', '小说中的姓名、家系及婚配，具体底本和回目待核。'),
    ('qiao_xuan_han', '《后汉书》卷五十一，桥玄传', 'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/051.htm', 'High', '载历官三公、赏识曹操和光和六年卒，年七十五。'),
    ('qiao_xuan_han', '《三国志》卷一，武帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/001.htm', 'High', '载桥玄、何颙早年赏识曹操。'),
    ('queen_zhang_lu', '本作汉中角色设定', '', 'Low', '卢夫人作为张鲁的配偶用于游戏。'),
    ('queen_zhang_lu', '《三国志》卷八，张鲁传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/008.htm', 'High', '记张鲁之母来往刘焉家，后为刘璋所杀。'),
    ('yu_ji', '《三国志》卷四十六，孙策传裴注', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/046.htm', 'Medium', '存《江表传》《搜神记》两种记载及裴松之的按语。'),
    ('yu_ji', '《后汉书》卷三十下，襄楷传', 'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/030b.htm', 'Medium', '载顺帝朝宫崇上干吉神书，号《太平清领书》。'),
    ('zuo_ci', '《后汉书》卷八十二下，方术列传', 'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/082b.htm', 'Medium', '载字元放、庐江人及曹操席间的方术故事。'),
    ('zuo_ci', '《三国志》卷二十九，方技传裴注引《魏略》等', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/029.htm', 'Medium', '记左慈知补导之术及被招致曹氏军中。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_116', title, url, confidence, notes
FROM sources WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officers
SET birth_year = NULL, birth_year_estimated = 0
WHERE id = 'ctk_5218_8206' AND (birth_year, birth_year_estimated) = (160, 1);

UPDATE officers
SET birth_year = 109
WHERE id = 'qiao_xuan_han' AND (birth_year, birth_year_estimated) = (110, 1);

UPDATE officers
SET death_year = 183
WHERE id = 'qiao_xuan_han' AND (death_year, death_year_estimated) = (184, 0)
  AND EXISTS (
    SELECT 1 FROM officer_life_events
    WHERE id = 'ad184_die_qiao_xuan' AND (event_year, event_month, notes) = (184, 12, 'ad180 补充人物离场')
  );

-- Remove unsupported game dates while retaining any customized event.
DELETE FROM officer_life_events
WHERE requires_defeated_faction_id IS NULL
  AND ((id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) IS (
'ctk_start_ctk_5218_8206', 'ctk_5218_8206', 190, 1, 'Appear', NULL, NULL, 76, 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件'
) OR (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) IS (
'chronology_016_death_ctk_5218_8206', 'ctk_5218_8206', 192, 12, 'Die', NULL, NULL, NULL, '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。'
));

WITH revised_events(id, officer_id, old_year, old_month, old_kind, old_faction, old_city, old_loyalty, old_notes,
                    year, month, kind, faction, city, loyalty, notes) AS (VALUES
    ('ctk_start_ctk_5218_9676_32', 'ctk_5218_9676_32', 240, 1, 'Appear', NULL, NULL, 76, '人物校订024：按史载活动时期或家族代际设定玩法登场年。', 240, 1, 'ServeFaction', 'cao_cao', 'luoyang', 76, '曹爽掌政时任选部郎。游戏取 240 年在洛阳登场。'),
    ('expansion_003_start_lady_feng', 'lady_feng', 190, 1, 'Appear', 'yuan_shu', 'shouchun', 76, 'expansion_003 扩充人物初始登场事件', 193, 1, 'Appear', 'yuan_shu', 'shouchun', 76, '随袁术移据淮南登场，以寿春代表扬州活动地。'),
    ('expansion_003_start_yu_ji', 'yu_ji', 190, 1, 'Appear', 'han_court', 'luoyang', 76, 'expansion_003 扩充人物初始登场事件', 199, 1, 'Appear', 'wild', 'wu', 76, '《江表传》载于吉往来吴、会，游戏以 199 年初安排在野登场。'),
    ('expansion_003_start_zuo_ci', 'zuo_ci', 190, 1, 'Appear', 'han_court', 'luoyang', 76, 'expansion_003 扩充人物初始登场事件', 208, 1, 'Appear', 'wild', 'xuchang', 76, '约取 208 年安排在野登场，以许昌代表曹操身边活动时期。'),
    ('ad184_die_qiao_xuan', 'qiao_xuan_han', 184, 12, 'Die', NULL, NULL, NULL, 'ad180 补充人物离场', 183, 12, 'Die', NULL, NULL, NULL, '本传记光和六年卒，确月缺载，游戏取岁末。'),
    ('chronology_016_death_gai_xun', 'gai_xun', 191, 12, 'Die', NULL, NULL, NULL, '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。', 191, 12, 'Die', NULL, NULL, NULL, '本传载盖勋病卒，年五十一。游戏沿用 191 年岁末。')
)
UPDATE officer_life_events AS event
SET event_year = revised.year, event_month = revised.month, event_kind = revised.kind,
    faction_id = revised.faction, city_id = revised.city, loyalty = revised.loyalty, notes = revised.notes
FROM revised_events AS revised
JOIN officers AS officer ON officer.id = revised.officer_id
WHERE (event.id, event.officer_id) = (revised.id, revised.officer_id)
  AND (event.event_year, event.event_month, event.event_kind, event.faction_id, event.city_id, event.loyalty, event.notes)
      IS (revised.old_year, revised.old_month, revised.old_kind, revised.old_faction, revised.old_city, revised.old_loyalty, revised.old_notes)
  AND event.requires_defeated_faction_id IS NULL
  AND (event.id <> 'ad184_die_qiao_xuan' OR (officer.death_year, officer.death_year_estimated) = (183, 0));

WITH events(id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes) AS (VALUES
    ('review_116_liu_tao_death', 'ctk_5218_9676_32', 255, 12, 'Die', NULL, NULL, NULL,
     '《刘晔传》裴注引干宝《晋纪》，记毌丘俭起事后刘陶被追杀。游戏取岁末。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
SELECT events.id, events.officer_id, events.event_year, events.event_month, events.event_kind,
       events.faction_id, events.city_id, events.loyalty, events.notes
FROM events
JOIN officers AS officer ON officer.id = events.officer_id
WHERE officer.death_year IS NULL
  AND NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE existing.officer_id = events.officer_id AND existing.event_kind IN ('Die', 'BecomeUnavailable')
  )
  AND EXISTS (
    SELECT 1 FROM officer_life_events AS appearance
    WHERE appearance.officer_id = events.officer_id
      AND (appearance.event_year, appearance.event_month) < (events.event_year, events.event_month)
      AND appearance.notes = '曹爽掌政时任选部郎。游戏取 240 年在洛阳登场。'
  )
ON CONFLICT DO NOTHING;

WITH families(first_id, second_id, confidence, notes) AS (VALUES
    ('ctk_5f20_9053_9675', 'ctk_5f20_8861', 'High', '《张鲁传》记张陵之子张衡承继其道。'),
    ('liu_ye', 'ctk_5218_9676_32', 'High', '《刘晔传》记刘陶为刘晔之幼子。')
),
directions(source_id, target_id, confidence, notes) AS (
    SELECT first_id, second_id, confidence, notes FROM families
    UNION ALL SELECT second_id, first_id, confidence, notes FROM families
)
INSERT INTO officer_relationships (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
SELECT source_id, target_id, 'ParentChild', confidence, notes, 'service_chronology_116'
FROM directions WHERE TRUE
ON CONFLICT DO NOTHING;

-- Complete two inherited parent-child links without changing either profile.
INSERT INTO officer_relationships (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
SELECT target_officer_id, source_officer_id, relationship_kind, confidence, notes, source
FROM officer_relationships
WHERE relationship_kind = 'ParentChild' AND source = 'manual_curated'
  AND (source_officer_id, target_officer_id, confidence, notes) IN (
    ('cai_yan', 'cai_yong', 'High', '蔡琰字文姬，为蔡邕之女，以才学和归汉故事知名。'),
    ('xin_xianying', 'xin_pi', 'High', '辛宪英为辛毗之女，以识见明敏见称。')
  )
ON CONFLICT DO NOTHING;
