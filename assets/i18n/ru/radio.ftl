## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = Вышка { $base }
atc-station-ground = Руление { $base }
atc-station-approach = Подход { $base }
atc-station-departure = Вылет { $base }
atc-station-gca = GCA { $base }

## Wind, weather and directions (parts of other calls)

atc-wind-calm = штиль
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = ветер { $from }° { $knots } { $knots ->
        [one] узел
        [few] узла
        [many] узлов
       *[other] узла
    }
atc-wind-gusting = ветер { $from }° { $knots } { $knots ->
        [one] узел
        [few] узла
        [many] узлов
       *[other] узла
    }, порывы до { $gust }
atc-visibility-good = видимость 10 км и более
atc-visibility = видимость { $km } км
# $feet: cloud base.
atc-ceiling = нижняя кромка облаков { $feet }
atc-sky-clear = ясно
atc-field-ifr = на аэродроме IFR
atc-field-vfr = на аэродроме VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = севернее
atc-northeast = северо-восточнее
atc-east = восточнее
atc-southeast = юго-восточнее
atc-south = южнее
atc-southwest = юго-западнее
atc-west = западнее
atc-northwest = северо-западнее

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Всем станциям, { $callsign }, проверка связи
atc-request-weather = { $station }, { $callsign }, прошу погоду
atc-request-approach = { $station }, { $callsign }, прошу заход
atc-request-vectors = { $station }, { $callsign }, прошу векторение
atc-ready-taxi = { $station }, { $callsign }, к рулению готов
atc-ready-pad = { $station }, { $callsign }, к взлёту с площадки готов
atc-ready-runway = { $station }, { $callsign }, к взлёту готов, полоса { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    } { $direction }, следую к вам
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    } { $direction }, следую на посадку
atc-straight-in = { $station }, { $callsign }, захожу с прямой, удаление { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    }, шасси выпустил
atc-initial = { $station }, { $callsign }, на начальной точке, полоса { $runway }
atc-base = { $callsign }, на третьем, шасси выпустил
atc-runway-in-sight = { $callsign }, полосу наблюдаю

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, вы на земле, повторите запрос после взлёта
atc-radar-contact = { $callsign }, вас наблюдаю, продолжайте
atc-vectors = { $callsign }, вас наблюдаю, { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    } { $direction } аэродрома { $base }, курс { $heading }, доложите на удалении { $report } { $report ->
        [one] мили
       *[other] миль
    }
atc-taxi = { $callsign }, рулите на полосу { $runway }, { $wind }
atc-line-up = { $callsign }, полоса { $runway }, занимайте исполнительный и ждите, борт на посадочной прямой
atc-takeoff-pad = { $callsign }, { $wind }, взлёт разрешаю
atc-takeoff = { $callsign }, { $wind }, полоса { $runway }, взлёт разрешаю
atc-frequency-change = { $callsign }, смену частоты разрешаю
atc-departed = { $callsign }, вас наблюдаю, набирайте по плану, далее самостоятельно по маршруту
atc-closed-divert = { $callsign }, аэродром { $base } закрыт, следуйте на запасной { $divert }, курс { $heading }, удаление { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    }
atc-closed-no-divert = { $callsign }, аэродром { $base } закрыт, запасного нет, посадка по вашему усмотрению
atc-cleared-helipad = { $callsign }, посадку на вертолётную площадку разрешаю
atc-expect-gca = { $callsign }, вас наблюдаю, { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    } { $direction }, ожидайте заход по GCA на полосу { $runway }, курс { $heading }
atc-descend = снижайтесь и выдерживайте 2000
atc-expect-overhead = { $callsign }, вас наблюдаю, { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    } { $direction }, ожидайте проход над полосой { $runway }, доложите начальную точку
atc-service-terminated = { $callsign }, радиолокационное обслуживание прекращено
atc-break = { $callsign }, полоса { $runway }, отворот над торцом, доложите на третьем, шасси выпустить
atc-break-number-two = { $callsign }, полоса { $runway }, вы второй, отворот над торцом, доложите на третьем, шасси выпустить
atc-go-around-gear = { $callsign }, уходите на второй круг, на второй круг, у вас убрано шасси
atc-check-gear = { $callsign }, проверьте выпуск шасси
atc-missed-approach = { $callsign }, уход на второй круг, следуйте с курсом полосы, набирайте и выдерживайте 2000
atc-re-enter = { $callsign }, повторите выход на начальную точку
atc-continue = { $callsign }, продолжайте, полоса занята
atc-cleared-land = { $callsign }, { $wind }, полоса { $runway }, посадку разрешаю
atc-go-around-traffic = { $callsign }, уходите на второй круг, полоса занята
atc-welcome = { $callsign }, с возвращением
atc-welcome-taxi = { $callsign }, с возвращением, рулите на стоянку
atc-turn-right = { $callsign }, вправо на курс { $heading }
atc-turn-left = { $callsign }, влево на курс { $heading }
atc-established = { $callsign }, на курсе, до касания { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    }, шасси должно быть выпущено, начинайте снижение по глиссаде
atc-too-far = { $callsign }, большое уклонение от курса, набирайте и выдерживайте 2000
atc-decision-height = { $callsign }, высота принятия решения, полосу наблюдаете?
atc-too-low = { $callsign }, низко идёте, немедленно набирайте высоту

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = до касания { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    }
atc-on-course = на курсе
atc-slightly-right = чуть правее курса, возьмите курс { $heading }
atc-right = правее курса, возьмите курс { $heading }
atc-slightly-left = чуть левее курса, возьмите курс { $heading }
atc-left = левее курса, возьмите курс { $heading }
atc-on-glidepath = на глиссаде
atc-well-above = значительно выше глиссады
atc-slightly-above = чуть выше глиссады
atc-slightly-below = чуть ниже глиссады
atc-below = ниже глиссады, исправьте вертикальную скорость
atc-check-wheels = проверьте выпуск шасси
atc-continue-traffic = продолжайте, полоса занята
atc-cleared-runway = { $wind }, посадку на полосу { $runway } разрешаю

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = прошу обстановку
awacs-request-bogey-dope = дайте ближайшего противника
awacs-request-support = прошу поддержку истребителей
awacs-request-base = прошу ближайший свой аэродром
awacs-divert = { $callsign }, { $station }, перенацеливание: { $mission }, как приняли?
awacs-wilco = { $station }, { $callsign }, выполняю, перенацеливаюсь

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = группа, азимут { $bearing }, { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    }
awacs-low = на малой высоте
awacs-angels = высота { $angels } тыс. футов
awacs-hot = идёт на вас
awacs-flank = идёт под углом
awacs-beam = идёт поперёк
awacs-cold = уходит
awacs-hostile = противник
awacs-hostile-helicopters = вертолёты противника
awacs-contacts = { $count } { $count ->
        [one] цель
        [few] цели
        [many] целей
       *[other] цели
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = обстановка чистая
awacs-single = одна { $group }
awacs-groups = { $count } { $count ->
        [one] группа
        [few] группы
        [many] групп
       *[other] группы
    }
awacs-nearest = ближайшая { $group }
awacs-next = следующая { $group }
awacs-third = третья { $group }
awacs-bogey-dope = ближайший противник
awacs-clean = чисто
awacs-field = ближайший свой аэродром { $base }, азимут { $bearing }, { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    }
awacs-deck = ближайшая своя палуба { $base }, азимут { $bearing }, { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    }
awacs-no-field = отрицательно, открытых своих аэродромов нет
awacs-primary-destroyed = отличная работа, основная цель уничтожена
awacs-secondary-destroyed = отличная работа, запасная цель уничтожена
awacs-splash = понял, один сбит
awacs-splash-clean = один сбит, обстановка чистая

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] один { $aircraft }
        [2] пару { $aircraft }
        [one] { $count } самолёт { $aircraft }
        [few] { $count } самолёта { $aircraft }
        [many] { $count } самолётов { $aircraft }
       *[other] { $count } самолёта { $aircraft }
    }
awacs-scrambling-from = понял, поднимаем { $fighters } с базы { $base }, удаление от вас { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    }
awacs-scrambling = понял, поднимаем { $fighters }
awacs-committing = понял, направляем к вам { $fighters }, удаление { $miles } { $miles ->
        [one] миля
        [few] мили
        [many] миль
       *[other] мили
    }
awacs-en-route = помощь уже в пути
awacs-unable = отрицательно, свободных истребителей нет

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles на связи, доложите «шар».
lso-ball = { $callsign }, шар, { $fuel }.
lso-roger = Принял, шар.
lso-wave-off = На второй круг, на второй круг.
lso-wave-off-gear = На второй круг, на второй круг. Шасси.
lso-wave-off-foul-deck = На второй круг, на второй круг. Палуба занята.
lso-power = Газу.
lso-low = Низко идёшь.
lso-high = Высоко идёшь.
lso-come-left = Левее.
lso-right-lineup = Правее, на ось.
lso-fast = Скорость велика.
lso-slow = Скорость мала.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = СБИТ
notice-kill = УНИЧТОЖЕН
