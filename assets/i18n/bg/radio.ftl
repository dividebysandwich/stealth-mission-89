## The radio calls on the message panel next to the HUD. The voices always say the English
## text; the other languages are only read. Callsigns, base names, aircraft names, "Paddles",
## "GCA", "IFR" and "VFR" stay as they are.

## Joining phrases of one call (the punctuation between them)

radio-clauses = { $first }, { $next }
radio-sentences = { $first }. { $next }

## The controllers' stations (the name of a speaker, before the colon)

atc-station-tower = Кула { $base }
atc-station-ground = Наземен контрол { $base }
atc-station-approach = Подход { $base }
atc-station-departure = Излитане { $base }
atc-station-gca = GCA { $base }

## Wind, weather and directions (parts of other calls)

atc-wind-calm = безветрие
# $from is a heading in degrees ("270"), $knots and $gust speeds in knots.
atc-wind = вятър { $from }° { $knots } { $knots ->
        [one] възел
       *[other] възела
    }
atc-wind-gusting = вятър { $from }° { $knots } { $knots ->
        [one] възел
       *[other] възела
    }, пориви до { $gust }
atc-visibility-good = видимост 10 km или повече
atc-visibility = видимост { $km } km
# $feet: cloud base.
atc-ceiling = долна граница на облаците { $feet }
atc-sky-clear = ясно небе
atc-field-ifr = летището е IFR
atc-field-vfr = летището е VFR
# Where the aircraft is seen from the field: used as "12 miles north" and "12 miles north of
# Gutersloh".
atc-north = северно
atc-northeast = североизточно
atc-east = източно
atc-southeast = югоизточно
atc-south = южно
atc-southwest = югозападно
atc-west = западно
atc-northwest = северозападно

## The pilot's calls to the controllers. $station is one of the stations above, $miles a
## distance in nautical miles, $direction one of the directions above.

atc-radio-check = До всички станции, { $callsign }, проверка на връзката
atc-request-weather = { $station }, { $callsign }, искам времето
atc-request-approach = { $station }, { $callsign }, искам заход
atc-request-vectors = { $station }, { $callsign }, искам векториране
atc-ready-taxi = { $station }, { $callsign }, готов за рулиране
atc-ready-pad = { $station }, { $callsign }, готов за излитане от площадката
atc-ready-runway = { $station }, { $callsign }, готов за излитане, писта { $runway }
atc-inbound = { $station }, { $callsign }, { $miles } { $miles ->
        [one] миля
       *[other] мили
    } { $direction }, приближавам
atc-inbound-land = { $station }, { $callsign }, { $miles } { $miles ->
        [one] миля
       *[other] мили
    } { $direction }, приближавам за кацане
atc-straight-in = { $station }, { $callsign }, заход по права, { $miles } { $miles ->
        [one] миля
       *[other] мили
    }, колесникът е спуснат
atc-initial = { $station }, { $callsign }, начална точка, писта { $runway }
atc-base = { $callsign }, на база, колесникът е спуснат
atc-runway-in-sight = { $callsign }, виждам пистата

## The controllers' calls. $wind is one of the wind phrases above, $heading a heading in
## degrees ("045"), $runway a runway number ("36").

# $visibility, $sky and $rules are the weather phrases above.
atc-weather = { $callsign }, { $wind }, { $visibility }, { $sky }, { $rules }
atc-on-ground = { $callsign }, на земята сте, повторете след излитане
atc-radar-contact = { $callsign }, радарен контакт, продължавайте
atc-vectors = { $callsign }, радарен контакт, { $miles } { $miles ->
        [one] миля
       *[other] мили
    } { $direction } от летище { $base }, поемете курс { $heading }, доложете на { $report } { $report ->
        [one] миля
       *[other] мили
    }
atc-taxi = { $callsign }, рулирайте до писта { $runway }, { $wind }
atc-line-up = { $callsign }, писта { $runway }, заемете позиция и чакайте, трафик на финала
atc-takeoff-pad = { $callsign }, { $wind }, разрешено излитане
atc-takeoff = { $callsign }, { $wind }, писта { $runway }, разрешено излитане
atc-frequency-change = { $callsign }, смяната на честотата е разрешена
atc-departed = { $callsign }, радарен контакт, набирайте по плана, продължете по собствена навигация
atc-closed-divert = { $callsign }, летище { $base } е затворено, отклонете се към { $divert }, курс { $heading }, { $miles } { $miles ->
        [one] миля
       *[other] мили
    }
atc-closed-no-divert = { $callsign }, летище { $base } е затворено, няма запасно летище, кацнете по ваша преценка
atc-cleared-helipad = { $callsign }, разрешено кацане на вертолетната площадка
atc-expect-gca = { $callsign }, радарен контакт, { $miles } { $miles ->
        [one] миля
       *[other] мили
    } { $direction }, очаквайте заход по GCA на писта { $runway }, поемете курс { $heading }
atc-descend = снижете и поддържайте 2000
atc-expect-overhead = { $callsign }, радарен контакт, { $miles } { $miles ->
        [one] миля
       *[other] мили
    } { $direction }, очаквайте оувърхед заход на писта { $runway }, доложете на начална точка
atc-service-terminated = { $callsign }, радарното обслужване е прекратено
atc-break = { $callsign }, писта { $runway }, брейк над прага, доложете на база, спуснете колесника
atc-break-number-two = { $callsign }, писта { $runway }, номер две сте, брейк над прага, доложете на база, спуснете колесника
atc-go-around-gear = { $callsign }, на втори кръг, на втори кръг, колесникът ви е прибран
atc-check-gear = { $callsign }, проверете колесника
atc-missed-approach = { $callsign }, прекратен заход, следвайте курса на пистата, набирайте и поддържайте 2000
atc-re-enter = { $callsign }, излезте отново на начална точка
atc-continue = { $callsign }, продължавайте, трафик на пистата
atc-cleared-land = { $callsign }, { $wind }, писта { $runway }, разрешено кацане
atc-go-around-traffic = { $callsign }, на втори кръг, трафик на пистата
atc-welcome = { $callsign }, добре дошли у дома
atc-welcome-taxi = { $callsign }, добре дошли у дома, рулирайте към стоянката
atc-turn-right = { $callsign }, десен завой на курс { $heading }
atc-turn-left = { $callsign }, ляв завой на курс { $heading }
atc-established = { $callsign }, на курса, { $miles } { $miles ->
        [one] миля
       *[other] мили
    } до точката на допиране, колесникът трябва да е спуснат, започнете снижение по глисадата
atc-too-far = { $callsign }, твърде голямо отклонение от курса, набирайте и поддържайте 2000
atc-decision-height = { $callsign }, на височина за вземане на решение, виждате ли пистата?
atc-too-low = { $callsign }, твърде ниско, веднага набирайте височина

## The GCA talkdown: phrases put one after the other

atc-miles-touchdown = { $miles } { $miles ->
        [one] миля
       *[other] мили
    } до точката на допиране
atc-on-course = на курса
atc-slightly-right = леко вдясно от курса, поемете курс { $heading }
atc-right = вдясно от курса, поемете курс { $heading }
atc-slightly-left = леко вляво от курса, поемете курс { $heading }
atc-left = вляво от курса, поемете курс { $heading }
atc-on-glidepath = на глисадата
atc-well-above = доста над глисадата
atc-slightly-above = леко над глисадата
atc-slightly-below = леко под глисадата
atc-below = под глисадата, коригирайте скоростта на снижение
atc-check-wheels = проверете колесника
atc-continue-traffic = продължавайте, трафик на пистата
atc-cleared-runway = { $wind }, разрешено кацане на писта { $runway }

## The AWACS. $station is its callsign ("Magic"), $mission a mission's title.

awacs-request-picture = искам обстановка
awacs-request-bogey-dope = bogey dope
awacs-request-support = искам изтребителна подкрепа
awacs-request-base = искам най-близкото свое летище
awacs-divert = { $callsign }, { $station }, пренасочване: { $mission }, как приехте?
awacs-wilco = { $station }, { $callsign }, wilco, пренасочвам се

# A group of hostile aircraft: the parts are put one after the other, "group bearing 045,
# 32 miles, angels 20, hot, hostile, 2 contacts". $bearing is in degrees, $miles in nautical
# miles, $angels in thousands of feet. hot: flying toward the pilot; flank and beam: across;
# cold: away.
awacs-group = група, пеленг { $bearing }, { $miles } { $miles ->
        [one] миля
       *[other] мили
    }
awacs-low = на малка височина
awacs-angels = височина { $angels } хил. фута
awacs-hot = идва към вас
awacs-flank = движи се под ъгъл
awacs-beam = движи се напречно
awacs-cold = отдалечава се
awacs-hostile = противник
awacs-hostile-helicopters = вражески хеликоптери
awacs-contacts = { $count } { $count ->
        [one] контакт
       *[other] контакта
    }
# $group is such a group's description, starting with "group bearing".
awacs-picture-clean = обстановката е чиста
awacs-single = една { $group }
awacs-groups = { $count } { $count ->
        [one] група
       *[other] групи
    }
awacs-nearest = най-близка { $group }
awacs-next = следваща { $group }
awacs-third = трета { $group }
awacs-bogey-dope = най-близък противник
awacs-clean = чисто
awacs-field = най-близко свое летище { $base }, пеленг { $bearing }, { $miles } { $miles ->
        [one] миля
       *[other] мили
    }
awacs-deck = най-близка своя палуба { $base }, пеленг { $bearing }, { $miles } { $miles ->
        [one] миля
       *[other] мили
    }
awacs-no-field = отрицателно, няма отворено свое летище
awacs-primary-destroyed = добър ефект, основната цел е унищожена
awacs-secondary-destroyed = добър ефект, второстепенната цел е унищожена
awacs-splash = прието, splash one
awacs-splash-clean = splash one, обстановката е чиста

# The answers to a call for reinforcements. $aircraft is an aircraft's type name, $fighters is
# awacs-fighters.
awacs-fighters = { $count ->
        [1] един { $aircraft }
        [2] двойка { $aircraft }
        [one] { $count } самолет { $aircraft }
       *[other] { $count } самолета { $aircraft }
    }
awacs-scrambling-from = прието, вдигаме { $fighters } от база { $base }, на { $miles } { $miles ->
        [one] миля
       *[other] мили
    } от вас
awacs-scrambling = прието, вдигаме { $fighters }
awacs-committing = прието, насочваме към вас { $fighters }, на { $miles } { $miles ->
        [one] миля
       *[other] мили
    }
awacs-en-route = помощта вече идва
awacs-unable = отрицателно, няма свободни изтребители

## The carrier's landing signal officer ("Paddles") and the pilot's ball call. "Ball" is the
## landing light the pilot follows; $fuel is in thousands of pounds ("5.2").

lso-call-the-ball = { $callsign }, Paddles на връзка, обадете топката.
lso-ball = { $callsign }, топка, { $fuel }.
lso-roger = Прието, топка.
lso-wave-off = На втори кръг, на втори кръг.
lso-wave-off-gear = На втори кръг, на втори кръг. Колесникът.
lso-wave-off-foul-deck = На втори кръг, на втори кръг. Палубата е заета.
lso-power = Газ.
lso-low = Нисък си.
lso-high = Висок си.
lso-come-left = Вземи наляво.
lso-right-lineup = Надясно, по оста.
lso-fast = Бърз си.
lso-slow = Бавен си.

## The player's own kills, on the panel only: "SPLASH MIG-29  #2"

notice-splash = СВАЛЕН
notice-kill = УНИЩОЖЕН
