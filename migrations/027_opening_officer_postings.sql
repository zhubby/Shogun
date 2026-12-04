CREATE UNIQUE INDEX idx_scenario_city_states_owner
    ON scenario_city_states(scenario_id, city_id, faction_id);

CREATE TABLE scenario_officer_postings (
    scenario_id TEXT NOT NULL,
    officer_id TEXT NOT NULL REFERENCES officers(id),
    faction_id TEXT NOT NULL,
    source_city_id TEXT NOT NULL,
    city_id TEXT NOT NULL,
    PRIMARY KEY (scenario_id, officer_id),
    CHECK (source_city_id <> city_id),
    FOREIGN KEY (scenario_id, faction_id)
        REFERENCES scenario_faction_states(scenario_id, faction_id),
    FOREIGN KEY (scenario_id, source_city_id, faction_id)
        REFERENCES scenario_city_states(scenario_id, city_id, faction_id),
    FOREIGN KEY (scenario_id, city_id, faction_id)
        REFERENCES scenario_city_states(scenario_id, city_id, faction_id)
);

-- Opening deployments for gameplay. The same group can serve in several
-- starts, provided that the faction holds both cities in that scenario.
WITH postings(first_year, last_year, faction_id, source_city_id, city_id, officer_ids) AS (VALUES
    -- 洛阳向外郡派出部分文武。
    (180, 180, 'han_court', 'luoyang', 'changan', '["huangfu_song","fu_xie_han"]'),
    (180, 180, 'han_court', 'luoyang', 'hongnong', '["yang_biao_han","yang_ci_han"]'),
    (180, 180, 'han_court', 'luoyang', 'chenliu', '["cai_yong","qiao_xuan_han"]'),
    (180, 180, 'han_court', 'luoyang', 'beihai', '["kong_rong"]'),
    (180, 180, 'han_court', 'luoyang', 'zhuo', '["lu_zhi"]'),
    (180, 180, 'han_court', 'luoyang', 'donglai', '["liu_yao"]'),

    -- 曹氏以谯、陈留、汝南和颍川等城分担许昌的驻将。
    (190, 220, 'cao_cao', 'xuchang', 'qiao', '["cao_hong","cao_chun","cao_xiu","cao_tai","xiahou_ba","xiahou_wei","wen_qin"]'),
    (190, 220, 'cao_cao', 'xuchang', 'chenliu', '["xiahou_yuan","dian_wei","guo_huai","wang_shuang","hao_zhao","lady_ding_cao","xiahou_he","xiahou_shang","wen_yang"]'),
    (190, 220, 'cao_cao', 'xuchang', 'runan', '["li_tong","wen_pin","he_yan","deng_zhong","empress_guo_cao_rui","lady_yin_cao","lady_zou"]'),
    (190, 220, 'cao_cao', 'xuchang', 'yingchuan', '["guo_jia","xun_you","zhong_yao","xin_pi","xin_ping","xin_xianying","chen_qun","cao_xi","cao_xun","cao_zhao","xiahou_hui_male"]'),
    (190, 220, 'cao_cao', 'xuchang', 'puyang', '["cheng_yu","yu_jin","tian_yu","sun_li"]'),
    (190, 220, 'cao_cao', 'xuchang', 'jiyin', '["dong_zhao","qian_zhao","empress_mao_cao_rui"]'),
    (190, 220, 'cao_cao', 'xuchang', 'shanyang', '["man_chong","zhang_he","hua_xin"]'),
    (190, 220, 'cao_cao', 'xuchang', 'dongping', '["yue_jin","wang_lang","wang_su"]'),
    (190, 220, 'cao_cao', 'xuchang', 'chen', '["liu_ye","jiang_ji","cao_xiong","cao_yu"]'),
    (200, 220, 'cao_cao', 'xuchang', 'luoyang', '["cao_zhen","sima_yi","sima_fu","zhang_chunhua","jia_xu"]'),
    (208, 220, 'cao_cao', 'xuchang', 'ye', '["cao_zhang","cao_rui","lady_zhen"]'),
    (208, 220, 'cao_cao', 'xuchang', 'xiapi', '["xu_huang","deng_ai"]'),

    -- 河北各城分担邺城驻军。
    (190, 200, 'yuan_shao', 'ye', 'nanpi', '["tian_feng","yan_liang"]'),
    (190, 200, 'yuan_shao', 'ye', 'zhongshan', '["gao_gan","wen_chou"]'),
    (190, 200, 'yuan_shao', 'ye', 'linzi', '["guo_tu","gao_lan"]'),
    (190, 200, 'yuan_shao', 'ye', 'ganling', '["chunyu_qiong","han_meng"]'),
    (190, 200, 'yuan_shao', 'ye', 'hejian', '["jiang_yiqu","lu_kuang"]'),
    (190, 200, 'yuan_shao', 'ye', 'jimo', '["lu_xiang","yuan_yi"]'),
    (190, 200, 'yuan_shao', 'ye', 'donglai', '["xu_you"]'),
    (200, 200, 'liu_bei', 'pingyuan', 'xiapi', '["mi_zhu","sun_qian"]'),

    -- 江东由本地文武分驻，较晚剧本再部署荆州。
    (200, 220, 'sun_quan', 'jianye', 'wu', '["gu_yong","lu_kai","zhu_huan","zhu_ju","quan_cong","quan_huijie","quan_yi","lady_xu_sunquan"]'),
    (200, 220, 'sun_quan', 'jianye', 'kuaiji', '["he_qi","yu_fan","dong_xi","lady_xie_sunquan","pan_shu","bu_lianshi"]'),
    (200, 220, 'sun_quan', 'jianye', 'danyang', '["zhu_zhi","zhu_ran","ling_cao","ling_tong","lady_yuan_sunquan"]'),
    (200, 220, 'sun_quan', 'jianye', 'lujiang', '["chen_wu","ding_feng","xiao_qiao","lv_ju","sun_jiao","empress_zhu_sunxiu"]'),
    (200, 220, 'sun_quan', 'jianye', 'shouchun', '["jiang_qin","zhou_tai","lu_su","lu_shu","sun_huan","sun_kuang"]'),
    (200, 220, 'sun_quan', 'jianye', 'hefei', '["xu_sheng","sun_shao","pan_zhang","sun_lang","zhang_hong"]'),
    (200, 220, 'sun_quan', 'jianye', 'yuzhang', '["gan_ning","yan_jun","sun_yu","empress_teng_sunhao","lady_wang_sunhe"]'),
    (220, 220, 'sun_quan', 'jianye', 'jiangling', '["zhuge_jin","zhuge_rong"]'),
    (220, 220, 'sun_quan', 'jianye', 'jiangxia', '["lv_fan","bu_xie"]'),
    (220, 220, 'sun_quan', 'jianye', 'cangwu', '["bu_zhi"]'),

    -- 益州保留成都班底，向汉中和东部城池补足人手。
    (220, 220, 'liu_bei', 'chengdu', 'hanzhong', '["wei_yan","ma_chao"]'),
    (220, 220, 'liu_bei', 'chengdu', 'zitong', '["huang_quan","dong_yun","wu_yi","liu_yan_shu","huang_zhong"]'),
    (220, 220, 'liu_bei', 'chengdu', 'jiangzhou', '["zhao_yun","deng_zhi","wu_ban","chen_zhen","jian_yong"]'),
    (220, 220, 'liu_bei', 'chengdu', 'yongan', '["chen_dao","huo_jun","fu_shiren","ma_liang","mi_fang"]'),
    (220, 220, 'liu_bei', 'chengdu', 'fuling', '["liao_hua","liu_feng","xiang_lang","zhuge_jun","jiang_wei"]'),
    (220, 220, 'liu_bei', 'chengdu', 'jiangyang', '["guan_xing","zhou_cang","ma_su","mi_zhu","yang_yi"]')
)
INSERT INTO scenario_officer_postings (scenario_id, officer_id, faction_id, source_city_id, city_id)
SELECT s.id, officer.id, p.faction_id, p.source_city_id, p.city_id
FROM postings p
JOIN json_each(p.officer_ids) names
JOIN officers officer ON officer.id = names.value
JOIN scenarios s ON s.year BETWEEN p.first_year AND p.last_year
    AND s.id IN ('ad180', 'ad190', 'ad200', 'ad208', 'ad220')
JOIN scenario_faction_states f ON f.scenario_id = s.id AND f.faction_id = p.faction_id
    AND f.exists_in_scenario = 1 AND f.ruler_id <> officer.id
JOIN scenario_city_states source ON source.scenario_id = s.id AND source.city_id = p.source_city_id
    AND source.faction_id = p.faction_id AND source.governor_id IS NOT officer.id
JOIN scenario_city_states destination ON destination.scenario_id = s.id AND destination.city_id = p.city_id
    AND destination.faction_id = p.faction_id;

-- Gameplay armistices with both neighbors give Pingyuan eight months to
-- prepare during the coalition against Dong Zhuo.
INSERT INTO scenario_diplomacy (scenario_id, faction_a, faction_b, score, truce_until_turn)
VALUES ('ad190', 'liu_bei', 'yuan_shao', 0, 8),
       ('ad190', 'han_court', 'liu_bei', 0, 8)
ON CONFLICT DO NOTHING;

-- Represent the opening Sun–Liu understanding with a limited truce.
UPDATE scenario_diplomacy
SET truce_until_turn = 8
WHERE scenario_id = 'ad208' AND faction_a = 'liu_bei' AND faction_b = 'sun_quan'
    AND score = 45 AND truce_until_turn IS NULL;

UPDATE scenarios
SET background_zh = background_zh || ' 本剧本中，刘备军与汉室、袁绍军的开局停战持续至第 8 回合（含）。'
WHERE id = 'ad190';

UPDATE scenarios
SET background_zh = background_zh || ' 本剧本中，孙刘两家开局停战，保护持续至第 8 回合（含）。'
WHERE id = 'ad208';
