## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = Вежа { $base }
atc-station-ground = Руління { $base }
atc-station-approach = Підхід { $base }
atc-station-departure = Виліт { $base }
atc-station-gca = GCA { $base }

## Wind, weather and directions (parts of other calls)

atc-wind-calm = штиль
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = вітер { $from }° { $knots } { $knots ->
        [one] вузол
        [few] вузли
        [many] вузлів
       *[other] вузла
    }
atc-wind-gusting = вітер { $from }° { $knots } { $knots ->
        [one] вузол
        [few] вузли
        [many] вузлів
       *[other] вузла
    }, пориви до { $gust }
atc-visibility-good = видимість 10 км і більше
atc-visibility = видимість { $km } км
# $feet: cloud base.
atc-ceiling = нижня межа хмар { $feet }
atc-sky-clear = ясно
atc-field-ifr = на аеродромі IFR
atc-field-vfr = на аеродромі VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = північніше
atc-northeast = північно-східніше
atc-east = східніше
atc-southeast = південно-східніше
atc-south = південніше
atc-southwest = південно-західніше
atc-west = західніше
atc-northwest = північно-західніше

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = Усім станціям, { $callsign }, перевірка зв'язку
atc-request-weather = { $station }, { $callsign }, прошу погоду
atc-request-approach = { $station }, { $callsign }, прошу захід
atc-request-vectors = { $station }, { $callsign }, прошу векторення
atc-ready-taxi = { $station }, { $callsign }, до руління готовий
atc-ready-pad = { $station }, { $callsign }, до зльоту з майданчика готовий
atc-ready-runway = { $station }, { $callsign }, до зльоту готовий, смуга { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    } { $direction }, прямую до вас
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    } { $direction }, прямую на посадку
atc-straight-in = { $station }, { $callsign }, заходжу з прямої, віддалення { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    }, шасі випустив
atc-initial = { $station }, { $callsign }, на початковій точці, смуга { $runway }
atc-base = { $callsign }, на третьому, шасі випустив
atc-runway-in-sight = { $callsign }, смугу бачу

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, ви на землі, повторіть запит після зльоту
atc-radar-contact = { $callsign }, вас спостерігаю, продовжуйте
atc-vectors = { $callsign }, вас спостерігаю, { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    } { $direction } аеродрому { $base }, курс { $heading }, доповісте на віддаленні { $report } { $report ->
        [one] милі
       *[other] миль
    }
atc-taxi = { $callsign }, руліть на смугу { $runway }, { $wind }
atc-line-up = { $callsign }, смуга { $runway }, займіть виконавчий старт і чекайте, борт на посадковій прямій
atc-takeoff-pad = { $callsign }, { $wind }, зліт дозволяю
atc-takeoff = { $callsign }, { $wind }, смуга { $runway }, зліт дозволяю
atc-frequency-change = { $callsign }, зміну частоти дозволяю
atc-departed = { $callsign }, вас спостерігаю, набирайте за планом, далі самостійно за маршрутом
atc-closed-divert = { $callsign }, аеродром { $base } закрито, прямуйте на запасний { $divert }, курс { $heading }, віддалення { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    }
atc-closed-no-divert = { $callsign }, аеродром { $base } закрито, запасного немає, посадка на ваш розсуд
atc-cleared-helipad = { $callsign }, посадку на вертолітний майданчик дозволяю
atc-expect-gca = { $callsign }, вас спостерігаю, { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    } { $direction }, очікуйте захід за GCA на смугу { $runway }, курс { $heading }
atc-descend = знижуйтесь і витримуйте 2000
atc-expect-overhead = { $callsign }, вас спостерігаю, { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    } { $direction }, очікуйте прохід над смугою { $runway }, доповісте початкову точку
atc-service-terminated = { $callsign }, радіолокаційне обслуговування припинено
atc-break = { $callsign }, смуга { $runway }, відворот над торцем, доповісте на третьому, випустіть шасі
atc-break-number-two = { $callsign }, смуга { $runway }, ви другий, відворот над торцем, доповісте на третьому, випустіть шасі
atc-go-around-gear = { $callsign }, ідіть на друге коло, на друге коло, у вас прибране шасі
atc-check-gear = { $callsign }, перевірте випуск шасі
atc-missed-approach = { $callsign }, відхід на друге коло, прямуйте з курсом смуги, набирайте й витримуйте 2000
atc-re-enter = { $callsign }, повторіть вихід на початкову точку
atc-continue = { $callsign }, продовжуйте, смуга зайнята
atc-cleared-land = { $callsign }, { $wind }, смуга { $runway }, посадку дозволяю
atc-go-around-traffic = { $callsign }, ідіть на друге коло, смуга зайнята
atc-welcome = { $callsign }, з поверненням
atc-welcome-taxi = { $callsign }, з поверненням, руліть на стоянку
atc-turn-right = { $callsign }, вправо на курс { $heading }
atc-turn-left = { $callsign }, вліво на курс { $heading }
atc-established = { $callsign }, на курсі, до торкання { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    }, шасі має бути випущене, починайте зниження по глісаді
atc-too-far = { $callsign }, велике відхилення від курсу, набирайте й витримуйте 2000
atc-decision-height = { $callsign }, висота прийняття рішення, смугу бачите?
atc-too-low = { $callsign }, ідете занизько, негайно набирайте висоту

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = до торкання { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    }
atc-on-course = на курсі
atc-slightly-right = трохи правіше курсу, візьміть курс { $heading }
atc-right = правіше курсу, візьміть курс { $heading }
atc-slightly-left = трохи лівіше курсу, візьміть курс { $heading }
atc-left = лівіше курсу, візьміть курс { $heading }
atc-on-glidepath = на глісаді
atc-well-above = значно вище глісади
atc-slightly-above = трохи вище глісади
atc-slightly-below = трохи нижче глісади
atc-below = нижче глісади, виправте вертикальну швидкість
atc-check-wheels = перевірте випуск шасі
atc-continue-traffic = продовжуйте, смуга зайнята
atc-cleared-runway = { $wind }, посадку на смугу { $runway } дозволяю

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = прошу обстановку
awacs-request-bogey-dope = дайте найближчого противника
awacs-request-support = прошу підтримку винищувачів
awacs-request-base = прошу найближчий свій аеродром
awacs-divert = { $callsign }, { $station }, перенацілювання: { $mission }, як прийняли?
awacs-wilco = { $station }, { $callsign }, виконую, перенацілююсь

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = група, азимут { $bearing }, { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    }
awacs-low = на малій висоті
awacs-angels = висота { $angels } тис. футів
awacs-hot = іде на вас
awacs-flank = іде під кутом
awacs-beam = іде впоперек
awacs-cold = відходить
awacs-hostile = противник
awacs-hostile-helicopters = гелікоптери противника
awacs-contacts = { $count } { $count ->
        [one] ціль
        [few] цілі
        [many] цілей
       *[other] цілі
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = обстановка чиста
awacs-single = одна { $group }
awacs-groups = { $count } { $count ->
        [one] група
        [few] групи
        [many] груп
       *[other] групи
    }
awacs-nearest = найближча { $group }
awacs-next = наступна { $group }
awacs-third = третя { $group }
awacs-bogey-dope = найближчий противник
awacs-clean = чисто
awacs-field = найближчий свій аеродром { $base }, азимут { $bearing }, { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    }
awacs-deck = найближча своя палуба { $base }, азимут { $bearing }, { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    }
awacs-no-field = негативно, відкритих своїх аеродромів немає
awacs-primary-destroyed = гарна робота, основну ціль знищено
awacs-secondary-destroyed = гарна робота, додаткову ціль знищено
awacs-splash = прийняв, один збитий
awacs-splash-clean = один збитий, обстановка чиста

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] один { $aircraft }
        [2] пару { $aircraft }
        [one] { $count } літак { $aircraft }
        [few] { $count } літаки { $aircraft }
        [many] { $count } літаків { $aircraft }
       *[other] { $count } літака { $aircraft }
    }
awacs-scrambling-from = прийняв, піднімаємо { $fighters } з бази { $base }, віддалення від вас { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    }
awacs-scrambling = прийняв, піднімаємо { $fighters }
awacs-committing = прийняв, направляємо до вас { $fighters }, віддалення { $miles } { $miles ->
        [one] миля
        [few] милі
        [many] миль
       *[other] милі
    }
awacs-en-route = допомога вже в дорозі
awacs-unable = негативно, вільних винищувачів немає

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles на зв'язку, доповісте «кулю».
lso-ball = { $callsign }, куля, { $fuel }.
lso-roger = Прийняв, куля.
lso-wave-off = На друге коло, на друге коло.
lso-wave-off-gear = На друге коло, на друге коло. Шасі.
lso-wave-off-foul-deck = На друге коло, на друге коло. Палуба зайнята.
lso-power = Газу.
lso-low = Ідеш низько.
lso-high = Ідеш високо.
lso-come-left = Лівіше.
lso-right-lineup = Правіше, на вісь.
lso-fast = Швидкість завелика.
lso-slow = Швидкість замала.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = ЗБИТО
notice-kill = ЗНИЩЕНО
