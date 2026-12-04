WITH profiles(id, old_biography, old_notes, biography, notes) AS (VALUES
 ('ctk_5f20_4e16_5e73',
  '张世平是中山马商，与苏双在涿郡一带贩马，见刘备有号召力，便赠以资财，刘备借此招合部众。',
  '史料依据为《三国志》卷三十二，蜀书二　先主传第二。事迹见《先主传》开篇，籍贯按所载商人归属。',
  '张世平是中山的大商人，与苏双等人在涿郡一带贩马，积累了丰厚的家财。他们见刘备能招引乡里豪侠，便赠给刘备许多财物。刘备因此得以招集部众。',
  '《先主传》在刘备随邹靖讨黄巾之前记此事。赠财年月、字号及生卒未详。游戏约取 184 年在涿县登场，以在野表示商人身份。'),
 ('ctk_5f20_52cb',
  '张勋是袁术部将，袁术称帝后任大将军。他与桥蕤出兵攻吕布而败，曹操征袁术时又参与蕲阳一带的防御。袁术死后，他曾考虑率部投孙策。',
  '史料依据为《三国志》卷六，魏书六　董二袁刘传第六。后续行动见《孙策传》，确切生卒未详。',
  '张勋是袁术部将。袁术移据寿春后，以他和桥蕤等为大将军。197 年，张勋奉命攻吕布。原与袁军连兵的韩暹、杨奉倒向吕布，张勋兵败。《后汉书》记当年曹操进兵，袁术留张勋、桥蕤守蕲阳，桥蕤被杀，张勋退走。199 年袁术死后，张勋和长史杨弘领众打算投奔孙策，被庐江太守刘勋截获。',
  '字号、籍贯和生卒缺载。游戏取袁术移据淮南的 193 年安排寿春登场，以 199 年岁末代表被俘离场。《武帝纪》列此战被杀诸将时有桥蕤等四人，未列张勋。'),
 ('ctk_5f20_534e',
  '张华字茂先，范阳方城人。西晋初与杜预等推动伐吴，战后任中书令，曾镇幽州。后来参与辅政，赵王司马伦政变时遇害。他还以诗文及《博物志》传世。',
  '史料依据为《晋书》卷三十六，列传第六。伐吴前与晋武帝弈棋之事见本传。',
  '张华字茂先，范阳方城人。少时孤贫，曾牧羊，后以《鹪鹩赋》为阮籍赏识。曹魏时经荐任太常博士，西晋建立后任黄门侍郎，后迁中书令。晋武帝与羊祜筹划伐吴，张华支持此议，出任度支尚书，部署各路军队及漕运。吴亡后进封广武县侯，后出镇幽州。晋惠帝时入朝辅政，官至司空。300 年，赵王司马伦等发动政变，张华与裴頠遇害。张华著有《博物志》。',
  '232 年据《张华传》所载遇害时年六十九折算。《惠帝纪》记永康元年四月遇害。早年受荐年月缺载，游戏约取 250 年在洛阳登场，西晋任事沿用曹魏势力槽位。'),
 ('ctk_5f20_5cfb',
  '张峻在蜀汉末年任太常。邓艾入成都后，与原蜀汉官员合作安抚各郡，派张峻等领命出行。',
  '史料依据为《三国志》卷二十八，魏书二十八　王毋丘诸葛邓钟传第二十八。记载集中在蜀亡交接阶段，其他生平未详。',
  '张峻在蜀汉末年任太常。263 年，邓艾在绵竹击败诸葛瞻，刘禅遣使奉表请降。邓艾答书后，刘禅又派张峻和益州别驾汝超前去听受节度。',
  '事见《后主传》，当时邓艾尚未抵达成都城北。山阳张峻见《后汉书·杨震传》附杨彪，另有其人。此人的字号、籍贯、生卒和降蜀以后的经历缺载。游戏取 263 年十月在成都登场，以便呈现降魏前已在蜀廷任职。'),
 ('ctk_5f20_5f53',
  '张当是魏宫中黄门，曹爽以其为都监。高平陵之变后，他因私出才人与曹爽等案遭下狱讯问，随即与曹爽一党同被诛。',
  '史料依据为《三国志》卷九，魏书九　诸夏侯曹传第九。史书对其供词的记录属于政变后的案情叙述。',
  '张当是曹魏黄门。司马懿罢免曹爽时上奏，称曹爽以张当为都监，借他窥察宫中动向。249 年高平陵之变后，张当因私自将宫中才人给曹爽而下狱。他供称曹爽、何晏等谋反，随后同曹爽等被诛。',
  '任都监及狱中供词出自司马懿奏疏和政变后案情叙述。字号、籍贯和生年缺载。游戏以 239 年曹爽辅政为登场起点，按《齐王纪》所载嘉平元年正月排定离场。'),
 ('ctk_5f20_627f_31',
  '张承字公先，河内脩武人，张范之弟。早年历议郎、伊阙都尉，后仕曹操，曾领赵郡太守。曹操西征时召其参军事，张承在长安病卒。',
  '史料依据为《三国志》卷十一，魏书十一　袁张凉国田王邴管传第十一。与吴将张承分列。',
  '张承字公先，河内修武人，是张范的弟弟。早年由方正征为议郎，迁伊阙都尉。董卓掌权后，他一度想起兵讨董，听从弟弟张昭劝告后解印，与张范避乱扬州。袁术曾向他询问霸业，他劝袁术以德取信。曹操平定冀州后，张承奉兄命应召，任谏议大夫。魏国初建，张承以丞相参军祭酒领赵郡太守。曹操西征时召他参军事，他到长安后病卒。',
  '此人为河内张承，其弟张昭亦有别于孙吴张昭。生年缺载。卒年缺载，游戏参照建安二十年曹操西征排在 215 年岁末。早年以洛阳代表伊阙，以庐江代表避乱扬州，约取 205 年初入邺，后以中山代表赵郡。'),
 ('ctk_5f20_6768',
  '张杨字稚叔，云中人。曾在丁原部下任职，后率众据河内，逢汉献帝东归曾资助供给。曹操围吕布时，他试图出兵响应，遭部将杨丑杀害。',
  '史料依据为《三国志》卷八，魏书八　二公孙陶四张传第八。同卷与《武帝纪》可互证汉末活动。',
  '张杨字稚叔，云中人，早年以武勇任并州武猛从事。丁原遣他到京师，隶属蹇硕。何进命他回并州募兵，张杨后来留兵上党，并与袁绍合兵讨董，遭于夫罗挟持。董卓任他为建义将军、河内太守。他与吕布交好，吕布避袁绍时曾来投奔。196 年汉献帝返回洛阳，张杨供给粮食，修缮宫室，进位大司马后还屯野王。曹操围吕布时，张杨出兵声援，被部将杨丑所杀。',
  '生年缺载。《后汉书·献帝纪》记建安三年十一月遇害，《武帝纪》将杨丑之变置于建安四年二月段，《董昭传》系于建安三年。游戏取 198 年十一月，以河内代表野王驻地。'),
 ('ctk_5f20_6a2a',
  '张横参与建安十六年关中诸军对抗曹操，与马超、韩遂同列。曹军渡河并在渭南交战，关中联军战败。',
  '史料依据为《三国志》卷一，魏书一　武帝纪第一。史书未记其确切结局；掉入陷马坑而死是小说情节。',
  '张横是建安年间关中将领。211 年，曹操遣钟繇讨张鲁，关中诸将疑心曹军将转而攻打自己。据《马超传》裴注引《典略》，张横和马超、韩遂、侯选等十部结兵，屯于黄河和潼关一带。同年九月，曹军渡渭发动进攻，马超等战败。',
  '《武帝纪》概称关中诸将，张横姓名见《马超传》裴注。字号、籍贯、生卒和战后去向缺载。游戏以关西势力的武威代表联军驻地。落陷马坑而死见《三国演义》第五十八回。'),
 ('ctk_5f20_6b66',
  '张武是《三国演义》中江夏起兵反刘表的人物，与陈孙同行。刘备奉命讨伐，赵云在交战中击杀张武，夺得后来被称为的卢的马。',
  '演义依据为《三国演义》第三十四回　蔡夫人隔屏听密语　刘皇叔跃马过檀溪。该人物小传依小说第三十四回。',
  '《三国演义》写张武、陈孙曾降刘表，后在江夏掳掠百姓，谋划反叛。刘备主动请战。张武策马迎战，被赵云刺落马下。赵云夺马回阵，刘备转赠刘表，蒯越相马后称其为的卢。',
  '张武取自《三国演义》第三十四回。小说把江夏之战写在曹操攻定冀州之后、刘禅出生之前，未标明此战年月。游戏以 205 年正月江夏登场、岁末离场呈现剧情。'),
 ('ctk_5f20_723d',
  '张爽在刘备称帝前任劝学从事。他与诸葛亮等在劝进奏文中署名，参与建议刘备即皇帝位。',
  '史料依据为《三国志》卷三十二，蜀书二　先主传第二。本传保存奏文署名，其他任官与生卒未详。',
  '张爽是刘备部属。曹丕称帝后，张爽与尹默、谯周都以劝学从事的身份，与张裔、黄权等联名上书，援引谶纬和当时所报祥瑞，请刘备即皇帝位。刘备随后在成都武担之南称帝。',
  '《先主传》保存这份劝进奏文及署名。字号、籍贯、生卒及其他官职缺载。游戏取 221 年春在成都登场。'),
 ('ctk_5f20_7edf',
  '张统是张辽之孙。父亲张虎去世后，他承袭晋阳侯爵位。其个人功业见载甚少。',
  '史料依据为《三国志》卷十七，魏书十七　张乐于张徐传第十七。承袭次序见《张辽传》；旧160年为占位，更新为代际近似。',
  '张统是张虎之子、张辽之孙。张辽受曹丕封为晋阳侯，死后由张虎继承。张虎任偏将军，去世后张统继承家爵。',
  '《张辽传》只记张统承袭爵位，未载承袭年月、官职和生卒。籍贯栏沿用张氏族籍雁门马邑，225 年生是代际估值，245 年洛阳登场为剧本安排。'),
 ('ctk_5f20_7f09',
  '张缉字敬仲，张既之子，袭封西乡侯。魏时历任县令、郡太守，作为张皇后之父入任光禄大夫。嘉平六年与李丰、夏侯玄同案遇害。',
  '史料依据为《三国志》卷十五，魏书十五　刘司马梁张温贾传第十五。事见张既传裴注及《三少帝纪》；出生年份缺载，采用代际估值。',
  '张缉字敬仲，冯翊高陵人，张既之子，承袭西乡侯。魏明帝时任温令，曾在诸葛亮出兵时上奏献策，受命参征蜀军。后来任尚书郎、中书郎，出为东莞太守。女儿被曹芳立为皇后后，他被征为光禄大夫、位特进。254 年，张缉与中书令李丰等谋以夏侯玄代司马师为大将军，事泄后被赐死狱中。',
  '生年缺载，205 年为代际估值。游戏以河内代表温县，228 年正月为剧本排期。《齐王纪》载其女 252 年二月立后，张缉受召的确月缺载。曹芳张皇后有别于蜀汉同姓皇后。'),
 ('ctk_5f20_82f1',
  '张英是扬州牧刘繇部将，曾与樊能驻守江边，拒吴景、孙贲。孙策渡江攻刘繇时，张英的防线先后被突破。',
  '史料依据为《三国志》卷四十九，吴书四　刘繇太史慈士燮传第四。攻横江、当利口另见《孙策传》；确切生死缺载。',
  '张英是刘繇部将。刘繇赴曲阿任扬州刺史后，命张英屯驻当利口，又派樊能、于麋驻守横江津，以抵御袁术。袁术派吴景、孙贲领军进攻，久攻未下。195 年，孙策渡江击败张英、樊能等，刘繇退往丹徒。',
  '字号、籍贯、生卒及败后去向缺载。陈武刺死张英见《三国演义》第十五回。游戏按刘繇赴曲阿阶段取 194 年初登场，以建业代表当利口附近驻地。'),
 ('ctk_5f20_8302',
  '张茂字彦林，魏明帝朝曾任太子舍人。他上书反对大兴宫室，论述征役过重、将士婚配变动等问题，并以汉武帝旧事进谏。',
  '史料依据为《三国志》卷三，魏书三　明帝纪第三。旧记录写现代地名，原文作谯国；160年为游戏估值。',
  '张茂字彦林，沛人，曹魏太子舍人。《魏略》记青龙三年魏明帝营建洛阳宫，又下令把已嫁给吏民的士女收回，改配士卒。张茂上书，指出这会拆散已经成家的夫妻，使百姓倾家赎妻。他也批评宫室玩饰和赏赐耗费国用。魏明帝将奏事交给散骑处理。',
  '事见《明帝纪》裴注引《魏略》，文末明记沛人。上书自称五十岁，游戏据 235 年按虚岁推为约 186 年生，卒年缺载。登场年份取进谏年，确月缺载，游戏取年初洛阳。'),
 ('ctk_5f20_864e',
  '张虎是张辽之子，张辽去世后继承晋阳侯爵，官至偏将军。其子张统又承张虎之爵。',
  '史料依据为《三国志》卷十七，魏书十七　张乐于张徐传第十七。演义所载与诸葛亮交兵不能据为履历，出生采用代际估值。',
  '张虎是张辽之子。曹丕封张辽为晋阳侯，张辽去世后，张虎继承侯爵。张虎任偏将军，去世后由儿子张统袭爵。',
  '字号、生卒年月及偏将军任年缺载。籍贯栏沿用张氏族籍雁门马邑，200 年生为代际估值。游戏在张辽卒年的岁末将他安排在洛阳。刘表招降的江夏张虎另有其人。'),
 ('ctk_5f20_95ff',
  '张闿是陶谦部下都尉。《三国志》裴注引《吴书》称，他在奉命护送曹嵩时杀人劫财，逃往淮南。《后汉书》另记袁术遣张闿杀陈王刘宠。',
  '史料依据为《三国志》卷一，魏书一　武帝纪第一。曹嵩遇害经过诸书记法不同；旧籍贯缺乏直接史证。',
  '《武帝纪》裴注引韦曜《吴书》称，陶谦遣都尉张闿护送曹嵩，张闿在泰山华、费之间杀曹嵩夺财，逃往淮南。同一裴注所引《世语》另称陶谦密遣骑兵追杀曹嵩一家。《后汉书》载袁术因求粮被拒，派人杀陈王刘宠和国相骆俊。注文引谢承《后汉书》，载袁术部将张闿假称私行到陈国，设法杀害骆俊。',
  '张闿参与前后两事分别见韦曜《吴书》和谢承《后汉书》。后者指名张闿杀骆俊，正文以袁术所遣之人概称刘宠和骆俊遇害。字号、籍贯和生卒缺载。游戏约取 193 年随陶谦在彭城登场，194 年在寿春以在野表示逃亡，197 年按袁术部将再登场。'),
 ('ctk_5f20_97f3',
  '张音是东汉末的官员。汉献帝准备传位曹丕时，命兼御史大夫张音持节奉玺绶，宣读禅代文书。',
  '史料依据为《三国志》卷二，魏书二　文帝纪第二。详见《文帝纪》及裴注所引禅代文献，生卒未详。',
  '张音是东汉末年官员。220 年冬十月，汉献帝将禅位之事告于高庙，命张音持节奉册、玺绶给魏王曹丕。《文帝纪》称张音兼御史大夫，《献帝纪》注文引《献帝春秋》称他为太常。曹丕其后在繁阳登坛即位。',
  '字号、籍贯、生卒和入魏后的官历缺载。游戏取禅位当月，以许昌代表汉廷任所，以在野表示此时的汉廷使者。')
)
UPDATE officers AS officer
SET biography = CASE WHEN officer.biography = profiles.old_biography THEN profiles.biography ELSE officer.biography END,
    notes = CASE WHEN officer.notes = profiles.old_notes THEN profiles.notes ELSE officer.notes END
FROM profiles
WHERE officer.id = profiles.id
  AND (officer.biography = profiles.old_biography OR officer.notes = profiles.old_notes);

-- Replace inherited age placeholders only when both age fields have their stock values.
UPDATE officers
SET birth_year = NULL, birth_year_estimated = 0
WHERE id IN (
    'ctk_5f20_4e16_5e73', 'ctk_5f20_52cb', 'ctk_5f20_5cfb', 'ctk_5f20_5f53',
    'ctk_5f20_627f_31', 'ctk_5f20_6768', 'ctk_5f20_6a2a', 'ctk_5f20_6b66',
    'ctk_5f20_723d', 'ctk_5f20_82f1', 'ctk_5f20_95ff', 'ctk_5f20_97f3'
) AND (birth_year, birth_year_estimated) = (160, 1);

UPDATE officers
SET birth_year_estimated = 1
WHERE id = 'ctk_5f20_534e' AND (birth_year, birth_year_estimated) = (232, 0);

UPDATE officers
SET birth_year = 186
WHERE id = 'ctk_5f20_8302' AND (birth_year, birth_year_estimated) = (205, 1);

UPDATE officers
SET native_place = CASE
    WHEN id = 'ctk_5f20_8302' THEN '沛'
    WHEN id = 'ctk_5f20_6768' THEN '并州云中郡'
    WHEN id = 'ctk_5f20_627f_31' THEN '河内修武'
END
WHERE (id, native_place) IN (
    ('ctk_5f20_8302', '谯国'),
    ('ctk_5f20_6768', '并州云中郡云中县'),
    ('ctk_5f20_627f_31', '河内脩武')
);

UPDATE officers
SET death_year = 215, death_year_estimated = 1
WHERE id = 'ctk_5f20_627f_31' AND death_year IS NULL AND death_year_estimated = 0;

WITH sources(officer_id, book, page, title, confidence, note) AS (VALUES
 ('ctk_5f20_4e16_5e73', 'sanguozhi', '032.htm', '《三国志》卷三十二，先主传', 'High', '记中山大商张世平、苏双等贩马往来涿郡，赠给刘备财物。'),
 ('ctk_5f20_52cb', 'sanguozhi', '006.htm', '《三国志》卷六，袁术传', 'High', '记袁术移据淮南后，以张勋、桥蕤等为大将军。'),
 ('ctk_5f20_52cb', 'sanguozhi', '007.htm', '《三国志》卷七，吕布传', 'High', '记韩暹、杨奉与吕布合击张勋。'),
 ('ctk_5f20_52cb', 'houhanshu', '075.htm', '《后汉书》卷七十五，袁术传', 'High', '记张勋及桥蕤攻吕布失败，之后守蕲阳时桥蕤被斩而张勋退走。'),
 ('ctk_5f20_52cb', 'sanguozhi', '046.htm', '《三国志》卷四十六，孙策传', 'High', '记袁术死后，张勋等想投孙策，被刘勋截获。'),
 ('ctk_5f20_534e', 'jinshu', '1166.html', '《晋书》卷三十六，张华传', 'High', '记早年入仕、中书令、伐吴筹划、任司空、遇害时年六十九，及《博物志》传世。'),
 ('ctk_5f20_534e', 'jinshu', '1164.html', '《晋书》卷三十四，羊祜传', 'High', '记晋武帝遣张华问羊祜伐吴之策。'),
 ('ctk_5f20_534e', 'jinshu', '1133.html', '《晋书》卷三，武帝纪', 'High', '记太康三年正月，张华任都督幽州诸军事。'),
 ('ctk_5f20_534e', 'jinshu', '1134.html', '《晋书》卷四，惠帝纪', 'High', '记元康元年六月楚王司马玮被杀，永康元年四月司空张华等遇害。'),
 ('ctk_5f20_5cfb', 'sanguozhi', '033.htm', '《三国志》卷三十三，后主传', 'High', '载蜀汉太常张峻与益州别驾汝超奉刘禅命，受邓艾节度。'),
 ('ctk_5f20_5cfb', 'sanguozhi', '004.htm', '《三国志》卷四，陈留王纪', 'High', '载景元四年十一月刘禅降邓艾。'),
 ('ctk_5f20_5f53', 'sanguozhi', '009.htm', '《三国志》卷九，曹爽传', 'High', '载司马懿奏疏所述张当任都监，及张当私出才人、下狱和伏诛。'),
 ('ctk_5f20_5f53', 'sanguozhi', '004.htm', '《三国志》卷四，齐王纪', 'High', '载嘉平元年正月高平陵之变，张当下廷尉狱。'),
 ('ctk_5f20_627f_31', 'sanguozhi', '011.htm', '《三国志》卷十一，张范传附张承', 'High', '记张承任伊阙都尉、避乱扬州、受曹操任用及在长安病卒。'),
 ('ctk_5f20_627f_31', 'sanguozhi', '001.htm', '《三国志》卷一，武帝纪', 'High', '载建安九年曹操定邺、十八年建魏国、二十年西征张鲁。'),
 ('ctk_5f20_6768', 'sanguozhi', '008.htm', '《三国志》卷八，张杨传', 'High', '记张杨在并州任职、据河内、奉迎献帝及被杨丑杀害。'),
 ('ctk_5f20_6768', 'houhanshu', '009.htm', '《后汉书》卷九，献帝纪', 'High', '记建安元年八月张杨任大司马，建安三年十一月遇害。'),
 ('ctk_5f20_6768', 'sanguozhi', '001.htm', '《三国志》卷一，武帝纪', 'High', '在建安四年二月段记杨丑杀张杨、眭固复杀杨丑。'),
 ('ctk_5f20_6768', 'sanguozhi', '014.htm', '《三国志》卷十四，董昭传', 'High', '在建安三年段记张杨为杨丑所杀。'),
 ('ctk_5f20_6a2a', 'sanguozhi', '036.htm', '《三国志》卷三十六，马超传', 'Medium', '裴注引《典略》列张横为建安十六年关中十部之一。'),
 ('ctk_5f20_6a2a', 'sanguozhi', '001.htm', '《三国志》卷一，武帝纪', 'High', '记曹操征关中、马超等结兵和渭南获胜。'),
 ('ctk_5f20_6b66', 'sanguoyanyi', '410.html', '《三国演义》第三十四回', 'Low', '小说记张武与陈孙在江夏再叛刘表，赵云刺落张武、夺得的卢。'),
 ('ctk_5f20_723d', 'sanguozhi', '032.htm', '《三国志》卷三十二，先主传', 'High', '存刘备称帝前的劝进奏文，张爽以劝学从事署名。'),
 ('ctk_5f20_7edf', 'sanguozhi', '017.htm', '《三国志》卷十七，张辽传', 'High', '记张统是张虎之子，父卒后继承爵位。'),
 ('ctk_5f20_7f09', 'sanguozhi', '015.htm', '《三国志》卷十五，张既传附张缉', 'High', '载张缉承爵、任东莞太守和光禄大夫，裴注引《魏略》补官历、其字及狱中结局。'),
 ('ctk_5f20_7f09', 'sanguozhi', '009.htm', '《三国志》卷九，夏侯玄传', 'High', '载张缉参与李丰之谋，事发在嘉平六年二月。'),
 ('ctk_5f20_7f09', 'sanguozhi', '004.htm', '《三国志》卷四，齐王纪', 'High', '载嘉平四年立张皇后，嘉平六年二月张缉等被诛。'),
 ('ctk_5f20_82f1', 'sanguozhi', '049.htm', '《三国志》卷四十九，刘繇传', 'High', '载刘繇遣张英等屯江边，抵御袁术，后为孙策所破。'),
 ('ctk_5f20_82f1', 'sanguozhi', '046.htm', '《三国志》卷四十六，孙策传', 'High', '载张英屯当利口，裴注引《江表传》系孙策渡江破牛渚于兴平二年。'),
 ('ctk_5f20_8302', 'sanguozhi', '003.htm', '《三国志》卷三，明帝纪', 'Medium', '裴注引《魏略》，载青龙三年太子舍人张茂谏疏，自述五十岁，注文作沛人。'),
 ('ctk_5f20_864e', 'sanguozhi', '017.htm', '《三国志》卷十七，张辽传', 'High', '记张虎袭张辽爵，任偏将军，死后子张统嗣。'),
 ('ctk_5f20_95ff', 'sanguozhi', '001.htm', '《三国志》卷一，武帝纪', 'Medium', '裴注引《吴书》记张闿杀曹嵩后奔淮南，所引《世语》记法不同。'),
 ('ctk_5f20_95ff', 'houhanshu', '050.htm', '《后汉书》卷五十，陈愍王刘宠传', 'Medium', '正文载袁术派人杀刘宠、骆俊，注文引谢承书记张闿如何杀骆俊。'),
 ('ctk_5f20_95ff', 'houhanshu', '009.htm', '《后汉书》卷九，献帝纪', 'High', '系袁术杀陈王刘宠于建安二年。'),
 ('ctk_5f20_97f3', 'sanguozhi', '002.htm', '《三国志》卷二，文帝纪', 'High', '称张音兼御史大夫，载其奉玺绶向魏王曹丕行禅让礼。'),
 ('ctk_5f20_97f3', 'houhanshu', '009.htm', '《后汉书》卷九，献帝纪', 'High', '载冬十月献帝逊位，注文引《献帝春秋》称张音为太常。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_114', title,
       'https://github.com/Ancient-China-Books/' || book || '/blob/' ||
       CASE book
           WHEN 'houhanshu' THEN '6c40e804141fa7cbe686629373fe1cd9b3ad9b78'
           WHEN 'jinshu' THEN '7ab60ece69db62d9bc40a62918f93e14432e96a3'
           WHEN 'sanguoyanyi' THEN '761813427eb5685c395804493f9fbd7ad8dc7d8d'
           ELSE '10a0b1ab3019d8821262f7402366d14fb4aaa102'
       END || '/OEBPS/Text/' || page, confidence, note
FROM sources WHERE TRUE
ON CONFLICT DO NOTHING;

WITH entries(officer_id, old_year, year, month, faction_id, city_id, notes) AS (VALUES
 ('ctk_5f20_4e16_5e73', 190, 184, 1, 'wild', 'zhuo', '《先主传》记张世平在刘备讨黄巾前资助其募众，游戏取 184 年初涿县。'),
 ('ctk_5f20_52cb', 190, 193, 1, 'yuan_shu', 'shouchun', '《袁术传》记袁术入淮南后，以张勋为大将军。游戏取 193 年初寿春。'),
 ('ctk_5f20_534e', 250, 250, 1, 'cao_cao', 'luoyang', '《晋书》本传记张华由郡守举荐出仕。游戏约取 250 年，以洛阳为曹魏任所。'),
 ('ctk_5f20_5cfb', 190, 263, 10, 'liu_bei', 'chengdu', '《后主传》载张峻于蜀亡交接中已任太常，游戏取 263 年十月在成都登场。'),
 ('ctk_5f20_5f53', 190, 239, 1, 'cao_cao', 'luoyang', '《曹爽传》载张当为曹爽所任都监，游戏从曹爽辅政开始安排登场。'),
 ('ctk_5f20_627f_31', 190, 188, 1, 'han_court', 'luoyang', '《张范传》记张承在董卓作乱前任伊阙都尉。游戏约取 188 年，以洛阳代表伊阙。'),
 ('ctk_5f20_6768', 190, 189, 1, 'han_court', 'shangdang', '《张杨传》记何进派张杨回并州募兵并留上党。游戏取 189 年，以便在讨董开局登场。'),
 ('ctk_5f20_6a2a', 190, 211, 3, 'ma_teng', 'wuwei', '建安十六年三月曹操遣钟繇讨张鲁后，关中诸将结兵。游戏以武威代表关西驻地。'),
 ('ctk_5f20_6b66', 190, 205, 1, 'wild', 'jiangxia', '《三国演义》第三十四回记张武、陈孙起兵，游戏约取 205 年初江夏登场。'),
 ('ctk_5f20_723d', 190, 221, 3, 'liu_bei', 'chengdu', '《先主传》存劝学从事张爽署名的劝进文。游戏取 221 年春在成都登场。'),
 ('ctk_5f20_7edf', 245, 245, 1, 'cao_cao', 'luoyang', '《张辽传》记张统袭其父张虎之爵。承袭年月缺载，游戏约取 245 年初洛阳。'),
 ('ctk_5f20_7f09', 228, 228, 1, 'cao_cao', 'henei', '裴注引《魏略》记张缉太和中为温令，游戏取 228 年，以河内代表温县。'),
 ('ctk_5f20_82f1', 190, 194, 1, 'han_court', 'jianye', '《孙策传》载刘繇遣张英屯当利口。游戏随刘繇剧本排期，于 194 年初以建业代表沿江驻地。'),
 ('ctk_5f20_8302', 233, 235, 1, 'cao_cao', 'luoyang', '裴注引《魏略》载青龙三年太子舍人张茂上书劝谏，游戏取该年初洛阳登场。'),
 ('ctk_5f20_864e', 222, 222, 12, 'cao_cao', 'luoyang', '《张辽传》载张辽卒后张虎嗣爵。游戏随张辽卒年排在 222 年岁末，以洛阳代表魏廷。'),
 ('ctk_5f20_95ff', 190, 193, 1, 'tao_qian', 'pengcheng', '裴注引《吴书》称张闿为陶谦都尉，游戏约取 193 年初在彭城登场。'),
 ('ctk_5f20_97f3', 190, 220, 10, 'wild', 'xuchang', '《献帝纪》载延康元年十月献帝逊位，特使张音奉册玺。许昌代表当时汉廷任所。')
)
UPDATE officer_life_events AS event
SET event_year = entries.year, event_month = entries.month, notes = entries.notes,
    faction_id = entries.faction_id, city_id = entries.city_id
FROM entries
WHERE event.id = 'ctk_start_' || entries.officer_id
  AND (event.officer_id, event.event_year, event.event_month, event.event_kind, event.loyalty) =
      (entries.officer_id, entries.old_year, 1, 'Appear', 76)
  AND event.faction_id IS NULL AND event.city_id IS NULL AND event.requires_defeated_faction_id IS NULL
  AND event.notes = CASE WHEN entries.old_year IN (222, 228, 233, 245)
      THEN '人物校订024：按史载活动时期或家族代际设定玩法登场年。'
      ELSE 'Characters_of_the_Three_Kingdoms 导入人物初始登场事件' END;

WITH departures(officer_id, year, month, notes) AS (VALUES
 ('ctk_5f20_534e', 300, 4, '《惠帝纪》载永康元年四月，司空张华在赵王司马伦等发动的政变中遇害。'),
 ('ctk_5f20_5f53', 249, 1, '《齐王纪》载嘉平元年正月张当下狱，《曹爽传》载其与曹爽等被诛。'),
 ('ctk_5f20_6768', 198, 11, '《献帝纪》系大司马张杨遇害于建安三年十一月，《武帝纪》则记在四年段。'),
 ('ctk_5f20_7f09', 254, 2, '《齐王纪》《夏侯玄传》记张缉案在嘉平六年二月。')
)
UPDATE officer_life_events AS event
SET event_month = departures.month, notes = departures.notes
FROM departures
WHERE event.id = 'chronology_016_death_' || departures.officer_id
  AND (event.officer_id, event.event_year, event.event_month, event.event_kind, event.notes) =
      (departures.officer_id, departures.year, 12, 'Die',
       '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。')
  AND event.faction_id IS NULL AND event.city_id IS NULL AND event.loyalty IS NULL
  AND event.requires_defeated_faction_id IS NULL;

WITH stages(id, officer_id, start_year, start_city, year, month, kind, faction_id, city_id, notes) AS (VALUES
 ('review_114_zhang_xun_captured', 'ctk_5f20_52cb', 193, 'shouchun', 199, 12, 'BecomeUnavailable', 'yuan_shu', NULL,
  '《孙策传》记袁术死后张勋等为刘勋截获，游戏约取 199 年末。'),
 ('review_114_zhang_hua_youzhou', 'ctk_5f20_534e', 250, 'luoyang', 282, 1, 'MoveToCity', 'cao_cao', 'ji',
  '《武帝纪》记太康三年正月张华都督幽州诸军事，游戏以蓟代表幽州驻地。'),
 ('review_114_zhang_hua_court', 'ctk_5f20_534e', 250, 'luoyang', 291, 6, 'MoveToCity', 'cao_cao', 'luoyang',
  '张华此前已经回京，291 年六月参与平定楚王司马玮之变，随后出任中书监。游戏以这一任命阶段安排回洛阳。'),
 ('review_114_zhang_cheng_refuge', 'ctk_5f20_627f_31', 188, 'luoyang', 190, 2, 'ServeFaction', 'wild', 'lujiang',
  '《张范传》载董卓掌权后张承解印，与兄长避乱扬州。游戏约取 190 年二月，以庐江代表扬州避地。'),
 ('review_114_zhang_cheng_cao', 'ctk_5f20_627f_31', 188, 'luoyang', 205, 1, 'ServeFaction', 'cao_cao', 'ye',
  '曹操平定冀州后征张范，张范遣张承先赴，曹操任张承为谏议大夫。游戏约取 205 年初邺城。'),
 ('review_114_zhang_cheng_zhao', 'ctk_5f20_627f_31', 188, 'luoyang', 213, 7, 'MoveToCity', 'cao_cao', 'zhongshan',
  '魏国初建后张承领赵郡太守。游戏以中山代表赵郡，取 213 年七月。'),
 ('review_114_zhang_cheng_changan', 'ctk_5f20_627f_31', 188, 'luoyang', 215, 3, 'MoveToCity', 'cao_cao', 'changan',
  '《张范传》载张承在曹操西征时应召赴长安。游戏参照 215 年春出兵张鲁。'),
 ('review_114_zhang_yang_henei', 'ctk_5f20_6768', 189, 'shangdang', 192, 1, 'ServeFaction', 'wild', 'henei',
  '《张杨传》载董卓任张杨为河内太守，游戏约取 192 年初，以在野表示自领部众。'),
 ('review_114_zhang_wu_departure', 'ctk_5f20_6b66', 205, 'jiangxia', 205, 12, 'BecomeUnavailable', 'wild', NULL,
  '《三国演义》第三十四回载赵云在江夏刺落张武。小说未载确月，游戏取 205 年岁末离场。'),
 ('review_114_zhang_ji_court', 'ctk_5f20_7f09', 228, 'henei', 252, 2, 'MoveToCity', 'cao_cao', 'luoyang',
  '《张既传》记张缉在女儿立后后入朝。《齐王纪》载曹芳于嘉平四年二月立张皇后，游戏同月登记。'),
 ('review_114_zhang_kai_refuge', 'ctk_5f20_95ff', 193, 'pengcheng', 194, 1, 'ServeFaction', 'wild', 'shouchun',
  '裴注引《吴书》记张闿从泰山逃往淮南，游戏约取 194 年初，以寿春代表去向。'),
 ('review_114_zhang_kai_yuan', 'ctk_5f20_95ff', 193, 'pengcheng', 197, 1, 'ServeFaction', 'yuan_shu', 'shouchun',
  '《后汉书》注文引谢承书记张闿为袁术部将。《献帝纪》系刘宠遇害于 197 年，年初为游戏排期。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, notes)
SELECT stages.id, stages.officer_id, stages.year, stages.month, stages.kind, stages.faction_id, stages.city_id, stages.notes
FROM stages
JOIN officer_life_events AS start ON
    (start.id, start.officer_id, start.event_year, start.event_kind, start.city_id) =
    ('ctk_start_' || stages.officer_id, stages.officer_id, stages.start_year, 'Appear', stages.start_city)
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE (existing.officer_id, existing.event_year, existing.event_month, existing.event_kind) =
          (stages.officer_id, stages.year, stages.month, stages.kind)
)
ON CONFLICT DO NOTHING;

INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, notes)
SELECT 'review_114_zhang_cheng_death', officer.id, 215, 12, 'Die',
       '《张范传》载张承赴长安后病卒。游戏参照曹操西征排为 215 年岁末。'
FROM officers AS officer
WHERE officer.id = 'ctk_5f20_627f_31'
  AND (officer.death_year, officer.death_year_estimated) = (215, 1)
  AND NOT EXISTS (
      SELECT 1 FROM officer_life_events WHERE officer_id = officer.id AND event_kind = 'Die'
  )
ON CONFLICT DO NOTHING;

WITH family(child, parent, child_note, parent_note, note) AS (VALUES
 ('ctk_5f20_7edf', 'ctk_5f20_864e', '父子/父女: 张辽之子', '亲子: 亲子',
  '《张辽传》载张虎去世后，子张统袭爵。'),
 ('ctk_5f20_864e', 'zhang_liao', '父子/父女: 曹魏名将，五子良将之首', '亲子: 在张辽死后嗣继其爵位，后来任至偏将军。',
  '《张辽传》载张辽去世后，子张虎袭爵。'),
 ('ctk_5f20_7f09', 'ctk_5f20_65e2', '父子/父女: 曹魏凉州刺史', '亲子: 继承西乡侯爵位。曹魏官员，官至光禄大夫，位特进。被司马师赐死狱中。',
  '《张既传》载张既去世后，子张缉袭爵。')
)
UPDATE officer_relationships AS relationship
SET confidence = 'High', notes = family.note, source = 'service_chronology_114'
FROM family
WHERE (relationship.relationship_kind, relationship.confidence, relationship.source) =
      ('ParentChild', 'Medium', 'characters_of_the_three_kingdoms')
  AND (relationship.source_officer_id, relationship.target_officer_id, relationship.notes) IN (
      (family.child, family.parent, family.child_note),
      (family.parent, family.child, family.parent_note)
  );

INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
VALUES
 ('ctk_5f20_52cb', 'yuan_shu', 'RulerSubject', 'High', '袁术任张勋为大将军，曾命其出兵攻吕布。', 'service_chronology_114'),
 ('ctk_5f20_534e', 'sima_yan', 'RulerSubject', 'High', '晋武帝任张华为度支尚书，参与制定伐吴之策。', 'service_chronology_114'),
 ('ctk_5f20_5cfb', 'liu_shan', 'RulerSubject', 'High', '刘禅命时任太常的张峻赴邓艾军中听候节度。', 'service_chronology_114'),
 ('ctk_5f20_5f53', 'cao_shuang', 'RulerSubject', 'High', '《曹爽传》所录司马懿奏疏称，曹爽命张当为都监。', 'service_chronology_114'),
 ('ctk_5f20_627f_31', 'cao_cao', 'RulerSubject', 'High', '曹操表张承为谏议大夫，西征时又召他参军事。', 'service_chronology_114'),
 ('ctk_5f20_6768', 'han_xian_di', 'RulerSubject', 'High', '张杨迎奉献帝还洛阳，受任大司马。', 'service_chronology_114'),
 ('ctk_5f20_6b66', 'zhao_yun', 'Enemy', 'Low', '《三国演义》第三十四回记赵云击败张武并夺取其马。', 'service_chronology_114'),
 ('zhao_yun', 'ctk_5f20_6b66', 'Enemy', 'Low', '《三国演义》第三十四回记赵云击败张武并夺取其马。', 'service_chronology_114'),
 ('ctk_5f20_723d', 'liu_bei', 'RulerSubject', 'High', '张爽以劝学从事参与具名劝刘备即帝位。', 'service_chronology_114'),
 ('ctk_5f20_7f09', 'cao_fang', 'RulerSubject', 'High', '曹芳立张缉之女为后，征张缉为光禄大夫。', 'service_chronology_114'),
 ('ctk_5f20_8302', 'cao_rui', 'RulerSubject', 'High', '太子舍人张茂曾就营建宫室及士女婚配事向魏明帝上书。', 'service_chronology_114'),
 ('ctk_5f20_95ff', 'tao_qian', 'RulerSubject', 'Medium', '裴注引《吴书》称陶谦遣都尉张闿护送曹嵩。', 'service_chronology_114'),
 ('ctk_5f20_95ff', 'yuan_shu', 'RulerSubject', 'Medium', '《后汉书》注文引谢承书记袁术派部将张闿赴陈。', 'service_chronology_114'),
 ('ctk_5f20_97f3', 'han_xian_di', 'RulerSubject', 'High', '《文帝纪》载献帝遣张音持节奉册、玺绶。', 'service_chronology_114')
ON CONFLICT DO NOTHING;
