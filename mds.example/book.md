# Tales of Argosa — правила игры и боя

Частное правило способности, предмета или существа уточняет общее.

## 1. Разрешение действий

- GM — мастер: описывает доступные персонажам обстоятельства, управляет NPC и разрешает действия. PC — персонаж игрока; игрок также может управлять наёмником или питомцем.
- Игрок описывает намерение и способ действия. GM определяет осуществимость, проверку, модификаторы и последствия. Очевидное действие происходит без броска; невозможное отклоняется; значимая неопределённость разрешается проверкой.
- GM окончательно толкует правила. Броски открытые. Баланс сил не гарантируется; допустимы переговоры, бегство, засады и использование окружения.
- Кости: `2d6+3` — сумма двух шестигранных кубиков плюс 3; `d66` — два d6 как цифры десятков и единиц (11–66); `d100` — 1–100 (00 = 100). Взрывной кубик: при максимуме бросить его ещё один раз и прибавить результат (только один раз на кубик). Деление округляется вниз, если прямо не указано иначе.

## 2. Характеристики и ресурсы

| Поле | Значение |
|---|---|
| Str | Сила: физическая мощь, ближние атаки и урон, переносимый груз |
| Dex | Ловкость: AC, скрытность, реакция, уклонение |
| Con | Телосложение: HP, выносливость, сопротивление ядам |
| Int | Интеллект: знания, заклинания, часть инициативы |
| Perc | Восприятие: обнаружение, дальние атаки и урон |
| Will | Воля: сопротивление влиянию, восстановление, мораль NPC |
| Cha | Харизма: социальные действия, лидерство |
| Init | Инициатива = floor((Dex + Int)/2), с учётом специальных бонусов |
| Luck | Удача: спасброски, великие манёвры, спасение союзников, отступление |
| HP | Текущие и максимальные очки здоровья |
| AC | Класс брони = 10 + бонус брони + Dex mod + бонус щита и прочие применимые бонусы |
| AB | Базовый бонус атаки класса; не путать с итоговым бонусом атаки |
| HD | Hit Dice: для PC равны уровню, для NPC указаны в статблоке |
| Rerolls | Ограниченный запас перебросов |
| DDM | Нарастающий риск опасной магии |

Модификатор характеристики (`mod`) по её значению: 3–4: −3; 5–6: −2; 7–8: −1; 9–12: 0; 13–14: +1; 15–16: +2; 17–18: +3; 19–20: +4; 21–22: +5. При снижении характеристики до нуля персонаж становится недееспособным. Luck не имеет такого модификатора.

### 2.1. Создание PC

По умолчанию: уровень 1; раса d12 (1–9 человек, 10 дворф, 11 эльф, 12 полурослик или полу-скорн); предыстория d66 даёт +1 к характеристике (макс. 16), навык и предмет. Бросить 3d6 семь раз по порядку Str, Dex, Con, Int, Perc, Will, Cha. Должны быть как минимум одна характеристика ≥15 и другая ≥13; при отсутствии повысить выбранные до нужных значений. Можно поменять местами две характеристики. Выбрать класс, применить его требования и способности, расовые бонусы, навыки и экипировку. Дубли навыков перебрасываются. Начальная Luck 11, DDM 1, Rerolls 2 для человека или 1 для иной расы. Death Save = 10 + max(0, Con mod, Will mod). Начальные HP = Con + бонус класса; HP растут только на этот бонус за каждый уровень. Максимальный уровень 9. При повышении уровня +1 к выбранной основной характеристике (макс. 16), не к Init/Luck. Новый навык на 2, 5, 8; согласованная с GM Unique Feature на 3, 6, 9. Доп. языки = Int mod, при −2/−3 неграмотность. Начальные предметы: факел, спальник, рацион на 5 дней, трутница, 10 sp, предметы класса и предыстории. Возраст 1d20+16; старые люди (1d10+60) −1 Str/Con, +1 Int/Will (макс. 16), +1 применение способности первого уровня в начале приключения.

### 2.2. Расы (если разрешены GM)

- Человек: при использовании других рас +1 к максимуму Rerolls и +1 к выбранной основной характеристике (макс. 16).
- Дворф: преимущество против яда и магии, положительная магия даёт половину эффекта, если делимо; Perc для поиска горсти серебра/золота или самоцвета в Close; Will для сопротивления жажде богатства или мести за обиду по решению GM.
- Эльф: преимущество Dex checks и защитных Luck (Dex); помеха Con checks и Luck (Con); 6 ч транса вместо сна, дозор с −3 Perc; возможны Will проверки на расовые склонности.
- Полурослик: преимущество скрытности, помеха Str проверкам кроме атак/урона; +1 начальная Luck, +1 AC без тяжёлой брони; союзники PC в пределах видимости/слышимости также +1 Luck (не складывается). Не владеет крупным оружием; длинный меч требует двух рук без бонуса двуручного хвата. Удвоенные расходы на жизнь, возможны Will проверки на любопытство/излишества.
- Полу-скорн: преимущество Str проверкам кроме атак/урона, против болезней/паразитов; помеха Int проверкам кроме магии и инициативы; +2 Death Save (не складывается с магическим +2); возможны Will проверки против стремления доминировать.
- Дворфы, эльфы и полу-скорны лучше видят при слабом свете, но не видят в полной темноте.

### 2.3. Навыки и перебросы

Навык не обязателен для большинства действий. Релевантный навык даёт +1 к порогу проверки (макс. 18) и разрешает тратить Reroll. `Str (Athletics)` — навык применим, но необязателен; `Dex (Acrobatics*)` — навык обязателен. GM может потребовать навык для Great Success, смягчить Terrible Failure или разрешить автоматический успех. Релевантная предыстория может разрешать Reroll по решению GM.

| Навык | Обычно | Применение |
|---|---|---|
| Acrobatics | Dex | Акробатика, прыжки, лазание, освобождение, вставание |
| Animal Lore | Int/Cha | Животные, верховая езда и бой, дрессировка |
| Apothecary | Int | Первая помощь, болезни, травмы, яды |
| Arcane Lore | Int | Магия, её обнаружение, магические существа |
| Athletics | Str/Con | Сила, захваты, толчки, плавание, бег |
| Deception | Cha | Ложь, маскировка, подделки |
| Detection | Perc | Обнаружение засад, скрытых целей, ловушек |
| Divine Lore | Int | Религия, обряды, божества и связанные существа |
| Gather Information | Cha/Int | Слухи, свидетели, поиски сведений |
| General Lore | Int | Общие знания |
| Leadership | Cha | Мораль, приказы, запугивание |
| Persuasion | Cha | Переговоры, убеждение |
| Sleight of Hand | Dex | Ловкость рук, скрытное применение предметов |
| Stealth | Dex | Скрытность, обычно против Perc (Detection) |
| Traps & Locks | Dex | Взлом и обезвреживание ловушек |
| Watercraft | Con/Int | Водный транспорт, плавание |
| Wilderness Lore | Int | Выживание, охота, следы |

Максимум Rerolls: уровни 1–3 = уровень, 4–6 = 4, 7–9 = 5; расовые бонусы отдельно. В начале приключения ресурс полный. Можно использовать после неудовлетворительного результата: проверка характеристики с навыком/релевантной предысторией, активация классовой способности, Luck, Death Save, Will восстановления после Short Rest. Обычная атака и урон НЕ перебрасываются за обычный Reroll без специальной способности. Не более одного Reroll на действие; при advantage/disadvantage перебрасывается только один из двух результатов.

## 3. Проверки

### 3.1. Attribute check: roll-under

`d20 <= значение характеристики + бонус навыка + ситуативные поправки` — успех. Не добавлять обычный Str mod / Dex mod и т.п. к проверяемой характеристике. Модифицированный порог максимум 18, если не оговорено иное. Натуральная 20 всегда провал. Незначительные обстоятельства обычно ±1–2 к порогу; существенные дают advantage/disadvantage. При advantage бросить 2d20 и выбрать лучший (для roll-under меньший), при disadvantage худший (больший). Для атак наоборот. GM решает, складываются ли поправки.

- Great Success (GS): бросок ≤ floor(базовая характеристика / 2).
- Terrible Failure (TF): бросок > floor(1.5 × базовая характеристика); натуральная 20 обычно TF.
- GS/TF определяются по базовому значению без навыка и ситуативных поправок. Особо сложное действие может требовать GS.
- Opposed check (contest): обе стороны бросают соответствующие проверки; выигрывает успешно прошедшая с наибольшим запасом (порог минус бросок). Ничья сохраняет положение либо требует переброса по решению GM. Если никто не преуспел, успешного победителя нет.
- Group check: все участники бросают; успех группы — строго больше половины успешных. При равенстве GM может использовать GS/TF или дополнительный Luck save провалившегося PC. Обычно бросают все, даже если итог уже ясен.
- Representative check: один бросок может представлять группу NPC.
- Consult the Bones: для разрешения внешней неопределённости допустим процентный бросок: 50% при равновероятных исходах, 75% для существенно более вероятного, 25% для менее вероятного.
- Повторить неудачную проверку обычно можно только при благоприятном изменении обстоятельств; решение GM.
- Montage: длительная сложная задача, нужно 6 успехов прежде чем накопится 3 (Moderate), 2 (Hard) или 1 (Very Hard) провала; GS/TF дают 2 соответствующих результата. PC действуют по очереди, не повторяя тот же подход. GM решает последствия и автоматические успехи от затрат ресурса.

### 3.2. Luck check / save

Для серьёзных внешних угроз (магия, яды, болезни, ловушки, способности монстров, серьёзная опасность), Major Exploit, Rescue, Party Retreat. В начале приключения Luck = 10 + ceil(level/2), с расовыми/классовыми изменениями. Проверка: `d20 <= текущая Luck + соответствующий mod + ситуативные поправки`. Например Luck (Dex) при Luck 11 и Dex mod +2: порог 13. Reroll всегда доступен при наличии. Натуральная 20 провал. Каждый успешный Luck roll уменьшает текущую Luck на 1 (минимум 5), неудачный не уменьшает. Эффект определяется правилом угрозы: избежать, ослабить и т.п. Oracle-использование Luck для внешних случайностей не уменьшает Luck. Долгий отдых восстанавливает 1 Luck. NPC Luck при успешном спасброске не уменьшается.

## 4. Встреча и порядок боя

Первоначальная реакция NPC: GM может определить её сам или бросить 2d6 по таблице Reac статблока. Общая таблица: 2–3 враждебность; 4–5 недружелюбие; 6–8 нейтральность/осторожность; 9–10 умеренное дружелюбие; 11–12 готовность помогать. Для влияния на NPC при неопределённости Cha (Persuasion/Leadership/Deception): GS — активное содействие, успех — помощь без значительного риска, провал — отказ/осложнение, TF — противодействие.

Раунд длится 3–6 секунд. **Инициатива общая для стороны, заново каждый раунд.**
- 1.До первого обычного раунда GM определяет Surprise: если сторона застала другую врасплох, получает дополнительный раунд. Первая атака из засады с преимуществом, физический AoE вместо этого накладывает помеху на Luck save.
- 2.Один PC делает `Init check` за всю группу. В следующих раундах роллер меняется по кругу либо по порядку GM. Успех: PC перед обычными врагами. GS: PC также перед Boss и Heavy. Провал: враги раньше PC.
- 3.PC, бросавший инициативу, действует первым из PC; остальные по кругу. GM определяет порядок NPC. В свой ход каждый имеет **одно действие (Action) и одно перемещение (Move)**. Исключения только по специальным правилам.
- 4.При необходимости проверяется мораль NPC.
- 5.Если бой не завершён, начинается новый раунд с новой проверки инициативы.

Delay: можно отложить ход, чтобы действовать после других. Ready Action: объявить действие и событие-триггер; действие происходит одновременно с триггером по решению GM. Если одновременно невозможно, Init check/contest определяет очерёдность. Если триггер не наступил, действие обычно теряется. Специальные действия вне хода (Rescue, Intercept, способности) не являются дополнительными произвольными ходами.

### Мораль

PC не обязаны делать проверки морали; наёмники и питомцы обязаны. GM определяет момент и модификаторы. Обычно Will check на группу однотипных NPC в конце раунда (или немедленно). Типичные триггеры: потеря лидера, половины группы, пугающая магия против нескольких союзников. При провале NPC обычно бегут или сдаются; выход из Melee может дать свободные атаки. По решению GM групповая Luck (Str или Perc) позволяет добить/взять в плен бегущих. PC может потратить Action на Rally NPC: Cha (Leadership), успех даёт новую проверку морали, GS автоматически возвращает в бой.

## 5. Перемещение

| Дистанция | Ориентир |
|---|---|
| Melee | Рукопашная, до ~5 ft |
| Close | Текущая комната, до ~30 ft |
| Far | Соседняя комната, до ~60 ft |
| Very Far | Далее, GM определяет число Move |

Normal: один Move до любой точки в Melee/Close; два Move до Far (второй вместо Action). Slow — половина, Fast — двойная, Very Fast — тройная или больше. Дистанции абстрактны, GM учитывает препятствия, рельеф, видимость и взаимное расположение. Открыть обычную дверь, взобраться по лестнице, скрытно двигаться можно как часть Move. Скрытность обычно Dex (Stealth) vs Perc (Detection) при наличии укрытия. Нельзя разбить один Move атакой/заклинанием посередине; исключение для летящих/верховых при движении в одном направлении. Допустимо Action до или после Move.

- **Charge:** Action + Move, до двойной обычной дистанции (минимум Close), чтобы войти в Melee с новым противником. +2 к ближней атаке (включая Extra/Second Attack); до следующего хода атакующие персонажа враги также +2 к атакам. Перегруженный не может Charge.
- **Intercept:** если не surprised, не в Melee, ещё не двигался в этот ход, а враг хочет переместиться в Close, можно попытаться перехватить. Init check (NPC Dex), до первого собственного хода в бою с помехой. Успех перемещает перехватчика в Melee с врагом до завершения его движения. Расходует Move этого хода.
- **Withdraw:** выйти из Melee активного врага — дать ему одну бесплатную ближнюю атаку.
- **Prone:** встать стоит Move, либо Luck (Dex) / иная проверка по GM (например Dex (Acrobatics*)).
- **Blocking:** существо размером с человека блокирует Melee-область; нельзя пройти, не устранив препятствие. Очень большие/малые могут игнорировать по GM.
- **Fall:** падение до Close наносит 3d6 и 1d12 Blunt Trauma. Luck (Dex) либо Dex (Acrobatics*) отменяет только Trauma, не HP damage. Более высокие падения — GM.

### Party Retreat

В начале раунда вся группа может предложить способ бегства. Если возможен — Group Luck check с поправками GM (например Dex mod, препятствия, бросить груз, переносить раненых). Успех: группа уходит, забирая недееспособных согласно заявленному способу; может начаться погоня. Провал: GM может разрешить успешно бросившим бежать отдельно. Повторить в следующем раунде можно.

Погоня: разрыв 1d4+3 абстрактных длин или GM; максимум 6 этапов. На каждом этапе обе стороны выбирают нового лидера (не повторять, пока все не были лидерами), opposed Con (Athletics); победившие закрывают/увеличивают разрыв на 1 (на 2 при GS или TF проигравших). Лидер PC бросает d20 Chase Event, GM определяет затронутых. Разрыв 0 — поймали; после 6 этапов или достаточно большого разрыва — ушли. События — в разделе Chase Event.

## 6. Действия и атаки

Действие: атака, заклинание, Dodge, выпить зелье, активировать предмет, убрать оружие, поднять предмет с земли или взять второй Move. Извлечение Battle Gear включено в Action использования. Сбросить предмет — бесплатно; убрать в ножны/поднять с земли — Action. Pack Gear обычно недоступно в бою. Взлом/обезвреживание обычно занимает больше одного Action, даже если проверка одна.

### 6.1. Атака и урон

- Melee PC: `d20 + AB класса + Str mod + поправки >= AC цели`. Требуется Melee либо Second Rank weapon при подходящей позиции. Урон `кость оружия + Str mod + бонусы`.
- Ranged PC: `d20 + AB класса + Perc mod + поправки >= AC цели`. Урон `кость оружия + Perc mod + бонусы`. В том числе метательное оружие.
- NPC/монстр: `d20 + HD` (макс. +12, исключения GM), урон строго по статблоку; не прибавлять ещё Str/Perc mod. Каждая атака из Attack(s) бросается отдельно.
- Урон вычитается из HP (не из AC); броня обычно влияет только на вероятность попадания. 0 HP — см. раздел 9. Для обычной атаки не требуется дополнительный спасбросок цели, если нет специального эффекта.
- **Critical Hit:** натуральная 20, или расширенный диапазон способности. PC наносит максимальный урон + ceil(level/2), прочие только максимальный урон. Взрывные кубики на крите не взрываются.
- **Fumble:** натуральная 1. Если цель в Melee с атакующим — одна бесплатная атака цели; если цель вдали и не в Melee — немедленная ответная атака готовым дальним/метательным оружием (если есть); если цель вдали в Melee с союзником атакующего — повторить неудачную атаку против случайного союзника в этой схватке.
- **Nat 19:** натуральная 19 даёт специальный эффект оружия/монстра в дополнение к обычному урону. Если эффект пересекается с критом — оба.  Если предлагается альтернатива Trauma, атакующий выбирает её вместо броска по таблице. Fighter Deadly Strikes расширяет и крит, и Nat 19 эффект.
- **Dodge:** Action; до начала следующего хода преимущество на защитные Dex и Luck (Dex), все атаки против уклоняющегося с помехой.

### 6.2. Модификаторы боя

| Ситуация | Эффект |
|---|---|
| Численное преимущество в Melee | +1 к атаке; при 3:1 и более +2 |
| Prone / Grabbed цель | +2 к атаке по ней |
| Prone / Grabbed атакующий | −2 к атаке (Prone только ближняя) |
| Стрелок в Melee | disadvantage |
| Стрельба по цели в Melee | цель получает Half Cover; промах — 33% переброс атаки по союзнику в этом Melee, если есть |
| Half Cover | +2 AC и Luck (Dex) цели |
| Three Quarters Cover | +4 AC и Luck (Dex) цели |
| Full Cover | Прямая атака невозможна, пока укрытие не обойдено |
| Near Blind | 33% шанс промаха |
| Blind | 66% шанс промаха, если известна позиция; иначе прямая атака невозможна |
| Невидимый атакующий / видящий против Blind | advantage |
| Стрельба сверх дальности | по решению GM, если допустима — disadvantage |
| Оружие вне разрешённых классом | GM может запретить или дать disadvantage/штраф |
| Попытка нокаута оружием | −2 атака; при 0 HP цель жива без сознания, обычно 1 HP через 2d6 минут. Безоружная — без штрафа |
| Прочие условия (возвышение, скользкий пол) | обычно ±1–2, GM решает складывание |

При плохой видимости проверка попадания дополняется процентным шансом промаха, а не заменяется им. AoE может игнорировать этот эффект по GM. Под водой колющее оружие нормально, режущее с помехой, дробящее неэффективно; стрелы работают до ~10 ft глубины. Задержка дыхания: вне боя Con раундов +1d4; в бою базово ceil(Con/3) раундов (правило дополнительного 1d4 указано для общей активности). После — Luck (Con) в конце каждого раунда или 0 HP. Летающий +1 атака по наземным, Skirmisher, атака в ходе однонаправленного Move; специальный Charge с двойным уроном по surprised цели.

### 6.3. Fighting Styles — опциональный раздел книги

- Single Weapon: одна свободная рука (может держать источник света), +1 Init и +1 Battle Gear slot.
- Two Weapon: Extra attack с помехой; GM может ограничить второе оружие d6 или менее. Щит как второе оружие 1d3+Str mod, все бонусы щита теряются до начала следующего хода.
- Unarmed: все владеют, 1d2+Str mod, Nat 19 Blunt Trauma 1d10; нокаут без штрафа.
- Two Handed: некоторые одноручные при хвате двумя руками дают +1 урон; крупные и луки требуют двух рук.
- Mounted: боевой скакун позволяет атаковать посреди однонаправленного Move и даёт Skirmisher (свободные атаки врагов из-за твоего перемещения с помехой); GM может разрешить атаку скакуна.
- При точном позиционировании GM может использовать +1 за flanking (союзник на противоположной стороне), иначе работает абстрактное численное преимущество.

## 7. Exploits — боевые манёвры

**Minor Exploit:** PC и NPC. Одна цель, краткий эффект, часть атаки, не вместо урона. Сначала попасть и нанести обычный урон, затем объявить манёвр; GM определяет осуществимость и проверку. Например opposed Str для захвата, толчка, сбивания с ног; opposed Dex для песка в глаза или обезоруживания. Incapacitating (например Stunned) обычно Major. Успех даёт заявленный эффект; провал закрывает дальнейшие Minor Exploits этого боя для данного участника; TF ещё и осложнение. Для случайного NPC манёвра d6: Grab, Push, Prone, Daze, Disarm, Blind.

**Major Exploit:** только PC. Может затронуть несколько целей, иметь серьёзные/постоянные последствия. Не увеличивает HP damage по одной цели. Мгновенно убить или вывести из строя одиночную цель можно лишь если её HD ≤ уровня PC. Boss/Heavy до Wounded иммунны. GM решает возможность с учётом ситуации, класса и навыков. Обычно сначала обычная успешная атака и урон (или другая релевантная проверка), затем заявление и Luck check с назначенными модификаторами. Успех — манёвр реализован, Luck −1; провал — дальнейшие Major Exploits в этом бою недоступны; TF — дополнительное осложнение.

**Rescue:** одна попытка на приключение для каждого PC, вне собственного хода, для защиты другого существа или предмета в Close; только один PC на конкретное событие. Объяснить способ вмешательства; GM подтверждает возможность и условия (принять удар, лишиться следующего Action, сломать оружие и т.п.). Init check, затем Luck check (часто Dex/Str mod). Успех отменяет/обращает событие по решению GM, Luck −1. Ресурс Rescue расходуется даже при неудаче; TF — осложнение. Encumbered не может Rescue. Способности могут изменять эту процедуру.

## 8. Состояния

| Состояние | Правило |
|---|---|
| Blind | 66% промаха при известных координатах; видящие атакуют с advantage |
| Near Blind | 33% промаха |
| Burning | 1d6 урона в начале хода; Will check, чтобы делать что-либо кроме тушения (Action, обычно автоматически). Косметические шрамы при Injuries заменяются серьёзными |
| Dazed | Следующее Action последнее в инициативе; до него нет свободных атак на уход/fumble |
| Encumbered | Помеха Athletics, Acrobatics, Chases, Party Retreat; нельзя Charge/Rescue |
| Fatigued | −1 Con за каждый случай; Encumbered до 6 часов сна; без сна помеха всем проверкам на следующий день до сна |
| Grabbed | −2 атака; против него +2; нельзя перемещаться до освобождения (opposed Str, no action) |
| Helpless | Не защищается, может быть убит одним Melee Action (иногда дальним по GM) |
| Prone | −2 ближняя атака; против него +2 ближняя атака; вставание см. Move |
| Starving | −1 Str и Con в день, смерть при 0; еда/вода снимает, потерянные пункты восстанавливаются отдельно |
| Stunned | Теряет следующее Action (не обязательно весь ход) |
| Wounded | HP ≤ половины максимальных; видимые травмы, триггер способностей; само по себе без универсального штрафа |

## 9. Ранения, смерть, восстановление

HP отражают не только физические раны, но и боевой дух, усталость, опыт. При HP ≤ половины — Wounded. При 0 HP NPC обычно умирает, PC без сознания (Dead или Dying пока неизвестно). Отрицательные HP игнорируются. Death Save PC делают после боя, если тело найдено и осмотрено.

Death Save: `d20 <= 10 + max(0, Con mod, Will mod) + специальные бонусы`. Reroll разрешён. Любая лечебная магия до этой проверки даёт +2 к Death Save (не складывается, HP не восстанавливает). Успех — Dying; провал или тело не найдено — Dead. Dying: соседний союзник оказывает помощь (перевязка, магия и т.п.) при отсутствии непосредственной опасности; через 1d3 минуты PC восстанавливается до 1 HP. Магическое лечение даёт дополнительные HP, но также требует 1d3 минуты. Бросить d20 по Injuries & Setbacks. Smelling Salts после успешного Death Save — 1 HP за 1 раунд вместо 1d3 минут. Травмы из Nat 19 могут происходить независимо от достижения 0 HP; применяются по таблице соответствующего типа.

**Short Rest:** после значимого боя по GM несколько минут (можно спокойно идти или ехать). Две Will checks; на каждую успешную выбрать одно: половина потерянных HP; 1 применение истраченной классовой способности; 1 Reroll; при GS — также доступен вариант 1 пункт потерянной характеристики, кроме Luck. Два выбора HP восстанавливают суммарно три четверти потерь (округление вниз). Rerolls доступны на этих проверках. Healer's Kit (2 использования): потратить 1 при отдыхе, Int (Apothecary); успех превращает одну неудачную Will recovery check пациента в успех. Один пациент на лечащего за отдых, включая себя.

**Sleep:** ≥6 ч сна за ночь +1 HP, в безопасном комфортном месте +2; GM может отменить при болезни, нехватке еды/воды и т.п. **Long Rest:** 7 дней преимущественно спокойной деятельности в безопасном месте, бой/тяжёлая деятельность продлевают на день; GM может сократить в комфортном месте. Полностью HP, классовые применения, Rerolls, потери характеристик кроме Luck; Luck +1 до максимума. Постоянные/особые травмы лечатся по своим правилам.

## 10. Экипировка

Слоты = Str (мин. 10), первая половина Battle Gear (округлить вниз), вторая Pack Gear (вверх). Предмет примерно размером с меч занимает слот; двуручный — 2; лук/арбалет/праща — 1 плюс отдельный слот для боеприпасов; надетая одежда/броня не занимают. Небольшие вещи и комплекты из 5 могут занимать один слот, до 200 монет в слоте. Нагрузка свыше Str — Encumbered; максимум вдвое Str. Учитывать занятые руки. Животные вроде лошади несут 20 слотов.

| Броня | AC | Особенности |
|---|---:|---|
| Нет | +0 | — |
| Light | +1 | без штрафов |
| Medium | +3 | −2 скрытность и плавание |
| Heavy | +5 | как Medium, плюс −2 бег/лазание, игнорирует отрицательный Dex mod к AC |
| Shield | +1 | один раз за приключение отменить направленную атаку/урон, щит уничтожается; магический/адамантиновый не уничтожается, но эта функция недоступна до ремонта за 50 sp; обычно сохраняет +1 AC |

### Оружие (урон до модификатора, Nat 19 — в дополнение)

B = Blade Trauma, C = Blunt Trauma, M = Missile Trauma. Звёздочка означает выбор альтернативы вместо травмы.

| Оружие | Damage | Метание/дальность | Nat 19 | Свойства |
|---|---|---|---|---|
| Battle axe | d8 | — | B d8+4 | +1 урон двумя руками |
| Light axe | d6 | Close | B d12 | — |
| Club | d6 | — | C d10 | — |
| Dagger | d4 | Close | B d10 | +2 Init, скрываемый |
| Flail | d8 | — | C d12* | trip/disarm |
| Great axe / great sword | d12 | — | B d8+4 | 2 руки, −2 Init |
| Great hammer | d12 | — | C d8+4 | 2 руки, −2 Init |
| Heavy hammer / heavy mace | d8 | — | C d10+2* | +1 урон двумя руками; push/prone |
| Light hammer / light mace | d6 | Close | C d10* | push/prone |
| Lance | 2d4+1 | — | impale/push/prone | только верхом, двойной урон Charge |
| Polearm | d10 | — | B d6+6 | 2 руки, −2 Init, Second Rank |
| Rapier | d8 | — | B d12 | +2 Init |
| Spear | d6+1 | Far | B d12 | +1 урон двумя руками, Second Rank |
| Staff | d6 | — | C d12 | +1 урон двумя руками, Second Rank |
| Bastard sword / longsword | d8 | — | B d10+2* | +1 урон двумя руками, disarm |
| Shortsword | d6 | — | B d12* | +2 Init, disarm |
| Whip | d4 | — | trip/pull/disarm | Second Rank |
| Long bow | d8 | Very Far | M d12 | 2 руки |
| Short bow | d6 | Very Far | M d10 | 2 руки, можно верхом |
| Heavy crossbow | 2d8 | Very Far | M d10+2 | 2 руки, Action перезарядки |
| Light crossbow | 2d4+1 | Far | M d10 | 1 рука стрелять, 2 заряжать, Action перезарядки |
| Javelin | d6 | Far | M d10+2 | в Melee вместо M — B |
| Sling | d4 | Very Far | C d10 | 1 рука стрелять, 2 заряжать |

Second Rank: атаковать из-за союзника в Melee с целью; атакующий сам обычно не в Melee цели (исключения длинная досягаемость/GM). Арбалет: если во время раунда перезарядки получен урон, действие перезарядки теряется. Бонусы +2 Init однотипных клинков/митрила не складываются. Если боеприпасы не считаются поштучно, после боя с использованием оружия шанс x-in-6 остаться с боеприпасами ещё на один бой: первый раз 1/6, увеличивается на 1 за бой, сбрасывается до 1 при пополнении.

Особые металлы: Cold Iron пробивает сопротивление демонов/нежити; Silvered — ликантропов/аберраций; Mithral +2 Init и слабое свечение Melee (Near Blind); Adamantine +1 урон, advantage против поломки. Свойства обычно не комбинируются. Обычный ремонт — несколько часов и половина стоимости предмета.

Боевые предметы: Fire Pot — метательное Far, +2 атака, взрыв Melee area, 1d10 урон, Nat 19 Luck (Con) или Burning; дым Near Blind на 1 раунд. Acid — Close, 1d8 acid damage. Caltrops — Melee область, Dex check или сниженная скорость до Action обработки ног. Antitoxin — в течение минуты после отравления вторая Luck save или иной эффект GM (не возвращает потерянные HP/характеристики); заранее действует 2d6 раундов. Poison наносится Action, действует до удара или 1 минуты. Trollblood Ointment — +1 HP/раунд 5 раундов, кислота/огонь прекращают, максимум раз в день, не лечит persistent injuries. Poppy Milk подавляет одну травму на 2 часа, −1 Perc/Will/Int, 20% Addiction. Факел 1 час Close, фонарь 6 ч на фляге масла Close, направленный фонарь Far узким лучом.

## 11. Классы

| Класс | HP max | AB по уровням 1–9 | Оружие | Броня |
|---|---|---|---|---|
| Artificer | Con+level | 0/1/2/2/3/4/5/5/6 | одноручное, light crossbow, sling, изобретения | Light/Medium |
| Barbarian | Con+2level | 1/2/3/4/5/6/7/8/9 | всё кроме арбалетов | Light/Medium/Shield |
| Bard | Con+2level | 0/1/2/2/3/4/5/5/6 | всё | Light/Medium/Shield |
| Cultist | Con+2level | 0/1/2/2/3/4/5/5/6 | дробящее и священное культу | Light/Medium/Shield |
| Fighter | Con+3level | 1/2/3/4/5/6/7/8/9 | всё | всё |
| Magic User | Con+level | 0/1/2/2/3/4/5/5/6 | одноручное, light crossbow, sling | Light |
| Monk | Con+2level | 0/1/2/2/3/4/5/5/6 | spear, shortsword, dagger, staff, short bow, sling | Light |
| Ranger | Con+2level | 1/1/2/2/3/4/5/5/6 | одноручное, всё дальнее кроме heavy crossbow | Light/Medium |
| Rogue | Con+2level | 0/1/2/2/3/4/5/5/6 | одноручное, light crossbow, short bow, sling | Light |

У всех классов +1 AC на 4 и ещё +1 на 8 согласно таблицам класса; общие повышения навыков/Unique Feature выше. Большинство основных активных способностей имеют общий запас применений = level на начало приключения (не отдельный запас для каждого варианта); восстанавливаются отдыхом. Варианты, обозначенные always active, не тратят ресурс. Знать способность и иметь её применение — разные вещи. Подробности классов приведены ниже.

Second Attack: при Action атаки две атаки вместо одной. Для классов с этой способностью при Two Weapon Fighting не даётся вторая Extra attack.

### Artificer
Int ≥15. Gear: Heavy Hammer, Leather, Toolkit. Skills: Apothecary, General Lore; d12 ×3: Acrobatics, Animal Lore, Athletics, Deception, Detection, Divine Lore, Gather Information, Persuasion, Watercraft, Sleight of Hand, Stealth, Traps & Locks.
Alchemy & Mechanica: learn Int mod inventions (d12) at L1; +1 chosen/level. Uses = level/adventure; expend as part of normal Action unless specified; maximum Int mod activations/day; Int activation checks allow Reroll.
- 1 Black Powder Weapon: unique two-handed prototype, Far, 4d4 exploding, Nat 19 Missile Trauma d8+4. Reload as crossbow; loud; fumble → unusable except as club until repaired. No use cost. Replace in Downtime.
- 2 Chaintooth Weapon: unique two-handed melee prototype, 2d4+1 exploding, Nat 19 Blade Trauma d6+6. Loud; fumble → club until repaired. No use cost. Replace in Downtime.
- 3 Breathing Mask: Action or response to gas; Int check → immune to gas and breathe underwater 2d6 min; GM may allow shared air (divide duration by users).
- 4 Corroding Spray: destroy one metal object in Melee; carried object: Luck(Dex) resists. Magical/special metal immune.
- 5 Flash Rig: when hit in melee by sight-based enemy, Int check → 66% miss chance.
- 6 Fume Flask: Action, Far, Close area, choose Dark Slumber/Fetid Fog/Place of Perfect Night, nonmagical, 2d6 min. Int check; failure centers on self. Normally no attack roll.
- 7 Hellfire Glass: Action, Close, Melee area, exploding 2d4 + d4 per odd level above 1; no save. Int check; failure centers on self. Cannot use while in Melee with enemy. May set trap; cannot recover use while trap persists. Normally no attack roll.
- 8 Ironward: on metal attack hit, Int check → deflect. Loud; breaks stealth.
- 9 Thunder Gauntlet: Action, one Melee target hurled up to Close; Luck(Con) resists. d8 if hits hard surface. Int check; failure Stunned self. Larger/fixed objects normally immune. May launch self.
- 10 Truth Serum: injected/ingested target answers honestly 2d6 rounds; Luck(Will) resists.
- 11 Mutagen: one active at a time; roll d8, 2d6 rounds. On expiry Int check or Toxin Trauma d12 for d6 h.
- 12 Xray Goggles: Int check, see through objects up to Close for 1 round; thin lead blocks.
Mutagen d8: 1 Str=17; 2 Dex=17; 3 both=17; 4 Action spit poison at one Close target, Luck(Con) or paralyzed d4 h (unused spit inert on expiry); 5 Melee fumes, all creatures Luck(Con) or Blind d4 rounds; 6 Hunger for Blood self; 7 heal d10 HP end of each own turn, stops at 0 HP; 8 physical damage −5 (min 1).
L2 Troubleshooter: Int mod uses/adventure; toolkit + Int check (Reroll); improvise temporary feasible device/mixture, max d4 h. GM determines time, modifiers, possible Luck −1 for complex items.
L5 Major Breakthrough: Field Repair once/adventure, d6×10 min with tools; Replacement Limb during Downtime ≥1000 sp, removes limb injury penalties, permanent Dex−1, max HP+2, max one per subject; one new custom invention during Downtime, GM agreement.
L7 Supercharged: spend Reroll to reroll any/all invention damage dice, number of targets, or Mutagen result.

### Barbarian
Con ≥13. Gear: Great Axe, Hide. Skills: Athletics, Wilderness Lore; d10 ×3: Acrobatics, Animal Lore, Deception, Detection, Divine Lore, Gather Info, Leadership, Persuasion, Watercraft, Stealth.
L1 Wild Born: adv Wilderness Lore; Light armor +3 AC (not +1); ignore Medium armor skill penalties.
Ferocious Rage: uses = level/adventure; spend one as part of Action unless specified; choose one; Con activation checks allow Reroll.
- +2 melee attack, melee damage and Luck rolls; reroll fumbled attacks; lasts Con mod rounds.
- Reroll failed Str check for physical power (not attacks), no Reroll cost.
- When damaged, halve damage; once/combat.
- After melee weapon damage, Con check → relevant Trauma roll; once/target.
- On adverse mental effect, Con check → negate (not Madness).
L2 Sixth Sense: surprised/ambushed → Con check (Reroll); GS → act normally.
L5 Second Attack, crit 19–20. L7 Killer Instinct: reduce target to ≤9 HP → 0 HP instead.

### Bard
Key Cha. Gear: Spear, Chain shirt, optional instrument. Skills: Persuasion, Deception, General Lore; d10 ×3: Apothecary, Arcane Lore, Athletics, Detection, Divine Lore, Gather Info, Leadership, Stealth, Watercraft, Traps & Locks.
L1 Silver Tongued: adv Gather Info, entertainment/inspiration, either Persuasion or Deception (choose).
Inspire Greatness: uses = level/adventure; no Action, anytime; ally within Far must see/hear bard. Choose one:
- Apply Cha mod bonus to one roll (not Trauma), including after seeing roll. Own roll allowed if ally seen/heard within Far; GM decides stacking/eligible rolls.
- Ally affected by ongoing adverse magic ≥1 round: second Luck save → end effect, Luck−2 on success. Not instant/permanent effects; once/round or effect.
- Ally reduced to 0 HP: immediate melee/ranged attack against opponent; simultaneous, ally still reduced to 0 HP.
L2 Bardic Knowledge: Cha check to understand a few unknown-language words; Cha instead of Int for history, culture, legends, etiquette.
L5 Rallying Shout: crit 19–20. Spend Reroll to reroll missed attack of ally within Far seeing/hearing bard; own attack allowed if ally seen/heard within Far. Once/round.
L7 Warlord: ally within Close seeing/hearing bard rerolls fumble automatically; own fumble also if ally seen/heard within Close; no Reroll cost.

### Cultist
Key Will. Gear: Heavy Mace, Chain shirt, holy symbol. Skills: Apothecary, Divine Lore; d10 ×3: Arcane Lore, Athletics, Deception, Detection, Gather Info, General Lore, Persuasion, Watercraft, Stealth, Wilderness Lore.
Blessings: choose patron; learn Will mod blessings (d12) at L1, +1 chosen/level. Uses = level/adventure; divine casting rules apply.
- 1 Blessed Weapon: touch one weapon, magical and +1 attack, d6×10 min; no Action.
- 2 Holy Smite: on melee hit, max weapon damage + level instead of damage roll; magical; no Action; once/combat.
- 3 Sense Abomination: detect Undead, Demons, Aberrant Terrors and direction, Far, 2d6 min.
- 4 Turning: holy symbol, 1d8+level Undead/Aberrations/Demons in Far. HD < level/2 destroyed; HD ≤ level Luck(Will) or flee d6×10 min; HD > level immune.
- 5 Watched Over: self + PC allies Close gain +1 AC while cultist HP>0 and no Atonement required; passive, no use cost.
- 6 Divine Word: one creature Close, command ≤3 words for ≤1 round, cannot directly incapacitate/kill; Luck(Will) negates.
- 7–12 Spell-like Blessing: 7 Mend Flesh; 8 Cleansing Charm; 9 Light of Soliri; 10 Pierce the Veil; 11 Sever Arcarnum; 12 Abjure the Unnatural. Each known spell-like blessing ≤ Will mod times/day.
L1 Sacred Lore: may use Will instead of Int on Divine Lore checks. L2 Child of the Gods: max Luck+1. L5 Second Attack. L7 Church Militant: crit 19–20.

#### Patron Benefits and Tenets
- Argona: foster hope; aid sick/injured; fight for those who cannot fight for themselves; embrace toil and prosper; celebrate good works. Will for Apothecary; extra spell-like options Elemental Ward, None Shall Pass.
- Baal: pray for departed; heed suffering; end those deserving death; purge undead/demons; stifle disease; repurpose decaying things. Shadow of Death: on melee crit, living target with HD ≤ level dies, no save, magical, DDM check; may decline. Extra Riddle of Bones, Bestial Communion (vermin/crows/ravens), Glimpse the True Gods.
- Graxus: test mettle; live boldly; finish foes without hesitation; honour iron and steel; bring glory. Choose all melee weapons or heavy armour; Rerolls for melee attack and damage.
- Shennog: exchange secrets; trickery; delve dark places; embrace mystery; consort with mad and un-mad; find comfort at night. Will for Stealth or Deception (choose one); extra Mask of Many Faces, Place of Perfect Night, Strange Joining.
- Soliri: venerate sun/flame; explore wilds; give to and take from earth; reject luxuries; destroy abominations. Will for Wilderness Lore; extra Bestial Communion, One with the Deep, Thunderous Invocation.
- Wodon: keep word; justice; learn; preserve lore/relics; appreciate art. Will for General Lore; Hammer of Judgment: after successful melee hit, spend Reroll to knock Prone and Blind until end of target's next turn, no save, once per target, no DDM. Extra Witchblade, Whispers of the Watchers.

### Fighter
Key Str. Gear: Longsword or Spear, Chain shirt, Shield. Skills: Leadership, Athletics; d12 ×3: Acrobatics, Animal Lore, Apothecary, Deception, Detection, Gather Info, General Lore, Persuasion, Watercraft, Stealth, Traps & Locks, Wilderness Lore.
L1 Deadly Strikes: weapon crit 19–20; Nat 19 effect also on crit.
Adaptable: learn Str mod stances (d12) at L1, +1 chosen/level; uses = level/adventure. Choose default stance at L1, may change on level-up; active except when switched. Spend use as part of Action to switch until combat ends. Only current stance applies. Stow gear as part of Action if swapping. Revert to default during own turn for free.
- 1 Charger: no +2 enemy attack bonus from Charge; on hit, Luck(Str) or target Prone and/or pushed short distance.
- 2 Dual Weapons: each missed Extra attack gives cumulative +1 to later Extra attacks until hit.
- 3 Long Reach: Second Rank weapon, free melee attack when first engaging foe, once/battle total.
- 4 Opportunist: reduce foe to 0 HP via melee/thrown attack → immediate melee/thrown attack; may activate on kill, no Action during own turn; once/round.
- 5 Protector: automatic Rescue Init success; shield +2 AC instead of +1.
- 6 Ranged: ignore target cover AC; no reroll against ally on ranged/thrown miss.
- 7 Single Weapon: one-handed + free hand (light allowed), +2 Init, defensive Luck(Dex), Party Retreat.
- 8 Two Hander: adv damage rolls for melee weapon wielded two-handed.
- 9 Unarmed: d6 instead of d2; Nat 19 may grab/disarm.
- 10 Brutal: +2 to melee Nat 19 Trauma rolls; nonstacking.
- 11 Rearguard: can activate start of round before turn; all party adv Party Retreat tests.
- 12 Expert Guard: weapon fumbles become ordinary misses; may activate on fumble.
L2 Supplies: add d4 related mundane items, GM limits cost/size; once until resupply at settlement. L5 Second Attack. L7 Master of Arms: weapon crit 18–20; on melee hit against fighter spend Reroll for 50% chance to negate (GM may exclude surprise/huge monsters).

### Magic User
Key Int. Gear: Spellbook, Longsword, Leather. Skills: Arcane Lore, Apothecary; d10 ×3: Animal Lore, Deception, Detection, Divine Lore, Gather Info, General Lore, Persuasion, Watercraft, Stealth, Wilderness Lore.
Spellcraft: learn Int mod spells (d100) at L1; +1 spell/level via Magical Research in Downtime. Uses = level/adventure, one per attempt. Without spellbook, eventually lose casting ability or suffer consequences (GM).
L1 Sense Magic: Int mod uses/adventure; Action, Int(Arcane Lore*), line of sight Close; success detect presence/location, GS general type; illusions undetectable. Failure locks ability until 6 h sleep.
L2 Mental Apparatus: wear crafted headgear (50 sp) openly, adv resist mental effects except Madness; only works for Magic Users. Replace in Downtime.
L5 Veil Amulet (100 sp): wear openly, spend Reroll to reroll DDM effect; only Magic Users. Replace in Downtime.
L7 Battle Foci (200 sp): wield crafted wand/staff/sword, spend Reroll to reroll any/all spell damage dice or number of targets; replace in Downtime.

### Monk
Key Will, Dex. Gear: Staff, Leather, Healer’s Kit. Skills: Acrobatics, Apothecary, Athletics; d10 ×3: Arcane Lore, Deception, Detection, Divine Lore, General Lore, Persuasion, Watercraft, Stealth, Traps & Locks, Wilderness Lore.
Martial Arts: unarmed d6, Nat 19 Blunt Trauma d12; may use Dex mod instead of Str mod for armed/unarmed melee attack and damage; unarmed Extra attack as Two Weapon Fighting without disadvantage.
Techniques: learn Will mod (d12) at L1, +1 chosen/level; uses = level/adventure; spend as part of normal Action unless specified; Will activation checks allow Reroll.
- 1 Formless Water: +Will mod to AC, Luck(Dex), defensive Dex checks until start of next turn; may activate after targeted/hit.
- 2 Spirit Strike: melee attacks magical, crit 19–20, suppress target regen; 2d6 rounds.
- 3 Moon Shields Sun: when hit by nonmagical ranged attack, Will check → miss; no crit deflection; once/round.
- 4 Heaven’s Leap: jump Close in any direction (GM may require launch point); Skirmisher until end of turn.
- 5 Strength of One: Str 19 for one Action.
- 6 Mind over Matter: delay one persistent physical injury until next Long Rest; only one at a time.
- 7 Purity of Self: on disease/poison (incl magic), Will check → negate.
- 8 Moment of Clarity: ignore visibility penalties until end of next turn; Will check pinpoints invisible/hidden foes in Far.
- 9 Perfection of Will: substitute Will check for required Luck(Will) save.
- 10 Fork the River: on melee damage, Will check → transfer damage to other enemy in Melee of monk or attacker; once/round.
- 11 Dream Sight: Will check → Pierce the Veil, nonmagical.
- 12 Iron Fist: living target Melee Luck(Will) or Stunned; large bonus, very large may be immune (GM).
L2 Open Hand Versatility: unarmed Nat 19 may grab, trip, disarm or push short distance. L5 Spirit Warrior: unarmed d10; Open Hand Versatility Nat 19–20; once/adventure after meditation spend Reroll for useful insight; once/adventure during own turn spend Reroll + Will check to end one magical effect on self only. L7 Counterattack: after enemy damage, spend Reroll to make one unarmed attack against foe, once/round.

### Ranger
Key Perc. Gear: Longbow, Quiver, Shortsword, Leather. Skills: Animal Lore, Wilderness Lore, Stealth; d10 ×3: Acrobatics, Athletics, Apothecary, Deception, Detection, Divine Lore, General Lore, Persuasion, Watercraft, Traps & Locks.
Beast Companion L1: moderate-sized animal; replace during Downtime. Max HP of base statblock +2 per ranger level; attack bonus and crit damage based on ranger level; AC + Perc mod; one suitable skill; Luck = ranger current Luck (successful beast saves do not lower ranger Luck); PC rules for Death Save, injuries, healing; morale only exceptional circumstances; shares ranger Rerolls. Communicate via sounds, gestures, touch.
- Wolf: AC11+Perc mod, HD1+2, Bite d8; Nat 19 Prone, Str contest to stand. S15 D13 C16 I5 P14 W13 Ch7; Move Far; adv tracking; additional +1 attack when outnumbering.
- Viper: AC12+Perc mod, HD d6, Bite d3 + poison d8 (Luck(Con) negates poison); Nat 19 strong dose 3d6. S10 D17 C14 I5 P13 W14 Ch6; Climb Close; squeeze small spaces; detect body heat Close.
- Owl: AC12+Perc mod, d6 HP, Rake d4+1; Nat 19 target Blind until end of its next turn. S7 D16 C12 I6 P16 W15 Ch8; Fly Very Far; adv sight Perc, minimal-light vision.
Rangercraft: learn Perc mod (d12) at L1, +1 chosen/level; uses = level/adventure; spend as part of normal Action unless specified; Perc activation checks allow Reroll.
- 1 Animal Ken: detailed exchange with beast; Perc check for complex info (GM).
- 2 Antitoxin Draught: Melee target gets Antitoxin; restore d4 poison-lost attribute points over d6 h.
- 3 Instinctive Rescue: beast rescues ranger/ally if possible; beast Dex + ranger Perc checks, no Luck; once/adventure.
- 4 Nature’s Venom: after weapon hit, 75% target Dazed; Poison effect.
- 5 Off Hand Adept: before Extra attack, remove Two Weapon disadvantage this turn.
- 6 Cover Fire: self/ally hit by ranged attack → reroll attack, keep lower result. Ranger must have ranged/thrown weapon and attacker within range.
- 7 Ranger’s Ointment: one Melee target adv resist cold/heat/fire/lightning (incl magic), d6+6 h.
- 8 Seasoned Explorer: Perc not Int for Wilderness Lore, passive no use cost.
- 9 Sharpshooter: before ranged damage, Perc check → critical damage; once/combat.
- 10 Trackless: self and beast leave no tracks, ignore armour penalties, stealth without speed reduction; d6×10 min.
- 11 Slip Away: Skirmisher until end of next turn.
- 12 Healing Salve: during Short Rest, self + up to 8 allies regain Perc mod HP, independent of recovery benefits; once/rest.
L2 Steady Shot: ignore cover AC on ranged attacks; no reroll against ally on miss. L5 Second Attack. L7 Master Hunter: ranged crit 19–20; beast reduces all damage by 2 (min1), gains Skirmisher (or +1 AC if already has).

### Rogue
Key Dex. Gear: Shortsword, Dagger, Leather, Thieves’ Tools. Skills: Stealth, Sleight of Hand, Traps & Locks; d10 ×3: Acrobatics, Apothecary, Arcane Lore, Deception, Detection, Divine Lore, Gather Info, General Lore, Persuasion, Watercraft.
L1 Backstab: melee against surprised target, once/turn, +4 attack and +d8 damage (+3d6 at L5). Finisher: on melee hit against Wounded target, add Backstab damage once/target.
Tricks: learn Dex mod (d12) at L1, +1 chosen/level; uses = level/adventure; spend as part of normal Action unless specified; Dex activation checks allow Reroll. Other classes cannot effectively use rogue tools.
- 1 Cat’s Grace: turn failed climbing/acrobatics/falling check/save into success (GM).
- 2 Choking Dust: d4 Melee targets Luck(Con) or mute d4 rounds.
- 3 Blind Sense: Blind→Near Blind or negate Near Blind, d6×10 min.
- 4 Flash Powder: d4 Melee targets Luck(Dex) or Blind until end of their next turn.
- 5 Glue Pot: one Far target Luck(Str) or Grabbed (Str14).
- 6 Hidden Blade: reroll failed melee attack.
- 7 Quick Reflexes: reroll Init check, keep better.
- 8 Rapid Dose: apply one poison dose or drink potion/similar.
- 9 Slippery Mind: against magical mind control/reading/location, Will check to fool/mislead/negate; 2d6 min.
- 10 Smoke Bomb: throw Far, Close area Blind + blocked LOS; disperses d4 rounds.
- 11 Unseen Whip: one Melee target Luck(Dex) or trip/pull short distance/disarm.
- 12 Recon Leader: ally Close fails stealth roll → reroll, keep better.
L2 Skirmisher: enemy free attacks due to rogue movement at disadvantage. L7 Lethal Precision: spend Reroll to reroll any/all Backstab damage dice or number of targets affected by trick.

## 12. Магия

### Заклинания

Требуется известное заклинание, доступное применение способности, Action, чёткая речь, хотя бы одна свободная рука, линия видимости и дальность. Скрытное колдовство может потребовать Dex (Sleight of Hand*) vs Perc (Detection). Int (Arcane Lore) check: GS усиленный эффект по описанию, успех обычный эффект, провал заклинание не срабатывает, TF не срабатывает и автоматически DDM effect. На любую попытку, даже провальную, проверить DDM (при TF эффект уже гарантирован). Одинаковое заклинание нельзя применять более Int mod раз в день; требуется изучать spellbook ночью. Применение Spellcraft расходуется на попытку, не только успех. У каждого заклинания свои цели, урон, спасбросок, длительность и GS — см. раздел «Заклинания». Нельзя выводить механику по одному названию заклинания. Окончить действующее заклинание можно Action; смерть/бессознательность заклинателя обычно прекращают его эффекты. Иллюзии могут подделывать зрение, слух, вкус, запах, температуру, но не осязание, не наносят прямой урон; проверка Int для распознания по GM. Arcane Lore* позволяет за несколько минут Int проверить наличие магии Close, кроме иллюзий. Телепортация, путешествие во времени, воскрешение, лечение Madness/Addiction недоступны обычной смертной магии.

### Dark & Dangerous Magic (DDM)

Счётчик начинается с 1. DDM die: уровни 1–3 d8; 4–6 d10; 7–9 d12; магические предметы d20. При каждой попытке использовать магию, благословение без Favour или активный магический предмет бросить этот кубик. Если результат ≤ текущего счётчика DDM, возникает дополнительный эффект: d100 по таблице DDM (или Divine Rebuke); счётчик сбрасывается до 1. Иначе счётчик +1. TF проверки колдовства сразу вызывает эффект и сброс. Сам DDM не отменяет успешно сработавшее заклинание, если не указано иное. Постоянные пассивные магические бонусы не требуют DDM. Счётчик также сбрасывается в начале нового приключения. DDM/DR обычно самоподдерживающиеся, минимум 1 минута, не снимаются досрочно обычной магией.

### Divine Blessings / Favour

Cultist выбирает покровителя и Tenets; Favour — бинарный ресурс, не накапливается. GM дарует его за соблюдение/воплощение Tenets; нарушение лишает Favour, иногда Luck (Cha), систематические нарушения могут блокировать благословения. Требующий Atonement Rebuke не даёт получить Favour до искупления. Для Blessing — речь, видимость, обычно Action, использование общего запаса Blessings. При расходовании Favour благословение автоматически успешно, для spell-like эффекта Will (Divine Lore*) определяет степень успеха; провал считается обычным успехом. Без Favour — Will (Divine Lore*) как spell casting, вместо DDM effect бросать Divine Rebuke. Spell-like Blessing не более Will mod раз в день на конкретное благословение. Некоторые благословения не требуют Action или пассивны, см. профиль класса.

## 13. Противники

Статблок NPC: `#` обычное число встречаемых, `AC`, `HD`, Attack(s) и их готовый урон, Nat 19, `S D C I P W Ch L` (Str Dex Con Int Perc Will Cha Luck), Move, Reac, Special Abilities. HP = HD × d8 (бросить столько кубиков) плюс указанные добавки; HD меньше 1 или специальные формулы HP по статблоку. Attack Bonus = HD (макс. +12, кроме отдельных Boss). Не применять повторно модификаторы характеристик к урону и атаке NPC. Luck NPC не уменьшается от успешных спасбросков. Способности обычно Action, число в скобках — общий лимит применений за встречу; Recharge восстанавливается по указанному условию (процент — в начале хода). Для NPC magic использовать Int статблока или отдельный Int spells. Эффекты на основе уровня ограничены 10, если GM не определил иначе.

| HD | Ориентир AC | Ориентир damage | Luck |
|---|---:|---|---:|
| <1 | 11 | d6 | 3 |
| 1 | 11 | d8 | 4 |
| 2 | 12 | d8 | 5 |
| 3 | 12 | d10 | 6 |
| 4 | 13 | 2d6 | 7 |
| 5 | 13 | 2d6 | 8 |
| 6 | 14 | 2d8 | 8 |
| 7–8 | 14 | 2d8 | 9 |
| 9–10 | 15 | 2d10 | 10 |
| 11–12 | 16 | 3d8 | 12 |
| 13–14 | 17 | 3d8 | 13 |
| 15–16 | 18 | 3d10 | 15 |
| 17+ | 20 | 3d12 | 16 |

Это ориентиры создания NPC, не обязательная замена статблоков.

- **Boss:** Quick (раньше PC кроме GS инициативы); HP ×2; Off Turn Attacks; иммунитет Major Exploit пока не Wounded; Stronger Luck (может спасаться даже от эффектов без обычного save, отмена/ослабление); 1d4+1 Rerolls на любые броски. Если HP уже записаны с шаблоном, второй раз не удваивать.
- **Heavy:** Quick, HP ×1.5, Stronger Luck, иммунитет Major Exploit до Wounded; дополнительные свойства по GM. Нет автоматических Off Turn Attacks или Rerolls от самого шаблона.
- **Off Turn Attacks:** одна физическая атака или заклинание после каждого хода PC/союзного NPC, кроме момента когда наступает собственный обычный ход монстра. Если только Melee атаки и рядом нет врагов, может также Move. Обычный ход сохраняется.
- **Demons/Undead:** не дышат/едят/спят, иммунны яду и влиянию на разум (кроме Madness); демоны и некоторые undead иммунны немагическому оружию кроме cold iron. Holy water d10 урона.
- **Incorporeal:** полёт, движение через объекты, иммунитет немагическому оружию кроме cold iron.
- **Lycanthrope:** смена формы Action; Regen (All damage, silver, fire), регенерирует даже на 0 HP; укушенные/поцарапанные после боя Luck (Con) или проклятие; до следующего полнолуния снять, иначе PC становится NPC.
- **Magic Resistance X%:** d100 ≤ X отменяет вредную магию только для защищённого существа, не для всего AoE.
- **Regeneration:** восстановление HP в конце раунда, если не получил указанный запрещающий тип урона в этом раунде; обычно прекращается при 0 HP.
- **Swarm:** атакует всех в Melee каждый раунд; половина урона от оружия, двойной от AoE; при 0 HP делится один раз на две копии с половиной HP; Nat 19 Helpless на 1d3 раундов, Luck (Str/Dex) сопротивляется.

 Для монстра с нестандартными HD/HP, специальной атакой или способностью применять именно его статблок; общие ориентиры не заменяют его.

## 14. Травмы

### Injuries & Setbacks — d20
- 1-3 Scarring You suffer some cosmetic scars. No mechanical effect.
- 4 System Shock You suffer disad on Init checks. The injury mends in 1d3 days.
- 5 Sprained Ankle You must make a Dex check to charge, jump, or move twice in one round, and apply disadvantage on mobility related checks (including Party Retreats and chases). If you fail such checks you fall Prone. The injury mends in 1d6 days.
- 6 Head Injury You suffer 1d6 Int, Perc, Will, or Cha loss.
- 7 Muscle Tear You suffer 1d6 Str, Dex, or Con loss.
- 8 Infected Wound Lose 2d4 Con, and a further 1d4 Con every dawn until the wound is healed. You die if your Con is reduced to zero. Treatment with the Apothecary skill cures the wound after 1d2 days, or Cleansing Charm cures it instantly.
- 9 Damaged Battle Gear A random piece of Battle Gear has been damaged. Until repaired, the item cannot be used, imposes disadvantage, or suffers some other penalty as the GM determines. Magical items have a 50% chance to negate this effect.
- 10 Damaged Armour Armour you are wearing is damaged. Until repaired, your armour provides only half the normal AC bonus. Magical items have a 50% chance to negate this effect.
- 11 Damaged Magical Item A random magical item (not a weapon or armour) is damaged (if not applicable, reroll). Until repaired, trying to use it requires a Luck save; a failure triggers a DDM effect.
- 12 Swelling on the Brain You suffer a random Madness. The madness naturally subsides after 1d10 days.
- 13 Disfigured You suffer nasty permanent scarring to your head, neck, hands, or other obvious spot. The scars generally impose a -2 penalty on social checks (GM’s call).
- 14 Broken Ribs When you suffer physical damage, you must make a Con or Will check (your choice) or lose your next action. 3d6 days of rest mends the injury.
- 15 Internal Bleeding When you take an action in combat, you must make a Con or Will check (your choice) or lose 1d8 hp. 3d6 days of rest mends the injury.
- 16 Ear Injury You suffer disadvantage on hearing Perc checks and balance related checks. Make a Luck (Con) save; on a fail the ear is lost. On a success the ear is damaged but will heal in eight weeks.
- 17 Leg or Foot Injury Roll 1d6: 1-3: foot, 4- 5: below knee, 6: leg. Your move speed is Slow and apply disad on mobility related checks. Make a Luck (Con) save; on a fail the limb is lost (requiring a peg leg, etc). On a success the limb is broken and non functional but will heal in eight weeks.
- 18 Arm or Hand Injury Roll 1d6: 1-3 hand, 4-5: below elbow, 6: arm. Make a Luck (Con) save; on a fail the limb is lost. On a success the limb is broken and non functional but will heal in eight weeks.
- 19 Eye Injury You suffer disad on sight Perc checks, and a 33% miss chance on attack rolls. Make a Luck (Con) save; on a fail the eye is lost. On a success the eye is damaged but will heal in eight weeks.
- 20 Neck Injury Your neck is fractured. You are Helpless, paralysed from the neck down until treated by an apothecary and twelve weeks of rest. Permanently lose 1 point of Con.

### Blade Trauma

Roll 1d12 unless instructed otherwise.
- 1 Pinned The attacker may choose to pin the target to a nearby surface (if possible, GM’s call) by piercing their armour, clothing, gear, etc. Breaking free requires a Str check or contest (no action).
- 2 Disarmed The target is disarmed. The attacker may choose to make a Dex check to catch the weapon in their hand, beneath their foot, kick it away, etc.
- 3 Impaled The target is impaled, suffering automatic weapon damage at the start of their turn. Unimpaling requires a Str contest (or a Will check if unopposed).
- 4 Damaged Gear A random piece of Battle Gear is damaged. The item is non functional or suffers some other penalty until repaired (GM’s call).
- 5 Ligament Slash Target suffers 1d6 Str, Dex, or Con loss.
- 6 Sliced Nose Target loses their olfactory sense and 1d3 Cha until healed. Make a Luck (Dex) save; on a success the nose is split but will self heal with six weeks rest. Otherwise the nose is lost.
- 7 Shorn Ear Target suffers disadvantage on hearing Perc checks and balance related checks. Make a Luck (Dex) save; on a success the ear is partly shorn but will self heal with six weeks rest. Otherwise the ear is lost.
- 8 Stabbed Eye Target suffers disadvantage on sight Perc checks, and a 33% miss chance on attack rolls. Make a Luck (Dex) save; on a success the eye is damaged but will self heal with six weeks rest. Otherwise the eye is lost.
- 9 Bleeding Out A deep gash causes the target to lose 2d6 hp at the start of their turn each round. An action bandaging stems the flow for ten minutes. A few minutes stitching by someone with the Apothecary skill stops further hp loss.
- 10 Severed Arm or Hand Roll 1d6: 1-3 hand, 4-5: below elbow, 6: arm. Target’s limb is severed unless they make a Luck (Con) save. On a success the limb is badly lacerated and non functional, but will heal with treatment and eight weeks rest.
- 11 Severed Leg or Foot Roll 1d6: 1-3: foot, 4-5: below knee, 6: leg. Target’s move speed is halved, they require a crutch or peg leg to walk, and suffer disad on mobility related checks. Target’s limb is severed unless they make a Luck (Con) save. On a success the limb is badly lacerated and non functional, but will heal with treatment and eight weeks rest.
- 12 Severed Neck Target makes a Luck (Con) save. On a fail they are decapitated (instant death). On a success, they are reduced to zero hit points.

### Blast Trauma
- 1-2 Ragdoll The target is hurled away from the blast (GM determines distance) and falls Prone. May stand at the end of their next turn with a successful Str, Will, or Con check.
- 3 Concussion The target falls Prone and is Stunned. Standing requires a successful Str, Will, or Con check.
- 4 Structural Damage The target falls Prone and loses their next turn. Minor cover is destroyed, and large chunks of structural material fall from the ceiling (Luck save or roll 1d10 on the Blunt Trauma table).
- 5 Destroyed Gear The target falls Prone and loses their next turn. A random piece of Battle Gear is destroyed.
- 6 Deafened The target falls Prone and is Stunned. Make a Luck (Con) save. On a success the target is deafened for 2d6 minutes. If failed the injury is permanent.
- 7 Retreat! Surviving targets and nearby allies must retreat to a safer location and regroup. PCs may make a Luck (Will) save to resist.
- 8 Secondary Detonation An explosive device (eg fire pot, powder keg, etc) on or nearby the target is detonated by the attack. The object explodes in the usual way. If inapplicable, reroll.
- 9 Structural Collapse An affected room, cavern, or vehicle collapses (if possible, GM’s call). Characters in the area must make a Luck (Dex) save or become trapped in rubble (Helpless until freed, or as GM determines).
- 10 Arm or Hand Blown Off Roll 1d6: 1-3 hand, 4-5: below elbow, 6: arm. The limb is lost and the target reduced to zero hp.
- 11 Leg or Foot Blown Off 1d6: 1-3: foot, 4-5: below knee, 6: leg. The limb is lost and the target reduced to zero hp.
- 12 Vaporised Target makes a Luck (Con) save at disadvantage or they are vaporised in a red mist (dead). All gear is destroyed. On a success, target is reduced to zero hp.

### Blunt Trauma
- 1 Prone & Winded Knocked to the ground Prone and winded. Target may stand at the end of their next turn with a successful Str, Will, or Con check.
- 2 Head Knock A head impact renders the target Stunned. If wearing a helmet, PCs may make a Luck (Con) save to negate.
- 3 Hurled Backwards The target is thrown backwards (GM decides how far) and falls prone. They drop whatever they were holding at the point of impact.
- 4 Concussion The target’s skull gets hammered, causing 1d6 Int, Will, Cha, or Perc loss (if wearing a helmet, 1d2). The target is also Stunned.
- 5 Damaged Gear A random piece of Battle Gear is damaged. The item is non functional or suffers some other penalty until repaired (GM’s call).
- 6 Broken Ribs When the target suffers physical damage, they must make a Con or Will check or lose their next action. 3d6 days of rest mends the injury
- 7 Mangled Ear Target suffers disad on hearing Perc checks and balance related checks. Target’s ear is lost unless they make a Luck (Con) save. On a success the ear will heal with treatment and six weeks rest.
- 8 Smashed Eye Target suffers disad on sight related Perc checks, and a 33% miss chance on attack rolls. Target’s eye is lost unless they make a Luck (Con) save. On a success the eye will heal with treatment and eight weeks rest.
- 9 Crushed Larynx Target makes a Luck (Con) save; on a success unable to speak for four weeks. On a fail the character is permanently mute.
- 10 Broken Arm or Hand Roll 1d6: 1-3 hand, 4-5: below elbow, 6: arm. Target’s limb is lost unless they make a Luck (Con) save. On a success the limb is broken and non functional, but will heal with treatment and eight weeks rest.
- 11 Fractured Leg or Foot Roll 1d6: 1-3: foot, 4-5: below knee, 6: leg. Target’s move speed is halved, they require a crutch or peg leg to walk, and suffer disad on mobility related checks. Target’s limb is lost unless they make a Luck (Con) save. On a success the limb is broken and non functional, but will heal with treatment and eight weeks rest.
- 12 Skull Crush Target makes a Luck (Con) save. On a fail they die instantly. On a success they enter a coma for 2d6 days and then die (may be healed with intensive apothecary treatment and a Luck (Con) save in the interim).

### Missile Trauma

MiSSile TRAUMA Missile injuries and related setbacks are caused by arrows, bolts, sling stones, thrown daggers, and so on. Very large missiles use other tables (eg for boulders use the Blunt Trauma table, for explosive catapult ammunition use Blast Trauma, etc). Roll 1d12 unless noted otherwise.
- 1 Duck for Cover The target abandons their next action to hunker down behind cover and regain their composure.
- 2 Damaged Gear A random piece of Battle Gear is damaged. The item is non functional or suffers some other penalty until repaired (GM’s call).
- 3 Disarmed The target is disarmed, and the weapon skitters away several yards in a random direction. If the weapon is fragile, the attacker may choose to destroy the weapon instead.
- 4 Stray Shot The target is spun about and accidentally shoots or stabs a nearby ally (apply standard damage).
- 5 Hasty Retreat The target decides discretion is the better part of valour, and makes a hasty exit. PCs, elite guards, and other combat veterans may make a Luck (Will) save to resist.
- 6 Rapid Shot The target is struck by two missiles instead of one; roll damage twice.
- 7 Skull Tap The target falls Prone and loses their next turn. Standing up requires a successful Str, Will, or Con check. If wearing a helmet, PCs may make a Luck (Con) save to fall Prone only.
- 8 Explosion An explosive item (fire pot, powder bomb, etc) on or nearby the target is detonated by the attack (if applicable). The object explodes in the usual way. If inapplicable, reroll.
- 9 Stomach Wound A life threatening stomach wound causes the target to lose 1d8 hp at the start of their turn each round. An Int (Apothecary) check prevents further damage (if failed, may try again next round).
- 10 Wounded Arm or Hand Roll 1d6: 1-3 hand, 4-5: below elbow, 6: arm. The affected limb is non functional. Target makes a Luck (Con) save; on a success the limb is damaged but will self heal with four weeks rest. Otherwise treatment by an apothecary is required.
- 11 Wounded Leg or Foot Roll 1d6: 1-3: foot, 4-5: below knee, 6: leg. Move speed is halved, and apply disadvantage on mobility related checks. Target makes a Luck (Con) save; on a success the limb is damaged but will self heal with four weeks rest. Otherwise treatment by an apothecary is required.
- 12 Head Shot Target makes a Luck (Con) save. On a fail they die instantly. On a success, they are reduced to zero hit points instead.

### Toxin Trauma

Roll 1d12 unless noted otherwise.
- 1 Sweaty Target sweats uncontrollably; the effect is obvious and quickly saturates their clothing. Disad on all social checks and gains no benefits from resting.
- 2 Slurring Target has trouble speaking and cannot cast spells. PCs may make a Luck save to speak clearly for a moment.
- 3 Distractible The target becomes highly distractible, even amidst the most serious or dangerous situations. The GM may require Willpower checks to avoid pre occupation with random minutia, eg: a flickering torch, glare from the sun, sudden bird call, etc. If triggered, the target may only take actions related to the distraction for 1d3 rounds.
- 4 Suggestible The target becomes highly suggestible. If a version of events or course of action is suggested to them, a Willpower check is required to resist adopting it.
- 5 Nausea The target suffers powerful nausea, vomiting and fever, imposing disadvantage on attack rolls.
- 6 Lethargic Persistent fatigue handicaps the target, imposing disadvantage on Initiative and Party Retreats. A Will check is required to run, swim, climb, or stand up from Prone.
- 7 Clumsy Target becomes uncoordinated and clumsy, temporarily reducing their Dexterity score to 6.
- 8 Twitchy The target becomes hyper vigilant to danger and unable to regulate their self defence impulse. For example, if surprised by someone turning a corner, they might instinctively punch or stab them, or reactively hurl a dagger in the direction of a sudden noise. The GM may require Will checks to avoid over reacting.
- 9 Delusional The target suffers vivid visual and audial hallucinations. The target believes in the delusions no matter how fanciful they might seem to others. The GM may require Will checks to avoid reacting to the figments.
- 10 Paranoid The target becomes acutely paranoid, interpreting the conduct of others in a way that suggests they are plotting to harm or steal from them. The GM may require Will checks to avoid taking action against perceived threats.
- 11 Drug Induced Rage The target is overwhelmed by murderous rage. For 2d6 rounds, they believe everyone is their enemy, and must use their action to attack until all foes are dead or incapacitated.
- 12 Black Out The target falls into a chemically induced coma and is reduced to zero hit points. If the target survives, they awaken in 1d6 x 10 minutes with Swelling on the Brain (see #12 Injuries & Setbacks table).

## 15. DDM, Divine Rebuke, Madness

### Dark & Dangerous Magic — d100

Veil monster d12: (i) Gmorsha, (ii) Shade, (iii) Surgat, (iv) Doppelganger, (v) Infernal Minotaur, (vi) Gibbering Terror, (vii) Chuul, (viii) Grey Ooze, (ix) Invisible Stalker, (x) Tentacle Spawn, (xi) Yegnu, (xii) Spectre.
- 1-2 Tentacled A random arm transforms into a branching, flesh coloured tentacle (Str 15). The tentacle can hold items but is incapable of spell casting. It returns to normal after 1d6 days.
- 3-4 Foul Beard You grow a beard of short rubbery tentacles that you can’t control. They shrivel and drop off after 1d6 days.
- 5-6 Fell Fingers Your fingers turn into tentacles, serpents, leeches or something similarly creepy for 1d6 minutes. You cannot cast spells during this time. You count as Two Weapon Fighting and cause 2d6 acid or poison based damage on a hit.
- 7 Dark Seed A Doppelganger magically splits from you. The monster wishes to kill and replace you, but may flee until a better opportunity presents itself. The monster lasts 1d12 months or until destroyed.
- 8 Tusks You sprout two inch, blackened tusks from your jaw, making eating and speech awkward (you may still cast spells). They recede in 1d6 weeks
- 9 Tenuous Connection Your connection to magic fades for a time, imposing disadvantage on all casting checks for the next 4d6 hours.
- 10 Heartless You have no discernible heartbeat, and do not bleed. The effect lasts 1d12 months.
- 11-12, 21-22, 31-32, 41-42, 61-62, 81-82 Rift: A random enraged monster (Veil monster d12) from the Veil appears within Close range of you. The monster wreaks havoc for 1d4 minutes then vanishes.
- 13-14 Frost Soul Your skin is always cool to the touch, and your breath condensates under hard physical exertion. The effect lasts 1d12 months.

Random spell d8: (i) Place of Perfect Night, (ii) Glimpse the True Gods, (iii) Beseech the Ancient Ones, (iv) Gabbling of the Jade Moon, (v) Brain Burst, (vi) Strange Joining (link between you and target), (vii) Hellblast, (viii) Flesh to Stone.
- 15-16 Life Leech All plant life within Far range of you withers and dies.
- 17 Behold the Secret Truth You gain a random Madness.
- 18 Breathless You do not breathe and cannot mimic breathing. If subject to drowning or asphyxiation, you enter a dormant state rather than die. The effect lasts 1d12 months.
- 19 Mucus Your skin oozes a foul smelling mucus for 1d3 days.
- 20 Time is Mutable The target ages 2d6 years but gains an extra action that they must use immediately.

- 23-24, 35-36, 55-56, 69, 85-86 Spellburst: You cast a random spell (Random spell d8) at the intended target. The spell lasts a minimum of 1 minute (cannot be ended early by mortal magic).
- 25-26 Whisperer You speak only in a sibilant whisper for 1d12 months.
- 27 Called from Below Whenever you linger on earthen soil, worms, beetles or other insects squirm to the surface. The effect lasts for 1d12 months.
- 28 Aqueous Shift All independent liquids within Close range turn to salt, ash, dust, or slime (GM’s call). A large body of liquid such as a pool or lake is only affected up to a depth of three feet.
- 29 Whisper of the Watchers A random creature within Close range suffers a random Madness.
- 30 Fey Horns You grow antlers from your skull in 1d4 mins (if cut they regrow). The horns drop off after 1d12 months.

- 33-34 Mute Your lips fuse shut, preventing speech and spell casting. They return to normal in 2d12 hours.

- 37 Spirit Form You turn Incorporeal for 2d6 minutes.
- 38 Hairless Over the next hour, all of your head and body hair falls out. It grows back as normal.
- 39 Third Eye You grow a fishlike eye in one palm, the centre of your forehead, or at the end of your tongue (GM’s call). If the eye is uncovered, you can see perfectly in non magical darkness up to Close range. The eye rots away after 1d10 days leaving behind a rune scar.
- 40 Shadowless You cast no shadow. The effect lasts 1d12 months.

- 43-44 Devil Eyes Your eyes turn white, black, or another colour for 1d12 months.
- 45-46 The Claw One of your forelimbs transforms into a chitinous claw. A melee attack causes 1d12+2 damage (Nat 19: snip off target’s limb, no save). The claw flakes away and returns to normal after 1d4 days.
- 47 Soulless You feel no emotions for 1d4 months; no fear, no love. Nothing.
- 48 Darkening Small open flames such as candles and torches are automatically extinguished within Close range of you. The effect lasts 1d12 months.
- 49 Speaker of the Void You speak only in a disturbing alien chittering that no-one understands. You may still cast spells. The effect lasts 1d4 months.
- 50 Mind Pod The intended target suffers a random Madness.
- 51-52 Conclave of Wind & Sky A super natural weather event immediately occurs (storm, wind, etc). If indoors, the effect is limited to the current building level. The effect lasts 2d6 hours.
- 53-54 Rotting Your surface flesh begins to rot, starting with your extremities and spreading inwards. The effect is painful but cosmetic. It fades after 1d6 months.

- 57 Bestial Fear For 1d12 months, small and medium sized animals (eg cats and dogs) within Close range instinctively fear you, entering fight or flight mode.
- 58 Winged You sprout large membranous wings from your back, elbows, neck or ears (GM’s call). You can fly at your normal speed. The wings wither and slough off after 2d12 hours.
- 59 Lightning Storm Electricity surges outwards from you in all directions, striking up to Far range. Everything in the area suffers a Lightning Bolt effect (including yourself).
- 60 Inner Child Your personality reverts to that of a 1d6+6 year old for 1d12 days.

- 63-64 One Hatred All enemies within Close range target you above all others (they will expose themselves to free attacks due to movement in order to do so). The effect lasts 2d6 rounds.
- 65-66 Hollow You are never hungry or thirsty, and cannot abide food or drink. Even the smell makes you nauseous. The effect lasts 1d12 months.
- 67 Spines Six inch bony spines emerge to form a line down the centre of your back. They splinter and drop off after 1d12 months (if cut away, they regrow).
- 68 Void Pulse You radiate a wave of dissonance; all creatures within Close range (including you) must make a Luck (Will) save or suffer a random Madness.

- 70 Divine Interference Roll on the Divine Rebuke table instead.
- 71-72, 91-92 Rift: A random enraged monster (Veil monster d12) from the Veil appears within Melee range of you. The monster wreaks havoc for 1d4 minutes then vanishes.
- 73-74 Astral Coma You drop to the ground, unconscious and unresponsive for 2d6 minutes (no save).
- 75-76 Fey Ears Over the next 1d12 hours, your ears become pointed like an elf. The effect is permanent.
- 77 Forbidden Lore Learn a new spell, but also suffer a random Madness. If the Madness is cured, you lose the spell.
- 78 Stillness The air around you is breezeless and still. Your hair, cloak, etc are unmoved by wind, smoke clings to you, etc. The effect lasts 1d12 months.
- 79 No Mercy All creatures within Close range lose all sense of clemency or quarter, and will not accept surrender if engaged in combat (foes are put to the sword). The effect lasts 2d6 days, at which time PCs might suffer a related Madness (GM’s call).
- 80 Jaws You grow to eight feet tall, your jaws and limbs distending to grotesque proportions. You gain a powerful urge to devour your enemies. If possible you must use your move to engage with an enemy. If in Melee you must use your action to make a bite attack causing 2d6+3 damage. On a natural 19-20 attack roll you sever a target’s limb or head (GM discretion). After 1 minute, you return to normal.

- 83-84 Ironbane Carrying iron causes you severe nausea, and touching it causes pain (using such objects imposes disadvantage or some other penalty; GM’s call). The effect lasts 1d8 months.

- 87 Diseased A random limb turns black, rots, and drops off over the next 1d20 hours, roll 1d4: (i) foot, (ii) lower leg, (iii) hand, (iv) forearm. The rot cannot be stopped once it starts, but Starmaiden’s Miracle restores the lost appendage.
- 88 Regurgitator You develop a wet, hacking cough, imposing disadvantage on Athletics related checks. From time to time you cough up grubs, worms, etc. The cough subsides after 1d6 weeks.
- 89 Gibbering Terror You transform into a Gibbering Terror for 1d4 minutes. Your personality is substituted with the sentience of a Gibbering Terror until the effect ends.
- 90 Glimpse the True Gods You and all creatures within Close range gain a random Madness.

- 93-94 Gravity Warp Gravity reverses within Close range of the target, causing those within to fall upwards until the end of the next round (no save).
- 95-96 Spellburst You cast a random spell (Random spell d8) at a random Close target. The spell lasts a minimum of 1 minute (cannot be ended early by mortal magic).
- 97 Soul Harvest Your intended target must make a Luck (Will) save. On a success they lose half their current hp. On a fail they die.
- 98 Nightmare Manifest An enraged Balor appears within Close range of you. It wreaks havoc for 1 min, then vanishes.
- 99 Marked Gain the following table effect permanently; Roll 1d10: (i) Heartless, (ii) Breathless (iii) Called From Below, (iv) Shadowless, (v) Regurgitator, (vi) Hollow, (vii) Darkening, (viii) Bestial Fear, (ix) Speaker of the Void, (x) Devil Eyes. No mortal magic can end this effect.
- 100 Claimed Gain the following DDM effect permanently; Roll 1d8: (i) Foul Beard, (ii) Mucus, (iii) Third Eye, (iv) The Claw, (v) Winged, (vi) Tentacled, (vii) Jaws, (viii) Spines. No mortal magic can end this effect.

### Divine Rebuke — d100
- 1-2 Dark Interference Roll on the Dark & Dangerous Magic table.
- 3-4 Broken Icon Your holy symbol no longer functions and appears tarnished, cracked, or faded. Atonement ends the rebuke.
- 5-6 Mark of Shame A holy brand burns itself onto your face, hand, or chest, clearly indicating your divine disfavour. Atonement heals the brand overnight.
- 7-8 Divine Warning Lose 1d6 Con.
- 9-10 Bear Witness You catch a glimpse your patron’s true form and suffer a random Madness. Atonement ends the rebuke after 1d4 months.
- 11-12 Trappings of Wealth Any coins, gems, and trinkets on your person turn to worthless rust, stone, or sand.
- 13-14 Dark Interference Roll on the Dark & Dangerous Magic table.
- 15-16 The Flesh is Weak Lose 1d4 Str.
- 17-18 And The Lord Taketh Away You unlearn a random blessing. Atonement ends the rebuke.
- 19-20 Soul Cleansing You lose 1 level until the end of the adventure.
- 21-24 Confess You immediately fall to your knees, dropping whatever you are holding, clasping your hands together in obeisance. Your next action is spent praying for forgiveness.
- 25-26 Speak In Tongues You speak only in meaningless babble for 1d6 months (may still invoke blessings). Atonement ends the rebuke.
- 27-28 Frail of Spirit Lose 1d4 Will.
- 29-30 Shameful Pride Your skin manifests ugly boils, causing 1d4 Charisma loss. The condition heals in 1d4 months.
- 31-32 Plague of Flies Lingering in the open attracts an abundance of flies, gnats, mosquitoes, locusts, etc, to your person. Atonement ends the rebuke.
- 33-34 No Respite You gain no benefit from Short Rests until the next dawn.
- 35-38 Unbidden Heresies Lose 1d4 Int.
- 39-40 Test of Devotion You cannot invoke blessings until you enact five different tenets. Atonement ends the rebuke.
- 41-42 Ancestral Reckoning You suffer a 2 point penalty when invoking blessings until you perform the Consecrated Ground Rite of Atonement at a place special to your ancestors.
- 43-44 Holy Edict You are subject to a one sentence command that you must obey before you may invoke Blessings again (GM determines details). Atonement ends the rebuke.
- 45-48 Tears of Blood You weep blood for 2d6 rounds (Near Blind).
- 49-50 Empty Vessel You lose all memory of the last 48 hours. No mortal magic can reverse this effect.
- 51-52 No Light But Mine Torches, lanterns, and other small mundane light sources are extinguished within Melee range of yourself for 1d6 months. Atonement ends the rebuke.
- 53-54 Gift of Truth You cannot intentionally lie for 1d6 months.
- 55-56 Trial By Combat In an impending battle, enemies target you above all others (GM decides when).
- 57-58 Unwelcome Avatar An agent of your patron possesses your body for 2d6 minutes. It pursues your patron’s ends, heedless of any consequences to you.
- 59-60 Sacred Visions Lose 1d4 Perc.
- 61-64 Forbidden Truth You learn a disturbing cosmic truth, which inflicts a random Madness.
- 65-66 Second Chance You may plead your case as to why your patron should intervene. If the GM agrees, a Cha check causes the intended blessing to occur. If failed, roll again with disadvantage.
- 67-68 Condign Affliction You manifest a random disease. Atonement ends the rebuke.
- 69-70 Soul Tithe You cannot invoke blessings until an enemy is reduced to zero hp by your hand. Reroll if contrary to your patron’s ethos. Atonement ends the rebuke.
- 71-72 Silent Torment You may not invoke blessings until the next dawn, and may never explain why (or the rebuke becomes permanent).
- 73-74 On Your Belly You are compelled to prostrate yourself upon the ground, dropping whatever you are holding. On subsequent turns, a Luck (Will) save is required to end the effect.
- 75-77 Stigmatic Flagellation You instantly manifest 1d8 + level damage.
- 78-80 Timely Offering Your weapon, shield, or armour breaks (even chance. If magical the item is damaged instead, not usable until repaired).
- 81-82 Cast Out You suffer disad on social checks as others instinctively shun you. Atonement ends the rebuke.
- 83-84 Toll of Mortals You age 3d6 years. No mortal magic can restore the lost years.
- 85-86 Redeeming Agony Lose 1d4 Dex.
- 87-88 Struck Deaf You are deaf for 1d4 months. Atonement ends the rebuke.
- 89-92 I Summon Thee You vanish from existence for 1d6 rounds, then reappear within Close range of your original location (with no memory of where you went, but restore 1 Luck).
- 93-94 Struck Blind You are blind for 1d4 weeks. Atonement ends the rebuke.
- 95-96 Struck Mute You cannot speak or invoke blessings for 1d4 weeks. Atonement ends the rebuke.
- 97-98 Repent or Perish You lose 1d2 Con every dawn (not recoverable by any means) until dead at zero Con. Atonement ends the rebuke.
- 99 Final Judgment You die immediately. A Luck (Will) save reduces you to zero hp instead.
- 100 Wrath of the Gods As Unchain the World Eater, centred on you.

### Rites of Atonement — d20

Выбрать обряд или бросить d20; несовместимый с требованиями божества результат заменить или перебросить. Завершение обряда снимает Rebuke, если это указано в его эффекте.
- 1 Healing Host Spend 1d4 days tending to strangers’ physical injuries or illnesses.
- 2 Add to the Flock Convert a pagan or non-believer to the faith (GM decides the details).
- 3 Liturgy of the Word Preach to a congregation or crowd of strangers for 1d6 x 10 minutes.
- 4 Ministry of Compassion Spend 1d4 days counselling strangers, including treating or managing madness.
- 5 Blood Redemption Slay a dangerous foe single handed, then perform a 1d4 hour offering ritual (50 sp).
- 6 Seat of Worship Spend 1d8 days consecrating a new shrine or temple to honour your god.
- 7 Catechism Spend 1d4 days instructing novices in your hallowed ways.
- 8 Sanctum Sanctorum Spend 1d6 hours purifying a defiled shrine or temple (dedicated to your god or one of similar ethos, 100 sp in materials).
- 9 Bitter Flagellation Spend 1 hour a day painfully drawing your own blood. The ritual causes 1 Con loss per day for 1d8 days.
- 10 Restored Relic Retrieve, reinstate, or cleanse a lost relic, holy symbol, or other religious object of your god or one of similar ethos.
- 11 End the Accursed Personally slay a sapient creature faithful to an opposed god or other supernatural force.
- 12 Cloistered Contemplation You must sequester yourself for 1d4 months, studying holy scripture.
- 13 Transcendence Attain greater power within your order (rise in station, conferral of greater authority, obtain a special accolade, etc).
- 14 Render Their Idols Dust Destroy a relic, holy symbol, or other sanctified paraphernalia of an opposing god.
- 15 Pilgrimage Visit a distant shrine or temple to your god or one of similar ethos.
- 16 Tithe of Absolution Donate your share of treasure from the current adventure to your order or an unrelated charity.
- 17 Oppose the Misguided Take public action to discredit or disrupt the activities of a competing god’s agent.
- 18 Glorious Adornment Commission a statue, symbol, or other religious paraphernalia worth 1 x Valuables B, which is gifted to your order, charity, or a deserving stranger.
- 19 Holy Quest Complete a special task for another of your order, or in accordance with a vision.
- 20 Tear Down Their Temples Destroy or defile an altar, shrine, or temple to an opposing god.

### Madness

When sanity is threatened: Luck (Will) save; failure gives Madness (d20). Acute episode at least once/adventure, more for multiple symptoms (GM). Luck or attribute check may mitigate. Recovery during Downtime removes Madness; magic cannot cure it.

MADNESS
- 1 Tremors You exhibit shaking hands, twitchy eyelids, and/or other visible tremors.
- 2 Night Terrors You find it hard to achieve restful sleep. When you wake in the morning, a Luck (Con) save is required to avoid being Fatigued.
- 3 Poor Hygiene You stop looking after yourself, preoccupied with other more pressing concerns (real or imaginary).
- 4 Skewed Levity You laugh at odd or inappropriate moments, and no longer find common humour funny.
- 5 Social Deficit You tend to speak plainly, without regard for the usual social norms and etiquettes.
- 6 Dissociative Fugue You experience short periods of time where you cannot recall what happened to you (“blackouts”).
- 7 Trophy Fetish You develop a growing compulsion to keep trophies of those you kill or otherwise defeat, as a reminder of your victory and power.
- 8 Obsession You develop an unhealthy devotion to an allied NPC, or an obsessive vengeance against an individual enemy or faction.
- 9 OCD You develop an OCD ritual that “protects” you or those you love against some form of perceived danger, threat, or bad luck.
- 10 Phobia You develop an acute phobia related to the event that caused your Madness (directly or indirectly).
- 11 Mute From time to time, you inexplicably lose the power of speech.
- 12 Confusion You are prone to becoming disoriented about where you are, and what you are meant to be doing.
- 13 Deathwish You are addicted to the thrill of extreme danger and/or are in a spiral of deadly despondency.
- 14 Voices You hear whispering voices that compel you to do things, or not do things.
- 15 Hallucinations Now and then you are subject to distracting visual delusions, roll 1d8: (i) roaches, (ii) flies, (iii) snakes, (iv) spiders, (v) devils, (vi) ghosts, (vii) sprites, (viii) wombats.
- 16 Empathy Deficit You develop an obvious lack of empathy and guilt. You kill or maim foes without mercy or hesitation.
- 17 Explosive Rage You have impaired impulse control when it comes to outbursts of verbal aggression and physical violence, especially when provoked.
- 18 Paranoia You believe one of your party (determine randomly) intends to betray or harm you.
- 19 Catatonia From time to time, particularly under periods of stress, you withdraw into a non responsive, catatonic stupor. You may be shaken out of such with a Luck (Will) save (GM’s call).
- 20 God Delusion You believe you are a demi god, daemon, or spirit in mortal form. You have no fear of death; if this body is destroyed, you will simply manifest a new physical avatar.

## 16. Заклинания
Формат: диапазон d100 изучения — Name | Range; Duration | effect; GS = Great Success. Условия общего колдовства действуют всегда. Min = minutes, h = hours.

- 01–02 A Wisp Unseen | Self; d6×10 min | Invisible until attack, cast, or expiry. GS: second target by touch. On expiry 25% chance random body part stays invisible 2d6 days (even to self).
- 03–04 Abjure the Unnatural | Self; 2d6 min | +1 AC; Melee protection field blocks supernatural monsters. Ends if attacking/pushing such a monster from/using field. GS: duration d6×10 min.
- 05–06 Arcane Aegis | Self; 2d6 h or expended | Force shield +1 AC; ends when used to negate physical attack as shield. GS: +2 AC. Only one shield at a time.
- 07–08 Bending the Stone | Close; up to 2d6 min shaping, permanent effect | Reshape wagon-volume stone, incl simple moving parts; time depends on detail. GS: may trap one creature (GM); Luck(Dex) resists.
- 09–10 Beseech the Ancient Ones | Self; 2d6 min | Ask entity ≤5 yes/no questions; truthful, possibly cryptic. Afterwards 75% random Madness; GS: 25% instead.
- 11–12 Bestial Communion | Self; d6×10 min | Normal animals/insects within Close friendly unless actions indicate otherwise; two-way speech; adv Cha with them. GS: may affect 2d6 Giant/Dire animals or insects instead.
- 13–14 Blast of Frozen Ruin | Close; instant | Cone from caster, up to Close-wide; d6/level damage. Luck(Dex) half; fail also quasi-frozen (Grabbed vs Str13). GS: adv damage.
- 15–16 Brain Burst | Close; instant | One living creature 3d8 damage, no save. GS: adv damage. Doubles on damage roll → caster random Madness.
- 17–18 Cleansing Charm | Touch; special | End curse/poison now or cure disease in d3 days; no restored attribute/HP damage. GS: two targets or maladies. Not Madness.
- 19–20 Conjure Entity | Special | Choose Shade, Hell Hound, Surgat, Sentient Ooze, Gibbering Terror, Imp (GM may modify). GS: chosen entity Close, obeys 3d6 rounds. Success: random entity Melee, obeys 2d6 rounds. Fail: no entity. TF: random uncontrolled enraged entity Melee, attacks, vanishes d4 min. Max one summoned entity, controlled or not. Appears casting round, acts next round. Each round after first spend Action + Will check (Reroll) or goes uncontrolled (TF result, targets caster if possible). Defends caster or follows specific orders; after ordering no range/LOS limit. Conjuring costs 1 Luck. Death, unconsciousness or loss of mental control → uncontrolled.
- 21–22 Cradle of Formlessness | Close; 2d6 rounds | Self/willing ally becomes mist, AC14, flies normal speed; immune weapons except magical, silver or cold iron; passes cracks unless airtight/magically sealed. GS: double speed.
- 23–24 Crush of the Warp | Close; 2d6 rounds | d4 humanoids Luck(Str) or Helpless; HD > 2×level immune; saved targets cannot be retargeted same encounter. GS: may affect other monster types.
- 25–26 Dark Slumber | Far; d6×10 min | Close area, 4d4 HD living humanoids (lowest HD first) Luck(Will) or asleep/Helpless; HD≥5 immune. Shaking permits Will check to awaken. GS: other living creatures allowed.
- 27–28 Echo of Days | Self; 2d6 rounds | Touch item, view past event ≤2d6 rounds, up to level days ago; choose event/time or GM chooses. Cannot repeat same object/subject (GM). On expiry Madness; GS negates.
- 29–30 Elemental Ward | Touch; 2d6 min | Immune to one damaging energy/element/hazard. GS: may choose unusual supernatural hazard (e.g. ability drain).
- 31–32 Fetid Fog of the Pit People | Far; d6×10 min | Close cloud Near Blind. Creatures Luck(Con) or lose Action+Move d4 rounds, then stagger out. Poison. GS: save −2.
- 33–34 Flesh to Stone | Touch; until dispelled | Flesh↔stone; touch attack adv, target Luck(Con) or petrified in stasis (no aging); save still Dazed, no retarget same encounter. GS: dispel only via ritual magic.
- 35–36 Gabbling of the Jade Moon | Far; 2d6 min | Creatures within Close of apparition looking at it when cast: Luck(Will) or madness d4: 1 attack caster/allies (reroll if unaware); 2 yell/pull hair/clothes; 3 stand drooling; 4 attack each other. Defend if attacked. GS: choose result.
- 37–38 Gaze of Beguilement | Close; 2d6 h | One humanoid regards caster as friend; Luck(Will) resists. Cannot cast in combat. Caster/apparent ally attacks target → ends. Danger/against nature may permit further saves (GM). GS: trusted friend.
- 39–40 Glimpse the True Gods | Far; 2d6 min | d4 creatures Luck(Will) or flee in terror; 50% chance fleeing creatures drop held items. GS: d4+2 targets.
- 41–42 Hand of the Void | Close; 2d6 rounds | Invisible force hand, Str/Dex/Perc7, simple tasks only; directing Action; weapon attack uses caster class AB and hand attribute. GS: attributes14.
- 43–44 Hellblast | Far; instant | Fireball explodes in Close area, detonates early on obstacle. d6/level damage; Luck(Dex) half, TF also Burning. Loud; ignites surroundings. GS: adv damage.
- 45–46 Hex of Volcanic Steel | Far; 2d6 rounds | Small metal object (not worn clothes/armor) red-hot, no save. Touching: d8 damage, Burning (Luck(Con) negates condition only), drop/release. Dim light, ignites flammables. GS: two objects.
- 47–48 Hunger for Blood | Close; 2d6 rounds | Target gains bonus attack when using Action to attack. GS: second target. Expiry Will check or compelled to drink from dead enemy skull (if prevented, murderous rage); TF also Madness.
- 49–50 Infuse Animus | Touch; 2d6 rounds | Animate object ≤1 HD/level; GM sets Move, use Animated Object stats. Mental orders as part of Action. GS: two objects, total HD≤level. Expiry 25% uncontrolled spirit for d4 min (d3 Shade/Ghost/Wraith).
- 51–52 Light of Soliri | Close; 2d6 h | Object emits dim to Far-area light (Action change brightness), or Blind target by casting on eyes (Luck(Con) negates). GS: sunlight; if object hits Demon/Undead +d6 damage.
- 53–54 Lightning Bolt | Very Far; instant | Straight line from caster, d6/level damage; Luck(Dex) half, TF also Dazed; flammables may ignite. GS: adv damage.
- 55–56 Mask of Many Faces | Touch; d6×10 min | Target resembles another seen humanoid (not identical) including gear; everything must be disguised, nothing invisible. Familiar observer inspecting specific item/uniform may detect by Perc/Int. GS: detection requires GS.
- 57–58 Mend Flesh | Touch; special | Target HP≥1: heal d6+level immediately. HP0 unconscious: +2 Death Save only. Alternatively restore d4 lost attribute points except Luck/Init, or attempt persistent nonpermanent injury healing once per injury: GS heals in 4d6 h.
- 59–60 None Shall Pass | Close; until dispelled | Seal door/container; caster/designated may open; others below caster level cannot; equal/higher level opposed Str vs20 to force. Max seals=level. GS: may inflict 4d6 rune damage on forced opener, Luck(Con) half.
- 61–62 One with the Deep | Touch; 2d6 h | Up to level creatures breathe water/air. GS: swim as fast as sharks.
- 63–64 Phase Door | Self; 2d6 rounds | Door-sized passage through wall/floor/ceiling ≤3 ft; safely eject contents on closure. GS: 2d6 min or ≤6 ft thick.
- 65–66 Pierce the Veil | Self; d6×10 min | Detect magical/spirit auras incl invisible targets, magic type, physical Veil echoes, Far. Blocked by thin lead or >1 ft stone/earth/wood. GS: identify/see through illusions.
- 67–68 Place of Perfect Night | Far; d6×10 min | Close magical darkness, Blind nonmagical sight; magical light reduces to Near Blind. GS: unaffected by magical light.
- 69–70 Rain of Stone | Far; special | Close area d6/level damage; Luck(Con) half, TF also Blast Trauma d6. Scree for 3 rounds: moving >half speed requires Dex or Prone. GS: adv damage.
- 71–72 Riddle of Bones | Touch; special | Ask humanoid corpse/bones with skull 3 questions; answers from knowledge in life, private sorcerous tongue, possibly cryptic. Expiry 25% Madness; GS negates.
- 73–74 Sever Arcarnum | Far; special | Opposed Int(Arcane Lore) vs other caster (unknown caster Int d4+12). Success ends temporary magic or suspends permanent enchantment 2d6 min. Failure DDM effect instead, no retry until level-up. GS: owner unaware of dispelling (normally senses it, GM).
- 75–76 Shadows & Dust | Far; d6×10 min | Close-area illusion of seen/studied creature/object; sight/hearing/smell/taste/temperature, not touch. Program actions or spend Action to control each round. Perc/Int to detect at GM discretion. GS: detection needs GS.
- 77–78 Sight Beyond Sight | Far; 2d6 min | Tangible invisible flying eye, normal speed, stays within Far. Action direct or switch senses; real eyes inactive while using. GS: ear included, real ears inactive while using.
- 79–80 Silent Shroud | Self; 2d6 min | Silence self and creatures/objects touched/held. Creature Luck(Will) resists. GS: level targets Close.
- 81–82 Speaker of Tongues | Touch; 2d6 h | Speak/understand all languages. GS: read/write also.
- 83–84 Strange Joining | Very Far; d6×10 min | Telepathy among level intelligent creatures (GS: 2×level), no Action; all receive unless sender limits; Will check anytime to leave; no compelled response. 25% alien intrusion (GM).
- 85–86 Sundering Sign | Close; instant | Opens/unlocks/unbars all doors, locks, windows, manacles, traps etc including magical locks. 25% additional DDM effect. GS: choose what opens.
- 87–88 Thrice Bound Curse | Close; 3 days | Target Blind one day, mute another, deaf third; caster chooses order, separate Luck(Will) per effect. GS: lasts 3 years instead of 3 days.
- 89–90 Thunderous Invocation | Self; instant | Up to 3 Melee targets, d4/level damage and short push (GM); Luck(Con) half + negate push, TF also Prone. GS: adv damage. Alternative: touch nonmagical object door-sized or smaller, Luck(Int) to shatter (GM may limit/require GS/disadv); loud.
- 91–92 Transmogrification | Self; d6×10 min | Form of previously touched creature, size≥large rat, HD≤ceil(level/2) (GS:+2). Gain physical attributes incl AC, Str/Dex/Con/Perc, AB, damage, movement, senses, not magical traits/HP. Retain personality; spells only with speech/hands. Gear melds unless chosen otherwise. Lose d4 Con until next Downtime (no earlier recovery).
- 93–94 Undead Servant | Touch; permanent | Animate humanoid corpse as Skeleton/Zombie. Spoken orders as part of Action, acts same time as caster in future turns. Always DDM effect. GS: two corpses.
- 95–96 Whispers of the Watchers | Very Far; d6×10 min | Direction to sufficiently identified person/object or object type. Blocked by thin lead or >1 ft stone/earth/wood. GS: greater range (GM) or largest concentration. Expiry Will check or Madness.
- 97–98 Wings of the Raven King | Close; 2d6 min | Target flies at 2× normal speed. GS: d6×10 min.
- 99–00 Witchblade | Special; 2d6 rounds | Conjure spectral melee weapon ≤polearm in hand or enchant touched nonmagical weapon; can give to other, any wielder proficient. d6 enchantment (GS: choose): 1 Darkness: hit Luck(Will) or Near Blind until end of target's next turn; 2 Wyrd Sharpness: crit range +2; 3 Frost: hit Luck(Con) or Dazed + Grabbed(Str14); 4 Vampiric: heal2 HP per hit living foe; 5 Strength: Str+3 max19; 6 Flame: hit Luck(Dex) or Burning, once/target.

### Old Magic: эффекты, на которые ссылаются DDM и Divine Rebuke

- Starmaiden’s Miracle | Touch; instant | Regrow one lost eye, ear, limb or similar appendage in 2d6 days (GS: half time). Recipient permanently loses 1d2 Con; caster loses 1d4 Luck, unrecoverable until end of next adventure.
- Unchain the World Eater | Line of Sight; instant | Earthquake in Very Far area; structures collapse, rockslides and fissures. Humanoids Luck(Dex) or 50% buried (1d4 hours to dig out), 50% killed. No tremors outside area. Casting: once/year (GS: twice), DDM effect, permanent −1 Luck and −1 Con.

## 17. Статблоки противников

- ARCHER #4d6 AC 11 (leather) HD 1 Bow 1d8 Nat 19 MissileTrauma (1d12) S10 D11 C10 I10 P12 W10 Ch10 L4. Reac 2-3 Hostile 4-5 Cautious 6-8 Civil 9-10 Interested 11-12 Friendly.
- BANDIT #3d6 AC 11 (leather) HD 1 Spear 1d6+1 Nat 19 Blade Trauma (1d12) S12 D11 C11 I10 P10 W10 Ch10 L4. Reac 2-6 Bullying 7-8 Covetous 9-10 Civil 11-12 Sociable.
- BERSERKER #3d8 AC 13 (heavy hide) HD 1 Axe 1d8+1 Nat 19 Blade Trauma (1d8+4) S13 D10 C13 I8 P9 W12 Ch10 L4. +2 bonus on attack rolls and advantage on Morale checks. Reac 2-6 Hostile 7-8 Quarrelsome 9-10 Leery 11-12 Civil.
- COMMONER #1d6 AC 10 HD 1d6 hp Knife 1d4 Nat 19 Blade Trauma (1d10) S10 D10 C10 I10 P10 W10 Ch10 L4. Reac 2-3 Opposed 4-5 Unfriendly 6-8 Civil 9-10 Friendly 11-12 Hospitable.
- CULTIST #3d10 AC 11 HD 1 Knife 1d4 Nat 19 Blade Trauma (1d10) S10 D10 C10 I13 P10 W13 Ch9 L4. Some rare members may have Spells (2, Int 16) Gabbling of the Jade Moon, Dark Slumber, Brain Burst, Gaze of Beguilement. Reac 2-5 Hostile 6-8 Deceptive 9-10 Jealous 11-12 Conspiratorial.
- CHAMPION #1 AC 14 (scale) HD 4 Greatsword 1d12+3 Nat 19 Blade Trauma (1d8+4) S16 D10 C14 I10 P12 W13 Ch10 L7. At the GM’s option may gain a random Heavy ability. Reac 2-4 Violent 5-6 Insulting 7-8 Civil 9-10 Inquiring 11-12 Cordial.
- GUARD #1d6+4 AC 14 (chain, shield) HD 1 Sword 1d8+1 Nat 19 Blade Trauma (1d10+2) or Disarm S13 D10 C12 I10 P12 W10 Ch10 L4. Reac 2-3 Hostile 4-6 Difficult 7-9 Civil 10-12 Helpful.
- KNIGHT #2d4 AC 16 (plate, shield) HD 2 Lance 2d4+1 Nat 19 Impale, push, or prone S14 D10 C13 I10 P12 W10 Ch10 L5. Usually comes with a Warhorse. Reac 2-3 Hostile 4-6 Civil 7-9 Courteous 10-12 Gracious.
- HUMAN MOB #1 AC 10 HD 4 Pitchforks 1d10 Nat 19-20 Overwhelmed! Str contest or Helpless for 1d3 rounds S15 D6 C10 I7 P10 W10 Ch7 L5. Swarm. A rousing speech or display of overwhelming force might disperse or delay a mob (GM’s call). Reac 2-6 Riotous! 7-9 Hostile 10-12 Jeering and disruptive.
- SORCERER #1 AC 12 HD 5 Sword 1d8 Nat 19 The Sorcerer triggers a DDM effect S9 D14 C10 I16 P14 W15 Ch10 L8. Adv resisting mind effects. Spells (5) Crush of the Warp, Hellblast, Mask of Many Faces, Undead Servant, Conjure Entity, Light of Soliri, Arcane Aegis. Reac 2-4 Malevolent 5-7 Reserved 8-9 Civil 10-12 Inquisitive.

- WOLF #4d4 AC 12 HD 1+2 Bite 1d8 Nat 19 Knocked Prone, Str contest to stand up S13 D14 C15 I4 P12 W10 Ch6 L4. Move Fast. Adv when tracking, and extra +1 to attack when outnumber foe. Reac 2-4 Hostile 5-6 Hungry 7-8 Cagey 9-10 Sniffing curiously 11-12 Friendly.
- GOBLIN #4d6 AC 11 HD 1d4 hp Bite 1d6 Nat 19 Frenzy: bonus Bite attack S7 D14 C10 I9 P11 W8 Ch8 L3. Adv on stealth related checks. Near Blind in sunlight. Reac 2-6 Hostile 7-8 Unkind 9-10 Withdrawn 10-12 Interested. (при 10 — GM выбирает между Withdrawn и Interested: диапазоны пересекаются).
- OGRE #2d4 AC 12 HD 4+3 Club 2d8 Nat 19-20 Blunt Trauma (1d8+4) S19 D8 C15 I6 P7 W8 Ch7 L7. Murderous rage when Wounded: free attack against all foes in Melee range. Move Fast. Reac 2-6 Enraged 7-8 Starving 9-10 Rude 11-12 Confused.
- GIANT RAT #5d4 AC 11 HD 1d4 hp Bites 1d3 + disease Nat 19 Another Giant Rat comes to this Rat’s aid (if possible) S3 D14 C8 I2 P13 W6 Ch4 L3, Climb Norm. Threatening a Giant Rat with fire may keep it at bay for a short time (Will check resists). After combat, anyone injured must make a Luck (Con) save or suffer a random disease. Reac 2-3 Ravenous! 4-6 Hostile 7-8 Steady 9-10 Scared 11-12 Attracted.
- SKELETON #3d10 AC 11 HD 1 Spear 1d6+1 Nat 19 Another Skeleton animates to aid this one S13 D10 C10 I- P13 W- Ch- L4. Undead. Immune to piercing dmg. Reac Creator’s orders or Hostile.

## 18. Heavy Abilities (d20)
- 1 Scrapper Suffers half damage while Wounded.
- 2 Bloodletter Rolls double the usual number of melee damage dice.
- 3 Warlord Advantage on Cha and Will related checks, including Luck saves. Allies in Close range gain advantage on Morale checks.
- 4 Eldritch Blood Advantage on all tests to resist magic, and/or the Heavy’s spells impose disadvantage on targets’ saves.
- 5 True Prodigy Contrary to popular belief, this NPC may attempt one Major Exploit per combat. A targeted PC may make an appropriate Luck save to resist.
- 6 Void Conduit May cast one spell per combat (Int 16).
- 7 Triple Threat May use any weapon or armour.

- 8 Sentinel Contrary to the usual rules, this NPC may attempt one Rescue per adventure.
- 9 Infamous Beheads or otherwise ensures defeated foes are definitely dead. If a PC is reduced to zero hp, the body must be recovered before the Heavy’s next action or the adventurer dies!
- 10 Shield Master May use a shield, and can negate up to two attacks before the shield requires repair.
- 11 Ruinous Corruption Roll on the Dark & Dangerous Magic table, entry #99 or 100 (even chance).
- 12 Mercurial Never grants enemies a free attack due to movement, and once per combat may turn an enemy’s hit into a miss.
- 13 Auspicious Once per combat, after the Heavy attempts an action, may reroll any single die (eg attack or damage roll, save, Str check to grapple, etc).

- 14 Back in Black If reduced to zero hp, unless the party ensures the NPC is definitely dead (eg beheading), she miraculously survives to fight another day.
- 15 Treacherous Dog Gains advantage when attempting sneaky tactics or Minor Exploits such as tripping, throwing sand in eyes, using poison, etc.
- 16 Lightning Reflexes The GM chooses when the NPC takes their turn (instead of the usual initiative rules).
- 17 Monstrous Ally The NPC has a loyal Dire Wolf, Giant Eagle, or other monstrous ally that serves and protects them.
- 18 Arcana Equipped The NPC has a random magical item.
- 19 Backup When Wounded, 2d6 allies break from nearby cover to assist the NPC (eg Guards  or similar creatures).
- 20 Doom Pact When reduced to zero hp, a horrifying monstrosity bursts forth from the corpse! (per #11-12 Rift entry in the Dark & Dangerous Magic table,).

## 19. Chase Event (d20)

### Chase Event — d20
- 1 Large Crowd A large group of creatures impedes the progress of the characters in a non-violent manner (eg: a funeral procession, bison herd, dwarven mining crew, cloud of curious air spirits). One or more characters may (amongst other things) attempt to persuade or intimidate the group to assist them (GM’s call). If the crowd is not managed or bypassed, the opposing side changes the gap by two lengths.
- 2 Dangerous Hazard The GM improvises a physical threat of some kind (eg: a street riot, poisonous vines, carnivorous plant, underground slime, swarm of giant insects). 1d4 characters must make a Luck (Dex) save (or similar) or suffer 2d6 + level damage.
- 3 Obstruction The GM improvises a physical obstruction of some kind (eg: horse & cart, thick scrub, crumbling passage, powerful winds). If the characters cannot bypass or resolve the obstruction, the opposing side changes the gap by 1d2 lengths.
- 4 Snap Opportunity Randomly nominate 1d4 characters from both sides. Those participants may take an action to assist themselves or act against the opposing side, provided they declare their action within a 5 second count down! The GM adjudicates what kinds of actions are possible in the circumstances, but might include making ranged attacks, casting spells, attempting to lasso a quarry, dropping caltrops, etc. If events lead to a failed Morale check, the party’s opponents drop out of the chase.
- 5 Random Setback Roll 1d6: i. Drop Something The leader accidentally drops something valuable (randomly determine from the PC’s Battle Gear). For a large item, the PC notices such immediately. If a smaller item, the GM decides whether the adventurer makes a Perc (Det) check to notice to loss now or only after the chase ends. If the PC notices the loss, they may choose to drop out of the chase to retrieve the item. ii. Fatigue The leader is overcome by unexpected exhaustion and is Fatigued. iii. Head Strike The leader is struck on the head by an object; Con check or Stunned and drop out of the chase. iv. Fall The leader must make a Dex (Acrobatics) check or trips and falls, suffering a setback improvised by the GM (eg: falls down stairs, injured knee, damaged object, etc). v. Hostile Third Party A random PC is beset by a hostile random encounter. The character must make a Luck (Dex) save or drop out of the chase and deal with the random encounter. vi. Lost A random PC is somehow separated from the party. The adventurer must make an Int check or become lost (momentarily or otherwise) and drop out of the chase.
- 6 Burst of Speed If the party succeed on a Group Con (Athletics) check, they are inspired to dig deep and put on a burst of speed, changing the gap by one length.
- 7 Dangerous Hazard The GM improvises a physical threat of some kind (eg: falling debris from an upper storey window, hunting trap, dungeon deadfall, hostile giant bird). The leader must make a Luck (Dex) save (or similar) or roll 1d12 on an appropriate Trauma table.
- 8 Obstruction The GM improvises a physical obstruction of some kind (eg: barrels and crates, treacherous creek, jammed dungeon door, smoke). If the characters cannot bypass or resolve the obstruction, the opposing side changes the gap by two lengths.
- 9 Random Setback As Entry #5.
- 10 Hidey Hole The quarry locate a viable hiding place. If the PCs are the quarry they make a Group Dex (Stealth) check. If the PCs are the chasers they make a Group Perc (Detection) check. The GM may impose modifiers based on distances, terrain, lighting, senses, and other circumstances. If the quarry succeed they escape! If they fail they are caught. Either way the chase ends.
- 11 Snap Opportunity As Entry #4.
- 12 Third Party A single or small number of creatures impede the party’s progress in a non-violent manner (eg: 1d6 beggars or guards, a drunk woodsman with log cart, 1d6 underground Rock Grinders, 1d4 mischievous Sprites). One or more characters may (amongst other things) attempt to persuade or intimidate the creature(s) to assist them (GM’s call). If the creature(s) is not managed or bypassed, the opposing side changes the gap by 1d2 lengths.
- 13 Fell Vapours The GM improvises a gaseous or inhalation vector threat of some kind (eg: poison vapours from an alchemist’s lab, carbon dioxide in deep tunnels, rising bog fumes, psychedelic plant spores). 1d4 PCs must make a Luck (Con) save or roll 1d12 on the Toxin Trauma table.
- 14 Cross Paths A random chaser gets lucky with a shortcut and catches up to a random quarry lagging behind (if feasible, otherwise reroll). Each character may make a single melee attack against the other, or take some other action, before being separated again.
- 15 Split Up The party’s opponents split up into two groups of quarry or chasers respectively. If the quarry split, they go in opposite directions, and the party must decide whether to focus on just one group or also split themselves.This may require running an extra mini chase, if so the new mini chase has the same number of remaining legs as the main chase and ends at the same time. If the chasers split, half the NPCs are fatigued and drop out of the chase.
- 16 Random Setback As Entry #5 above.
- 17 Major Obstruction The GM improvises a major physical obstruction of some kind (eg: busy marketplace, slippery mud, spider webs, hail storm). If the characters cannot bypass or resolve the major obstruction, the opposing side changes the gap by 1d2 lengths. In addition, a random PC must make a Luck (Dex) save (or similar) or a tear in their pack causes a random piece of Pack Gear to be lost (see Entry #5(i) for more details).
- 18 Burst of Speed The opposition is inspired to dig deep and put on a burst of speed, changing the gap by two lengths! The party may choose to attempt a group Luck save to negate this event if they wish.
- 19 All In! The whole party and up to the same number of characters from the opposing side, may take an action to assist themselves or act against their opponents, provided each player declares their action within a 5 second count down! The GM adjudicates what kinds of actions are possible in the circumstances, but might include making ranged attacks, casting spells, attempting to lasso a quarry, dropping caltrops, etc.
- 20 Hidey Hole As Entry #10 above, but after the chase ends, all PCs must make a Luck (Con) save or be Fatigued.

## 20. Предыстории (d66)

Каждая даёт +1 указанной характеристике (макс. 16), навык и предмет.

| d66 | Background | Attr | Skill | Item |
|---|---|---|---|---|
| 11 | Pickpocket | Dex | Sleight of Hand | Secret Pocket |
| 12 | Rat Catcher | Dex | Stealth | Cheese Wedge |
| 13 | Ditch Digger | Str | Athletics | Shovel |
| 14 | Beggar | Will | Gather Info | Bitey Dog |
| 15 | Fur Trapper | Int | Wilderness Lore | Bear Trap |
| 16 | Cook | Cha | General Lore | Spice Jar |
| 21 | Galley Slave | Will | Watercraft | Fishing Rod |
| 22 | Herbalist’s Assistant | Int | Wilderness Lore | Poppy Milk |
| 23 | Street Preacher | Cha | Divine Lore | Holy Symbol |
| 24 | Brigand | Str | Stealth | Wine Flask |
| 25 | Prisoner | Con | Sleight of Hand | Manacles |
| 26 | Tinkerer | Int | Traps & Locks | Pouch of Marbles |
| 31 | Bone Grubber | Perc | Detection | Sack of Broken Glass |
| 32 | Actor | Cha | Deception | Lucky Coin (1 use reroll) |
| 33 | Graverobber | Str | Athletics | String of Garlic |
| 34 | Yellow Lotus Addict | Will | Deception | Yellow Lotus Powder |
| 35 | Thief | Dex | Traps & Locks | Lockpicks |
| 36 | Sailor | Con | Watercraft | Ancient Map |
| 41 | Kennelman | Dex | Animal Lore | War Dog |
| 42 | Mercenary | Str | Leadership | Deck of Cards |
| 43 | Barkeep | Cha | Persuasion | Small Barrel of Spirits |
| 44 | Pilgrim | Cha | Divine Lore | Scriptures |
| 45 | Wagoneer | Perc | Animal Lore | Whip |
| 46 | Miner | Str | Detection | Pickaxe |
| 51 | Messenger | Con | General Lore | Horse |
| 52 | Street Acrobat | Dex | Acrobatics | 10 ft Pole |
| 53 | Alchemist’s Assistant | Int | Arcane Lore | Fire Pot |
| 54 | Organlegger | Con | Apothecary | Bandages |
| 55 | Scribe | Int | General Lore | Parchment & Ink |
| 56 | Hunter | Perc | Wilderness Lore | Spear |
| 61 | Busker | Cha | Persuasion | Pipe, Drum, Horn or Lute |
| 62 | Swineherd | Perc | Animal Lore | Burly Pig (as Dog) |
| 63 | Apothecary’s Assistant | Int | Apothecary | Healer’s Kit |
| 64 | Street Crier | Will | General Lore | Hand Bell |
| 65 | Gong Farmer | Con | Gather Information | Antitoxin |
| 66 | Hangman | Will | Leadership | Rope 30 ft |