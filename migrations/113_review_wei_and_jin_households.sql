WITH profiles(id, old_biography, old_notes, biography, notes) AS (VALUES
 ('bai_lingyun',
  '柏灵筠是电视剧《大军师司马懿之军师联盟》系列创作的人物。故事中，她由曹氏一方安排进入司马家，随后卷入司马氏的家庭与政治纷争。',
  '创作依据为电视剧《大军师司马懿之军师联盟》。创作角色，生卒与籍贯无史料。',
  '柏灵筠是电视剧《大军师司马懿之军师联盟》中的原创人物。剧中曹丕将她送入司马家，原意是借她探知司马懿的动向。她在交往中逐渐取得司马懿的信任，并在张春华、司马懿及曹魏宫廷之间周旋。',
  '此人生平取自电视剧，籍贯、生卒与具体入府月份均为虚构人物的留白。游戏以曹丕称帝后的 221 年在洛阳登场，作为影视情节的排期。'),
 ('cao_xi',
  '曹羲是曹真之子、曹爽之弟。曹爽辅政时，他任中领军，居于禁军要职。高平陵之变时同曹爽交出兵权，随后一并遇害。',
  '史料依据为《三国志》卷九，魏书九　诸夏侯曹传第九。曹羲与曹爽、曹训的身份见《曹爽传》。',
  '曹羲是曹真之子、曹爽之弟。曹真去世后，魏明帝追念其功，将曹羲等五子封为列侯。曹芳即位后，曹羲任中领军，掌宫廷禁兵。裴注引《魏书》记曹爽请曹羲代拟奏表，请升司马懿为太傅、大司马。249 年正月，司马懿在高平陵之变中解除曹羲兵权，曹羲随后与曹爽、曹训等一并被诛。',
  '生年、字及任中领军的确切月份缺载。游戏以曹真去世的 231 年三月在洛阳登场，列侯封授月份随父卒月排定。卒月据《齐王芳纪》。'),
 ('cao_xun',
  '曹训是曹真之子、曹爽之弟。曹爽辅政时任武卫将军，掌宿卫之一部。高平陵之变后与曹爽、曹羲一同遇害。',
  '史料依据为《三国志》卷九，魏书九　诸夏侯曹传第九。武卫将军官职见《曹爽传》。',
  '曹训是曹真之子、曹爽之弟。魏明帝在曹真死后封曹训等五子为列侯。曹爽辅政时，曹训任武卫将军，掌禁卫。他与任中领军的兄长曹羲同在洛阳典兵。249 年正月，司马懿借曹芳出城谒高平陵之机罢免曹训，令他以侯爵归家。曹训随后与曹爽、曹羲等一并被诛。',
  '生年、字及任武卫将军的确切月份缺载。游戏从曹真去世的 231 年三月安排在洛阳登场，列侯封授月份随父卒月排定。卒月据《齐王芳纪》。'),
 ('cao_yu',
  '曹宇字彭祖，是曹操与环夫人之子。明帝末年一度拜大将军，很快被免，回到燕国。其子曹奂后来继承魏帝位，曹宇依然以燕王身份在国。',
  '史料依据为《三国志》卷二十，魏书二十　武文世王公传第二十。《魏世谱》所载卒年见《邓王宇传》裴注。',
  '曹宇字彭祖，是曹操与环夫人之子。211 年封都乡侯，后改封鲁阳侯、下邳王、单父王，232 年改封燕王。魏明帝少时曾与他同住，始终厚待他。景初二年岁末，明帝病重，拜曹宇为大将军，托付后事。曹宇坚辞，任职四日便被免去，次年夏回邺。其子曹奂最终继承魏帝位。曹宇上表称臣时，朝廷曾为父子与君臣礼次专议仪制。',
  '生年缺载，游戏于初封都乡侯的 211 年以邺登场，十二月为排期。以陈城近似鲁阳至单父诸封地，以蓟城近似燕国。游戏维持资料原列的 278 年卒，本传未载卒月。'),
 ('deng_zhong',
  '邓忠是邓艾之子。邓艾灭蜀时，他与师纂等攻绵竹，一度受挫，重整后击破诸葛瞻军。邓艾被押送途中遇害，邓忠同时被杀。',
  '史料依据为《三国志》卷二十八，魏书二十八　王毋丘诸葛邓钟传第二十八。确切生年无载。',
  '邓忠是邓艾之子，魏封惠唐亭侯。263 年冬随父入蜀，邓艾令他攻绵竹守军右翼，司马师纂攻左翼。两军初战不利，撤回后奉命再攻，击败诸葛瞻等，邓艾随即进逼成都。次年邓艾被拘押，钟会事败后，田续奉卫瓘命在绵竹西追杀邓艾，邓忠同时遇害。',
  '生年、籍贯和最早任事年月缺载。游戏取 263 年十月随邓艾伐蜀登场，以 陇西 代表陇右军的出发地，以成都代表入蜀后的军中驻地。卒月据《陈留王纪》。'),
 ('empress_cao_jie',
  '曹节是曹操之女，入汉献帝宫为贵人，伏皇后死后立为皇后。曹丕受禅时，她曾拒交玺绶，随后随刘协居山阳，去世后以汉礼合葬。',
  '史料依据为《后汉书》卷十下，皇后纪第十下。本传记景元元年卒。',
  '曹节是曹操之女。213 年，与姊妹曹宪、曹华一同被送入汉献帝后宫。次年三人同拜贵人，215 年正月她继伏氏为皇后。曹丕代汉时，曹节数次拒交玺绶，最后当面责斥魏使，把玉玺掷到栏杆下。汉献帝退居山阳后，她称山阳公夫人。260 年六月去世，追谥献穆皇后，依汉礼合葬禅陵。',
  '生年与入宫月份缺载，游戏取 213 年岁末在许昌登场，220 年岁末以河内城代表山阳公的封地。所据《后汉书》底本作景初元年，与文中四十一年抵牾，卒年与卒月采用《陈留王纪》的景元元年六月。'),
 ('empress_guo_cao_rui',
  '郭氏出身西平。魏明帝即位后纳她入宫，临终前立为皇后。曹芳继立后尊她为皇太后，魏末多次以太后诏命处理废立。',
  '史料依据为《三国志》卷五，魏书五　后妃传第五。本传称明元郭皇后，未载其名。',
  '明元郭皇后出自西平大族。黄初年间，西平叛乱，她被没入宫廷。曹叡即位后拜为夫人，病重时立她为皇后。曹芳继位后尊她为皇太后，居永宁宫。此后魏廷在废立等大事上先向她禀告，高平陵之变也以永宁宫敕令行事。毌丘俭、钟会起兵时，均借太后诏命为名。她卒于景元四年岁末，葬在高平陵西。',
  '姓名与生年缺载，入宫确切年月也未详。游戏取曹叡即位的 226 年五月在洛阳登场。景元四年十二月在公历已入 264 年，游戏按公历年份记为 264 年初。'),
 ('empress_guo_nuwang',
  '郭氏是安平广宗人，早年家道失散，后入曹丕府。曹丕称帝后立她为皇后，曹叡即位后尊她为皇太后。',
  '史料依据为《三国志》卷五，魏书五　后妃传第五。本传记其父以女中王称许，遂以女王为字。生年据史载年龄推算。',
  '郭氏是安平广宗人，字女王。幼失父母，乱中流离，曾入铜鞮侯家。曹操为魏公时，她进入曹丕内廷。《三国志》记她常向曹丕进言，并参与曹魏嗣位谋议。222 年曹丕立她为皇后。她禁止亲族仗势强婚，也劝阻亲戚厚葬。曹叡即位后尊她为皇太后。235 年正月，她在许昌去世，葬于首阳陵西。',
  '个人名无载，女王为字，游戏沿用郭女王的显示名。184 年三月生见裴注引《魏书》，可据纪年。游戏约取 213 年末入曹丕内廷，以邺代表魏公府，225 年后以许昌代表《郭皇后传》中的活动。裴注对死因有异说。'),
 ('empress_mao_cao_rui',
  '毛氏是河内人，曹叡为平原王时入邸，即位后立为皇后。她后来失宠，因得知宫中游宴而询问曹叡，事后被赐死，谥明悼皇后。',
  '史料依据为《三国志》卷五，魏书五　后妃传第五。本传记青龙、景初之际宫中经过，景初元年遇害。',
  '毛皇后是河内人，父名毛嘉。黄初年间，她应选入曹叡内廷，平原王曹叡常与她同乘车辇。曹叡即位后，她先为贵嫔，227 年十一月被立为皇后。曹叡后来宠爱郭氏。237 年，毛后得知皇帝曾在后园设宴，次日问起。曹叡怀疑有人泄密，处死十余名近侍，随后赐死毛后，以明悼皇后谥号葬于愍陵。',
  '私人名与生年缺载，入曹叡内廷的确月缺载，游戏由受册为贵嫔的 226 年五月安排在洛阳登场。立后月和卒月据《明帝纪》。'),
 ('empress_yang_yan',
  '杨艳字琼芝，弘农华阴人，是司马炎的第一位皇后，生司马衷等子女。她在世时忧虑太子地位，临终前请求以堂妹杨芷继居后位。',
  '史料依据为《晋书》卷三十一，列传第一。生年据本传年龄推算。',
  '杨艳字琼芝，弘农华阴人。幼年丧母，由舅家哺育，后来随继母段氏生活。她少习书写与女工，司马昭为世子司马炎娶她。司马炎代魏后立她为后，她生司马轨、司马衷、司马柬及三位公主。她主张由嫡长子司马衷继位，并支持贾充之女成为太子妃。病重时，她请求让堂妹杨芷入宫。274 年七月，杨艳去世，葬于峻阳陵。',
  '238 年由《晋书》所记泰始十年卒、年三十七折算。婚期缺载，继续以 256 年作为游戏登场年份，改驻洛阳。魏晋政权更替在此沿用同一势力席位。'),
 ('empress_yang_zhi',
  '杨芷字季兰，弘农华阴人，杨骏之女。杨艳死后，她继为晋武帝皇后。惠帝即位后尊为皇太后，贾后诛杨骏后废黜杨芷，杨芷死于幽禁。',
  '史料依据为《晋书》卷三十一，列传第一。本传记元康二年卒，生年据年龄推算。',
  '杨芷字季兰，小字男胤，弘农华阴人，是杨骏之女、杨艳的堂妹。276 年十月立为晋武帝皇后，所生渤海王早夭。她曾劝司马炎保留太子妃贾氏的位号。晋惠帝即位后尊她为皇太后。291 年贾后诛杨骏，杨芷因向城外呼援被废，移禁金墉城，母亲庞氏亦被杀。292 年二月，杨芷在幽禁中被断绝饮食而死，后来获恢复尊号。',
  '259 年由元康二年卒、年三十四折算。以立皇后的 276 年十月在洛阳登场，卒月据《惠帝纪》。魏晋政权更替在此沿用同一势力席位。'),
 ('lady_bian',
  '卞氏是琅邪开阳人，早年入曹操家，生曹丕、曹彰、曹植、曹熊。丁夫人离开后，她主持家事，曹操为魏王时立为王后，后来尊为皇太后、太皇太后。',
  '史料依据为《三国志》卷五，魏书五　后妃传第五。本传称武宣卞皇后，个人名未载。',
  '卞氏籍贯琅邪开阳，裴注引《魏书》记她生于齐郡白亭。二十岁在谯入曹操家，随曹操赴洛阳。董卓执政时曹操离京，袁术传他已死，她劝随从留下等待消息。曹操与丁夫人分开后，她继为正室，并抚养曹家早年丧母的子女。她所生四子为曹丕、曹彰、曹植、曹熊。219 年封魏王后，后先后尊为皇太后、太皇太后，230 年六月去世，与曹操合葬高陵。',
  '本名缺载。裴注引《魏书》载延熹三年十二月生，依公历年份记作 161 年。190 年取洛阳代表董卓时期的活动，196 年岁末赴许昌作为随曹氏迁许的剧本排期。'),
 ('lady_ding_cao',
  '丁夫人是曹操早年正妻，抚育早年丧母的曹昂。曹昂死于宛城后，她与曹操失和并归家，曹操亲往挽回也未能复合。',
  '史料依据为《三国志》卷五，魏书五　后妃传第五。详见《卞皇后传》裴注引《魏略》，本名与生卒未详。',
  '丁夫人为曹操早年的正室。曹昂的生母刘氏早逝，丁夫人将曹昂抚养成人。197 年曹昂在宛城随军战死，丁夫人悲悼不已，曹操令她回娘家。曹操后来亲自登门相邀，她继续织布，始终未应，两人遂分开。继室卞氏后来常派人馈赠她。丁夫人去世后，卞氏请准将她安葬在许城南。',
  '生卒、个人名及籍贯缺载。《魏略》记葬许城南，190 年陈留代表曹氏家眷驻地。游戏取 197 年正月以许昌在野表示归家，具体居所无载。'),
 ('lady_du_cao',
  '杜夫人早年嫁秦宜禄。下邳陷落前，关羽向曹操请求娶其妻之事见裴注所引材料。曹操后来纳杜氏，秦朗在曹氏府中长大。',
  '史料依据为《三国志》卷三十六，蜀书六　关张马黄赵传第六。秦朗出身亦见《明帝纪》裴注；无确切生卒。',
  '杜氏曾嫁秦宜禄，生秦朗。198 年吕布困守下邳，派秦宜禄外出求援，杜氏仍留城内。《献帝传》和《蜀记》都记关羽曾向曹操请求娶杜氏，曹操破城后自己纳了她。秦朗随她在曹操府中长大。曹操与杜氏又生下曹林和曹衮，后来两子分别获封沛王、中山王。',
  '姓名、籍贯、生卒均缺载。游戏以 198 年十二月下邳城破后在许昌登场，代表杜氏开始随曹氏家眷生活。'),
 ('lady_hu_fen',
  '胡芳为晋将胡奋之女。司马炎大规模选纳宫人时，她入宫为贵嫔，生武安公主。史书记载她与皇帝应对直率的宫闱轶事。',
  '史料依据为《晋书》卷三十一，列传第一。本传未载确切生卒；入宫年代见《晋书·武帝纪》。',
  '胡芳是西晋将领胡奋之女，家出安定临泾。273 年，司马炎挑选宫人，胡芳被选中，她走下殿后当众哭泣。司马炎遣洛阳令司马肇册拜她为贵嫔。胡芳应对直率，史书载她与司马炎争掷骰子时弄伤皇帝手指，遭讥为将门出身，她以胡家曾东征公孙氏、西御诸葛氏答对。她生武安公主。',
  '胡奋的家世见本传。胡芳的生卒与入宫月份缺载，273 年正月是游戏排期，驻地改为洛阳。魏晋政权更替在此沿用同一势力席位。'),
 ('lady_huan_cao',
  '环夫人是曹操妾室，生曹冲、曹据、曹宇。史书主要在诸子分传中记录她的家属身份，曹宇之子曹奂后来继承魏帝位。',
  '史料依据为《三国志》卷二十，魏书二十　武文世王公传第二十。具体生卒与籍贯缺载。',
  '环夫人是曹操的妾室，生曹冲、曹据、曹宇。《三国志》将她系于三子的家世之下。曹冲早逝，后追封邓哀王。曹据后来封彭城王，曹宇封燕王。曹宇的儿子曹奂于 260 年继位，是她的孙辈。',
  '本名、籍贯、生卒以及入曹氏家门的年月缺载。游戏以曹冲出生的推算年份 196 年为人物登场依据，九月许昌代表曹操迎献帝迁许后的曹氏驻地。'),
 ('lady_liu_cao',
  '刘夫人是曹操早年妾室，生曹昂、曹铄，也生清河长公主。她去世后，曹昂由丁夫人抚养。',
  '史料依据为《三国志》卷二十，魏书二十　武文世王公传第二十。曹昂抚育经过见《卞皇后传》裴注，刘氏姓名与卒年未载。',
  '刘夫人是曹操早期的妾室。《武文世王公传》记她生曹昂、曹铄，裴注引《魏略》另记她生清河长公主。刘夫人早逝，曹昂由曹操正妻丁夫人抚育。曹昂后来随曹操南征，在宛城战死。清河长公主长大后嫁给夏侯楙。',
  '姓名、籍贯及生卒年月缺载。游戏以 190 年初陈留作为曹氏家眷的登场驻地。她去世在曹昂战死前，游戏取 196 年岁末为排期。'),
 ('lady_yin_cao',
  '尹夫人先为何进之子何咸之妻，生何晏。曹操后来纳尹氏，何晏随母在曹氏府中成长。他的外戚家世见《曹爽传》裴注。',
  '史料依据为《三国志》卷五，魏书五　后妃传第五。其子何晏的家世主要见《曹爽传》裴注，生卒缺载。',
  '尹夫人早年为何氏家妇，生何晏。曹操任司空时纳尹氏，何晏随母进曹府，从小在宫府中生活。尹氏与曹操所生的曹矩后来追封范阳闵王。史书记载何晏年少时的处境，也借此保留下尹氏进入曹家的经历。',
  '尹氏的名字、籍贯和生卒均缺载。史称何晏为何进之孙，游戏档案按尹氏的两段家属关系叙述。曹操任司空始于 196 年，游戏约取 200 年初入许昌。'),
 ('lady_zhen',
  '甄夫人是中山无极人，先嫁袁熙。曹操取邺后为曹丕所纳，生曹叡与东乡公主。曹丕称帝后，她留居邺地，黄初二年被遣使赐死。曹叡即位后追尊为文昭皇后。',
  '史料依据为《三国志》卷五，魏书五　后妃传第五。史书未载本名，生年据本传纪年。',
  '甄氏是中山无极人，父甄逸曾任上蔡令。她先嫁袁绍之子袁熙。袁熙出镇幽州时，甄氏留在邺侍奉婆母刘氏。204 年曹操取邺后，曹丕纳她为妻妾，她生曹叡与东乡公主。曹丕称帝后，甄氏留邺，221 年六月被遣使赐死。曹叡即位后追尊她为文昭皇后，并在邺设寝庙。',
  '本传未载本名。裴注引《魏书》记光和五年十二月生，折作公历 183 年。游戏约取 199 年末以邺代表在袁家的居所。赐死依本传，《魏书》称病逝，裴松之认为魏史饰辞。'),
 ('lady_zou',
  '邹氏是《三国演义》中张济的遗孀。小说写曹操在宛城纳邹氏，张绣深以为耻，转而袭击曹军。',
  '演义依据为《三国演义》第十六回　吕奉先射戟辕门　曹孟德败师淯水。《张绣传》裴注提到纳张济妻的异说，但未记邹姓和小说细节。',
  '邹氏是《三国演义》中张济的遗孀。小说写曹操受张绣降后，命侄儿曹安民将她带入营中。张绣得知后，与贾诩商议，夜袭曹营。小说在曹军溃乱后未再交代邹氏的去向。',
  '邹姓、曹安民引见和营中细节来自小说。《张绣传》正文记曹操纳张济妻，未载她的姓氏，裴注另载胡车儿受赏等说。游戏按 197 年正月宛城之变安排为宛城在野。'),
 ('wang_yuanji',
  '王元姬是魏臣王肃之女，嫁司马昭，生司马炎等。史书称她在钟会有功受宠时已提醒司马昭留意。司马炎称帝后，她被尊为皇太后。',
  '史料依据为《晋书》卷三十一，列传第一。本传记泰始四年卒，出生按年龄折算。',
  '王元姬是东海郯人，魏臣王肃之女。《晋书》说她自幼熟悉《诗经》《论语》和丧礼，曾帮助父母处理家事。她长大后嫁司马昭，生司马炎、司马攸等子女。钟会得重用时，她曾劝司马昭谨防钟会因宠生乱。司马炎代魏后尊她为皇太后，居崇化宫。268 年三月去世，与司马昭合葬崇阳陵。',
  '217 年由《晋书》所记泰始四年卒、年五十二折算。婚期缺载，游戏取 235 年初作为在洛阳登场的时间。魏晋政权更替在此沿用同一势力席位。'),
 ('xiahou_hui',
  '夏侯徽字媛容，夏侯尚之女，嫁司马师，生五女。《晋书》称她早年协助司马师筹议，后因夫妻猜忌被毒杀，西晋追尊为景怀皇后。',
  '史料依据为《晋书》卷三十一，列传第一。毒杀原因依《晋书》本传叙述；211年据史载年龄折算。',
  '夏侯徽字媛容，沛国谯人，夏侯尚与德阳乡主曹氏之女。她嫁给司马师，生五女。《晋书》说她常参与司马师行事前的筹划。后来司马师对魏室另有图谋，因她出自曹家而猜忌她。本传记她在青龙二年中毒而死，时年二十四。晋武帝即位之初未加追尊，经羊徽瑜多次请求，266 年追谥为景怀皇后。',
  '211 年据卒年与享年折算。中毒经过采用《晋书》本传说法。婚期与卒月缺载，游戏取 229 年在洛阳登场，234 年岁末录为去世。'),
 ('xun_guan',
  '荀灌是西晋、东晋之际荀崧之女。父亲守宛城时受围，她年方十三，夜间率少数壮士突围求援，成功送出告急文书。',
  '史料依据为《晋书》卷九十六，列传第六十六。出生年据围城年代和本传记载年龄推算。',
  '荀灌是荀崧之女。荀崧镇守宛城时遭杜曾围攻，城中粮尽。荀灌当时十三岁，率数十名勇士夜间越城，且战且行，在鲁阳山避开追兵。她向石览和周访告急。周访派其子周抚率三千人会合石览，围军闻讯撤走。',
  '出自颍川荀氏，出生地点和卒年缺载。303 年由约 315 年遇围、时年十三倒推。游戏以 321 年宛城在野作为成年登场的排期，求援时仍只有十三岁。'),
 ('yang_huiyu',
  '羊徽瑜是羊衜之女、羊祜之姐，嫁司马师。司马炎称帝后尊她为弘训太后，她为司马师此前去世的夫人夏侯徽请求追加尊号。',
  '史料依据为《晋书》卷三十一，列传第一。本传称景献羊皇后，214年据享年折算。',
  '羊徽瑜是泰山南城人，父为上党太守，母亲蔡氏是蔡邕之女，弟为羊祜。司马师在夏侯徽死后先娶吴质之女，后来才娶羊徽瑜，两人无子。司马炎代魏后尊她为弘训太后。她屡次向司马炎提起司马师的原配夏侯徽，请求追尊。278 年六月去世，祔葬峻平陵。',
  '214 年依本传卒时年六十五折算。确切婚期无载，游戏取 235 年在洛阳登场，置于夏侯徽去世之后。卒月据《武帝纪》。'),
 ('zuo_fen',
  '左棻字兰芝，齐国临淄人，左思之妹。西晋时入宫，历任修仪、贵嫔，以文辞受重视，曾奉命撰写哀辞与赋。',
  '史料依据为《晋书》卷三十一，列传第一。墓志与本传可参，游戏原显示名左芬沿用通行异体，生年为推算。',
  '左芬字兰芝，齐国临淄人，左思之妹。她从小好学，擅写文章。司马炎听闻其才，将她纳入宫中，272 年拜修仪，后升贵嫔。她奉诏作《离思赋》，抒写身在深宫、思念亲人的心情。杨艳去世后，她作诔悼念。司马炎也常在游华林园时造访，与她谈论文义。',
  '《晋书》写作左芬，墓志写作左棻。兰芝见墓志。生年依旧资料估为 253 年，卒年依墓志记为 300 年三月。游戏按 272 年获拜修仪安排在洛阳登场，月份取正月。魏晋政权更替在此沿用同一势力席位。')
)
UPDATE officers AS officer
SET biography = CASE WHEN officer.biography = profiles.old_biography THEN profiles.biography ELSE officer.biography END,
    notes = CASE WHEN officer.notes = profiles.old_notes THEN profiles.notes ELSE officer.notes END
FROM profiles
WHERE officer.id = profiles.id
  AND (officer.biography = profiles.old_biography OR officer.notes = profiles.old_notes);

WITH sources(officer_id, title, url, confidence, notes) AS (VALUES
 ('bai_lingyun', '电视剧《大军师司马懿之军师联盟》', '', 'Low', '剧中曹丕遣柏灵筠入司马家监视司马懿，随后展开她与司马家的故事。'),
 ('cao_xi', '《三国志》卷九，曹真传与曹爽传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/009.htm', 'High', '载曹羲封侯、代拟奏表、任中领军和被诛。'),
 ('cao_xi', '《三国志》卷三，明帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/003.htm', 'High', '载太和五年三月曹真去世。'),
 ('cao_xi', '《三国志》卷四，齐王芳纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm', 'High', '载嘉平元年正月，高平陵之变时中领军曹羲被罢。'),
 ('cao_xun', '《三国志》卷九，曹真传与曹爽传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/009.htm', 'High', '载曹训受封列侯、任武卫将军及被诛。'),
 ('cao_xun', '《三国志》卷三，明帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/003.htm', 'High', '载太和五年三月曹真去世。'),
 ('cao_xun', '《三国志》卷四，齐王芳纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm', 'High', '载嘉平元年正月曹训被罢免。'),
 ('cao_yu', '《三国志》卷二十，燕王宇传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/020.htm', 'High', '载受封、明帝亲爱、短任大将军、还邺及曹奂为其子。'),
 ('cao_yu', '《三国志》卷四，陈留王纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm', 'High', '载曹奂入继大宗后朝廷议定燕王与皇帝间的礼节。'),
 ('cao_yu', '《三国志》卷十四，刘放孙资传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/014.htm', 'High', '载明帝病重时有关辅政人选的变化。'),
 ('deng_zhong', '《三国志》卷二十八，邓艾传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/028.htm', 'High', '载邓忠的封爵、绵竹攻势、初战受挫及与父同时遇害。'),
 ('deng_zhong', '《三国志》卷四，陈留王纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm', 'High', '载咸熙元年正月邓艾被征还，与钟会先后遇害。'),
 ('empress_cao_jie', '《后汉书》卷十下，献穆曹皇后纪', 'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/010b.htm', 'High', '载曹氏三姊妹入宫、拒交玺绶、山阳公夫人及合葬。'),
 ('empress_cao_jie', '《后汉书》卷九，孝献帝纪', 'https://github.com/Ancient-China-Books/houhanshu/blob/6c40e804141fa7cbe686629373fe1cd9b3ad9b78/OEBPS/Text/009.htm', 'High', '载建安二十年正月立贵人曹氏为皇后。'),
 ('empress_cao_jie', '《三国志》卷四，陈留王纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm', 'High', '载景元元年六月曹节去世及按汉礼安葬。'),
 ('empress_guo_cao_rui', '《三国志》卷五，明元郭皇后传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/005.htm', 'High', '载籍贯、入宫、立后、永宁宫及卒年。'),
 ('empress_guo_cao_rui', '《三国志》卷四，三少帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm', 'High', '载废立、景元末年皇太后去世及安葬。'),
 ('empress_guo_cao_rui', '《三国志》卷九，曹爽传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/009.htm', 'High', '载高平陵之变中司马懿曾奏报永宁宫。'),
 ('empress_guo_nuwang', '《三国志》卷五，文德郭皇后传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/005.htm', 'High', '载籍贯、女王为字、进入曹丕内廷、进言、立后及在许昌去世。裴注引《魏书》载生日。'),
 ('empress_guo_nuwang', '《三国志》卷三，明帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/003.htm', 'High', '载青龙三年正月太后去世，三月葬首阳陵西。'),
 ('empress_mao_cao_rui', '《三国志》卷五，明悼毛皇后传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/005.htm', 'High', '载出身、入曹叡内廷、立后、宫宴风波及赐死。'),
 ('empress_mao_cao_rui', '《三国志》卷三，明帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/003.htm', 'High', '载太和元年十一月立后，景初元年九月去世。'),
 ('empress_yang_yan', '《晋书》卷三十一，武元杨皇后传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1161.html', 'High', '载家世、婚姻、子女、拥立太子及临终荐杨芷。'),
 ('empress_yang_yan', '《晋书》卷三，武帝纪', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html', 'High', '载泰始二年正月立杨后，泰始十年七月卒。'),
 ('empress_yang_zhi', '《晋书》卷三十一，武悼杨皇后传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1161.html', 'High', '载家世、立后、贾后诛杨骏、被废及卒时年龄。'),
 ('empress_yang_zhi', '《晋书》卷三，武帝纪', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html', 'High', '载咸宁二年十月册立杨氏。'),
 ('empress_yang_zhi', '《晋书》卷四，惠帝纪', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1134.html', 'High', '载元康元年三月杨骏被诛、杨太后被废，次年二月杨太后在金墉城遇害。'),
 ('lady_bian', '《三国志》卷五，武宣卞皇后传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/005.htm', 'High', '载出身、劝曹氏随从留下、成为继室、封后及太后尊号。裴注引《魏书》载生辰。'),
 ('lady_bian', '《三国志》卷三，明帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/003.htm', 'High', '载太和四年六月太皇太后去世，七月祔葬高陵。'),
 ('lady_bian', '《三国志》卷二十，武文世王公传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/020.htm', 'High', '记卞氏所生四子。'),
 ('lady_ding_cao', '《三国志》卷五，武宣卞皇后传裴注引《魏略》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/005.htm', 'High', '载抚养曹昂、回娘家、决裂、卞氏馈问和葬于许城南。'),
 ('lady_ding_cao', '《三国志》卷一，武帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/001.htm', 'High', '载建安二年正月曹操南征，张绣反攻时曹昂战死。'),
 ('lady_du_cao', '《三国志》卷三，明帝纪裴注引《献帝传》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/003.htm', 'High', '载秦宜禄、杜氏与秦朗的关系，下邳之事及秦朗随母入曹府。'),
 ('lady_du_cao', '《三国志》卷三十六，关羽传裴注引《蜀记》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/036.htm', 'High', '载下邳围城时关羽请娶秦宜禄妻，曹操后来纳杜氏。'),
 ('lady_du_cao', '《三国志》卷二十，武文世王公传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/020.htm', 'High', '记杜夫人为曹林、曹衮之母。'),
 ('lady_hu_fen', '《晋书》卷三十一，胡贵嫔传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1161.html', 'High', '载选入宫、册贵嫔、宫中对答及所生公主。'),
 ('lady_hu_fen', '《晋书》卷五十七，胡奋传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1187.html', 'High', '载胡奋为安定临泾人及其家世。'),
 ('lady_huan_cao', '《三国志》卷二十，武文世王公传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/020.htm', 'High', '记环氏所生三子及各人的经历。'),
 ('lady_huan_cao', '《三国志》卷四，陈留王纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/004.htm', 'High', '载燕王曹宇之子曹奂于景元元年继位。'),
 ('lady_liu_cao', '《三国志》卷二十，武文世王公传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/020.htm', 'High', '载刘夫人为曹昂与曹铄生母。'),
 ('lady_liu_cao', '《三国志》卷五，武宣卞皇后传裴注引《魏略》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/005.htm', 'High', '载刘氏早逝、所生清河长公主及曹昂由丁夫人抚养。'),
 ('lady_liu_cao', '《三国志》卷九，夏侯惇传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/009.htm', 'High', '载夏侯楙婚配清河公主。'),
 ('lady_yin_cao', '《三国志》卷九，曹爽传与裴注引《魏略》', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/009.htm', 'High', '记何晏是何进之孙，曹操为司空时纳尹氏并收养何晏。'),
 ('lady_yin_cao', '《三国志》卷二十，武文世王公传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/020.htm', 'High', '记尹氏生范阳闵王曹矩。'),
 ('lady_zhen', '《三国志》卷五，文昭甄皇后传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/005.htm', 'High', '载家世、两段婚姻、子女、赐死及追尊，裴注录出生纪日与死因异说。'),
 ('lady_zhen', '《三国志》卷一，武帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/001.htm', 'High', '载建安九年八月曹操取邺。'),
 ('lady_zhen', '《三国志》卷三，明帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/003.htm', 'High', '载太和元年设文昭皇后寝庙于邺。'),
 ('lady_zou', '《三国演义》第十六回，曹孟德败师淯水', 'https://github.com/Ancient-China-Books/sanguoyanyi/blob/761813427eb5685c395804493f9fbd7ad8dc7d8d/OEBPS/Text/392.html', 'Low', '载邹姓、曹安民引见及宛城夜袭的小说叙事。'),
 ('lady_zou', '《三国志》卷八，张绣传', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/008.htm', 'High', '正文载曹操纳张济妻与张绣复叛，未记张济妻姓名。'),
 ('lady_zou', '《三国志》卷一，武帝纪', 'https://github.com/Ancient-China-Books/sanguozhi/blob/10a0b1ab3019d8821262f7402366d14fb4aaa102/OEBPS/Text/001.htm', 'High', '载建安二年正月宛城之战。'),
 ('wang_yuanji', '《晋书》卷三十一，文明王皇后传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1161.html', 'High', '载早年、婚姻、子女、对钟会的判断及受尊号。'),
 ('wang_yuanji', '《晋书》卷三，武帝纪', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html', 'High', '载泰始四年三月去世，四月祔葬。'),
 ('xiahou_hui', '《晋书》卷三十一，景怀夏侯皇后传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1161.html', 'High', '载父母、与司马师生五女、中毒去世和追谥。'),
 ('xiahou_hui', '《晋书》卷三，武帝纪', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html', 'High', '载泰始二年十一月追尊夏侯氏为景怀皇后。'),
 ('xun_guan', '《晋书》卷九十六，荀崧小女灌传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1226.html', 'High', '载十三岁夜间突围、经鲁阳山并请石览与周访来援。'),
 ('xun_guan', '《晋书》卷七十五，荀崧传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1205.html', 'High', '载荀崧镇宛、杜曾围城，以及荀灌奉命向二人求援。'),
 ('yang_huiyu', '《晋书》卷三十一，景献羊皇后传与景怀夏侯皇后传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1161.html', 'High', '载家世、婚姻、太后名号，以及请求追谥夏侯徽。'),
 ('yang_huiyu', '《晋书》卷三，武帝纪', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1133.html', 'High', '载咸宁四年六月弘训皇后去世，七月祔葬。'),
 ('yang_huiyu', '《晋书》卷三十四，羊祜传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1164.html', 'High', '载羊祜家世及羊徽瑜为其同母姊。'),
 ('zuo_fen', '《晋书》卷三十一，左贵嫔传', 'https://github.com/Ancient-China-Books/jinshu/blob/7ab60ece69db62d9bc40a62918f93e14432e96a3/OEBPS/Text/1161.html', 'High', '载左思之妹、入宫、泰始八年拜修仪，存《离思赋》和武元皇后诔。'),
 ('zuo_fen', '《晋左棻墓志》', '', 'High', '墓志录姓名作棻、字兰芝，以及永康元年三月去世。')
)
INSERT INTO officer_external_ids (officer_id, source, external_id, source_url, confidence, notes)
SELECT officer_id, 'service_chronology_113', title, url, confidence, notes
FROM sources WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officers SET birth_year = 161
WHERE id = 'lady_bian' AND birth_year IS NULL AND birth_year_estimated = 0;

UPDATE officers SET birth_year_estimated = 0
WHERE id = 'empress_guo_nuwang' AND birth_year = 184 AND birth_year_estimated = 1;

UPDATE officers SET death_year = 196, death_year_estimated = 1
WHERE id = 'lady_liu_cao' AND death_year IS NULL AND death_year_estimated = 0;

WITH starts(id, old_year, old_month, old_faction, old_city, old_loyalty, old_notes,
            year, month, faction, city, notes) AS (VALUES
 ('bai_lingyun', 190, 1, 'cao_cao', 'xuchang', 70, 'expansion_003 扩充人物初始登场事件', 221, 1, 'cao_cao', 'luoyang', '影视创作人物。游戏以曹丕称帝后的 221 年在洛阳登场。'),
 ('cao_xi', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 231, 3, 'cao_cao', 'luoyang', '魏明帝在曹真死后封曹羲为列侯。游戏取父卒之月为登场时间。'),
 ('cao_xun', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 231, 3, 'cao_cao', 'luoyang', '魏明帝在曹真死后封曹训为列侯。游戏取父卒之月为登场时间。'),
 ('cao_yu', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 211, 12, 'cao_cao', 'ye', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('deng_zhong', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 263, 10, 'cao_cao', 'longxi', '《邓艾传》载邓艾于景元四年十月经阴平入蜀。游戏以陇西代表出发地。'),
 ('empress_cao_jie', 190, 1, 'han_court', 'luoyang', 76, 'expansion_003 扩充人物初始登场事件', 213, 12, 'cao_cao', 'xuchang', '《后汉书》载建安十八年曹节等三人入宫，游戏取岁末，以曹操军表示许都驻地。'),
 ('empress_guo_cao_rui', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 226, 5, 'cao_cao', 'luoyang', '《明元郭皇后传》载曹叡即位后拜郭氏为夫人，游戏取即位月。'),
 ('empress_guo_nuwang', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 213, 12, 'cao_cao', 'ye', '《文德郭皇后传》记魏公时郭氏进入曹丕内廷。游戏以邺代表魏公府。'),
 ('empress_mao_cao_rui', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 226, 5, 'cao_cao', 'luoyang', '《明悼毛皇后传》载曹叡即位后拜毛氏为贵嫔，游戏取即位月。'),
 ('empress_yang_yan', 256, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。', 256, 1, 'cao_cao', 'luoyang', '与司马炎成婚的年月缺载，游戏约取 256 年洛阳登场。'),
 ('empress_yang_zhi', 277, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。', 276, 10, 'cao_cao', 'luoyang', '《武帝纪》载咸宁二年十月立杨氏为皇后。'),
 ('lady_bian', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 190, 1, 'wild', 'luoyang', '《武宣卞皇后传》载董卓之乱时劝曹氏随从留在洛阳。游戏以在野表示其暂留京师。'),
 ('lady_ding_cao', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 190, 1, 'cao_cao', 'chenliu', '游戏以陈留代表曹操起兵时的家眷驻地，丁氏确切居所缺载。'),
 ('lady_du_cao', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 198, 12, 'cao_cao', 'xuchang', '裴注载曹操破下邳后纳杜氏。游戏以许昌代表曹氏家眷驻地。'),
 ('lady_hu_fen', 273, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件；年代校订017：以成年或已知活动安排，部署为玩法近似。', 273, 1, 'cao_cao', 'luoyang', '《胡贵嫔传》载泰始九年入宫领册，月份取游戏排期。'),
 ('lady_huan_cao', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 196, 9, 'cao_cao', 'xuchang', '游戏据曹冲生年估值，在曹氏迁许阶段安排环夫人登场。'),
 ('lady_liu_cao', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 190, 1, 'cao_cao', 'chenliu', '游戏以陈留为曹氏家眷驻地，刘氏确切居所缺载。'),
 ('lady_yin_cao', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 200, 1, 'cao_cao', 'xuchang', '裴注载曹操任司空时纳尹氏，游戏约取 200 年初，以许昌代表曹府。'),
 ('lady_zhen', 190, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件', 199, 12, 'yuan_shao', 'ye', '《文昭甄皇后传》载袁熙出镇幽州时甄氏留邺，游戏约取 199 年末。'),
 ('lady_zou', 190, 1, 'cao_cao', 'xuchang', 70, 'expansion_003 扩充人物初始登场事件', 197, 1, 'wild', 'nanyang', '取《三国演义》宛城情节与《武帝纪》所记征宛月份，安排在野登场。'),
 ('wang_yuanji', 235, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。', 235, 1, 'cao_cao', 'luoyang', '成婚年月缺载，游戏约取 235 年在洛阳登场。'),
 ('xiahou_hui', 229, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。', 229, 1, 'cao_cao', 'luoyang', '与司马师成婚年月缺载，游戏约取 229 年在洛阳登场。'),
 ('xun_guan', 321, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。', 321, 1, 'wild', 'nanyang', '荀灌十三岁时自宛城突围。游戏约于 321 年安排成年后在宛登场。'),
 ('yang_huiyu', 232, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。', 235, 1, 'cao_cao', 'luoyang', '夏侯徽死后，司马师先娶吴氏，后娶羊氏。游戏取 235 年登场。'),
 ('zuo_fen', 271, 1, 'cao_cao', 'xuchang', 76, 'expansion_003 扩充人物初始登场事件；年代校订016：成年或已知活动年登场，任职部署为玩法近似。', 272, 1, 'cao_cao', 'luoyang', '《左贵嫔传》载泰始八年拜修仪，月份取游戏排期。')
)
UPDATE officer_life_events AS event
SET event_year = starts.year, event_month = starts.month, faction_id = starts.faction,
    city_id = starts.city, notes = starts.notes
FROM starts
WHERE event.id = 'expansion_003_start_' || starts.id
  AND (event.officer_id, event.event_year, event.event_month, event.event_kind,
       event.faction_id, event.city_id, event.loyalty, event.notes) =
      (starts.id, starts.old_year, starts.old_month, 'Appear',
       starts.old_faction, starts.old_city, starts.old_loyalty, starts.old_notes)
  AND event.requires_defeated_faction_id IS NULL;

WITH stages(id, officer_id, year, month, kind, faction, city, notes, start_notes) AS (VALUES
 ('review_113_cao_yu_chen', 'cao_yu', 217, 12, 'MoveToCity', 'cao_cao', 'chen', '鲁阳、单父均无独立城池，游戏以陈城近似两次封国之间的驻地。', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('review_113_cao_yu_ji', 'cao_yu', 232, 12, 'MoveToCity', 'cao_cao', 'ji', '《燕王宇传》记太和六年改封燕王。游戏以蓟代表燕地，月份取岁末。', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('review_113_cao_yu_luoyang', 'cao_yu', 235, 12, 'MoveToCity', 'cao_cao', 'luoyang', '《燕王宇传》载青龙三年入朝，游戏取岁末。', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('review_113_cao_yu_ye_237', 'cao_yu', 237, 12, 'MoveToCity', 'cao_cao', 'ye', '《燕王宇传》载景初元年还邺，游戏取岁末。', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('review_113_cao_yu_luoyang_238', 'cao_yu', 238, 6, 'MoveToCity', 'cao_cao', 'luoyang', '《燕王宇传》载景初二年夏入京，游戏约取六月。', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('review_113_cao_yu_ye_239', 'cao_yu', 239, 6, 'MoveToCity', 'cao_cao', 'ye', '《燕王宇传》载景初三年夏回邺，游戏约取六月。', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('review_113_deng_zhong_chengdu', 'deng_zhong', 263, 11, 'MoveToCity', 'cao_cao', 'chengdu', '攻破绵竹后邓艾所部抵达成都，游戏以十一月代表前线驻地转移。', '《邓艾传》载邓艾于景元四年十月经阴平入蜀。游戏以陇西代表出发地。'),
 ('review_113_cao_jie_henei', 'empress_cao_jie', 220, 12, 'MoveToCity', 'cao_cao', 'henei', '魏代汉后曹节成为山阳公夫人，以河内城代表山阳国。', '《后汉书》载建安十八年曹节等三人入宫，游戏取岁末，以曹操军表示许都驻地。'),
 ('review_113_guo_ye_to_xu', 'empress_guo_nuwang', 225, 1, 'MoveToCity', 'cao_cao', 'xuchang', '《文德郭皇后传》载曹丕东征时郭后留许昌，游戏取岁初代表此后驻地。', '《文德郭皇后传》记魏公时郭氏进入曹丕内廷。游戏以邺代表魏公府。'),
 ('review_113_bian_luoyang_to_xu', 'lady_bian', 196, 9, 'ServeFaction', 'cao_cao', 'xuchang', '建安元年迁许，游戏以此登记卞氏随曹氏家眷赴许。', '《武宣卞皇后传》载董卓之乱时劝曹氏随从留在洛阳。游戏以在野表示其暂留京师。'),
 ('review_113_ding_return_home', 'lady_ding_cao', 197, 1, 'ServeFaction', 'wild', 'xuchang', '《魏略》载曹昂遇害后，曹操送丁夫人归家。游戏以许昌近似其归家驻地。', '游戏以陈留代表曹操起兵时的家眷驻地，丁氏确切居所缺载。'),
 ('review_113_zhen_transfer_ye', 'lady_zhen', 204, 8, 'ServeFaction', 'cao_cao', 'ye', '《武帝纪》载建安九年八月曹操取邺，《文昭甄皇后传》载曹丕此后纳甄氏。', '《文昭甄皇后传》载袁熙出镇幽州时甄氏留邺，游戏约取 199 年末。')
)
INSERT INTO officer_life_events
 (id, officer_id, event_year, event_month, event_kind, faction_id, city_id, loyalty, notes)
SELECT stages.id, stages.officer_id, stages.year, stages.month, stages.kind,
       stages.faction, stages.city, start.loyalty, stages.notes
FROM stages
JOIN officer_life_events AS start ON start.id = 'expansion_003_start_' || stages.officer_id
  AND (start.officer_id, start.event_kind, start.notes) = (stages.officer_id, 'Appear', stages.start_notes)
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events AS existing
    WHERE existing.officer_id = stages.officer_id AND existing.event_kind = stages.kind
      AND (existing.event_year, existing.event_month) = (stages.year, stages.month)
)
ON CONFLICT DO NOTHING;

WITH deaths(event_id, old_year, old_month, old_notes, officer_id, year, month, notes) AS (VALUES
 ('chronology_016_death_empress_yang_yan', 274, 12, '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。', 'empress_yang_yan', 274, 7, '《武帝纪》载泰始十年七月皇后杨氏去世。'),
 ('chronology_016_death_empress_yang_zhi', 292, 12, '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。', 'empress_yang_zhi', 292, 2, '《惠帝纪》载元康二年二月杨芷于金墉城遇害，《武悼杨皇后传》记她被断绝饮食。'),
 ('chronology_016_death_wang_yuanji', 268, 12, '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。', 'wang_yuanji', 268, 3, '《武帝纪》载泰始四年三月皇太后王氏去世。'),
 ('chronology_016_death_xiahou_hui', 234, 12, '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。', 'xiahou_hui', 234, 12, '《景怀夏侯皇后传》记青龙二年去世，月份缺载，游戏取岁末。'),
 ('chronology_016_death_yang_huiyu', 278, 12, '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。', 'yang_huiyu', 278, 6, '《武帝纪》载咸宁四年六月弘训皇后去世。'),
 ('chronology_016_death_zuo_fen', 300, 12, '补齐资料卒年；只在新局历史快照中确定已故，年内月份为十二月的游戏约定。', 'zuo_fen', 300, 3, '墓志记永康元年三月去世。')
)
UPDATE officer_life_events AS event
SET event_year = deaths.year, event_month = deaths.month, notes = deaths.notes
FROM deaths
WHERE (event.id, event.officer_id, event.event_kind, event.event_year, event.event_month, event.notes) =
      (deaths.event_id, deaths.officer_id, 'Die', deaths.old_year, deaths.old_month, deaths.old_notes)
  AND event.faction_id IS NULL AND event.city_id IS NULL AND event.loyalty IS NULL
  AND event.requires_defeated_faction_id IS NULL;

WITH deaths(officer_id, year, month, notes) AS (VALUES
 ('cao_xi', 249, 1, '《齐王芳纪》与《曹爽传》载嘉平元年正月曹羲被罢后遭诛。'),
 ('cao_xun', 249, 1, '《齐王芳纪》与《曹爽传》载嘉平元年正月曹训被罢后遭诛。'),
 ('cao_yu', 278, 12, '沿用档案原列卒年，确切月份无考，游戏取岁末。'),
 ('deng_zhong', 264, 1, '《邓艾传》记邓忠与父同死，参《陈留王纪》取咸熙元年正月。'),
 ('empress_cao_jie', 260, 6, '《陈留王纪》载景元元年六月，故汉献帝夫人曹节去世。'),
 ('empress_guo_cao_rui', 264, 1, '《明元郭皇后传》载景元四年十二月崩，游戏折作公历 264 年初。'),
 ('empress_guo_nuwang', 235, 1, '《明帝纪》载青龙三年正月文德郭皇后去世。'),
 ('empress_mao_cao_rui', 237, 9, '《明帝纪》载景初元年九月皇后毛氏去世。'),
 ('lady_bian', 230, 6, '《明帝纪》载太和四年六月太皇太后去世。'),
 ('lady_liu_cao', 196, 12, '《魏略》记刘夫人早逝，丁夫人养曹昂。月份仅作曹昂战死前的游戏排期。'),
 ('lady_zhen', 221, 6, '《文昭甄皇后传》载黄初二年六月，曹丕遣使赐死甄氏。')
)
INSERT INTO officer_life_events (id, officer_id, event_year, event_month, event_kind, notes)
SELECT 'review_113_death_' || deaths.officer_id, deaths.officer_id, deaths.year, deaths.month, 'Die', deaths.notes
FROM deaths
JOIN officers AS officer ON officer.id = deaths.officer_id AND officer.death_year = deaths.year
WHERE NOT EXISTS (
    SELECT 1 FROM officer_life_events WHERE officer_id = deaths.officer_id AND event_kind = 'Die'
)
ON CONFLICT DO NOTHING;

WITH old_postings(scenario_id, officer_id, faction, source_city, city, start_notes) AS (VALUES
 ('ad190', 'cao_xi', 'cao_cao', 'xuchang', 'yingchuan', '魏明帝在曹真死后封曹羲为列侯。游戏取父卒之月为登场时间。'),
 ('ad200', 'cao_xi', 'cao_cao', 'xuchang', 'yingchuan', '魏明帝在曹真死后封曹羲为列侯。游戏取父卒之月为登场时间。'),
 ('ad208', 'cao_xi', 'cao_cao', 'xuchang', 'yingchuan', '魏明帝在曹真死后封曹羲为列侯。游戏取父卒之月为登场时间。'),
 ('ad220', 'cao_xi', 'cao_cao', 'xuchang', 'yingchuan', '魏明帝在曹真死后封曹羲为列侯。游戏取父卒之月为登场时间。'),
 ('ad190', 'cao_xun', 'cao_cao', 'xuchang', 'yingchuan', '魏明帝在曹真死后封曹训为列侯。游戏取父卒之月为登场时间。'),
 ('ad200', 'cao_xun', 'cao_cao', 'xuchang', 'yingchuan', '魏明帝在曹真死后封曹训为列侯。游戏取父卒之月为登场时间。'),
 ('ad208', 'cao_xun', 'cao_cao', 'xuchang', 'yingchuan', '魏明帝在曹真死后封曹训为列侯。游戏取父卒之月为登场时间。'),
 ('ad220', 'cao_xun', 'cao_cao', 'xuchang', 'yingchuan', '魏明帝在曹真死后封曹训为列侯。游戏取父卒之月为登场时间。'),
 ('ad190', 'cao_yu', 'cao_cao', 'xuchang', 'chen', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('ad200', 'cao_yu', 'cao_cao', 'xuchang', 'chen', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('ad208', 'cao_yu', 'cao_cao', 'xuchang', 'chen', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('ad220', 'cao_yu', 'cao_cao', 'xuchang', 'chen', '《燕王宇传》记建安十六年封都乡侯，游戏取岁末在邺登场。'),
 ('ad190', 'deng_zhong', 'cao_cao', 'xuchang', 'runan', '《邓艾传》载邓艾于景元四年十月经阴平入蜀。游戏以陇西代表出发地。'),
 ('ad200', 'deng_zhong', 'cao_cao', 'xuchang', 'runan', '《邓艾传》载邓艾于景元四年十月经阴平入蜀。游戏以陇西代表出发地。'),
 ('ad208', 'deng_zhong', 'cao_cao', 'xuchang', 'runan', '《邓艾传》载邓艾于景元四年十月经阴平入蜀。游戏以陇西代表出发地。'),
 ('ad220', 'deng_zhong', 'cao_cao', 'xuchang', 'runan', '《邓艾传》载邓艾于景元四年十月经阴平入蜀。游戏以陇西代表出发地。'),
 ('ad190', 'empress_guo_cao_rui', 'cao_cao', 'xuchang', 'runan', '《明元郭皇后传》载曹叡即位后拜郭氏为夫人，游戏取即位月。'),
 ('ad200', 'empress_guo_cao_rui', 'cao_cao', 'xuchang', 'runan', '《明元郭皇后传》载曹叡即位后拜郭氏为夫人，游戏取即位月。'),
 ('ad208', 'empress_guo_cao_rui', 'cao_cao', 'xuchang', 'runan', '《明元郭皇后传》载曹叡即位后拜郭氏为夫人，游戏取即位月。'),
 ('ad220', 'empress_guo_cao_rui', 'cao_cao', 'xuchang', 'runan', '《明元郭皇后传》载曹叡即位后拜郭氏为夫人，游戏取即位月。'),
 ('ad190', 'empress_mao_cao_rui', 'cao_cao', 'xuchang', 'jiyin', '《明悼毛皇后传》载曹叡即位后拜毛氏为贵嫔，游戏取即位月。'),
 ('ad200', 'empress_mao_cao_rui', 'cao_cao', 'xuchang', 'jiyin', '《明悼毛皇后传》载曹叡即位后拜毛氏为贵嫔，游戏取即位月。'),
 ('ad208', 'empress_mao_cao_rui', 'cao_cao', 'xuchang', 'jiyin', '《明悼毛皇后传》载曹叡即位后拜毛氏为贵嫔，游戏取即位月。'),
 ('ad220', 'empress_mao_cao_rui', 'cao_cao', 'xuchang', 'jiyin', '《明悼毛皇后传》载曹叡即位后拜毛氏为贵嫔，游戏取即位月。'),
 ('ad190', 'lady_ding_cao', 'cao_cao', 'xuchang', 'chenliu', '游戏以陈留代表曹操起兵时的家眷驻地，丁氏确切居所缺载。'),
 ('ad200', 'lady_ding_cao', 'cao_cao', 'xuchang', 'chenliu', '游戏以陈留代表曹操起兵时的家眷驻地，丁氏确切居所缺载。'),
 ('ad208', 'lady_ding_cao', 'cao_cao', 'xuchang', 'chenliu', '游戏以陈留代表曹操起兵时的家眷驻地，丁氏确切居所缺载。'),
 ('ad220', 'lady_ding_cao', 'cao_cao', 'xuchang', 'chenliu', '游戏以陈留代表曹操起兵时的家眷驻地，丁氏确切居所缺载。'),
 ('ad190', 'lady_yin_cao', 'cao_cao', 'xuchang', 'runan', '裴注载曹操任司空时纳尹氏，游戏约取 200 年初，以许昌代表曹府。'),
 ('ad200', 'lady_yin_cao', 'cao_cao', 'xuchang', 'runan', '裴注载曹操任司空时纳尹氏，游戏约取 200 年初，以许昌代表曹府。'),
 ('ad208', 'lady_yin_cao', 'cao_cao', 'xuchang', 'runan', '裴注载曹操任司空时纳尹氏，游戏约取 200 年初，以许昌代表曹府。'),
 ('ad220', 'lady_yin_cao', 'cao_cao', 'xuchang', 'runan', '裴注载曹操任司空时纳尹氏，游戏约取 200 年初，以许昌代表曹府。'),
 ('ad208', 'lady_zhen', 'cao_cao', 'xuchang', 'ye', '《文昭甄皇后传》载袁熙出镇幽州时甄氏留邺，游戏约取 199 年末。'),
 ('ad220', 'lady_zhen', 'cao_cao', 'xuchang', 'ye', '《文昭甄皇后传》载袁熙出镇幽州时甄氏留邺，游戏约取 199 年末。'),
 ('ad190', 'lady_zou', 'cao_cao', 'xuchang', 'runan', '取《三国演义》宛城情节与《武帝纪》所记征宛月份，安排在野登场。'),
 ('ad200', 'lady_zou', 'cao_cao', 'xuchang', 'runan', '取《三国演义》宛城情节与《武帝纪》所记征宛月份，安排在野登场。'),
 ('ad208', 'lady_zou', 'cao_cao', 'xuchang', 'runan', '取《三国演义》宛城情节与《武帝纪》所记征宛月份，安排在野登场。'),
 ('ad220', 'lady_zou', 'cao_cao', 'xuchang', 'runan', '取《三国演义》宛城情节与《武帝纪》所记征宛月份，安排在野登场。')
)
DELETE FROM scenario_officer_postings AS posting
WHERE EXISTS (
    SELECT 1 FROM old_postings
    JOIN officer_life_events AS start ON start.id = 'expansion_003_start_' || old_postings.officer_id
    WHERE (posting.scenario_id, posting.officer_id, posting.faction_id, posting.source_city_id, posting.city_id) =
          (old_postings.scenario_id, old_postings.officer_id, old_postings.faction, old_postings.source_city, old_postings.city)
      AND (start.officer_id, start.event_kind, start.notes) = (old_postings.officer_id, 'Appear', old_postings.start_notes)
);

WITH pairs(first_id, second_id, kind, confidence, notes) AS (VALUES
 ('cao_xi', 'cao_shuang', 'Sibling', 'High', '《曹真传》与《曹爽传》载曹羲是曹真之子、曹爽之弟。'),
 ('cao_xun', 'cao_shuang', 'Sibling', 'High', '《曹真传》与《曹爽传》载曹训是曹真之子、曹爽之弟。'),
 ('cao_xi', 'cao_xun', 'Sibling', 'High', '《曹真传》将曹羲、曹训同列曹真诸子。'),
 ('cao_yu', 'cao_cao', 'ParentChild', 'High', '《武文世王公传》记曹宇为曹操、环夫人之子。'),
 ('cao_yu', 'cao_chong', 'Sibling', 'High', '《武文世王公传》记曹宇与曹冲同为环夫人所生。'),
 ('lady_zou', 'ctk_5f20_6d4e', 'Spouse', 'Low', '小说记邹氏是张济妻。《张绣传》正文记张济妻，未记其姓。')
)
INSERT INTO officer_relationships
 (source_officer_id, target_officer_id, relationship_kind, confidence, notes, source)
SELECT first_id, second_id, kind, confidence, notes, 'service_chronology_113'
FROM pairs WHERE TRUE
UNION ALL
SELECT second_id, first_id, kind, confidence, notes, 'service_chronology_113'
FROM pairs WHERE TRUE
ON CONFLICT DO NOTHING;

UPDATE officer_relationships
SET notes = '邹姓见演义，《张绣传》正文载曹操纳张济遗孀。'
WHERE (source_officer_id, target_officer_id) IN (('lady_zou', 'cao_cao'), ('cao_cao', 'lady_zou'))
  AND (relationship_kind, confidence, notes, source) =
      ('Spouse', 'Low', '邹姓见演义，裴注所引材料另有纳张济遗孀的记载。', 'biography_review_024');
