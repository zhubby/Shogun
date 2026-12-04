-- The old expansion batch put every Shu official and story character in 190.
-- These are campaign entry dates, NOT newly asserted birth or appointment dates.
-- Undocumented birth/death years remain NULL. January is a gameplay convention.
-- Reserved identity only: no scenario faction state or selectable realm is added.
INSERT INTO factions (id, name, default_ruler_id, color_r, color_g, color_b)
VALUES ('wild', '在野', 'meng_huo', 0.5, 0.5, 0.5);
CREATE TEMP TABLE campaign_roster_018 (
    id TEXT PRIMARY KEY, first_year INTEGER NOT NULL,
    faction_id TEXT NOT NULL, city_id TEXT NOT NULL, basis_note TEXT NOT NULL
);
INSERT INTO campaign_roster_018 VALUES
('zhou_cang', 201, 'liu_bei', 'runan', '演义中追随关羽的阶段；人物为演义形象。'),
('guan_ping', 200, 'liu_bei', 'xiapi', '关羽之子；以汉末随军阶段安排，不断言确切从军年月。'),
('guan_xing', 220, 'liu_bei', 'chengdu', '以蜀汉建国前后的后辈班底安排，不反推生年。'),
('guan_suo', 225, 'liu_bei', 'jiangyang', '民间故事中的关氏后辈，配合南中故事阶段；现有地图以江阳代指益南部署。'),
('guan_tong', 234, 'liu_bei', 'chengdu', '关兴之子、关羽之孙，按后辈世代安排。'),
('guan_yi', 234, 'liu_bei', 'chengdu', '关兴之子、关羽之孙，按后辈世代安排。'),
('liu_feng', 201, 'liu_bei', 'runan', '以刘备荆州时期的养子班底安排。'),
('liu_yong', 221, 'liu_bei', 'chengdu', '刘备之子，以蜀汉建国阶段安排，不反推生年。'),
('liu_li', 221, 'liu_bei', 'chengdu', '刘备之子，以蜀汉建国阶段安排，不反推生年。'),
('liu_ba', 214, 'liu_bei', 'chengdu', '以刘备取得益州后的文官班底安排。'),
('li_yan', 213, 'liu_bei', 'jiangzhou', '以入蜀战争中转事刘备的阶段安排。'),
('ma_liang', 209, 'liu_bei', 'xiangyang', '以刘备经营荆州的文官班底安排。'),
('ma_su', 209, 'liu_bei', 'xiangyang', '以荆州入蜀阶段的文官班底安排。'),
('yang_yi', 214, 'liu_bei', 'chengdu', '以刘备取得益州后的文官班底安排。'),
('fei_yi', 214, 'liu_bei', 'chengdu', '以刘备取得益州后的文官班底安排。'),
('jiang_wan', 209, 'liu_bei', 'xiangyang', '以荆州入蜀阶段的文官班底安排。'),
('dong_yun', 214, 'liu_bei', 'chengdu', '以刘备取得益州后的文官班底安排。'),
('chen_zhen', 209, 'liu_bei', 'xiangyang', '以荆州入蜀阶段的文官班底安排。'),
('deng_zhi', 214, 'liu_bei', 'chengdu', '以刘备取得益州后的文官班底安排。'),
('liao_hua', 219, 'liu_bei', 'xiangyang', '以关羽荆州军中的活动阶段安排。'),
('wang_ping', 219, 'liu_bei', 'hanzhong', '以汉中战争后加入蜀军的阶段安排。'),
('wu_ban', 214, 'liu_bei', 'chengdu', '以刘备取得益州后的将领班底安排。'),
('wu_yi', 214, 'liu_bei', 'chengdu', '以刘备取得益州后的将领班底安排。'),
('ma_zhong_shu', 222, 'liu_bei', 'jiangzhou', '以夷陵战后进入蜀汉军政的阶段安排。'),
('huang_quan', 214, 'liu_bei', 'chengdu', '以刘璋降后转事刘备的阶段安排。'),
('meng_da', 211, 'liu_bei', 'jiangzhou', '以刘备入蜀阶段安排。'),
('huo_jun', 208, 'liu_bei', 'xiangyang', '以刘表去世后追随刘备的阶段安排。'),
('huo_yi', 223, 'liu_bei', 'jiangyang', '霍峻之子，以后主即位前后的后辈班底安排；现有地图以江阳代指益南部署。'),
('fu_qian', 243, 'liu_bei', 'hanzhong', '以蜀汉后期军将班底安排，不反推生年。'),
('zhuge_shang', 262, 'liu_bei', 'chengdu', '诸葛瞻之子，以蜀汉末年的后辈班底安排，不反推生年。'),
('zhuge_jun', 209, 'liu_bei', 'xiangyang', '以诸葛氏入蜀前后的班底安排。'),
('mi_fang', 196, 'liu_bei', 'xiapi', '以徐州阶段糜氏加入刘备班底安排。'),
('fu_shiren', 208, 'liu_bei', 'xiangyang', '以荆州阶段的关羽部属安排。'),
('liu_yan_shu', 194, 'liu_bei', 'xiapi', '以刘备领豫州前后的旧臣班底安排。'),
('xiang_lang', 208, 'liu_bei', 'xiangyang', '以刘表去世后转事刘备的阶段安排。'),
('xiang_chong', 221, 'liu_bei', 'chengdu', '以夷陵战争前后的将领班底安排。'),
('qiao_zhou', 233, 'liu_bei', 'chengdu', '以诸葛亮晚年征召治学的阶段安排。'),
('xi_zheng', 235, 'liu_bei', 'chengdu', '以蜀汉中后期文官班底安排，不反推生年。'),
('luo_xian', 238, 'liu_bei', 'jiangzhou', '以蜀汉后期文武班底安排，不反推生年。'),
('gao_xiang', 217, 'liu_bei', 'hanzhong', '以汉中战争阶段的将领班底安排。'),
('chen_shi_shu', 217, 'liu_bei', 'hanzhong', '以汉中战争阶段的将领班底安排。'),
('feng_xi', 221, 'liu_bei', 'jiangzhou', '以夷陵战争阶段的将领班底安排。'),
('sha_moke', 221, 'liu_bei', 'wuling', '以夷陵战争中武陵部众助战的阶段安排。'),
('meng_huo', 225, 'wild', 'jiangyang', '以南中活动阶段在野登场，需正常登用；现有地图以江阳代指益南部署。'),
('dailai_dongzhu', 225, 'wild', 'jiangyang', '演义南中人物在野登场，需正常登用；现有地图以江阳代指益南部署。'),
('mang_yachang', 225, 'wild', 'jiangyang', '演义南中人物在野登场，需正常登用；现有地图以江阳代指益南部署。'),
('duosi_dawang', 225, 'wild', 'jiangyang', '演义南中人物在野登场，需正常登用；现有地图以江阳代指益南部署。'),
('wutugu', 225, 'wild', 'jiangyang', '演义南中人物在野登场，需正常登用；现有地图以江阳代指益南部署。'),
('huang_yueying', 207, 'liu_bei', 'xiangyang', '以诸葛亮出仕前后的家族班底安排。'),
('xiahou_ji', 200, 'liu_bei', 'xiapi', '以汉末张飞家族班底安排；不把游戏成年年龄当作史实。'),
('empress_zhang_jingai', 221, 'liu_bei', 'chengdu', '以蜀汉建立阶段的后辈家族班底安排。'),
('empress_zhang_later', 237, 'liu_bei', 'chengdu', '以后主立后阶段的后辈家族班底安排。'),
('zhang_xingcai', 221, 'liu_bei', 'chengdu', '现代创作形象，按张氏后辈安排，不与历史皇后混同。'),
('zhu_rong', 225, 'wild', 'jiangyang', '演义南中人物在野登场，需正常登用；现有地图以江阳代指益南部署。'),
('hua_man', 225, 'wild', 'jiangyang', '民间南中故事人物在野登场，需正常登用；现有地图以江阳代指益南部署。'),
('bao_sanniang', 225, 'wild', 'jiangyang', '民间关索故事人物在野登场，需正常登用；现有地图以江阳代指益南部署。'),
('guan_yinping', 219, 'liu_bei', 'xiangyang', '民间关羽之女形象，按荆州后辈班底安排。'),
('ma_yunlu', 211, 'ma_teng', 'wuwei', '现代小说《反三国演义》人物，按马氏故事班底安排。'),
('lady_li_machao', 195, 'ma_teng', 'wuwei', '马超妻李氏的家族部署，编入马腾势力为玩法近似。'),
('zhuge_liang', 207, 'liu_bei', 'xiangyang', '以三顾茅庐前后出仕阶段安排。'),
('pang_tong', 209, 'liu_bei', 'xiangyang', '以赤壁战后加入刘备班底的阶段安排。'),
('fa_zheng', 214, 'liu_bei', 'chengdu', '以入蜀战争后刘备的益州班底安排。'),
('ma_chao', 214, 'liu_bei', 'chengdu', '以成都降前转投刘备的阶段安排。'),
('huang_zhong', 209, 'liu_bei', 'changsha', '以刘备取荆南后的将领班底安排。'),
('wei_yan', 209, 'liu_bei', 'changsha', '以荆州入蜀阶段的将领班底安排。');

UPDATE officer_life_events SET
    event_year = (SELECT first_year FROM campaign_roster_018 r WHERE r.id = officer_id),
    event_month = 1,
    faction_id = (SELECT faction_id FROM campaign_roster_018 r WHERE r.id = officer_id),
    city_id = (SELECT city_id FROM campaign_roster_018 r WHERE r.id = officer_id),
    notes = notes || '；出场校订018：' ||
        (SELECT basis_note FROM campaign_roster_018 r WHERE r.id = officer_id) ||
        '年份、月份、驻城和归属均为玩法部署，不作确切任官记录。'
WHERE (id LIKE 'expansion_003_start_%' OR id = 'start_' || officer_id)
  AND officer_id IN (SELECT id FROM campaign_roster_018);

UPDATE officers SET notes = notes || '；出场校订018：' ||
    (SELECT basis_note FROM campaign_roster_018 r WHERE r.id = officers.id) ||
    '游戏出场年' || (SELECT first_year FROM campaign_roster_018 r WHERE r.id = officers.id) ||
    '；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。'
WHERE id IN (SELECT id FROM campaign_roster_018);

-- Keep the source of a portrayal visible rather than treating a story as a record.
DELETE FROM officer_tags WHERE officer_id IN ('zhou_cang', 'guan_suo') AND tag_id = 'basis:history';
INSERT OR IGNORE INTO officer_tags (officer_id, tag_id) VALUES
('zhou_cang', 'basis:romance'), ('guan_suo', 'basis:tradition');
UPDATE officers SET confidence = 'Medium' WHERE id IN ('zhou_cang', 'guan_suo');
UPDATE officers SET biography = '关平为关羽之子，随父参与荆州战事，219年与关羽一同遇害。《三国演义》另作义子叙事，两种人物关系应区分。'
WHERE id = 'guan_ping';
UPDATE officers SET death_year = 219, death_year_estimated = 0 WHERE id = 'guan_ping';
INSERT INTO officer_life_events
(id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
VALUES ('campaign_018_death_guan_ping', 'guan_ping', 219, 12, 'Die', NULL, NULL, NULL,
        '参考《三国志·关羽传》；年内月份为十二月的游戏约定，开局后仍允许本局寿命分歧。');
UPDATE officers SET biography = '马云禄为现代小说《反三国演义》中的马超之妹、赵云之妻形象。本作作为创作角色保留，姓名、婚配和个人事迹不作史实。', confidence = 'Low'
WHERE id = 'ma_yunlu';
DELETE FROM officer_tags WHERE officer_id = 'ma_yunlu' AND tag_id IN ('basis:history', 'basis:tradition', 'basis:romance');
INSERT INTO officer_tags (officer_id, tag_id) VALUES ('ma_yunlu', 'basis:fiction');
UPDATE officer_relationships SET confidence = 'Low', notes = '现代小说人物关系，用于本作玩法，不作史实婚配。'
WHERE source_officer_id = 'ma_yunlu' OR target_officer_id = 'ma_yunlu';

INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT id, 'campaign_roster_review_018', id,
    CASE WHEN id = 'ma_yunlu' THEN 'https://zh.wikipedia.org/wiki/反三國演義'
         WHEN id IN ('zhou_cang', 'guan_suo', 'dailai_dongzhu', 'mang_yachang',
                     'duosi_dawang', 'wutugu', 'zhu_rong', 'hua_man', 'bao_sanniang',
                     'guan_yinping', 'zhang_xingcai') THEN ''
         ELSE 'https://zh.wikisource.org/wiki/三國志' END,
    'Medium', basis_note || '部署年份为玩法近似，未作为生卒或精确任官日期。'
FROM campaign_roster_018;
DROP TABLE campaign_roster_018;
