-- Fictional campaign episodes inspired by the officers' regional roles.
INSERT INTO event_stories (id, title, subject_officer_id) VALUES
('shi_xie_ferry_measures', '士燮·渡口验斛', 'shi_xie'),
('ma_teng_well_agreement', '马腾·井旁立约', 'ma_teng');

INSERT INTO dynamic_event_templates
(id, event_kind, polarity, severity, event_scope, target_scope, base_weight, target_cooldown_turns, deadline_turns, enabled, title, summary, detail) VALUES
('shi_xie_ferry_measures', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '渡口验斛', '{city}的船户与粮铺各执一只粮斛', '两艘载粮船到了{city}，卸船人却因收粮时用哪只斛吵了起来。船户怕再吃亏，宁可把粮留在舱中。河边几户人家的隔日口粮已经无着。{officer}请船户与粮铺各把量器搬来，又让里正报上缺粮人家。府中眼下可以先公验量器，也可以开仓应急。此为本局虚构见闻。'),
('shi_xie_market_ledger', 'Economy', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '公斛立簿', '{city}的船户来问下次进粮按哪一只斛', '量器公验之后，船户愿照当众认定的斛卸粮，粮铺也派人来看了刻痕。{officer}收到两件事。一是客商请府中留下可供查验的公斛记录，二是渡口还有一笔积欠的市钱。收钱可以补足库用，几家小铺却说刚周转过来。此为本局虚构见闻。'),
('shi_xie_relief_list', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '粮棚回簿', '{city}的里正送回来第一批散粮的领粮册', '开仓后，里正把{city}粮棚的领粮册送到{officer}面前。其中几户愿意留下谋生，问本地能否再接济几日。另有一位医工替排队的伤病人换过布带，想为粮棚留一只共用药囊。户册和经费都摆在案上，府中也可以先照原册结清。此为本局虚构见闻。'),
('ma_teng_well_agreement', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '井旁立约', '{city}的军士与乡民在井边争水', '{city}近郊的泉沟渐浅，守卒牵马来饮水时，乡民已经排满井栏。{officer}叫双方各留一人说话。乡老请求先清井沟、定下取水时辰，马户却说另有商队肯用钱买粮，府中可先做成这笔交易，再商量怎么补井上用度。此为本局虚构见闻。'),
('ma_teng_well_repairs', 'Opportunity', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '井栏与水槽', '{city}乡民依新时辰取水，旧木槽仍在漏水', '自从分时取水，{city}井边少了口角，漏水的旧槽却拖慢了队伍。修井匠提出更换槽板，并把溢水引到田沟。另一个办法是备下一箱料木，留给日后抢修。{officer}把两份用料单摊在井旁，请乡老先看清所需。此为本局虚构见闻。'),
('ma_teng_market_flag', 'Military', 'Positive', 'Info', 'Player', 'PlayerCity', 18, 0, 2, 1, '市前的旗样', '{city}商队带着样旗和新的买粮条款回来', '马户带回首笔交易的钱，井边的争执也因取水队伍分开而暂缓。{city}的匠人捎来一面样旗，可以用来辨认巡守队伍。客商则愿再付钱补进一批粮货。{officer}请先核库账，再定是留旗、卖粮，还是结清往来。此为本局虚构见闻。');

INSERT INTO event_story_chapters (template_id, story_id, chapter) VALUES
('shi_xie_ferry_measures', 'shi_xie_ferry_measures', 1),
('shi_xie_market_ledger', 'shi_xie_ferry_measures', 2),
('shi_xie_relief_list', 'shi_xie_ferry_measures', 2),
('ma_teng_well_agreement', 'ma_teng_well_agreement', 1),
('ma_teng_well_repairs', 'ma_teng_well_agreement', 2),
('ma_teng_market_flag', 'ma_teng_well_agreement', 2);

INSERT INTO dynamic_event_choices
(template_id, choice_id, label, description, is_default, sort_order, outcome_text) VALUES
('shi_xie_ferry_measures', 'measure', '请各铺公验量器', '金 −60，商业 +4。一个月后处理公斛与市钱。', 0, 1, '{city}出 60 金请人当众比较两斛容积。照公验结果，船户把第一批粮卸给粮铺，本城商业改善 4。{officer}约他们下月再议往后的量法。'),
('shi_xie_ferry_measures', 'relief', '先开仓接济', '粮 −160，治安 +4。两个月后查验散粮户册。', 0, 2, '{city}从仓中拨出 160 粮。里正另设一处粮棚，缺粮人家领到了口粮，渡口让出卸货的地方，治安改善 4。两个月后核对领粮户册。'),
('shi_xie_ferry_measures', 'witness', '请里正就地调停', '治安 +1，免费结束故事。', 1, 3, '里正在{city}渡口听完双方的话，请船户和粮铺当面约定本次用斛。船得以卸货，治安改善 1，往后的量法留待商户自行商议。'),
('shi_xie_market_ledger', 'ledger', '誊录公验规程', '金 −140，政务簿 1 件入库。领取受库容与围城限制。', 0, 1, '{city}付 140 金，请府吏把量器刻痕、验斛程序和市钱条目誊成政务簿。簿册 1 件收入府库，供日后配发。'),
('shi_xie_market_ledger', 'collect', '征清积欠市钱', '金 +100，治安 −3。', 0, 2, '{city}逐户催缴积欠的市钱，府库收进 100 金。几家小铺不得不把新粮转手筹钱，渡边怨声渐起，治安下降 3。'),
('shi_xie_market_ledger', 'post', '公示验斛结果', '商业 +2，免费结清。', 1, 3, '{city}将公验结果贴在渡口，让买卖双方都能查对。船户按刻痕量粮，往来顺畅了些，商业改善 2，积欠市钱仍按原例办理。'),
('shi_xie_relief_list', 'kit', '给粮棚备医药囊', '金 −110，医药囊 1 件入库。领取受库容与围城限制。', 0, 1, '医工按换洗所需列了单子，{city}付 110 金备下器具。医药囊 1 件收入府库，待另行配发。领粮册由里正签收结清。'),
('shi_xie_relief_list', 'settle', '续济愿意落籍的人家', '粮 −120，人口 +220，治安 +4。', 0, 2, '{city}再拨 120 粮，让愿意留下的外来人家先安顿几日。里正把他们登记入籍，本城人口增加 220，治安改善 4。'),
('shi_xie_relief_list', 'close', '照原册结清', '治安 +2，免费结清。', 1, 3, '里正当面念完领粮册，众人核对后各自散去。{city}将余下名单转交里正平常照看，治安改善 2，本次粮棚开支已结清。'),
('ma_teng_well_agreement', 'schedule', '清沟并约定取水时辰', '建材 −65，农业 +2，治安 +3。两个月后查看井栏。', 0, 1, '{city}拨出 65 建材修整井沟。清出的水先流入侧边田沟，农业改善 2。军士与乡民分时取水，治安改善 3。两个月后再看井栏和木槽。'),
('ma_teng_well_agreement', 'market', '借近郊集市筹钱', '粮 −110，金 +80，商业 +3。一个月后商队带货回访。', 0, 2, '{city}安排马户在集市装货，交割 110 粮，收进 80 金，商业改善 3。马匹改由集市旁另一处水槽接应，商队约下月再来。'),
('ma_teng_well_agreement', 'wait', '请两边错开今日取水', '治安 +1，免费结束故事。', 1, 3, '{officer}请两边先按今日的队伍错开取水。乡民取满水桶后，守卒才牵马过来，{city}治安改善 1。以后如何修井，乡老另行商议。'),
('ma_teng_well_repairs', 'rebuild', '换槽板并引水入田', '建材 −120，农业 +8，治安 +3。', 0, 1, '{city}拨出 120 建材换槽板。修井匠把多出来的水导入最近的田沟，农业改善 8。军士和乡民按新井栏取水，治安改善 3。'),
('ma_teng_well_repairs', 'tools', '购置备用木工料', '金 −65，工料箱 1 份入库。领取受库容与围城限制。', 0, 2, '{city}付 65 金买下一批裁好的木料和木楔。工料箱 1 份收入府库，日后可用于抢修。井边照原时辰继续取水。'),
('ma_teng_well_repairs', 'staves', '留下分时木牌', '治安 +2，免费结清。', 1, 3, '军士与乡民各认领一块木牌，换班时再依牌取水。{city}井边维持现有用水安排，治安改善 2。'),
('ma_teng_market_flag', 'banner', '请本地匠人制旗', '金 −145，军旗 1 件入库。领取受库容与围城限制。', 0, 1, '{city}付 145 金按样制旗。匠人交来的军旗 1 件收入府库，{officer}留待日后随军令配发。商队的粮货订单就此结清。'),
('ma_teng_market_flag', 'trade', '再交一批粮货', '粮 −340，金 +210，商业 +3。', 0, 2, '{city}备好 340 粮交割，客商付进 210 金，商业改善 3。马户按上次的地方装车，井旁的取水队伍继续照旧。'),
('ma_teng_market_flag', 'settle', '结清往来账目', '商业 +1，免费结清。', 1, 3, '{city}结清首笔交易，马户送商队离开市门，沿途相熟的买卖人又多了几家，商业改善 1。');

INSERT INTO dynamic_event_choice_effects (template_id, choice_id, effect_kind, amount, sort_order) VALUES
('shi_xie_ferry_measures', 'measure', 'CityGold', -60, 1),
('shi_xie_ferry_measures', 'measure', 'CityCommerce', 4, 2),
('shi_xie_ferry_measures', 'relief', 'CityFood', -160, 1),
('shi_xie_ferry_measures', 'relief', 'CityOrder', 4, 2),
('shi_xie_ferry_measures', 'witness', 'CityOrder', 1, 1),
('shi_xie_market_ledger', 'ledger', 'CityGold', -140, 1),
('shi_xie_market_ledger', 'collect', 'CityGold', 100, 1),
('shi_xie_market_ledger', 'collect', 'CityOrder', -3, 2),
('shi_xie_market_ledger', 'post', 'CityCommerce', 2, 1),
('shi_xie_relief_list', 'kit', 'CityGold', -110, 1),
('shi_xie_relief_list', 'settle', 'CityFood', -120, 1),
('shi_xie_relief_list', 'settle', 'CityPopulation', 220, 2),
('shi_xie_relief_list', 'settle', 'CityOrder', 4, 3),
('shi_xie_relief_list', 'close', 'CityOrder', 2, 1),
('ma_teng_well_agreement', 'schedule', 'CityMaterials', -65, 1),
('ma_teng_well_agreement', 'schedule', 'CityAgriculture', 2, 2),
('ma_teng_well_agreement', 'schedule', 'CityOrder', 3, 3),
('ma_teng_well_agreement', 'market', 'CityFood', -110, 1),
('ma_teng_well_agreement', 'market', 'CityGold', 80, 2),
('ma_teng_well_agreement', 'market', 'CityCommerce', 3, 3),
('ma_teng_well_agreement', 'wait', 'CityOrder', 1, 1),
('ma_teng_well_repairs', 'rebuild', 'CityMaterials', -120, 1),
('ma_teng_well_repairs', 'rebuild', 'CityAgriculture', 8, 2),
('ma_teng_well_repairs', 'rebuild', 'CityOrder', 3, 3),
('ma_teng_well_repairs', 'tools', 'CityGold', -65, 1),
('ma_teng_well_repairs', 'staves', 'CityOrder', 2, 1),
('ma_teng_market_flag', 'banner', 'CityGold', -145, 1),
('ma_teng_market_flag', 'trade', 'CityFood', -340, 1),
('ma_teng_market_flag', 'trade', 'CityGold', 210, 2),
('ma_teng_market_flag', 'trade', 'CityCommerce', 3, 3),
('ma_teng_market_flag', 'settle', 'CityCommerce', 1, 1);

INSERT INTO dynamic_event_choice_requirements (template_id, choice_id, requirement_kind, amount, sort_order) VALUES
('shi_xie_ferry_measures', 'measure', 'CityGold', 60, 1),
('shi_xie_ferry_measures', 'relief', 'CityFood', 160, 1),
('shi_xie_market_ledger', 'ledger', 'CityGold', 140, 1),
('shi_xie_relief_list', 'kit', 'CityGold', 110, 1),
('shi_xie_relief_list', 'settle', 'CityFood', 120, 1),
('ma_teng_well_agreement', 'schedule', 'CityMaterials', 65, 1),
('ma_teng_well_agreement', 'market', 'CityFood', 110, 1),
('ma_teng_well_repairs', 'rebuild', 'CityMaterials', 120, 1),
('ma_teng_well_repairs', 'tools', 'CityGold', 65, 1),
('ma_teng_market_flag', 'banner', 'CityGold', 145, 1),
('ma_teng_market_flag', 'trade', 'CityFood', 340, 1);

INSERT INTO event_story_links (template_id, choice_id, next_template_id, delay_turns) VALUES
('shi_xie_ferry_measures', 'measure', 'shi_xie_market_ledger', 1),
('shi_xie_ferry_measures', 'relief', 'shi_xie_relief_list', 2),
('ma_teng_well_agreement', 'schedule', 'ma_teng_well_repairs', 2),
('ma_teng_well_agreement', 'market', 'ma_teng_market_flag', 1);

INSERT INTO event_choice_equipment (template_id, choice_id, equipment_id, count) VALUES
('shi_xie_market_ledger', 'ledger', 'administrative-ledger', 1),
('shi_xie_relief_list', 'kit', 'healer-kit', 1),
('ma_teng_market_flag', 'banner', 'command-banner', 1);

INSERT INTO dynamic_event_choice_items
(template_id, choice_id, item_id, required_count, change_amount) VALUES
('ma_teng_well_repairs', 'tools', 'tool-crate', 0, 1);
