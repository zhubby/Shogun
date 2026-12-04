ALTER TABLE scenarios ADD COLUMN background_zh TEXT NOT NULL DEFAULT '';
ALTER TABLE scenarios ADD COLUMN background_en TEXT NOT NULL DEFAULT '';

UPDATE scenarios SET
background_zh = '汉灵帝在位，党锢余波未息，宦官与士人之间的冲突日深。太平道借治病传教聚集信众，地方秩序正面临新的考验。朝廷、州郡与民间力量各有处境：是先安民积蓄，还是争取人才、整军备变，将由你的选择决定。',
background_en = 'Emperor Ling rules a Han court divided by the aftermath of the partisan prohibitions and conflict between eunuchs and officials. The Way of Great Peace gathers followers through healing and religious teaching. Local order is under strain. Build public support, recruit talent, and decide how your faction will prepare for the coming upheaval.'
WHERE id = 'ad180';

UPDATE scenarios SET
background_zh = '董卓控制朝政，关东诸侯举兵讨董。共同的敌人并未消除各方的猜忌与野心，盟军的粮道、声望和地方根基同样关系成败。在汉室权威衰落之际，你需要经营自己的城池，并判断何时联络诸侯、何时独立进取。',
background_en = 'Dong Zhuo controls the imperial court as eastern warlords raise a coalition against him. A common enemy has not removed their rivalries. Supplies, reputation, and a secure local base will matter as much as battlefield strength. Build your cities and decide when cooperation serves your faction and when to pursue your own ambitions.'
WHERE id = 'ad190';

UPDATE scenarios SET
background_zh = '曹操与袁绍在北方相持，官渡之战尚未分出胜负。刘备辗转于诸侯之间，孙氏继续经营江东，荆益各方也在观察天下大势。北方的胜负不会自动写定：人才部署、后方财政与前线粮草，都会改变这一局的走向。',
background_en = 'Cao Cao and Yuan Shao confront one another in the north before the decisive fighting at Guandu. Liu Bei navigates rival courts, the Sun family consolidates Jiangdong, and the powers of Jing and Yi watch for opportunities. The outcome is not predetermined: the placement of officers, rear-area finances, and army supplies can change the course of this campaign.'
WHERE id = 'ad200';

UPDATE scenarios SET
background_zh = '曹操在北方的优势渐趋稳固，南方局势即将迎来巨变。荆州连接中原、江汉与益州，江东则凭借长江与地方人才自守。各方能否组织兵力、维持后勤并经营外交，将影响赤壁前夜的选择；历史上的战果不会替你完成这一局。',
background_en = 'Cao Cao has strengthened his position in the north while a major change approaches in the south. Jing Province links the central plains, the Han River basin, and Yi Province; Jiangdong relies on the Yangtze and its local talent. Military preparation, logistics, and diplomacy will shape the choices before Red Cliffs. Historical victories will not win this campaign for you.'
WHERE id = 'ad208';

UPDATE scenarios SET
background_zh = '汉魏更迭前后，北方曹氏、益州刘备与江东孙氏形成三方争衡。荆州易手留下的矛盾仍在，三家的地理优势和人才布局各不相同。你需要巩固腹地、调任人才、补足边城，再寻找打破均势的机会。三方虽各据一隅，天下归属仍未可知。',
background_en = 'Around the transition from Han to Wei, the Cao family in the north, Liu Bei in Yi, and the Sun family in Jiangdong contest a divided realm. The change of control in Jing Province has left unresolved tensions. Secure your interior, relocate talent, and supply frontier cities before seeking a way to break the balance. Each power holds a different advantage, and unification remains an open struggle.'
WHERE id = 'ad220';
