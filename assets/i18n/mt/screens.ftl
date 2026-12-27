# Il-kneeboard (src/kneeboard.rs, font tal-linji), il-planner tal-missjoni (src/planner.rs) u
# l-missjonijiet maħżuna (src/savegame.rs). L-abbrevjazzjonijiet tan-navigazzjoni (PT, BRG, ETA,
# PRI, SEC, KM, KT) jibqgħu bl-Ingliż.

kb-brief = BRIEF
kb-route = ROTTA
kb-map = MAPPA
kb-target = MIRA
kb-keys = TASTI
kb-tip = Mapep, noti tal-missjoni u l-gwida tat-tasti
kb-geran-file = GERAN-2 (ARKIVJU)
kb-objectives = GĦANIJIET
kb-primary = PRIMARJU: { $objective }
kb-secondary = SEKONDARJU: { $objective }
kb-times = ĦINIJIET
kb-deadline = TERMINU { $time }
kb-now = ISSA { $time }
kb-conditions = KONDIZZJONIJIET
kb-moon = QAMAR: { $phase } ({ $lit }% IMNAWWAR)
kb-armament = ARMAMENTI
kb-roe = REGOLI TAL-IMPENN
kb-total = TOTAL { $km } KM B'{ $kt } KT
kb-fuel = FJUWIL { $lbs } LBS
kb-preparing = QED JITTAĦĦAR...
kb-airborne = FIL-AJRU
kb-developing = QED JIĠI IŻVILUPPAT...
kb-no-photo = EBDA RITRATT
kb-airborne-target = MIRA FIL-AJRU
kb-scroll-vr = SKROLLJA: THUMBSTICK, SBAGĦ FUQ IL-BORD
kb-scroll-desktop = SKROLLJA: ROTA TAL-MOUSE FUQ IL-BORD

## Planner tal-missjoni

planner-low = LOW 500 FT
planner-medium = MED 5000 FT
planner-high = GĦOLI 20000 FT
planner-title = PLANNER TAL-MISSJONI
planner-route = Rotta
planner-base = BAŻI
planner-total = TOTAL { $km } KM  { $time }
planner-briefed = Rotta brifjata { $km } km, fuel { $fuel } lbs
planner-coverage = Kopertura tar-radar għal
    .note = Il-kopertura tar-radar tassumi titjira ċatta f'480kt, bay doors magħluqa.
planner-detected = { $km } km tar-rotta skoperti
planner-vprofile = PROFIL VERTIKALI: art u detezzjoni tar-radar tul ir-rotta
planner-pulse = Firxa ta' skoperta tar-radar pulse (P)
planner-doppler = Firxa ta' skoperta tar-radar doppler (D)
planner-missile = Firxa tal-missili
planner-uav = UAV tal-għadu
planner-edit-hint = Kaxkar punt biex tmexxih, il-mappa biex tgħaddiha. Ikklikkja fuq segment biex iżżid punt, ikklikkja bil-lemin biex tneħħih. Rota: zoom.
planner-edit-hint-big = Kaxkar punt biex tiċċaqilqu, ikklikkja fuq parti biex iżżid wieħed, fuq punt għall-għażliet tiegħu
planner-reset = RESET
planner-add-after = ŻID WARA
planner-view-hint = Kaxkar il-mappa biex tgħaddiha. Rota: zoom.
planner-layers = SAFFI
planner-layer-sams = Radar / sit SAM
planner-radar-types = Tipi ta' radar
planner-layer-pulse = Firxa ta' skoperta tar-radar pulse
planner-layer-doppler = Firxa ta' skoperta tar-radar Doppler
planner-layer-airfield = Ajruport

## Missjonijiet maħżuna

saves-title = MISSJONIJIET MAĦŻUNA
saves-none = L-ebda missjoni maħżuna
saves-line = { $theater }  -  { $aircraft }  -  ħin tal-missjoni { $time }
saves-saved-at = Maħżun { $date }
saves-unreadable = Ħażna li ma tinqarax (verżjoni oħra)
saves-old-map = Din il-missjoni ġiet issejvjata fuq il-mappa l-antika u iżgħar tat-teatru u ma tistax tittajjar fuq il-ġdida
saves-delete =
    .facts = Ħassar din il-ħażna
saves-rename =
    .facts = Semmi mill-ġdid din il-ħażna
saves-not-renamed = Il-ħażna ma setgħetx tiġi msemmija mill-ġdid: { $error }
saves-back =
    .facts = Lura għall-iskrin tal-missjoni waħda
saves-note = IMĦZUNA FIT-TIR: MENU > AĦZEN IL-MISSJONI
saves-delete-all = ĦASSAR KOLLHOM
    .facts = Ħassar il-ħżin kollu
saves-count = Missjonijiet imħażna: { $count }
