WITH profiles(id, old_biography, old_notes, biography, notes) AS (VALUES
 ('guan_xing',
  '关兴字安国，关羽之子。少有声名，为诸葛亮所重，二十岁左右任侍中、中监军，任职数年后早逝。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。演义与张苞并肩征战的情节另属小说。 出场校订018：以蜀汉建国前后的后辈班底安排，不反推生年。游戏出场年220；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '关兴字安国，关羽之子，承袭父亲的爵位。他年轻时已有声名，受到诸葛亮器重。约二十岁时担任侍中、中监军，数年后去世。其子关统继承爵位，关统无子去世后，改由关兴的庶子关彝承袭。',
  '《三国志·关羽传》记关兴的官职和承袭次序，确切生卒、任官年月缺载。档案籍贯沿用关氏家族籍贯，220 年正月成都为剧本登场部署。《三国演义》另有他与张苞并肩作战的情节。'),
 ('guan_tong',
  '关统是关兴之子、关羽之孙。承袭父亲的爵位，娶蜀汉公主，官至虎贲中郎将。死后无子，由关彝承袭。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。本传称关彝为关兴庶子，关统的确切生卒未详。 出场校订018：关兴之子、关羽之孙，按后辈世代安排。游戏出场年234；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '关统是关兴之子、关羽之孙。关兴去世后，他承袭父亲的爵位，迎娶蜀汉公主，官至虎贲中郎将。关统无子，去世后由同父兄弟关彝续封。',
  '《三国志·关羽传》记其婚配和官职，公主姓名、任官和承袭年月、生卒年皆缺载。剧本按关氏后辈世代安排他于 234 年正月在成都登场。'),
 ('guan_yi',
  '关彝为关兴庶子、关羽之孙。关统死后无子，关彝继承爵位。裴注引《蜀记》记庞会入蜀后报复关氏，但未单列关彝的死亡经过。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。确切卒年、死因无直接记载。 出场校订018：关兴之子、关羽之孙，按后辈世代安排。游戏出场年234；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '关彝是关兴的庶子、关羽之孙。关统去世无子，关彝随后承袭关氏的封爵。裴松之注引《蜀记》，记庞会随军入蜀后诛杀关氏一家。该段记载未列被害者姓名，关彝的卒年和死因缺载。',
  '《三国志·关羽传》明载关彝续封，确切年月未详。游戏按关氏后辈世代安排他于 234 年正月在成都登场。'),
 ('guan_yinping',
  '《三国志》记关羽有一女，孙权曾遣使为儿子求婚，关羽拒绝。关银屏是后世以关羽女儿为原型发展出的通名，传说中另有随军和在南中生活的情节。',
  '传说依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。本传未记该女名字。南中相关说法属于地方传说。 出场校订018：民间关羽之女形象，按荆州后辈班底安排。游戏出场年219；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '《三国志·关羽传》记关羽有一女。孙权曾遣使替儿子求婚，关羽拒绝了这门婚事。史书未记她的姓名、母亲及后续经历。关银屏是后世以此人为原型使用的名字，随军和在南中生活等情节见于地方传说。',
  '《关羽传》在叙述樊城战事时追记求婚一事，确切年月缺载。游戏安排 219 年正月在江陵登场，以当时关羽一方的荆州据点代表家眷驻地。她的具体居处和生卒年均缺载。'),
 ('guan_suo',
  '关索在花关索传说与部分《三国演义》版本中为关羽之子，负伤后辗转来到蜀地，随诸葛亮南征。他在讲唱故事中还有独立的婚姻和征战经历。',
  '传说依据为《三国演义》第八十七回　征南寇丞相大兴师　抗天兵蛮王初受执。民间文学人物，小说不同版本有出入。 出场校订018：民间故事中的关氏后辈，配合南中故事阶段；现有地图以江阳代指益南部署。游戏出场年225；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '《三国演义》第八十七回称关索是关羽第三子。书中写他在荆州失陷后逃到鲍家庄养伤，伤愈后找到南征的诸葛亮，被任为前部先锋。其后两回写他分守营寨、押护车辆。《花关索传》还有以关索为主角的讲唱故事，其中写到他与鲍三娘结缘。',
  '《关羽传》记关羽之子关平、关兴。关索档案采用讲唱文学和小说形象。游戏按南征时段安排 225 年正月在江阳登场，年月和驻地属于剧本部署。'),
 ('bao_sanniang',
  '鲍三娘见于花关索故事。她以武艺见长，在故事中与关索交手，后来成为他的伴侣。',
  '传说依据为讲唱文学《花关索传》。民间文学人物，剧情随版本变化。 出场校订018：民间关索故事人物在野登场，需正常登用；现有地图以江阳代指益南部署。游戏出场年225；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '鲍三娘见于讲唱文学《花关索传》。她善武，在鲍家庄与关索交手，后来与关索成婚。这个形象在不同讲唱和改编作品中的经历有所变化。',
  '游戏以《花关索传》的鲍家庄故事为人物背景，沿用关索故事的时段，于 225 年正月安排鲍三娘在江阳以在野身份登场。江阳为地图部署，生卒和籍贯留空。')
)
UPDATE officers
SET biography = CASE WHEN officers.biography = profiles.old_biography
                     THEN profiles.biography ELSE officers.biography END,
    notes = CASE WHEN officers.notes = profiles.old_notes
                 THEN profiles.notes ELSE officers.notes END
FROM profiles
WHERE officers.id = profiles.id
  AND (officers.biography = profiles.old_biography OR officers.notes = profiles.old_notes);

WITH sources(officer_id, title, source_url, confidence, notes) AS (VALUES
 ('guan_xing', '《三国志》卷三十六，关羽传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/036.htm',
  'High', '载字安国、承袭父爵、为诸葛亮器重、弱冠为侍中及中监军，以及数年后去世。'),
 ('guan_tong', '《三国志》卷三十六，关羽传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/036.htm',
  'High', '载关统袭爵、尚公主、官至虎贲中郎将，去世后无子。'),
 ('guan_yi', '《三国志》卷三十六，关羽传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/036.htm',
  'High', '载关彝为关兴庶子，关统无子去世后续封。裴注引《蜀记》另载庞会入蜀后诛杀关氏一家，未列人名。'),
 ('guan_yinping', '《三国志》卷三十六，关羽传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/036.htm',
  'Medium', '载孙权遣使替儿子求娶关羽之女，关羽拒绝。所载女儿无姓名。'),
 ('guan_yinping', '《三国志》卷四十七，吴主传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/047.htm',
  'High', '载建安二十四年樊城战事与江陵易手，为荆州剧本部署提供年代背景。'),
 ('guan_suo', '《三国演义》第八十七回',
  'https://github.com/Ancient-China-Books/sanguoyanyi/blob/761813427eb5685c395804493f9fbd7ad8dc7d8d/OEBPS/Text/463.html',
  'Medium', '写关索在鲍家庄养伤，后来投见诸葛亮，充任前部先锋。'),
 ('guan_suo', '《三国演义》第八十八回',
  'https://github.com/Ancient-China-Books/sanguoyanyi/blob/761813427eb5685c395804493f9fbd7ad8dc7d8d/OEBPS/Text/464.html',
  'Medium', '写诸葛亮命关索与王平、张嶷、张翼各守一寨。'),
 ('guan_suo', '《三国演义》第八十九回',
  'https://github.com/Ancient-China-Books/sanguoyanyi/blob/761813427eb5685c395804493f9fbd7ad8dc7d8d/OEBPS/Text/465.html',
  'Medium', '写诸葛亮命关索护车。'),
 ('bao_sanniang', '讲唱文学《花关索传》',
  '', 'Medium', '讲唱文学中的鲍家庄、比武和婚配情节是本角色的创作依据。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_104', title, source_url, confidence, notes
FROM sources
WHERE TRUE
ON CONFLICT DO NOTHING;

WITH entries(officer_id, year, faction, old_city, city, loyalty, old_note, notes) AS (VALUES
 ('guan_xing', 220, 'liu_bei', 'chengdu', 'chengdu', 76,
  '以蜀汉建国前后的后辈班底安排，不反推生年。',
  '《关羽传》记关兴承袭父爵，后为侍中、中监军，年月缺载。游戏以 220 年成都开局代表入局。'),
 ('guan_tong', 234, 'liu_bei', 'chengdu', 'chengdu', 76,
  '关兴之子、关羽之孙，按后辈世代安排。',
  '《关羽传》载关统承袭父爵，并任虎贲中郎将。游戏按关氏后辈世代安排在 234 年成都登场。'),
 ('guan_yi', 234, 'liu_bei', 'chengdu', 'chengdu', 76,
  '关兴之子、关羽之孙，按后辈世代安排。',
  '《关羽传》载关彝在关统无子去世后续封。游戏以 234 年成都代表家族登场，袭爵年月缺载。'),
 ('guan_yinping', 219, 'liu_bei', 'xiangyang', 'jiangling', 70,
  '民间关羽之女形象，按荆州后辈班底安排。',
  '《关羽传》载孙权为子求娶关羽之女。游戏以 219 年江陵代表荆州家眷部署，史书未记她的住地。'),
 ('guan_suo', 225, 'liu_bei', 'jiangyang', 'jiangyang', 76,
  '民间故事中的关氏后辈，配合南中故事阶段；现有地图以江阳代指益南部署。',
  '《三国演义》第八十七回写关索投见诸葛亮并随军南征。游戏以 225 年江阳作为登场部署。'),
 ('bao_sanniang', 225, 'wild', 'jiangyang', 'jiangyang', 70,
  '民间关索故事人物在野登场，需正常登用；现有地图以江阳代指益南部署。',
  '《花关索传》讲述鲍三娘与关索的故事。游戏安排她于 225 年在江阳以在野身份登场。')
)
UPDATE officer_life_events AS event
SET city_id = entries.city, notes = entries.notes
FROM entries
WHERE event.id = 'expansion_003_start_' || entries.officer_id
  AND event.officer_id = entries.officer_id
  AND (event.event_year, event.event_month, event.event_kind, event.faction_id, event.city_id, event.loyalty) =
      (entries.year, 1, 'Appear', entries.faction, entries.old_city, entries.loyalty)
  AND event.notes = 'expansion_003 扩充人物初始登场事件；出场校订018：' || entries.old_note ||
      '年份、月份、驻城和归属均为玩法部署，不作确切任官记录。'
  AND event.requires_defeated_faction_id IS NULL;

DELETE FROM officer_relationships
WHERE target_officer_id = 'liu_bei' AND relationship_kind = 'RulerSubject'
  AND confidence = 'High' AND source = 'manual_curated'
  AND (source_officer_id, notes) IN (
    ('guan_xing', '关兴为关羽之子，蜀汉年轻将领，演义中与张苞并称。'),
    ('guan_tong', '关统为关羽后裔，承袭汉寿亭侯爵位。'),
    ('guan_yi', '关彝为关羽后裔，蜀汉灭亡时遭庞会报复牵连。')
  );

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('guan_tong', 'guan_yi', 'Sibling', 'High', '两人同为关兴之子。关统无子去世后，关彝续封。', 'service_chronology_104'),
 ('guan_yi', 'guan_tong', 'Sibling', 'High', '两人同为关兴之子。关统无子去世后，关彝续封。', 'service_chronology_104')
ON CONFLICT DO NOTHING;
