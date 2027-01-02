# Редактор озброєння (src/loadout.rs). Назви зброї справжні, не перекладені.

loadout-none = Немає
loadout-briefed = ЗА БРИФІНГОМ
    .facts = Підвіски, з якими місію було заплановано на брифінгу
loadout-own = Ваше власне озброєння: воно повернеться в наступних місіях такого типу на цьому літаку. { loadout-briefed } повертає озброєння місії.
loadout-clear = ОЧИСТИТИ
    .facts = Усі точки підвісу порожні
loadout-sync = СИНХР. ЛАНКУ
    .facts = Інші в цій місії, які ще на брифінгу, отримують цей літак і це озброєння
loadout-synced = Літак і озброєння від { $name }, планувальника місії
loadout-done = ГОТОВО
loadout-no-hardpoints = Немає точок підвісу
loadout-no-stores = Цей літак не несе підвісок
loadout-fantasy = Немає на справжньому літаку
loadout-empty = Порожньо
loadout-out-of-stock = Для цієї місії немає в наявності
loadout-mirror = Так само з обох боків
    .facts = Завантажує також: { $station }
loadout-stores = Підвіски
loadout-stations = Точки підвіски
loadout-click-drawing = Або клацніть точку на схемі
loadout-needs-equipment = Місії потрібні камера чи спеціальне обладнання

## Для чого призначена кожна зброя (типи зброї від 0 до 20)

# AIM-9M Sidewinder
weapon-role-0 = Повітря-повітря, інфрачервоне самонаведення, мала дальність
# AIM-120A AMRAAM
weapon-role-1 = Повітря-повітря, радіолокаційне самонаведення, середня дальність
# AGM-88A HARM
weapon-role-2 = Протирадіолокаційна ракета: радари та позиції ЗРК
# Penguin 3 ASM
weapon-role-3 = Протикорабельна ракета
# AGM-84A Harpoon
weapon-role-4 = Протикорабельна ракета великої дальності
# AGM-65 Maverick
weapon-role-5 = Ракета з телевізійним наведенням: техніка, бункери, будівлі
# GBU-12 Paveway
weapon-role-6 = Лазерна керована бомба: міцні цілі
# Mk 20 Rockeye
weapon-role-7 = Касетна бомба: м'які та площинні цілі
# Durandal
weapon-role-8 = Бомба для руйнування злітно-посадкової смуги
# Mk 82 LDGP
weapon-role-9 = Вільнопадаюча бомба 500 lb
# Mk 82 Snakeye
weapon-role-10 = Гальмівна бомба 500 lb для скидання з малої висоти
# Mk 20 Rockeye II
weapon-role-11 = Касетна бомба: броня та площинні цілі
# Mk 122 Fireye
weapon-role-12 = Запальна бомба
# CBU-72 FAE
weapon-role-13 = Об'ємно-детонувальний боєприпас: площинні цілі
# Mk 35 incendiary
weapon-role-14 = Запальна касетна бомба
# ISCB-1 mines
weapon-role-15 = Міни для заборони доступу на території
# IR/optical camera
weapon-role-16 = Розвідувальні знімки цілі
# 1900 lb fuel tank
weapon-role-17 = Додаткове пальне, переходить в основні баки при скиданні
# Special cargo
weapon-role-18 = Припаси чи вантаж для місії
# 20 mm cannon
weapon-role-19 = Гармата (не підвіска)
# AGM-114 Hellfire
weapon-role-20 = Лазерна протитанкова ракета: летить туди, куди дивиться прицільний контейнер

## Як застосовується кожна зброя (дальність у км на HUD, висоти у футах)

employment-0 = Дальність: 1-12 км, більше в лоб
employment-1 = Дальність: 1-38 км, більше в лоб
employment-2 =
    Дальність: 9-50 км
    Пуск: 5 000-20 000 ft
employment-3 =
    Дальність: 6-14 км (класичне наведення: 13-14 км)
    Пуск: 100-500 ft
employment-4 =
    Дальність: 6-41 км
    Пуск: 2 000-5 000 ft
employment-5 =
    Дальність: 5-10 км
    Пуск: 2 000-5 000 ft
employment-6 =
    Дальність: від 1,5 км до 2,5 висоти, LOCK стабільний (14 км з 15 000 ft, 18 км з 25 000 ft)
    Скидання: 15 000-25 000 ft
employment-8 =
    Дальність: 0,9-1,3 км до смуги
    Скидання: 200-500 ft
employment-9 =
    Дальність: 5-11 км до цілі
    Скидання: 3 000-20 000 ft
employment-12 =
    Дальність: 0,9-2,2 км до цілі
    Скидання: 100-500 ft
employment-16 = Дальність: знімки з 2-8 км (чим ближче, тим більше супротивників), носом на ціль
employment-18 = Дальність: скидати за командою "Drop supplies now", не далі 4 км від зони скидання
employment-20 =
    Дальність: 4-8 км
    Пуск: 2 000-3 000 ft
employment-guided-cluster =
    Дальність: від 1,5 км до 2,5 висоти, LOCK стабільний (3,7 км з 3 000 ft, 6 км з 5 000 ft)
    Скидання: 3 000-5 000 ft
employment-medium-retarded =
    Дальність: 1,1-1,6 км до цілі
    Скидання: 300-1 000 ft
employment-low-retarded =
    Дальність: 0,9-1,3 км до цілі
    Скидання: 200-500 ft

## Точки підвісу

hardpoint-left-bay = Лівий відсік
hardpoint-right-bay = Правий відсік
hardpoint-left-wing-bay = Лівий відсік у крилі
hardpoint-right-wing-bay = Правий відсік у крилі
hardpoint-station-1-left-wingtip = Станція 1, кінець лівого крила
hardpoint-station-2-left-outer-wing = Станція 2, зовнішня частина лівого крила
hardpoint-station-3-left-wing = Станція 3, ліве крило
hardpoint-station-4-left-inner-wing = Станція 4, внутрішня частина лівого крила
hardpoint-station-5-centreline = Станція 5, центральна вісь
hardpoint-station-6-right-inner-wing = Станція 6, внутрішня частина правого крила
hardpoint-station-7-right-wing = Станція 7, праве крило
hardpoint-station-8-right-outer-wing = Станція 8, зовнішня частина правого крила
hardpoint-station-9-right-wingtip = Станція 9, кінець правого крила
hardpoint-station-1-left-wingtip-rail = Станція 1, напрямна на кінці лівого крила
hardpoint-station-2-left-outer-pylon = Станція 2, зовнішній лівий пілон
hardpoint-station-3-left-inner-pylon = Станція 3, внутрішній лівий пілон
hardpoint-station-4-right-inner-pylon = Станція 4, внутрішній правий пілон
hardpoint-station-5-right-outer-pylon = Станція 5, зовнішній правий пілон
hardpoint-station-6-right-wingtip-rail = Станція 6, напрямна на кінці правого крила
hardpoint-tornado-left-wing-rail = Ліве крило, напрямна Sidewinder
hardpoint-tornado-left-wing-pylon = Пілон лівого крила
hardpoint-tornado-left-shoulder-forward = Лівий борт, передня
hardpoint-tornado-left-shoulder-aft = Лівий борт, задня
hardpoint-tornado-right-shoulder-aft = Правий борт, задня
hardpoint-tornado-right-shoulder-forward = Правий борт, передня
hardpoint-tornado-right-wing-pylon = Пілон правого крила
hardpoint-tornado-right-wing-rail = Праве крило, напрямна Sidewinder
hardpoint-a10-1-left-outer-wing = Станція 1, зовнішня частина лівого крила
hardpoint-a10-2-left-wing = Станція 2, ліве крило
hardpoint-a10-3-left-wing = Станція 3, ліве крило
hardpoint-a10-4-left-centre-wing = Станція 4, середина лівого крила
hardpoint-a10-5-left-fuselage = Станція 5, лівий бік фюзеляжу
hardpoint-a10-6-centreline = Станція 6, центральна вісь
hardpoint-a10-7-right-fuselage = Станція 7, правий бік фюзеляжу
hardpoint-a10-8-right-centre-wing = Станція 8, середина правого крила
hardpoint-a10-9-right-wing = Станція 9, праве крило
hardpoint-a10-10-right-wing = Станція 10, праве крило
hardpoint-a10-11-right-outer-wing = Станція 11, зовнішня частина правого крила
hardpoint-av8b-1-left-rail = Станція 1, ліва напрямна Sidewinder
hardpoint-av8b-3-left-middle-wing = Станція 3, ліве крило, середина
hardpoint-av8b-4-left-inboard-wing = Станція 4, ліве крило, біля фюзеляжу
hardpoint-av8b-6-right-inboard-wing = Станція 6, праве крило, біля фюзеляжу
hardpoint-av8b-7-right-middle-wing = Станція 7, праве крило, середина
hardpoint-av8b-9-right-rail = Станція 9, права напрямна Sidewinder
hardpoint-f22-left-side-bay = Лівий боковий відсік (Sidewinder)
hardpoint-f22-left-main-bay = Головний відсік, ліва половина
hardpoint-f22-right-main-bay = Головний відсік, права половина
hardpoint-f22-right-side-bay = Правий боковий відсік (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Станція 4, лівий відсік, зовнішня
hardpoint-f35c-5-left-inner-bay = Станція 5, лівий відсік, внутрішня (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Станція 7, правий відсік, внутрішня (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Станція 8, правий відсік, зовнішня
hardpoint-fa18e-8-right-inner-wing = Станція 8, внутрішня частина правого крила
hardpoint-fa18e-10-right-outer-wing = Станція 10, зовнішня частина правого крила
hardpoint-fa18e-11-right-wingtip = Станція 11, кінець правого крила
hardpoint-a6-1-left-outer-wing = Станція 1, зовнішня частина лівого крила
hardpoint-a6-2-left-inner-wing = Станція 2, внутрішня частина лівого крила
hardpoint-a6-4-right-inner-wing = Станція 4, внутрішня частина правого крила
hardpoint-a6-5-right-outer-wing = Станція 5, зовнішня частина правого крила
hardpoint-f14-1a-left-shoulder = Станція 1A, ліва плечова напрямна
hardpoint-f14-1b-left-glove = Станція 1B, лівий пілон напливу крила
hardpoint-f14-2-left-nacelle = Станція 2, ліва мотогондола
hardpoint-f14-3-left-front-tunnel = Станція 3, передній тунель, ліворуч
hardpoint-f14-4-left-rear-tunnel = Станція 4, задній тунель, ліворуч
hardpoint-f14-5-right-rear-tunnel = Станція 5, задній тунель, праворуч
hardpoint-f14-6-right-front-tunnel = Станція 6, передній тунель, праворуч
hardpoint-f14-7-right-nacelle = Станція 7, права мотогондола
hardpoint-f14-8b-right-glove = Станція 8B, правий пілон напливу крила
hardpoint-f14-8a-right-shoulder = Станція 8A, права плечова напрямна
hardpoint-f111-3a-left-rail = Станція 3A, ліва напрямна Sidewinder
hardpoint-f111-3-left-outer-wing = Станція 3, зовнішня частина лівого крила
hardpoint-f111-4-left-inner-wing = Станція 4, внутрішня частина лівого крила
hardpoint-f111-5-right-inner-wing = Станція 5, внутрішня частина правого крила
hardpoint-f111-6-right-outer-wing = Станція 6, зовнішня частина правого крила
hardpoint-f111-6a-right-rail = Станція 6A, права напрямна Sidewinder
hardpoint-f4-1-left-outboard = Станція 1, лівий зовнішній пілон
hardpoint-f4-2a-left-outer-rail = Станція 2A, ліва зовнішня напрямна Sidewinder
hardpoint-f4-2-left-inboard = Станція 2, лівий внутрішній пілон
hardpoint-f4-2b-left-inner-rail = Станція 2B, ліва внутрішня напрямна Sidewinder
hardpoint-f4-3-left-forward-well = Станція 3, ліва передня ніша Sparrow
hardpoint-f4-4-left-aft-well = Станція 4, ліва задня ніша Sparrow
hardpoint-f4-5-centreline = Станція 5, центральна вісь
hardpoint-f4-6-right-aft-well = Станція 6, права задня ніша Sparrow
hardpoint-f4-7-right-forward-well = Станція 7, права передня ніша Sparrow
hardpoint-f4-8b-right-inner-rail = Станція 8B, права внутрішня напрямна Sidewinder
hardpoint-f4-8-right-inboard = Станція 8, правий внутрішній пілон
hardpoint-f4-8a-right-outer-rail = Станція 8A, права зовнішня напрямна Sidewinder
hardpoint-f4-9-right-outboard = Станція 9, правий зовнішній пілон
hardpoint-f15e-2a-left-outer-rail = Станція 2A, ліва зовнішня напрямна ракети
hardpoint-f15e-2-left-wing = Станція 2, лівий крильовий пілон
hardpoint-f15e-2b-left-inner-rail = Станція 2B, ліва внутрішня напрямна ракети
hardpoint-f15e-lcft-outer = Лівий конформний бак, зовнішній ряд
hardpoint-f15e-lcft-inner = Лівий конформний бак, внутрішній ряд
hardpoint-f15e-3c-left-forward-cft = Станція 3C, лівий конформний бак, передня ракета
hardpoint-f15e-4c-left-aft-cft = Станція 4C, лівий конформний бак, задня ракета
hardpoint-f15e-7c-right-aft-cft = Станція 7C, правий конформний бак, задня ракета
hardpoint-f15e-6c-right-forward-cft = Станція 6C, правий конформний бак, передня ракета
hardpoint-f15e-rcft-inner = Правий конформний бак, внутрішній ряд
hardpoint-f15e-rcft-outer = Правий конформний бак, зовнішній ряд
hardpoint-f15e-8b-right-inner-rail = Станція 8B, права внутрішня напрямна ракети
hardpoint-f15e-8-right-wing = Станція 8, правий крильовий пілон
hardpoint-f15e-8a-right-outer-rail = Станція 8A, права зовнішня напрямна ракети
hardpoint-c5-hold = Вантажний відсік (піддони для скидання)
hardpoint-ch47-cabin = Кабіна (десантники)
weapon-role-21 = Повітря-повітря, ІЧ-наведення, дуже мала дальність
employment-21 = Дальність: 1-6 км, більша в лоб
loadout-none-in-stock = (немає на складі)
loadout-empties = Звільняє станцію { $stations } під час завантаження
loadout-empties-two = Звільняє станції { $first } і { $second } під час завантаження
hardpoint-oh58-left-pylon = Лівий пілон озброєння
hardpoint-oh58-right-pylon = Правий пілон озброєння
hardpoint-mh60r-left-outer = Лівий зовнішній вузол підвіски (пускова установка Hellfire)
hardpoint-mh60r-left-inner = Лівий внутрішній вузол підвіски
hardpoint-mh60r-right-inner = Правий внутрішній вузол підвіски
hardpoint-typhoon-5-left-front-fuselage = Станція 5, лівий бік фюзеляжу, спереду
hardpoint-typhoon-6-left-rear-fuselage = Станція 6, лівий бік фюзеляжу, ззаду
hardpoint-typhoon-7-centreline = Станція 7, центральна вісь
hardpoint-typhoon-8-right-rear-fuselage = Станція 8, правий бік фюзеляжу, ззаду
hardpoint-typhoon-9-right-front-fuselage = Станція 9, правий бік фюзеляжу, спереду
hardpoint-typhoon-10-right-inner-wing = Станція 10, внутрішня частина правого крила
hardpoint-typhoon-11-right-wing = Станція 11, праве крило
hardpoint-typhoon-12-right-wing = Станція 12, праве крило
hardpoint-typhoon-13-right-outer-wing = Станція 13, зовнішня частина правого крила
weapon-role-22 = Кулеметний контейнер: стріляє як гармата, уздовж носа
employment-22 = Дальність: до 1,5 км, 500 набоїв на контейнер
weapon-role-23 = Боєприпас із сенсорним підривником: сорок скітів стріляють униз по техніці
employment-23 =
    Наводиться на точку, позначену прицільним контейнером під час скидання
    Скидання: вище висоти розкриття на сторінці SMS (500-3000 ft)
weapon-role-24 = Легка торпеда: спускається на парашуті, шукає під водою й наводиться на підводний човен
employment-24 =
    Програмується на сторінці WPN оператора датчиків: курс, затримка ввімкнення, схема пошуку
    Скидання: над водою, нижче 300 ft і 100 kt
weapon-role-25 = Ракета для ударів по наземних цілях з далекої відстані: летить до цілі, потім пілот наводить її за зображенням головки
employment-25 =
    Програмується на сторінці SLAM: висота польоту, дальність увімкнення головки, основна або запасна ціль
    Дальність: до 250 км, чотири в польоті одночасно
weapon-role-26 = Планувальна бомба: планує до заданої точки; дальність зростає з висотою та швидкістю скидання
employment-26 =
    Наводиться на точку контейнера або наземне захоплення, інакше на основну ціль
    Дальність: близько 20 км з малої висоти, до 130 км з великої; ППО може її збити
weapon-role-27 = Авіаційна пастка: летить у зону ППО з сигнатурою літака й відволікає її ракети
employment-27 =
    Летить до заданої точки, потім прямо до 10 хвилин
    Безпечна для цілей
weapon-role-28 = Десантники: група вояків для викидання над місцем, яке вони займуть
employment-28 =
    Через двері C-5 (дві групи) або рампу CH-47 (одна група) над зоною висадки
    Стрибок від 500 до 1500 ft над землею, повільніше 150 kt; більша частина групи має приземлитися в зоні
weapon-role-29 = Тактичний контейнер завад: скорочує придушувані радари до їхньої дальності пропалювання
employment-29 =
    Налаштовується на сторінці JAM: для кожного контейнера радар або сектор, увімк. чи вимк.
    Постановка завад робить тебе помітним здалеку
weapon-role-30 = Контейнер для ударів по аеродромах: розкладає на парашутах бетонобійні суббоєприпаси та протитанкові міни смугою 500 м
employment-30 =
    Лишається на пілоні та скидає дві секунди; летіть горизонтально й низько над ціллю
    З висоти не більше 1000 ft над землею; три вирви закривають смугу, міни чекають на техніку
weapon-role-31 = Некеровані 70-мм ракети в блоці: парами або залпами по техніці й живій силі на відкритій місцевості
employment-31 =
    Цільтеся ракетним прицілом (CCIP): він показує, куди впаде ракета, пущена зараз
    Натисніть для пари, тримайте для залпу; найкраще з пологого пікірування ближче 4 km
weapon-role-32 = Керовані лазером 70-мм ракети: кожна наводиться на лазерну пляму прицільного контейнера
employment-32 =
    Наведіть прицільний контейнер на ціль і стріляйте по осі; ракети довернуть на пляму
    До 6 km; тримайте контейнер на цілі до влучання
weapon-role-33 = Вільнопадаюча бомба 1000 lb
weapon-role-34 = Вільнопадаюча бомба 2000 lb
weapon-role-35 = Протирадіолокаційна ракета: радари та позиції ЗРК, на малій дальності
employment-35 =
    Дальність: 9-20 км
    Пуск: 3 000-10 000 ft
weapon-role-36 = Некеровані 127-мм ракети в блоці: парами або залпами по техніці й живій силі на відкритій місцевості
employment-36 =
    Цільтеся ракетним прицілом (CCIP): він показує, куди впаде ракета, пущена зараз
    Натисніть для пари, тримайте для залпу; найкраще з пологого пікірування ближче 6 km
weapon-role-37 = Протирадіолокаційна ракета на базі Sidewinder: радари та позиції ЗРК, з гелікоптера або з малої висоти
employment-37 =
    Дальність: 1-10 км
    Нижче 1 000 ft вона робить гірку й пікірує на радар згори
# AIM-54C Phoenix
weapon-role-38 = Повітря-повітря, радіолокаційне наведення, велика дальність: до шести цілей одночасно
employment-38 =
    Дальність: 2-76 км, більше в лоб
    Радар веде її по трасі цілі; власна ГСН з 10 морських миль (PH ACT: одразу з напрямної)
# AIM-7M Sparrow
weapon-role-39 = Повітря-повітря, напівактивне радіолокаційне самонаведення, середня дальність
employment-39 =
    Дальність: 1-31 км, більше в лоб
    Тримайте радар у супроводі однієї цілі до влучання
# AIM-174B
weapon-role-40 = Повітря-повітря, радіолокаційне наведення, велика дальність
employment-40 = Дальність: 3-112 км, більше в лоб
# ALARM
weapon-role-41 = Протирадіолокаційна ракета з режимом очікування: радари та позиції ЗРК
employment-41 =
    Дальність: 9-32 km по захопленому радару
    Інакше набирає висоту над точкою, 30 s висить на парашуті й пікірує на радар, що вмикається внизу
# MICA IR
weapon-role-42 = Повітря-повітря, інфрачервоне самонаведення, середня дальність
employment-42 = Дальність: 1-22 км, більше в лоб
# MICA EM
weapon-role-43 = Повітря-повітря, радіолокаційне самонаведення, середня дальність
employment-43 = Дальність: 1-36 км, більше в лоб
# AASM Hammer
weapon-role-44 = Планувальна бомба: планує до заданої точки; дальність зростає з висотою та швидкістю скидання
employment-44 =
    Наводиться на точку контейнера або наземне захоплення, інакше на основну ціль
    Дальність: близько 14 км з малої висоти, до 55 км з великої; ППО може її збити
# Meteor
weapon-role-45 = Повітря-повітря, радіолокаційне наведення, велика дальність
employment-45 = Дальність: 1-72 км, більше в лоб
# ASRAAM
weapon-role-46 = Повітря-повітря, інфрачервоне самонаведення, мала дальність
employment-46 = Дальність: 1-27 км, більше в лоб
loadout-wingmen = ВЕДЕНІ
    .facts = Від 1 до 3 ведених ШІ на такому самому літаку з тим самим озброєнням злітають за вами з інтервалом (або прилаштовуються в повітрі) і летять клином; радіоменю ({ KEY("RadioMenu") }) віддає їм команди

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Збір розвідданих про ціль, що супроводжується DLIR
employment-sigint =
    Виберіть SIGINT POD; Enter вмикає і вимикає збір.
    Відкрийте відсік і тримайте ціль розвідки захопленою в DLIR, у межах дальності збору.
    Маскування, пам'ять, втрата супроводу, погода і закриті стулки призупиняють збір; поступ зберігається для кожної цілі.
    Потрібні дальність і час залежать від складності; поступ показано на середньому MFD.
