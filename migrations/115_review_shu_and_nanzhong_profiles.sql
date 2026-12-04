WITH profiles(id, old_biography, old_notes, biography, notes) AS (VALUES
 ('empress_zhang_jingai',
  '张飞长女嫁刘禅，章武元年为太子妃，刘禅即位后立为皇后，建兴十五年去世，谥敬哀。',
  '史料依据为《三国志》卷三十四，蜀书四　二主妃子传第四。史书未载个人名，与其妹和现代创作角色张星彩分列。 出场校订018：以蜀汉建立阶段的后辈家族班底安排。游戏出场年221；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '敬哀皇后是张飞长女。221 年，刘禅被立为太子，张氏成为太子妃。223 年刘禅即位，她被立为皇后。237 年六月，张氏去世，谥敬哀，葬于南陵。',
  '《敬哀皇后传》载册立、卒年和葬地，《后主传》载卒月，《先主传》载立太子月。史书未载本名、生年和纳妃月份，游戏以 221 年五月立太子的月份安排她在成都登场。'),
 ('empress_zhang_later',
  '张飞次女初为刘禅贵人，姐姐去世后于延熙元年立为皇后。蜀亡后随刘禅迁洛阳。',
  '史料依据为《三国志》卷三十四，蜀书四　二主妃子传第四。史书未载个人名与卒年，与敬哀皇后分列。 出场校订018：以后主立后阶段的后辈家族班底安排。游戏出场年237；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '张皇后是敬哀皇后的妹妹。237 年，她入宫为贵人。次年正月，刘禅命左将军向朗持节，册立她为皇后。蜀汉灭亡后，她于 264 年随刘禅迁居洛阳。',
  '《张皇后传》载其为敬哀皇后之妹、册立与迁洛。史书未载本名、生卒和入宫月份，游戏以 237 年岁末代表入宫阶段。迁洛以同年三月刘禅在洛阳受封的时段排期。'),
 ('fu_shiren',
  '士仁字君义，广阳人，任将军守公安。吕蒙袭取荆州时，虞翻写信劝降，士仁开城投降。吕蒙随后带他到江陵向糜芳示意。',
  '史料依据为《三国志》卷五十四，吴书九　周瑜鲁肃吕蒙传第九。史书作士仁，傅士仁为小说和通俗常用名。 出场校订018：以荆州阶段的关羽部属安排。游戏出场年208；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '士仁字君义，广阳人，是关羽所部将领，驻守公安。219 年关羽攻樊城时，士仁与江陵的糜芳因军资供应受到责备。吕蒙袭击公安，士仁起初闭城拒守，读到虞翻的劝降书后归降孙权。吕蒙随后带他去见驻守江陵的糜芳，糜芳也开城投降。',
  '《季汉辅臣赞》附记其字与里籍，称士仁，《关羽传》有作傅士仁的传本，游戏沿用傅士仁。降吴后踪迹及生卒未详。《三国演义》写其在刘备东征时被处死，属小说情节。游戏以江陵代表公安及降吴后的南郡驻地，随糜芳于 219 年末转仕。'),
 ('huang_yueying',
  '诸葛亮的妻子是襄阳名士黄承彦之女。裴注引《襄阳记》记黄承彦主动议婚，且以里中谣言描述此事。黄月英是后世通名。',
  '史料依据为《三国志》卷三十五，蜀书五　诸葛亮传第五。史料未记她的个人名、生卒或发明器械等事。 出场校订018：以诸葛亮出仕前后的家族班底安排。游戏出场年207；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '黄氏是沔南名士黄承彦之女、诸葛亮的妻子。裴松之注引《襄阳记》说，黄承彦亲自向诸葛亮提起婚事，说女儿的才干足以与他相配，诸葛亮应允。乡里流传过议论这桩婚事的谣语。',
  '《襄阳记》所载婚事见《诸葛亮传》裴注。黄月英是后世通名，原文未载本名、生卒和婚期，机关发明出自后世传说。游戏以 207 年的襄阳代表诸葛亮出仕前后的家族活动。'),
 ('zhang_xingcai',
  '张星彩是近现代三国题材创作中的人物，设定以张飞之女及刘禅后宫的历史家系为原型，游戏保留这一创作姓名。',
  '创作依据为现代三国题材创作中的张星彩形象。与史载敬哀皇后和其妹张皇后分列。现稿只标明角色性质及原型。 出场校订018：现代创作形象，按张氏后辈安排，不与历史皇后混同。游戏出场年221；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '现代游戏《真·三国无双》把星彩设定为张飞之女。她在刘备麾下将领身边长大，自愿投身征战，以护卫刘禅为己任。本作以张星彩的名字收录这一创作形象，安排她于蜀汉建国之年在成都登场。',
  '星彩的性格和护卫刘禅的经历见《真·三国无双８》官方人物介绍。刘禅两位史载张皇后的事迹分别载于《三国志》。本作登记的婚配属于游戏设定，生卒、籍贯留空。'),
 ('zhou_cang',
  '周仓在《三国演义》中原为黄巾旧部，后在关羽过关途中投奔，持刀随侍。荆州篇又写他随关羽作战、在关羽死后殉亡。',
  '演义依据为《三国演义》第二十八回　斩蔡阳兄弟释疑　会古城主臣聚义。人物见演义及民间关帝故事，后续情节见小说第七十七回。 出场校订018：演义中追随关羽的阶段；人物为演义形象。游戏出场年201；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '《三国演义》中的周仓曾随黄巾张宝，后来与裴元绍聚居山寨。他遇见护送刘备家眷的关羽，把部众交给裴元绍，自己徒步追随关羽。樊城水淹七军时，他下水擒住庞德。关羽离开麦城求援时，周仓与王甫留守。见到吴军送来的关羽父子首级后，周仓自刎。',
  '投奔、擒庞德和麦城结局分别见《三国演义》第二十八、第七十四和第七十七回。游戏用汝南和 201 年代表归队阶段，按小说情节在 220 年正月安排离场，生卒字段留空。'),
 ('zhuge_jun',
  '诸葛均是诸葛亮之弟。早年与兄长跟随叔父诸葛玄投奔刘表，后来仕蜀，官至长水校尉。',
  '史料依据为《三国志》卷三十五，蜀书五　诸葛亮传第五。本传只简记其官职与家世，确切年龄和卒年不详。 出场校订018：以诸葛氏入蜀前后的班底安排。游戏出场年209；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '诸葛均是诸葛亮的弟弟，家族出自琅邪阳都。《诸葛亮传》正文记兄弟二人幼时随叔父诸葛玄赴豫章。汉廷改派朱皓为太守后，诸葛玄前去依附荆州牧刘表。诸葛均后来在蜀汉任官，官至长水校尉。',
  '诸葛均的家世和官职见《诸葛亮传》。裴注引《献帝春秋》对诸葛玄赴任及其结局另有记述。诸葛均的生卒、入蜀日期和任官年月均缺载，游戏以 209 年襄阳代表诸葛家在荆州活动的阶段。'),
 ('sha_moke',
  '沙摩柯是五溪一带的首领，在夷陵战役中随刘备对抗孙吴。陆逊反攻破蜀军营寨后，沙摩柯等战死。',
  '史料依据为《三国志》卷五十八，吴书十三　陆逊传第十三。演义所写弓术、兵器等细节属小说。 出场校订018：以夷陵战争中武陵部众助战的阶段安排。游戏出场年221；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '沙摩柯是参加刘备东征的当地首领，《陆逊传》称他为胡王。刘备军进至秭归时，武陵五溪部众遣使请兵，后来响应马良联络。222 年六月，陆逊在猇亭反击，沙摩柯与冯习、张南等战死。',
  '沙摩柯姓名、称号和战死见《陆逊传》，五溪响应及猇亭战事日期见《先主传》。其生年和具体乡里缺载。游戏以武陵代表其活动区域，正式登场排在 221 年末；射杀甘宁等经历取自《三国演义》。'),
 ('meng_huo',
  '孟获见于诸葛亮南征的史料。《汉晋春秋》称南中人服其名望，诸葛亮俘获并释放他，使其归服。相关故事在《三国演义》中扩展为多场较量。',
  '史料依据为《三国志》卷三十五，蜀书五　诸葛亮传第五。七擒说见裴注引《汉晋春秋》，《华阳国志》亦载，具体战斗有文学扩写。 出场校订018：以南中活动阶段在野登场，需正常登用；现有地图以江阳代指益南部署。游戏出场年225；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '225 年，诸葛亮率军南征，平定南中数郡。裴松之注引《汉晋春秋》说，孟获在当地汉人和其他部众中有威望。诸葛亮命人生擒他，带他观看军营，随后多次放他回去再战。该书记七纵七擒，最终孟获归服，诸葛亮从当地人中选派官吏。',
  '南征年代见《后主传》，孟获故事见《诸葛亮传》裴注引《汉晋春秋》。其确切生卒未详，夫人祝融及南征各战细节出自《三国演义》。游戏以 225 年江阳的在野身份代表南中活动。'),
 ('dailai_dongzhu',
  '带来洞主是演义南征故事中的人物，祝融夫人之弟。他曾为孟获推荐木鹿大王相助，参与小说中的南中战事。',
  '演义依据为《三国演义》第九十回　驱巨兽六破蛮兵　烧藤甲七擒孟获。小说角色，洞主为称谓。 出场校订018：演义南中人物在野登场，需正常登用；现有地图以江阳代指益南部署。游戏出场年225；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '带来洞主是《三国演义》中的八番部长，也是孟获妻弟。孟获兵败时，他推荐八纳洞的木鹿大王，受命携信求援。木鹿大王战败后，他又建议孟获向乌戈国主兀突骨求助。',
  '亲属、称谓及两次求援均见《三国演义》第九十回。游戏以 225 年江阳的在野身份呈现南中人物，生卒和籍贯留空。'),
 ('duosi_dawang',
  '朵思大王在演义中为秃龙洞洞主，接纳败退的孟获，借当地泉水和险路阻挡蜀军。其四泉故事是小说描写南中险阻的一段。',
  '演义依据为《三国演义》第八十九回　武乡侯四番用计　南蛮王五次遭擒。小说角色，生卒未设史实。 出场校订018：演义南中人物在野登场，需正常登用；现有地图以江阳代指益南部署。游戏出场年225；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '朵思大王是《三国演义》中的秃龙洞洞主，与孟获之弟孟优相熟。他收留败退的孟获兄弟，想借洞前的险路和毒泉阻挡蜀军。杨锋将他和孟获兄弟擒去，诸葛亮释其归去。后来他受孟获之命守三江城，城破时死于乱军。',
  '秃龙洞及被俘获释见《三国演义》第八十九回，三江城结局见第九十回。游戏以 225 年江阳的在野身份呈现南中人物，生卒和籍贯留空。'),
 ('mang_yachang',
  '忙牙长是《三国演义》中的南中将领，随孟获抗击诸葛亮。小说写他进攻蜀军时被王平迎击，后与马岱交战而死。',
  '演义依据为《三国演义》第八十八回　渡泸水再缚番王　识诈降三擒孟获。该事取自小说的南征段落。 出场校订018：演义南中人物在野登场，需正常登用；现有地图以江阳代指益南部署。游戏出场年225；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '忙牙长是《三国演义》中的孟获部将。两军初次交战，他应孟获之命出阵迎战王平。王平佯退，孟获随即驱军追击。此后孟获又派忙牙长率兵前往夹山峪，他与马岱交锋时被斩。',
  '与王平交战见《三国演义》第八十七回，夹山峪结局见第八十八回。游戏以 225 年江阳的在野身份呈现南中人物，生卒和籍贯留空。'),
 ('wutugu',
  '兀突骨是《三国演义》中的乌戈国国主，率藤甲军援助孟获。小说描写蜀军将其引入盘蛇谷，以火攻击败。',
  '演义依据为《三国演义》第九十回　驱巨兽六破蛮兵　烧藤甲七擒孟获。小说角色，乌戈国和藤甲战斗依文学叙事。 出场校订018：演义南中人物在野登场，需正常登用；现有地图以江阳代指益南部署。游戏出场年225；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '兀突骨是《三国演义》中的乌戈国国主。孟获求援后，他带土安、奚泥领藤甲军到桃花渡。蜀将魏延连续佯败，兀突骨领兵追入盘蛇谷，中了诸葛亮埋伏，同藤甲军一并死于火攻。',
  '乌戈国、藤甲军与盘蛇谷结局均属《三国演义》第九十回情节。游戏以 225 年江阳的在野身份呈现南中人物，生卒和籍贯留空。'),
 ('zhu_rong',
  '祝融夫人是《三国演义》中的孟获之妻，能使飞刀。小说中她曾俘获蜀将张嶷、马忠，后来被蜀军擒获并作为交换俘虏的人选。',
  '演义依据为《三国演义》第九十回　驱巨兽六破蛮兵　烧藤甲七擒孟获。正史未载孟获配偶姓名，事迹来自小说南征篇。 出场校订018：演义南中人物在野登场，需正常登用；现有地图以江阳代指益南部署。游戏出场年225；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '祝融夫人是《三国演义》中的孟获之妻，小说称她是祝融氏后裔。三江城失守后，她主动请战，飞刀伤张嶷，部众又擒下前来救援的马忠。魏延随后将她引至伏兵处，马岱生擒她。诸葛亮以夫人换回张嶷和马忠。',
  '亲属和战斗均见《三国演义》第九十回，夫人本名未载。游戏以 225 年江阳的在野身份呈现南中人物，生卒和籍贯留空。'),
 ('hua_man',
  '花鬘是三国题材戏曲《龙凤巾帼》中的人物，在戏中为孟获、祝融之女，南征故事里与关索交锋并结缘。',
  '创作依据为戏曲《龙凤巾帼》。戏曲创作角色，未设史实生卒籍贯。 出场校订018：民间南中故事人物在野登场，需正常登用；现有地图以江阳代指益南部署。游戏出场年225；只调整玩法登场，不补造生卒年，也不穷尽出场前的个人经历。',
  '花鬘是戏曲《龙凤巾帼》中的孟获、祝融之女。剧中她随南中方面出战，与同来南征的蜀将关索交锋，后来两人结为夫妻。游戏把她安排为江阳一带可以寻访登用的人才。',
  '花鬘的家世和姻缘出自戏曲。游戏沿用南征年份 225 年排期，生卒和籍贯留空。')
)
UPDATE officers AS officer
SET biography = CASE WHEN officer.biography = profiles.old_biography THEN profiles.biography ELSE officer.biography END,
    notes = CASE WHEN officer.notes = profiles.old_notes THEN profiles.notes ELSE officer.notes END
FROM profiles
WHERE officer.id = profiles.id
  AND (officer.biography = profiles.old_biography OR officer.notes = profiles.old_notes);

-- Gameplay attributes reflect the roles in the cited works and preserve customized profiles.
UPDATE officers
SET leadership = 56, strength = 82, intelligence = 45, politics = 40
WHERE id = 'zhou_cang'
  AND (leadership, strength, intelligence, politics, charm) = (48, 32, 72, 76, 68);

UPDATE officers
SET leadership = 61, strength = 74, politics = 55
WHERE id = 'zhang_xingcai'
  AND (leadership, strength, intelligence, politics, charm) = (24, 18, 62, 66, 78);

UPDATE officers
SET leadership = 58, strength = 73, intelligence = 56, politics = 51
WHERE id = 'hua_man'
  AND (leadership, strength, intelligence, politics, charm) = (24, 18, 62, 66, 78);

WITH sources(officer_id, book, chapter, title, confidence, notes) AS (VALUES
 ('empress_zhang_jingai', 'history', '034.htm', '《三国志》卷三十四，敬哀皇后传', 'High', '载张飞长女的婚事、册后、卒年和葬地。'),
 ('empress_zhang_jingai', 'history', '032.htm', '《三国志》卷三十二，先主传', 'High', '载章武元年五月立刘禅为太子。'),
 ('empress_zhang_jingai', 'history', '033.htm', '《三国志》卷三十三，后主传', 'High', '载建兴十五年六月皇后张氏薨。'),
 ('empress_zhang_later', 'history', '034.htm', '《三国志》卷三十四，张皇后传', 'High', '载敬哀皇后之妹入宫为贵人、向朗主持册立以及随刘禅迁洛。'),
 ('empress_zhang_later', 'history', '033.htm', '《三国志》卷三十三，后主传', 'High', '载延熙元年正月立后及 264 年刘禅赴洛受封。'),
 ('fu_shiren', 'history', '045.htm', '《三国志》卷四十五，杨戏传附季汉辅臣赞', 'High', '载作士仁，字君义，广阳人，为将军，驻公安，归降孙权。'),
 ('fu_shiren', 'history', '036.htm', '《三国志》卷三十六，关羽传', 'High', '载军资纠纷与孙权招降士仁、糜芳，所引传本作傅士仁。'),
 ('fu_shiren', 'history', '054.htm', '《三国志》卷五十四，吕蒙传', 'High', '正文载两人投降。裴注引《吴书》载虞翻书降士仁及吕蒙携他赴南郡。'),
 ('fu_shiren', 'history', '047.htm', '《三国志》卷四十七，吴主传', 'High', '载 219 年闰月袭公安、取江陵。'),
 ('huang_yueying', 'history', '035.htm', '《三国志》卷三十五，诸葛亮传裴注引襄阳记', 'Medium', '载黄承彦向诸葛亮提亲以及乡里谣语，未录黄氏名讳。'),
 ('zhang_xingcai', 'creative', 'https://www.gamecity.ne.jp/smusou8/chara_seisai.html', '《真·三国无双８》星彩角色介绍', 'Low', '官方介绍设定她为张飞之女，以护卫刘禅为使命。'),
 ('zhang_xingcai', 'history', '034.htm', '《三国志》卷三十四，敬哀皇后传及张皇后传', 'High', '载史上的两位张氏皇后，以供参照。'),
 ('zhou_cang', 'romance', '404.html', '《三国演义》第二十八回', 'Low', '载原为张宝部众、与裴元绍同寨及投奔关羽。'),
 ('zhou_cang', 'romance', '450.html', '《三国演义》第七十四回', 'Low', '载周仓在樊城水战时擒庞德。'),
 ('zhou_cang', 'romance', '453.html', '《三国演义》第七十七回', 'Low', '载周仓随王甫守麦城，见关羽父子被杀后自刎。'),
 ('zhuge_jun', 'history', '035.htm', '《三国志》卷三十五，诸葛亮传', 'High', '载兄弟随诸葛玄赴豫章及诸葛均官至长水校尉。'),
 ('sha_moke', 'history', '058.htm', '《三国志》卷五十八，陆逊传', 'High', '载胡王沙摩柯死于夷陵战事。'),
 ('sha_moke', 'history', '032.htm', '《三国志》卷三十二，先主传', 'High', '载武陵五溪请兵及响应马良，系猇亭战败于章武二年六月。'),
 ('meng_huo', 'history', '035.htm', '《三国志》卷三十五，诸葛亮传裴注引汉晋春秋', 'Medium', '载孟获为当地人所服、七纵七擒及南中平定后的任官。'),
 ('meng_huo', 'history', '033.htm', '《三国志》卷三十三，后主传', 'High', '载建兴三年三月进军南中、平定四郡及十二月回成都。'),
 ('dailai_dongzhu', 'romance', '466.html', '《三国演义》第九十回', 'Low', '载八番部长身份、与祝融夫人的姐弟关系及先后推荐木鹿与兀突骨。'),
 ('duosi_dawang', 'romance', '465.html', '《三国演义》第八十九回', 'Low', '载秃龙洞接纳孟获、杨锋擒朵思及诸葛亮将其放还。'),
 ('duosi_dawang', 'romance', '466.html', '《三国演义》第九十回', 'Low', '载受命守三江城，在城破时身死。'),
 ('mang_yachang', 'romance', '463.html', '《三国演义》第八十七回', 'Low', '载初战王平和孟获追击。'),
 ('mang_yachang', 'romance', '464.html', '《三国演义》第八十八回', 'Low', '载在夹山峪遭马岱斩杀。'),
 ('wutugu', 'romance', '466.html', '《三国演义》第九十回', 'Low', '载兀突骨出兵助孟获、屯兵桃花渡、在盘蛇谷败亡。'),
 ('zhu_rong', 'romance', '466.html', '《三国演义》第九十回', 'Low', '载祝融出阵、俘张嶷与马忠、被马岱生擒及交换俘虏。'),
 ('hua_man', 'creative', '', '戏曲《龙凤巾帼》', 'Low', '孟获与祝融之女、与关索交锋及结姻的戏曲角色。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_115', title,
       CASE book
         WHEN 'history' THEN 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/' || chapter
         WHEN 'romance' THEN 'https://github.com/Ancient-China-Books/sanguoyanyi/blob/761813427eb5685c395804493f9fbd7ad8dc7d8d/OEBPS/Text/' || chapter
         ELSE chapter END,
       confidence, notes
FROM sources WHERE TRUE
ON CONFLICT DO NOTHING;

WITH entries(id, year, month, original_city, city, loyalty, original_note, note) AS (VALUES
 ('empress_zhang_jingai', 221, 5, 'chengdu', 'chengdu', 76,
  '以蜀汉建立阶段的后辈家族班底安排。',
  '《先主传》记章武元年五月立刘禅为太子。游戏以此月在成都安排张氏登场，纳妃月份失载。'),
 ('empress_zhang_later', 237, 12, 'chengdu', 'chengdu', 76,
  '以后主立后阶段的后辈家族班底安排。',
  '《张皇后传》载建兴十五年入为贵人。入宫月份未载，游戏取成都岁末部署。'),
 ('fu_shiren', 208, 1, 'xiangyang', 'jiangxia', 76,
  '以荆州阶段的关羽部属安排。',
  '首次任事时间失载，赤壁剧本以江夏代表随关羽在荆州活动的阶段。'),
 ('sha_moke', 221, 12, 'wuling', 'wuling', 70,
  '以夷陵战争中武陵部众助战的阶段安排。',
  '《先主传》载刘备东征后五溪部众遣使请兵。游戏约取 221 年末，以武陵为登场驻地。')
)
UPDATE officer_life_events AS event
SET event_month = entries.month, city_id = entries.city, notes = entries.note
FROM entries
WHERE event.id = 'expansion_003_start_' || entries.id
  AND (event.officer_id, event.event_year, event.event_month, event.event_kind,
       event.faction_id, event.city_id, event.loyalty) =
      (entries.id, entries.year, 1, 'Appear', 'liu_bei', entries.original_city, entries.loyalty)
  AND event.notes = 'expansion_003 扩充人物初始登场事件；出场校订018：' || entries.original_note ||
      '年份、月份、驻城和归属均为玩法部署，不作确切任官记录。'
  AND event.requires_defeated_faction_id IS NULL;

WITH stages(id, officer_id, year, month, kind, faction, city, required_defeat, notes) AS (VALUES
 ('review_115_empress_zhang_jingai_death', 'empress_zhang_jingai', 237, 6, 'Die', NULL, NULL, NULL,
  '《后主传》载建兴十五年六月皇后张氏薨。'),
 ('review_115_empress_zhang_later_luoyang', 'empress_zhang_later', 264, 3, 'ServeFaction', 'cao_cao', 'luoyang', 'liu_bei',
  '《张皇后传》载随后主东迁洛阳。《后主传》记同年三月刘禅在洛阳受册，游戏据此排期并以蜀汉失去全部城池为条件。'),
 ('review_115_fu_shiren_sun_quan', 'fu_shiren', 219, 12, 'ServeFaction', 'sun_quan', 'jiangling', NULL,
  '《吴主传》载吕蒙袭公安，士仁降吴。《吕蒙传》裴注引《吴书》载士仁被带至南郡，游戏以江陵代表驻地，并与糜芳同月转仕。'),
 ('review_115_zhou_cang_micheng', 'zhou_cang', 220, 1, 'Die', NULL, NULL, NULL,
  '《三国演义》第七十七回载周仓闻知关羽父子遇害后自刎。游戏以关羽遇害的同月安排这位文学人物离场。'),
 ('review_115_sha_moke_death', 'sha_moke', 222, 6, 'Die', NULL, NULL, NULL,
  '《陆逊传》载沙摩柯战死。《先主传》系猇亭之败于章武二年六月。')
)
INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, requires_defeated_faction_id, notes)
SELECT stages.id, stages.officer_id, stages.year, stages.month, stages.kind,
       stages.faction, stages.city, stages.required_defeat, stages.notes
FROM stages
JOIN officers AS officer ON officer.id = stages.officer_id
WHERE (officer.death_year IS NULL OR officer.death_year >= stages.year)
  AND (stages.kind <> 'Die' OR officer.death_year IS stages.year
       OR (stages.officer_id = 'zhou_cang' AND officer.death_year IS NULL))
  AND NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE existing.officer_id = stages.officer_id AND existing.event_kind = stages.kind
      AND (stages.kind = 'Die' OR (existing.event_year, existing.event_month) = (stages.year, stages.month))
  )
ON CONFLICT DO NOTHING;

DELETE FROM scenario_officer_postings AS posting
WHERE (posting.scenario_id, posting.officer_id, posting.faction_id, posting.source_city_id, posting.city_id) IN (
    ('ad220', 'fu_shiren', 'liu_bei', 'chengdu', 'yongan'),
    ('ad220', 'zhou_cang', 'liu_bei', 'chengdu', 'jiangyang')
  )
  AND EXISTS (
    SELECT 1 FROM officer_life_events AS event
    WHERE event.officer_id = posting.officer_id
      AND event.id IN ('review_115_fu_shiren_sun_quan', 'review_115_zhou_cang_micheng')
  );

WITH retags(id, old_tag, new_tag) AS (VALUES
 ('sha_moke', 'basis:romance', 'basis:history'),
 ('sha_moke', 'region:nanzhong', 'region:jingzhou'),
 ('meng_huo', 'basis:romance', 'basis:history'),
 ('fu_shiren', 'role:official', 'role:general'),
 ('zhou_cang', 'role:official', 'role:warrior')
)
INSERT INTO officer_tags (officer_id, tag_id)
SELECT id, new_tag FROM retags
WHERE EXISTS (SELECT 1 FROM officer_tags WHERE officer_id = retags.id AND tag_id = retags.old_tag)
ON CONFLICT DO NOTHING;

INSERT INTO officer_tags (officer_id, tag_id) VALUES
 ('zhang_xingcai', 'role:warrior'),
 ('hua_man', 'role:warrior')
ON CONFLICT DO NOTHING;

WITH retags(id, old_tag, new_tag) AS (VALUES
 ('sha_moke', 'basis:romance', 'basis:history'),
 ('sha_moke', 'region:nanzhong', 'region:jingzhou'),
 ('meng_huo', 'basis:romance', 'basis:history'),
 ('fu_shiren', 'role:official', 'role:general'),
 ('zhou_cang', 'role:official', 'role:warrior')
)
DELETE FROM officer_tags AS tag
WHERE EXISTS (
  SELECT 1 FROM retags JOIN officer_tags AS replacement
    ON replacement.officer_id = retags.id AND replacement.tag_id = retags.new_tag
  WHERE retags.id = tag.officer_id AND retags.old_tag = tag.tag_id
);

WITH outdated(id, note) AS (VALUES
 ('dailai_dongzhu', '带来洞主为《三国演义》南中人物，常与孟获阵营和祝融夫人故事相连。'),
 ('duosi_dawang', '朵思大王为《三国演义》南中洞主，以秃龙洞毒泉情节知名。'),
 ('mang_yachang', '忙牙长为《三国演义》南中武将，随孟获对抗诸葛亮南征。'),
 ('wutugu', '兀突骨为《三国演义》乌戈国主，率藤甲军助孟获抗蜀。'),
 ('meng_huo', '孟获为南中叛乱首领，演义中以诸葛亮七擒七纵故事最为知名。'),
 ('zhou_cang', '周仓为演义和民间传说中的关羽部将，以忠勇追随关羽形象流传。')
)
DELETE FROM officer_relationships AS relationship
WHERE (relationship.target_officer_id, relationship.relationship_kind, relationship.source) =
      ('liu_bei', 'RulerSubject', 'manual_curated')
  AND EXISTS (
    SELECT 1 FROM outdated
    WHERE outdated.id = relationship.source_officer_id AND outdated.note = relationship.notes
  );

WITH relations(source_id, target_id, kind, confidence, note) AS (VALUES
 ('empress_zhang_jingai', 'empress_zhang_later', 'Sibling', 'High', '《张皇后传》记敬哀皇后为张皇后的姐姐。'),
 ('empress_zhang_later', 'empress_zhang_jingai', 'Sibling', 'High', '《张皇后传》记敬哀皇后为张皇后的姐姐。'),
 ('fu_shiren', 'guan_yu', 'RulerSubject', 'High', '《季汉辅臣赞》附记士仁为将军，驻公安，统属关羽。'),
 ('fu_shiren', 'sun_quan', 'RulerSubject', 'High', '《吕蒙传》载士仁于荆州战事中归降孙权。'),
 ('zhou_cang', 'guan_yu', 'RulerSubject', 'Low', '《三国演义》写周仓投奔关羽并跟随他作战。'),
 ('zhou_cang', 'ctk_5f20_5b9d', 'RulerSubject', 'Low', '《三国演义》第二十八回记周仓曾在黄巾张宝手下。'),
 ('dailai_dongzhu', 'zhu_rong', 'Sibling', 'Low', '《三国演义》第九十回写带来洞主为孟获妻弟。'),
 ('zhu_rong', 'dailai_dongzhu', 'Sibling', 'Low', '《三国演义》第九十回写带来洞主为孟获妻弟。'),
 ('mang_yachang', 'meng_huo', 'RulerSubject', 'Low', '《三国演义》第八十八回称忙牙长为孟获副将。'),
 ('hua_man', 'meng_huo', 'ParentChild', 'Low', '戏曲《龙凤巾帼》设定花鬘为孟获之女。'),
 ('meng_huo', 'hua_man', 'ParentChild', 'Low', '戏曲《龙凤巾帼》设定花鬘为孟获之女。'),
 ('hua_man', 'zhu_rong', 'ParentChild', 'Low', '戏曲《龙凤巾帼》设定花鬘为祝融之女。'),
 ('zhu_rong', 'hua_man', 'ParentChild', 'Low', '戏曲《龙凤巾帼》设定花鬘为祝融之女。')
)
INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
SELECT source_id, target_id, kind, confidence, note, 'service_chronology_115'
FROM relations WHERE TRUE
ON CONFLICT DO NOTHING;
