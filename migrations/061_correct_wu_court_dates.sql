UPDATE officer_life_events
SET notes = '神凤元年四月，孙权去世，孙亮即位。游戏同月将其编入建业名册。'
WHERE id = 'expansion_003_start_sun_liang' AND (event_year, event_month) = (252, 4)
  AND notes = '太元二年四月，孙权去世，孙亮即位。游戏同月将其编入建业名册。';

UPDATE officer_life_events
SET notes = '神凤元年四月，孙权临终托孤，孙峻由侍中领武卫将军。'
WHERE id = 'review_058_sun_jun_appear' AND (event_year, event_month) = (252, 4)
  AND notes = '太元二年四月，孙权临终托孤，孙峻由侍中领武卫将军。';

UPDATE officer_life_events
SET event_month = 11,
    notes = '《吴主传》载 221 年十一月孙权受封吴王，当年立孙登为王太子。授官月份缺载，游戏取十一月，以江夏代表武昌。'
WHERE id = 'expansion_003_start_zhuge_ke' AND (event_year, event_month) = (221, 8)
  AND notes = '孙登于 221 年立为王太子，诸葛恪早年入其幕府。授官月份缺载，游戏取八月，以江夏代表武昌。';

UPDATE officer_life_events
SET event_month = 11,
    notes = '《滕胤传》记孙权为吴王时封滕胤为都亭侯。封侯年月缺载，游戏取孙权受封的 221 年十一月，以江夏代表武昌。'
WHERE id = 'review_058_teng_yin_appear' AND (event_year, event_month) = (221, 8)
  AND notes = '本传载孙权为吴王时封滕胤为都亭侯。封侯确切年月缺载，游戏取约 221 年八月，以江夏代表武昌。';

UPDATE officer_life_events
SET event_month = 8, notes = '《吴主传》载嘉禾三年八月，以诸葛恪为丹阳太守。'
WHERE id = 'review_058_zhuge_ke_danyang' AND (event_year, event_month) = (234, 2)
  AND notes = '任丹阳太守、抚越将军，搜括山民、征募兵员。任官年月依传载年龄估算，二月为游戏排期。';

UPDATE officer_life_events
SET event_month = 12, notes = '《吴主传》载太元元年十二月，孙权召诸葛恪拜太子太傅。'
WHERE id = 'review_058_zhuge_ke_taifu' AND (event_year, event_month) = (251, 10)
  AND notes = '太元元年冬召为太子太傅，游戏取十月回建业。';

UPDATE officer_external_ids
SET notes = '《吴主传》载嘉禾三年八月任丹阳太守，赤乌六年自皖徙柴桑，太元元年十二月被征为太子太傅。'
WHERE officer_id = 'zhuge_ke' AND source = 'service_chronology_058'
  AND external_id = '《三国志》卷四十七，吴主传'
  AND notes = '赤乌六年自皖徙柴桑，太元元年冬被征为太子太傅的具体季节另见《孙亮传》。';
