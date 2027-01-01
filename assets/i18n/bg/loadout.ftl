# Редакторът на въоръжението (src/loadout.rs). Имената на оръжията са истинските, непреведени.

loadout-none = Няма
loadout-briefed = ПО БРИФИНГ
    .facts = Оборудването, с което е планирана мисията
loadout-own = Вашето въоръжение: ще се появи отново в следващите мисии от този вид с този самолет. { loadout-briefed } връща това на мисията.
loadout-clear = ИЗЧИСТВАНЕ
    .facts = Всички точки на окачване празни
loadout-sync = СИНХР. ЗВЕНО
    .facts = Останалите в тази мисия, които са още на инструктажа, получават този самолет и това въоръжение
loadout-synced = Самолет и въоръжение от { $name }, планиращия мисията
loadout-done = ГОТОВО
loadout-no-hardpoints = Няма точки на окачване
loadout-no-stores = Този самолет не носи оборудване
loadout-fantasy = Няма на истинския самолет
loadout-empty = Празно
loadout-out-of-stock = Няма наличност за тази мисия
loadout-mirror = Същото и от двете страни
    .facts = Зарежда и { $station }
loadout-stores = Оборудване
loadout-stations = Точки на окачване
loadout-click-drawing = Или щракнете точка върху чертежа
loadout-needs-equipment = Мисията изисква камерата или специално оборудване си

## За какво служи всяко оръжие (типове оръжия от 0 до 20)

# AIM-9M Sidewinder
weapon-role-0 = Въздух-въздух, инфрачервено самонасочване, малък обсег
# AIM-120A AMRAAM
weapon-role-1 = Въздух-въздух, радарно самонасочване, среден обсег
# AGM-88A HARM
weapon-role-2 = Противорадарна ракета: радари и позиции на SAM
# Penguin 3 ASM
weapon-role-3 = Противокорабна ракета
# AGM-84A Harpoon
weapon-role-4 = Противокорабна ракета с голям обсег
# AGM-65 Maverick
weapon-role-5 = Ракета с телевизионно насочване: машини, бункери, сгради
# GBU-12 Paveway
weapon-role-6 = Бомба с лазерно насочване: здрави цели
# Mk 20 Rockeye
weapon-role-7 = Касетъчна бомба: меки и площни цели
# Durandal
weapon-role-8 = Бомба за разрушаване на писта
# Mk 82 LDGP
weapon-role-9 = 500 lb бомба със свободно падане
# Mk 82 Snakeye
weapon-role-10 = 500 lb бомба със спирачка за пускане от малка височина
# Mk 20 Rockeye II
weapon-role-11 = Касетъчна бомба: бронирани и площни цели
# Mk 122 Fireye
weapon-role-12 = Запалителна бомба
# CBU-72 FAE
weapon-role-13 = Обемно-детониращ боеприпас: площни цели
# Mk 35 incendiary
weapon-role-14 = Запалителна касетъчна бомба
# ISCB-1 mines
weapon-role-15 = Мини за забрана на района
# IR/optical camera
weapon-role-16 = Разузнавателни снимки на целта
# 1900 lb fuel tank
weapon-role-17 = Допълнително гориво, прехвърля се при пускане
# Special cargo
weapon-role-18 = Провизии или товар за мисията
# 20 mm cannon
weapon-role-19 = Оръдието (не е оборудване)
# AGM-114 Hellfire
weapon-role-20 = Противотанкова ракета с лазерно насочване: лети натам, накъдето гледа контейнерът за прицелване

## Как се използва всяко оръжие (обсегът в км на HUD, височините във футове)

employment-0 = Обсег: 1-12 км, по-голям челно
employment-1 = Обсег: 1-38 км, по-голям челно
employment-2 =
    Обсег: 9-50 км
    Пускане: 5,000-20,000 ft
employment-3 =
    Обсег: 6-14 км (класическо насочване: 13-14 км)
    Пускане: 100-500 ft
employment-4 =
    Обсег: 6-41 км
    Пускане: 2,000-5,000 ft
employment-5 =
    Обсег: 5-10 км
    Пускане: 2,000-5,000 ft
employment-6 =
    Обсег: 1.5 км до 2.5 пъти височината, LOCK постоянен (14 км от 15,000 ft, 18 км от 25,000 ft)
    Пускане: 15,000-25,000 ft
employment-8 =
    Обсег: 0.9-1.3 км преди пистата
    Пускане: 200-500 ft
employment-9 =
    Обсег: 5-11 км преди целта
    Пускане: 3,000-20,000 ft
employment-12 =
    Обсег: 0.9-2.2 км преди целта
    Пускане: 100-500 ft
employment-16 = Обсег: снимки от 2-8 км (колкото по-близо, толкова повече противници), носът към целта
employment-18 = Обсег: пускане при "Drop supplies now", в рамките на 4 км от зоната за пускане
employment-20 =
    Обсег: 4-8 км
    Пускане: 2,000-3,000 ft
employment-guided-cluster =
    Обсег: 1.5 км до 2.5 пъти височината, LOCK постоянен (3.7 км от 3,000 ft, 6 км от 5,000 ft)
    Пускане: 3,000-5,000 ft
employment-medium-retarded =
    Обсег: 1.1-1.6 км преди целта
    Пускане: 300-1,000 ft
employment-low-retarded =
    Обсег: 0.9-1.3 км преди целта
    Пускане: 200-500 ft

## Точки на окачване

hardpoint-left-bay = Ляв отсек
hardpoint-right-bay = Десен отсек
hardpoint-left-wing-bay = Ляв отсек в крилото
hardpoint-right-wing-bay = Десен отсек в крилото
hardpoint-station-1-left-wingtip = Станция 1, края на лявото крило
hardpoint-station-2-left-outer-wing = Станция 2, външна част на лявото крило
hardpoint-station-3-left-wing = Станция 3, ляво крило
hardpoint-station-4-left-inner-wing = Станция 4, вътрешна част на лявото крило
hardpoint-station-5-centreline = Станция 5, оста на самолета
hardpoint-station-6-right-inner-wing = Станция 6, вътрешна част на дясното крило
hardpoint-station-7-right-wing = Станция 7, дясно крило
hardpoint-station-8-right-outer-wing = Станция 8, външна част на дясното крило
hardpoint-station-9-right-wingtip = Станция 9, края на дясното крило
hardpoint-station-1-left-wingtip-rail = Станция 1, релса в края на лявото крило
hardpoint-station-2-left-outer-pylon = Станция 2, външен пилон вляво
hardpoint-station-3-left-inner-pylon = Станция 3, вътрешен пилон вляво
hardpoint-station-4-right-inner-pylon = Станция 4, вътрешен пилон вдясно
hardpoint-station-5-right-outer-pylon = Станция 5, външен пилон вдясно
hardpoint-station-6-right-wingtip-rail = Станция 6, релса в края на дясното крило
hardpoint-tornado-left-wing-rail = Ляво крило, релса за Sidewinder
hardpoint-tornado-left-wing-pylon = Пилон на лявото крило
hardpoint-tornado-left-shoulder-forward = Ляво рамо, отпред
hardpoint-tornado-left-shoulder-aft = Ляво рамо, отзад
hardpoint-tornado-right-shoulder-aft = Дясно рамо, отзад
hardpoint-tornado-right-shoulder-forward = Дясно рамо, отпред
hardpoint-tornado-right-wing-pylon = Пилон на дясното крило
hardpoint-tornado-right-wing-rail = Дясно крило, релса за Sidewinder
hardpoint-a10-1-left-outer-wing = Станция 1, външна част на лявото крило
hardpoint-a10-2-left-wing = Станция 2, ляво крило
hardpoint-a10-3-left-wing = Станция 3, ляво крило
hardpoint-a10-4-left-centre-wing = Станция 4, средна част на лявото крило
hardpoint-a10-5-left-fuselage = Станция 5, ляв фюзелаж
hardpoint-a10-6-centreline = Станция 6, оста на самолета
hardpoint-a10-7-right-fuselage = Станция 7, десен фюзелаж
hardpoint-a10-8-right-centre-wing = Станция 8, средна част на дясното крило
hardpoint-a10-9-right-wing = Станция 9, дясно крило
hardpoint-a10-10-right-wing = Станция 10, дясно крило
hardpoint-a10-11-right-outer-wing = Станция 11, външна част на дясното крило
hardpoint-av8b-1-left-rail = Станция 1, лява релса за Sidewinder
hardpoint-av8b-3-left-middle-wing = Станция 3, ляво крило, среда
hardpoint-av8b-4-left-inboard-wing = Станция 4, ляво крило, до фюзелажа
hardpoint-av8b-6-right-inboard-wing = Станция 6, дясно крило, до фюзелажа
hardpoint-av8b-7-right-middle-wing = Станция 7, дясно крило, среда
hardpoint-av8b-9-right-rail = Станция 9, дясна релса за Sidewinder
hardpoint-f22-left-side-bay = Ляв страничен отсек (Sidewinder)
hardpoint-f22-left-main-bay = Главен отсек, лява половина
hardpoint-f22-right-main-bay = Главен отсек, дясна половина
hardpoint-f22-right-side-bay = Десен страничен отсек (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Станция 4, ляв отсек, външна
hardpoint-f35c-5-left-inner-bay = Станция 5, ляв отсек, вътрешна (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Станция 7, десен отсек, вътрешна (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Станция 8, десен отсек, външна
hardpoint-fa18e-8-right-inner-wing = Станция 8, вътрешна част на дясното крило
hardpoint-fa18e-10-right-outer-wing = Станция 10, външна част на дясното крило
hardpoint-fa18e-11-right-wingtip = Станция 11, края на дясното крило
hardpoint-a6-1-left-outer-wing = Станция 1, външна част на лявото крило
hardpoint-a6-2-left-inner-wing = Станция 2, вътрешна част на лявото крило
hardpoint-a6-4-right-inner-wing = Станция 4, вътрешна част на дясното крило
hardpoint-a6-5-right-outer-wing = Станция 5, външна част на дясното крило
hardpoint-f14-1a-left-shoulder = Станция 1A, ляв рамен релс
hardpoint-f14-1b-left-glove = Станция 1B, ляв пилон на корена на крилото
hardpoint-f14-2-left-nacelle = Станция 2, лява мотогондола
hardpoint-f14-3-left-front-tunnel = Станция 3, преден тунел, ляв
hardpoint-f14-4-left-rear-tunnel = Станция 4, заден тунел, ляв
hardpoint-f14-5-right-rear-tunnel = Станция 5, заден тунел, десен
hardpoint-f14-6-right-front-tunnel = Станция 6, преден тунел, десен
hardpoint-f14-7-right-nacelle = Станция 7, дясна мотогондола
hardpoint-f14-8b-right-glove = Станция 8B, десен пилон на корена на крилото
hardpoint-f14-8a-right-shoulder = Станция 8A, десен рамен релс
hardpoint-f111-3a-left-rail = Станция 3A, лява релса за Sidewinder
hardpoint-f111-3-left-outer-wing = Станция 3, външна част на лявото крило
hardpoint-f111-4-left-inner-wing = Станция 4, вътрешна част на лявото крило
hardpoint-f111-5-right-inner-wing = Станция 5, вътрешна част на дясното крило
hardpoint-f111-6-right-outer-wing = Станция 6, външна част на дясното крило
hardpoint-f111-6a-right-rail = Станция 6A, дясна релса за Sidewinder
hardpoint-f4-1-left-outboard = Станция 1, ляв външен пилон
hardpoint-f4-2a-left-outer-rail = Станция 2A, лява външна релса за Sidewinder
hardpoint-f4-2-left-inboard = Станция 2, ляв вътрешен пилон
hardpoint-f4-2b-left-inner-rail = Станция 2B, лява вътрешна релса за Sidewinder
hardpoint-f4-3-left-forward-well = Станция 3, лява предна ниша за Sparrow
hardpoint-f4-4-left-aft-well = Станция 4, лява задна ниша за Sparrow
hardpoint-f4-5-centreline = Станция 5, оста на самолета
hardpoint-f4-6-right-aft-well = Станция 6, дясна задна ниша за Sparrow
hardpoint-f4-7-right-forward-well = Станция 7, дясна предна ниша за Sparrow
hardpoint-f4-8b-right-inner-rail = Станция 8B, дясна вътрешна релса за Sidewinder
hardpoint-f4-8-right-inboard = Станция 8, десен вътрешен пилон
hardpoint-f4-8a-right-outer-rail = Станция 8A, дясна външна релса за Sidewinder
hardpoint-f4-9-right-outboard = Станция 9, десен външен пилон
hardpoint-f15e-2a-left-outer-rail = Станция 2A, лява външна релса за ракета
hardpoint-f15e-2-left-wing = Станция 2, пилон на лявото крило
hardpoint-f15e-2b-left-inner-rail = Станция 2B, лява вътрешна релса за ракета
hardpoint-f15e-lcft-outer = Ляв конформен резервоар, външен ред
hardpoint-f15e-lcft-inner = Ляв конформен резервоар, вътрешен ред
hardpoint-f15e-3c-left-forward-cft = Станция 3C, ляв конформен резервоар, предна ракета
hardpoint-f15e-4c-left-aft-cft = Станция 4C, ляв конформен резервоар, задна ракета
hardpoint-f15e-7c-right-aft-cft = Станция 7C, десен конформен резервоар, задна ракета
hardpoint-f15e-6c-right-forward-cft = Станция 6C, десен конформен резервоар, предна ракета
hardpoint-f15e-rcft-inner = Десен конформен резервоар, вътрешен ред
hardpoint-f15e-rcft-outer = Десен конформен резервоар, външен ред
hardpoint-f15e-8b-right-inner-rail = Станция 8B, дясна вътрешна релса за ракета
hardpoint-f15e-8-right-wing = Станция 8, пилон на дясното крило
hardpoint-f15e-8a-right-outer-rail = Станция 8A, дясна външна релса за ракета
hardpoint-c5-hold = Товарен отсек (палети за десантиране)
hardpoint-ch47-cabin = Кабина (парашутисти)
weapon-role-21 = Въздух-въздух, инфрачервено насочване, много малък обхват
employment-21 = Обхват: 1-6 км, по-голям челно
loadout-none-in-stock = (няма наличност)
loadout-empties = Изпразва станция { $stations } при зареждане
loadout-empties-two = Изпразва станции { $first } и { $second } при зареждане
hardpoint-oh58-left-pylon = Ляв пилон за въоръжение
hardpoint-oh58-right-pylon = Десен пилон за въоръжение
hardpoint-mh60r-left-outer = Ляв външен възел (пускова установка Hellfire)
hardpoint-mh60r-left-inner = Ляв вътрешен възел
hardpoint-mh60r-right-inner = Десен вътрешен възел
hardpoint-typhoon-5-left-front-fuselage = Станция 5, ляв фюзелаж, отпред
hardpoint-typhoon-6-left-rear-fuselage = Станция 6, ляв фюзелаж, отзад
hardpoint-typhoon-7-centreline = Станция 7, оста на самолета
hardpoint-typhoon-8-right-rear-fuselage = Станция 8, десен фюзелаж, отзад
hardpoint-typhoon-9-right-front-fuselage = Станция 9, десен фюзелаж, отпред
hardpoint-typhoon-10-right-inner-wing = Станция 10, вътрешна част на дясното крило
hardpoint-typhoon-11-right-wing = Станция 11, дясно крило
hardpoint-typhoon-12-right-wing = Станция 12, дясно крило
hardpoint-typhoon-13-right-outer-wing = Станция 13, външна част на дясното крило
weapon-role-22 = Картуш с картечница: стреля като оръдието, по оста на носа
employment-22 = Обхват: до 1,5 км, 500 патрона на картуш
weapon-role-23 = Оръжие със сензорен взривател: четиридесет скийта стрелят надолу по машините под него
employment-23 =
    Насочва се към точката, маркирана с прицелния контейнер при пускането
    Пускане: над височината на отваряне от страницата SMS (500-3000 ft)
weapon-role-24 = Лека торпеда: спуска се с парашут, търси под водата и се насочва към подводница
employment-24 =
    Програмира се на страницата WPN на сензорния оператор: курс, закъснение, схема на търсене
    Пускане: над вода, под 300 ft и 100 kt
weapon-role-25 = Ракета за удари по наземни цели от разстояние: лети до целта, след което пилотът я насочва по образа от главата ѝ
employment-25 =
    Програмира се на страницата SLAM: височина на полета, разстояние за включване на главата, основна или резервна цел
    Обсег: до 250 km, четири едновременно във въздуха
weapon-role-26 = Планираща бомба: планира до зададената точка; обсегът расте с височината и скоростта на пускане
employment-26 =
    Насочва се към точката на контейнера или наземното прихващане, иначе към основната цел
    Обсег: около 20 км ниско, до 130 км от високо; ПВО може да я свали
weapon-role-27 = Въздушна примамка: влита в ПВО със сигнатурата на самолет и привлича ракетите ѝ
employment-27 =
    Лети до зададената точка, после направо до 10 минути
    Безвредна за целите
weapon-role-28 = Парашутисти: група войници за десант над място, което превземат
employment-28 =
    През вратите на C-5 (две групи) или рампата на CH-47 (една група) над зоната за десант
    Скок между 500 и 1500 ft над земята, под 150 kt; повечето от групата трябва да кацнат в зоната
weapon-role-29 = Тактически контейнер за заглушаване: свежда заглушените радари до обхвата им на пробив
employment-29 =
    Настройва се на страница JAM: по един радар или сектор за контейнер, вкл. или изкл.
    Заглушаването те прави видим от по-далеч
weapon-role-30 = Касета за атака на летища: разпръсква бомбички за кратери и противотанкови мини на парашути по ивица от 500 m
employment-30 =
    Остава на пилона и изхвърля две секунди; летете хоризонтално и ниско над целта
    От не повече от 1000 ft над земята; три кратера затварят писта, мините чакат превозни средства
weapon-role-31 = Неуправляеми 70-мм ракети в блок: по двойки или в залпове срещу техника и открито разположени войски
employment-31 =
    Целете се с ракетния мерник (CCIP): показва къде пада ракета, изстреляна сега
    Натиснете за двойка, задръжте за залп; най-добре от полегато пикиране до 4 km
weapon-role-32 = Лазерно насочвани 70-мм ракети: всяка се насочва към лазерното петно на прицелния контейнер
employment-32 =
    Насочете прицелния контейнер към целта и стреляйте по носа; завиват към петното
    До 6 km; дръжте контейнера на целта до попадението
weapon-role-33 = 1000 lb бомба със свободно падане
weapon-role-34 = 2000 lb бомба със свободно падане
weapon-role-35 = Противорадарна ракета: радари и позиции на SAM, на малък обсег
employment-35 =
    Обсег: 9-20 км
    Пускане: 3,000-10,000 ft
weapon-role-36 = Неуправляеми 127-мм ракети в блок: по двойки или в залпове срещу техника и открито разположени войски
employment-36 =
    Целете се с ракетния мерник (CCIP): показва къде пада ракета, изстреляна сега
    Натиснете за двойка, задръжте за залп; най-добре от полегато пикиране до 6 km
weapon-role-37 = Противорадарна ракета на Sidewinder: радари и позиции на SAM, от хеликоптер или от малка височина
employment-37 =
    Обсег: 1-10 км
    Под 1,000 ft излита нагоре и пикира върху радара отгоре
# AIM-54C Phoenix
weapon-role-38 = Въздух-въздух, радарно насочване, голям обсег: до шест цели едновременно
employment-38 =
    Обсег: 2-76 км, по-голям челно
    Радарът го насочва по неговата следа; собствената му глава от 10 морски мили (PH ACT: от релсата)
# AIM-7M Sparrow
weapon-role-39 = Въздух-въздух, полуактивно радарно самонасочване, среден обсег
employment-39 =
    Обсег: 1-31 км, по-голям челно
    Задръжте радарното съпровождане на целта до попадението
# AIM-174B
weapon-role-40 = Въздух-въздух, радарно насочване, голям обсег
employment-40 = Обсег: 3-112 км, по-голям челно
# ALARM
weapon-role-41 = Противорадарна ракета с режим на изчакване: радари и позиции на SAM
employment-41 =
    Обхват: 9-32 km срещу захванат радар
    Иначе се изкачва над точката, виси 30 s на парашута си и пикира към радар, който се включи отдолу
# MICA IR
weapon-role-42 = Въздух-въздух, инфрачервено самонасочване, среден обсег
employment-42 = Обсег: 1-22 км, по-голям челно
# MICA EM
weapon-role-43 = Въздух-въздух, радарно самонасочване, среден обсег
employment-43 = Обсег: 1-36 км, по-голям челно
# AASM Hammer
weapon-role-44 = Планираща бомба: планира до зададената точка; обсегът расте с височината и скоростта на пускане
employment-44 =
    Насочва се към точката на контейнера или наземното прихващане, иначе към основната цел
    Обсег: около 14 км ниско, до 55 км от високо; ПВО може да я свали
# Meteor
weapon-role-45 = Въздух-въздух, радарно насочване, голям обсег
employment-45 = Обсег: 1-72 км, по-голям челно
# ASRAAM
weapon-role-46 = Въздух-въздух, инфрачервено самонасочване, малък обсег
employment-46 = Обсег: 1-27 км, по-голям челно
loadout-wingmen = ВОДЕНИ
    .facts = 1 до 3 ИИ водени в същия самолет със същото въоръжение излитат с теб на стъпала (или се присъединяват във въздуха) и летят във V строй; радиоменюто ({ KEY("RadioMenu") }) им дава заповеди

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Събиране на разузнавателни данни за цел, следена с DLIR
employment-sigint =
    Изберете SIGINT POD; Enter включва и изключва събирането.
    Отворете отсека и дръжте разузнавателната цел захваната в DLIR, в обхвата на събиране.
    Маскиране, памет, загубено следене, време и затворени врати спират събирането; напредъкът се пази за всяка цел.
    Нужните обхват и време зависят от трудността; напредъкът е на средния MFD.
