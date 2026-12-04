UPDATE officers
SET biography = '张布曾任琅邪王孙休的左右将督。258 年孙休即位，时任长水校尉的张布升辅义将军、封永康侯。同年冬，他与丁奉参与谋诛孙綝，其后加任中军督。孙休令张布主管宫省，与濮阳兴分掌内外事务。264 年，张布与濮阳兴迎立孙皓，升骠骑将军、加侍中。两人后来私下后悔，由万彧告发，当年十一月流徙广州，途中被追杀。',
    notes = '字、籍贯和生年缺载，225 年为游戏估值。左右将督的授职年月缺载，游戏取孙休徙居会稽阶段安排驻地。'
WHERE id = 'ctk_5f20_5e03'
  AND biography = '张布在孙休为琅邪王时已掌其左右兵士。孙休即位后，张布与丁奉参与除掉孙綝。孙休死后，他同濮阳兴迎立孙皓，很快因失去信任而被杀。'
  AND notes LIKE '史料依据为%';

INSERT INTO officers
 (id, name, courtesy_name, native_place, death_year, gender, leadership, strength, intelligence, politics, charm, confidence, biography, notes)
VALUES
 ('puyang_xing', '濮阳兴', '子元', '陈留', 264, 'Male', 53, 39, 72, 82, 63, 'High',
  '濮阳兴字子元，陈留人。父濮阳逸避乱江东，官至长沙太守。孙权任命濮阳兴为上虞令，他后来奉使蜀汉，回吴后任会稽太守，与居会稽的琅邪王孙休结交。孙休即位后征他入朝参与军国事务。260 年他支持严密修浦里塘、辟丹阳湖田，工程耗费甚多，役夫死伤，引起民怨。262 年任丞相。264 年与张布迎立孙皓，当年十一月两人流徙广州，途中被追杀。',
  '生年缺载。剧本取约 250 年以上虞令阶段在会稽登场，约 254 年的会稽太守阶段亦在同郡。能力数值为游戏设定。')
ON CONFLICT(id) DO NOTHING;

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
VALUES
 ('puyang_xing', 'service_chronology_059', '《三国志》卷六十四，濮阳兴传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/064.htm',
  'High', '本传载上虞任事、会稽交游、浦里塘及获罪始末。'),
 ('puyang_xing', 'service_chronology_059', '《三国志》卷四十八，孙休传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/048.htm',
  'High', '永安五年十月由卫将军升丞相，张布典宫省，濮阳兴参与军国事务。'),
 ('ctk_5f20_5e03', 'service_chronology_059', '《三国志》卷四十八，孙休传与孙皓传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/048.htm',
  'High', '载张布自孙休藩邸起的仕历，并记孙皓即位后任骠骑将军、十一月遇害。'),
 ('ctk_5f20_5e03', 'service_chronology_059', '《三国志》卷六十四，濮阳兴传',
  'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/064.htm',
  'High', '载万彧告发濮阳兴与张布。二人入朝后被收捕，流徙广州途中遇害。')
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('puyang_xing', 'role:administrator'), ('puyang_xing', 'affiliation:eastern_wu'),
 ('puyang_xing', 'basis:history'), ('ctk_5f20_5e03', 'basis:history')
ON CONFLICT DO NOTHING;

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('puyang_xing', 'sun_xiu', 'RulerSubject', 'High', '孙休即位后征濮阳兴入朝，后来任为丞相。', 'service_chronology_059'),
 ('ctk_5f20_5e03', 'sun_xiu', 'RulerSubject', 'High', '张布原为孙休藩邸左右将督，孙休即位后令他主管宫省。', 'service_chronology_059')
ON CONFLICT DO NOTHING;

UPDATE officer_life_events
SET event_year = 254, faction_id = 'sun_quan', city_id = 'kuaiji',
    notes = '为孙休藩邸左右将督。游戏取约 254 年会稽表示孙休徙居会稽阶段。'
WHERE id = 'ctk_start_ctk_5f20_5e03' AND event_kind = 'Appear'
  AND (event_year, event_month) = (250, 1) AND faction_id IS NULL AND city_id IS NULL
  AND notes = '人物校订024：按史载活动时期或家族代际设定玩法登场年。';

UPDATE officer_life_events
SET event_month = 11, notes = '元兴元年十一月与濮阳兴被流徙广州，途中遇害。'
WHERE id = 'chronology_016_death_ctk_5f20_5e03' AND event_kind = 'Die'
  AND (event_year, event_month) = (264, 12)
  AND notes = '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。';

INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
VALUES
 ('review_059_puyang_xing_shangyu', 'puyang_xing', 250, 1, 'Appear', 'sun_quan', 'kuaiji', 82,
  '孙权时任上虞令，确切年月缺载，以约 250 年会稽代表上虞。'),
 ('review_059_puyang_xing_court', 'puyang_xing', 258, 10, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '孙休即位后征入朝为太常、卫将军，游戏按即位月调驻建业。'),
 ('review_059_zhang_bu_court', 'ctk_5f20_5e03', 258, 10, 'MoveToCity', 'sun_quan', 'jianye', NULL,
  '永安元年十月授辅义将军，封永康侯。'),
 ('review_059_puyang_xing_death', 'puyang_xing', 264, 11, 'Die', NULL, NULL, NULL,
  '元兴元年十一月与张布被流徙广州，途中遇害。')
ON CONFLICT DO NOTHING;
