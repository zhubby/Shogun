WITH profiles(id, previous_biography, biography, notes) AS (VALUES
 ('ctk_5f20_89d2', '张角是巨鹿人，以太平道组织信众。中平元年密谋起事遭告发后，他与张宝、张梁举兵，自称天公将军。皇甫嵩攻广宗时，张角已经病死。',
  '张角是巨鹿人，以太平道聚集信众，遣弟子往各地传教，编成三十六方。马元义在京活动时，张角的弟子唐周告发了起事计划。184 年，张角通知各方提前举兵，自号天公将军。卢植率汉军进围广宗，后来被召还。董卓接掌围军后未能破城，朝廷遂遣皇甫嵩北上。皇甫嵩攻下广宗前，张角已病死。',
  '生年缺载，约 160 年为游戏估值。张角死于广宗决战之前，游戏随 184 年十月广宗战事登记。180 年甘陵驻地为剧本配置。'),
 ('ctk_5f20_5b9d', '张宝与兄张角、弟张梁同起黄巾，称地公将军。中平元年，皇甫嵩连克广宗、下曲阳，张宝在下曲阳被击破，起事主力由此瓦解。',
  '张宝是张角之弟。184 年黄巾举兵，他自号地公将军。皇甫嵩在广宗破张梁军后，与钜鹿太守郭典合兵进攻下曲阳。张宝于该年十一月战败被杀。',
  '字号、生年缺载，约 160 年为游戏估值。180 年中山驻地为剧本配置，下曲阳之战见《灵帝纪》和《皇甫嵩传》。'),
 ('ctk_5f20_6881', '张梁为张角之弟，黄巾军称人公将军。中平元年率军守广宗，皇甫嵩观察其营防松懈后乘夜进兵，天明交战，张梁战死。',
  '张梁是张角之弟。184 年黄巾举兵，他自号人公将军。张角病死后，张梁在广宗抵抗皇甫嵩。汉军第一次交战未能取胜，随后闭营休整，待守军松懈再于夜间进兵。次日汉军攻破黄巾营垒，张梁战死。',
  '生年缺载，约 160 年为游戏估值。广宗之败据《灵帝纪》为 184 年十月。180 年甘陵驻地为剧本配置。'),
 ('ma_yuanyi', '马元义是张角的弟子，来往京师，联络内应并集荆扬教众于邺。唐周告发谋划后，他在洛阳被车裂，黄巾各部随后仓促起兵。',
  '马元义是太平道大方的首领，曾召集荆、扬两地的信众准备在邺起事，又几次前往洛阳，联络中常侍封谞、徐奉等人作内应。184 年，张角的弟子唐周揭发计划，马元义在洛阳被处死。张角得知朝廷追查后，通知各地提前举兵。',
  '籍贯、生年与遇害月份缺载，约 150 年生为游戏估值。游戏以各地举兵的二月登记其此前遇害一事。180 年甘陵驻地为剧本配置。'),
 ('bo_cai', '波才率颍川黄巾军，先击败朱儁，再将皇甫嵩围于长社。皇甫嵩借风纵火，曹操率援军赶到，汉军乘势反击。波才所部又在阳翟被追击。',
  '波才领颍川一带的黄巾军。184 年，他先击败朱儁，继而进围长社的皇甫嵩。五月，皇甫嵩趁风势火攻，曹操也率援军赶到。波才败走阳翟，随后又为皇甫嵩、朱儁所破，此后行踪不详。',
  '颍川为活动区，籍贯和生卒年月缺载。约 152 年生为游戏估值。180 年汝南驻地为剧本配置。游戏在 184 年五月后按黄巾是否失去全部城池处理离场。'),
 ('peng_tuo', '彭脱为汝南黄巾方面渠帅。皇甫嵩、朱儁击破长社之围后进军汝南，攻下西华，彭脱所部战败。',
  '彭脱统领汝南一带的黄巾军。184 年，皇甫嵩、朱儁在长社解围后进军汝南和陈国，在汝南郡西华击败彭脱。当地黄巾随后降散。史书未载彭脱此后的行踪。',
  '汝南为活动区，籍贯和生卒年月缺载。约 154 年生为游戏估值。180 年汝南驻地为剧本配置。游戏在 184 年五月后按黄巾是否失去全部城池处理离场。')
)
UPDATE officers
SET biography = profiles.biography, notes = profiles.notes
FROM profiles
WHERE officers.id = profiles.id AND officers.biography = profiles.previous_biography
  AND officers.notes LIKE '史料依据为《后汉书》卷七十一，列传第六十一。%';

WITH people(officer_id) AS (VALUES ('ctk_5f20_89d2'), ('ctk_5f20_5b9d'), ('ctk_5f20_6881'),
                                  ('ma_yuanyi'), ('bo_cai'), ('peng_tuo')),
sources(chapter, title) AS (VALUES ('008', '《后汉书》卷八，孝灵帝纪'),
                                 ('071', '《后汉书》卷七十一，皇甫嵩传'))
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_075', title,
       'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/' || chapter || '.htm',
       'High', CASE chapter WHEN '008' THEN '载黄巾起事及各地战事的年月。' ELSE '载太平道组织、马元义案及各方黄巾战事。' END
FROM people CROSS JOIN sources
WHERE chapter = '071' OR officer_id NOT IN ('ma_yuanyi', 'peng_tuo')
ON CONFLICT DO NOTHING;

DELETE FROM officer_life_events
WHERE id IN ('ctk_start_ctk_5f20_89d2', 'ctk_start_ctk_5f20_5b9d', 'ctk_start_ctk_5f20_6881')
  AND (event_year, event_month, event_kind, loyalty, notes) =
      (190, 1, 'Appear', 76, 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件')
  AND faction_id IS NULL AND city_id IS NULL AND requires_defeated_faction_id IS NULL;

WITH dates(officer_id, event_month, note) AS (VALUES
 ('ctk_5f20_89d2', 10, '攻广宗时张角已病死，游戏按广宗战事所在的十月登记。'),
 ('ctk_5f20_5b9d', 11, '《灵帝纪》载中平元年十一月，皇甫嵩下曲阳斩张宝。'),
 ('ctk_5f20_6881', 10, '《灵帝纪》载中平元年十月，皇甫嵩于广宗破张梁。'),
 ('ma_yuanyi', 2, '《皇甫嵩传》载唐周告发，马元义先于各方举兵遇害，游戏按举兵的二月登记。')
)
UPDATE officer_life_events
SET event_month = dates.event_month, notes = dates.note
FROM dates
WHERE officer_life_events.id = 'chronology_016_death_' || dates.officer_id
  AND (event_year, officer_life_events.event_month, event_kind, notes) =
      (184, 12, 'Die', '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。');

UPDATE officer_life_events
SET event_month = 5, event_kind = 'BecomeUnavailable', faction_id = 'yellow_turban', requires_defeated_faction_id = 'yellow_turban',
    notes = '战败后行踪缺载。游戏自五月长社之战起，在黄巾势力失去全部城池后登记离场。'
WHERE id IN ('chronology_016_death_bo_cai', 'chronology_016_death_peng_tuo')
  AND (event_year, event_month, event_kind, notes) =
      (184, 12, 'Die', '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。');
