# Eagarthóir an armlóin (src/loadout.rs). Is iad ainmneacha fíor na n-arm atá ann, gan aistriú.

loadout-none = Ceann ar bith
loadout-briefed = BRIEFING
    .facts = Na stóir a pleanáladh sa bhriefing
loadout-own = Do threalamh féin: tiocfaidh sé arís ar na chéad mhisin eile den chineál seo leis an aerárthach seo. Tugann { loadout-briefed } trealamh an mhisin ar ais.
loadout-clear = FOLAMH
    .facts = Gach pointe armála folamh
loadout-sync = SIONCRÓIGH EITILT
    .facts = Faigheann an chuid eile ar an misean seo atá fós ag an mbriefáil an t-aerárthach seo agus an t-armlón seo
loadout-synced = Aerárthach agus armlón ó { $name }, pleanálaí an mhisin
loadout-done = DÉANTA
loadout-no-hardpoints = Gan pointí armála
loadout-no-stores = Ní iompraíonn an t-aerárthach seo aon stóir
loadout-fantasy = Níl ar an aerárthach fíor
loadout-empty = Folamh
loadout-out-of-stock = Gan aon cheann i stoc don mhisean seo
loadout-mirror = Mar an gcéanna ar an dá thaobh
    .facts = Luchtaíonn { $station } freisin
loadout-stores = Stóir
loadout-stations = Stáisiúin
loadout-click-drawing = Nó cliceáil ar stáisiún ar an líníocht
loadout-needs-equipment = Teastaíonn a cheamara nó trealamh speisialta ón misean

## Cad chuige a bhfuil gach arm

# AIM-9M Sidewinder
weapon-role-0 = Aer-go-haer, baile infridhearg, raon gearr
# AIM-120A AMRAAM
weapon-role-1 = Aer-go-haer, baile radair, raon meánach
# AGM-88A HARM
weapon-role-2 = Diúracán frith-radair: radair agus láithreáin SAM
# Penguin 3 ASM
weapon-role-3 = Diúracán frith-loinge
# AGM-84A Harpoon
weapon-role-4 = Diúracán frith-loinge fadraoin
# AGM-65 Maverick
weapon-role-5 = Diúracán treoraithe ag teilifís: feithiclí, buncair, foirgnimh
# GBU-12 Paveway
weapon-role-6 = Buama treoraithe ag léasar: spriocanna crua
# Mk 20 Rockeye
weapon-role-7 = Buama braisle: spriocanna boga agus achair
# Durandal
weapon-role-8 = Buama chráitéar rúidbhealaigh
# Mk 82 LDGP
weapon-role-9 = Buama titim shaor 500 lb
# Mk 82 Snakeye
weapon-role-10 = Buama moillithe 500 lb do scaoileadh ísealairde
# Mk 20 Rockeye II
weapon-role-11 = Buama braisle: armúr agus spriocanna achair
# Mk 122 Fireye
weapon-role-12 = Buama dóiteáin
# CBU-72 FAE
weapon-role-13 = Pléascán aer-breosla: spriocanna achair
# Mk 35 incendiary
weapon-role-14 = Buama braisle dóiteáin
# ISCB-1 mines
weapon-role-15 = Mianaigh chosc achair
# IR/optical camera
weapon-role-16 = Grianghraif fhaisnéise den sprioc
# 1900 lb fuel tank
weapon-role-17 = Breosla breise, aistrithe nuair a scaoiltear é
# Special cargo
weapon-role-18 = Soláthairtí nó lasta don mhisean
# 20 mm cannon
weapon-role-19 = An gunna (ní stór é)
# AGM-114 Hellfire
weapon-role-20 = Diúracán frith-armúir treoraithe ag léasar: eitlíonn sé go dtí an áit a bhfuil an targeting pod ag féachaint

## Conas a úsáidtear gach arm (raonta i km an HUD, airde i bhfeet)

employment-0 = Raon: 1-12 km, níos faide ar aghaidh
employment-1 = Raon: 1-38 km, níos faide ar aghaidh
employment-2 =
    Raon: 9-50 km
    Lainseáil: 5,000-20,000 ft
employment-3 =
    Raon: 6-14 km (treoir chlasaiceach: 13-14 km)
    Lainseáil: 100-500 ft
employment-4 =
    Raon: 6-41 km
    Lainseáil: 2,000-5,000 ft
employment-5 =
    Raon: 5-10 km
    Lainseáil: 2,000-5,000 ft
employment-6 =
    Raon: 1.5 km go 2.5 oiread an airde, LOCK seasta (14 km ó 15,000 ft, 18 km ó 25,000 ft)
    Scaoileadh: 15,000-25,000 ft
employment-8 =
    Raon: 0.9-1.3 km roimh an rúidbhealach
    Scaoileadh: 200-500 ft
employment-9 =
    Raon: 5-11 km roimh an sprioc
    Scaoileadh: 3,000-20,000 ft
employment-12 =
    Raon: 0.9-2.2 km roimh an sprioc
    Scaoileadh: 100-500 ft
employment-16 = Raon: grianghraif ó 2-8 km (dá ghiorra, is mó naimhde), srón ar an sprioc
employment-18 = Raon: scaoil ag "Drop supplies now", laistigh de 4 km den limistéar scaoilte
employment-20 =
    Raon: 4-8 km
    Lainseáil: 2,000-3,000 ft
employment-guided-cluster =
    Raon: 1.5 km go 2.5 oiread an airde, LOCK seasta (3.7 km ó 3,000 ft, 6 km ó 5,000 ft)
    Scaoileadh: 3,000-5,000 ft
employment-medium-retarded =
    Raon: 1.1-1.6 km roimh an sprioc
    Scaoileadh: 300-1,000 ft
employment-low-retarded =
    Raon: 0.9-1.3 km roimh an sprioc
    Scaoileadh: 200-500 ft

## Pointí armála

hardpoint-left-bay = Clós clé
hardpoint-right-bay = Clós deas
hardpoint-left-wing-bay = Clós sciatháin chlé
hardpoint-right-wing-bay = Clós sciatháin dheis
hardpoint-station-1-left-wingtip = Stáisiún 1, barr sciatháin chlé
hardpoint-station-2-left-outer-wing = Stáisiún 2, sciathán clé seachtrach
hardpoint-station-3-left-wing = Stáisiún 3, sciathán clé
hardpoint-station-4-left-inner-wing = Stáisiún 4, sciathán clé istigh
hardpoint-station-5-centreline = Stáisiún 5, lárlíne
hardpoint-station-6-right-inner-wing = Stáisiún 6, sciathán deas istigh
hardpoint-station-7-right-wing = Stáisiún 7, sciathán deas
hardpoint-station-8-right-outer-wing = Stáisiún 8, sciathán deas seachtrach
hardpoint-station-9-right-wingtip = Stáisiún 9, barr sciatháin dheis
hardpoint-station-1-left-wingtip-rail = Stáisiún 1, ráille barr sciatháin chlé
hardpoint-station-2-left-outer-pylon = Stáisiún 2, pylon clé seachtrach
hardpoint-station-3-left-inner-pylon = Stáisiún 3, pylon clé istigh
hardpoint-station-4-right-inner-pylon = Stáisiún 4, pylon deas istigh
hardpoint-station-5-right-outer-pylon = Stáisiún 5, pylon deas seachtrach
hardpoint-station-6-right-wingtip-rail = Stáisiún 6, ráille barr sciatháin dheis
hardpoint-tornado-left-wing-rail = Sciathán clé, ráille Sidewinder
hardpoint-tornado-left-wing-pylon = Pylon sciatháin chlé
hardpoint-tornado-left-shoulder-forward = Gualainn chlé, chun tosaigh
hardpoint-tornado-left-shoulder-aft = Gualainn chlé, chun deiridh
hardpoint-tornado-right-shoulder-aft = Gualainn dheas, chun deiridh
hardpoint-tornado-right-shoulder-forward = Gualainn dheas, chun tosaigh
hardpoint-tornado-right-wing-pylon = Pylon sciatháin dheis
hardpoint-tornado-right-wing-rail = Sciathán deas, ráille Sidewinder
hardpoint-a10-1-left-outer-wing = Stáisiún 1, sciathán clé seachtrach
hardpoint-a10-2-left-wing = Stáisiún 2, sciathán clé
hardpoint-a10-3-left-wing = Stáisiún 3, sciathán clé
hardpoint-a10-4-left-centre-wing = Stáisiún 4, sciathán clé láir
hardpoint-a10-5-left-fuselage = Stáisiún 5, fiúslóg chlé
hardpoint-a10-6-centreline = Stáisiún 6, lárlíne
hardpoint-a10-7-right-fuselage = Stáisiún 7, fiúslóg dheas
hardpoint-a10-8-right-centre-wing = Stáisiún 8, sciathán deas láir
hardpoint-a10-9-right-wing = Stáisiún 9, sciathán deas
hardpoint-a10-10-right-wing = Stáisiún 10, sciathán deas
hardpoint-a10-11-right-outer-wing = Stáisiún 11, sciathán deas seachtrach
hardpoint-av8b-1-left-rail = Stáisiún 1, ráille Sidewinder clé
hardpoint-av8b-3-left-middle-wing = Stáisiún 3, sciathán clé, lár
hardpoint-av8b-4-left-inboard-wing = Stáisiún 4, sciathán clé, istigh
hardpoint-av8b-6-right-inboard-wing = Stáisiún 6, sciathán deas, istigh
hardpoint-av8b-7-right-middle-wing = Stáisiún 7, sciathán deas, lár
hardpoint-av8b-9-right-rail = Stáisiún 9, ráille Sidewinder deas
hardpoint-f22-left-side-bay = Clós taoibh clé (Sidewinder)
hardpoint-f22-left-main-bay = Príomhchlós, leath chlé
hardpoint-f22-right-main-bay = Príomhchlós, leath dheas
hardpoint-f22-right-side-bay = Clós taoibh deas (Sidewinder)
hardpoint-f35c-4-left-outer-bay = Stáisiún 4, clós clé, seachtrach
hardpoint-f35c-5-left-inner-bay = Stáisiún 5, clós clé, istigh (AMRAAM)
hardpoint-f35c-7-right-inner-bay = Stáisiún 7, clós deas, istigh (AMRAAM)
hardpoint-f35c-8-right-outer-bay = Stáisiún 8, clós deas, seachtrach
hardpoint-fa18e-8-right-inner-wing = Stáisiún 8, sciathán deas istigh
hardpoint-fa18e-10-right-outer-wing = Stáisiún 10, sciathán deas seachtrach
hardpoint-fa18e-11-right-wingtip = Stáisiún 11, barr sciatháin dheis
hardpoint-a6-1-left-outer-wing = Stáisiún 1, sciathán clé seachtrach
hardpoint-a6-2-left-inner-wing = Stáisiún 2, sciathán clé istigh
hardpoint-a6-4-right-inner-wing = Stáisiún 4, sciathán deas istigh
hardpoint-a6-5-right-outer-wing = Stáisiún 5, sciathán deas seachtrach
hardpoint-f14-1a-left-shoulder = Stáisiún 1A, ráille gualainne clé
hardpoint-f14-1b-left-glove = Stáisiún 1B, pílón fréimhe sciatháin clé
hardpoint-f14-2-left-nacelle = Stáisiún 2, nasaille clé
hardpoint-f14-3-left-front-tunnel = Stáisiún 3, tollán tosaigh, clé
hardpoint-f14-4-left-rear-tunnel = Stáisiún 4, tollán deiridh, clé
hardpoint-f14-5-right-rear-tunnel = Stáisiún 5, tollán deiridh, deas
hardpoint-f14-6-right-front-tunnel = Stáisiún 6, tollán tosaigh, deas
hardpoint-f14-7-right-nacelle = Stáisiún 7, nasaille deas
hardpoint-f14-8b-right-glove = Stáisiún 8B, pílón fréimhe sciatháin deas
hardpoint-f14-8a-right-shoulder = Stáisiún 8A, ráille gualainne deas
hardpoint-f111-3a-left-rail = Stáisiún 3A, ráille Sidewinder clé
hardpoint-f111-3-left-outer-wing = Stáisiún 3, sciathán clé seachtrach
hardpoint-f111-4-left-inner-wing = Stáisiún 4, sciathán clé istigh
hardpoint-f111-5-right-inner-wing = Stáisiún 5, sciathán deas istigh
hardpoint-f111-6-right-outer-wing = Stáisiún 6, sciathán deas seachtrach
hardpoint-f111-6a-right-rail = Stáisiún 6A, ráille Sidewinder deas
hardpoint-f4-1-left-outboard = Stáisiún 1, piolón seachtrach clé
hardpoint-f4-2a-left-outer-rail = Stáisiún 2A, ráille Sidewinder seachtrach clé
hardpoint-f4-2-left-inboard = Stáisiún 2, piolón inmheánach clé
hardpoint-f4-2b-left-inner-rail = Stáisiún 2B, ráille Sidewinder inmheánach clé
hardpoint-f4-3-left-forward-well = Stáisiún 3, log Sparrow tosaigh clé
hardpoint-f4-4-left-aft-well = Stáisiún 4, log Sparrow deiridh clé
hardpoint-f4-5-centreline = Stáisiún 5, lárlíne
hardpoint-f4-6-right-aft-well = Stáisiún 6, log Sparrow deiridh deas
hardpoint-f4-7-right-forward-well = Stáisiún 7, log Sparrow tosaigh deas
hardpoint-f4-8b-right-inner-rail = Stáisiún 8B, ráille Sidewinder inmheánach deas
hardpoint-f4-8-right-inboard = Stáisiún 8, piolón inmheánach deas
hardpoint-f4-8a-right-outer-rail = Stáisiún 8A, ráille Sidewinder seachtrach deas
hardpoint-f4-9-right-outboard = Stáisiún 9, piolón seachtrach deas
hardpoint-f15e-2a-left-outer-rail = Stáisiún 2A, ráille diúraicín seachtrach clé
hardpoint-f15e-2-left-wing = Stáisiún 2, piolón sciatháin clé
hardpoint-f15e-2b-left-inner-rail = Stáisiún 2B, ráille diúraicín inmheánach clé
hardpoint-f15e-lcft-outer = Umar comhfhoirmeach clé, sraith sheachtrach
hardpoint-f15e-lcft-inner = Umar comhfhoirmeach clé, sraith inmheánach
hardpoint-f15e-3c-left-forward-cft = Stáisiún 3C, umar comhfhoirmeach clé, diúraicín tosaigh
hardpoint-f15e-4c-left-aft-cft = Stáisiún 4C, umar comhfhoirmeach clé, diúraicín deiridh
hardpoint-f15e-7c-right-aft-cft = Stáisiún 7C, umar comhfhoirmeach deas, diúraicín deiridh
hardpoint-f15e-6c-right-forward-cft = Stáisiún 6C, umar comhfhoirmeach deas, diúraicín tosaigh
hardpoint-f15e-rcft-inner = Umar comhfhoirmeach deas, sraith inmheánach
hardpoint-f15e-rcft-outer = Umar comhfhoirmeach deas, sraith sheachtrach
hardpoint-f15e-8b-right-inner-rail = Stáisiún 8B, ráille diúraicín inmheánach deas
hardpoint-f15e-8-right-wing = Stáisiún 8, piolón sciatháin deas
hardpoint-f15e-8a-right-outer-rail = Stáisiún 8A, ráille diúraicín seachtrach deas
hardpoint-c5-hold = Coimeádán lasta (pailléid aerscaoilte)
hardpoint-ch47-cabin = Cábán (paraitrooperí)
weapon-role-21 = Aer-aer, treorú infridhearg, raon an-ghearr
employment-21 = Raon: 1-6 km, níos mó ón tosach
loadout-none-in-stock = (gan stoc)
loadout-empties = Folmhaíonn sé stáisiún { $stations } nuair a luchtaítear é
loadout-empties-two = Folmhaíonn sé stáisiúin { $first } agus { $second } nuair a luchtaítear iad
hardpoint-oh58-left-pylon = Piolón arm ar chlé
hardpoint-oh58-right-pylon = Piolón arm ar dheis
hardpoint-mh60r-left-outer = Stáisiún seachtrach ar chlé (lainseálaí Hellfire)
hardpoint-mh60r-left-inner = Stáisiún inmheánach ar chlé
hardpoint-mh60r-right-inner = Stáisiún inmheánach ar dheis
hardpoint-typhoon-5-left-front-fuselage = Stáisiún 5, fiúslóg chlé, chun tosaigh
hardpoint-typhoon-6-left-rear-fuselage = Stáisiún 6, fiúslóg chlé, ar chúl
hardpoint-typhoon-7-centreline = Stáisiún 7, lárlíne
hardpoint-typhoon-8-right-rear-fuselage = Stáisiún 8, fiúslóg dheas, ar chúl
hardpoint-typhoon-9-right-front-fuselage = Stáisiún 9, fiúslóg dheas, chun tosaigh
hardpoint-typhoon-10-right-inner-wing = Stáisiún 10, sciathán deas istigh
hardpoint-typhoon-11-right-wing = Stáisiún 11, sciathán deas
hardpoint-typhoon-12-right-wing = Stáisiún 12, sciathán deas
hardpoint-typhoon-13-right-outer-wing = Stáisiún 13, sciathán deas seachtrach
weapon-role-22 = Coimeádán gunna meaisín: lámhachtar é mar an gunna, feadh an tsrón
employment-22 = Raon: suas le 1.5 km, 500 babhta in aghaidh an choimeádáin
weapon-role-23 = Arm le brathadóir braiteora: lámhachann daichead skeet anuas ar na feithiclí
employment-23 =
    Treoraithe go dtí an pointe a marcáladh leis an bpod spriocdhírithe ag scaoileadh
    Scaoileadh: os cionn na hairde pléasctha ar an leathanach SMS (500-3,000 ft)
weapon-role-24 = Toirpéad éadrom: titeann sé ar pharaisiút, cuardaíonn sé faoi uisce agus aimsíonn sé fomhuireán
employment-24 =
    Cláraithe ar leathanach WPN an oibreora braiteoirí: ceannteideal, moill ghníomhachtaithe, patrún cuardaigh
    Scaoileadh: os cionn uisce, faoi 300 ft agus 100 kt
weapon-role-25 = Diúracán ionsaithe talún ó achar: eitlíonn sé go dtí an sprioc, ansin stiúrann an píolóta é de réir phictiúr a bhrathadóra
employment-25 =
    Ríomhchláraithe ar an leathanach SLAM: airde chúrsála, raon an bhrathadóra, príomhsprioc nó sprioc thánaisteach
    Raon: suas le 250 km, ceithre cinn san aer ag an am céanna
weapon-role-26 = Buama faoileála: faoileálann go dtí an pointe ainmnithe; méadaíonn a raon le hairde agus luas scaoilte
employment-26 =
    Dírithe ar phointe an phoid nó ar an nglas talún, nó ar an bpríomhsprioc
    Raon: thart ar 20 km íseal, suas le 130 km ó airde; is féidir leis an aerchosaint é a scaoileadh anuas
weapon-role-27 = Mealladh aerscaoilte: eitlíonn le síniú aerárthaigh isteach san aerchosaint agus tarraingíonn sé a diúracáin
employment-27 =
    Eitlíonn go dtí an pointe ainmnithe, ansin díreach ar aghaidh suas le 10 nóiméad
    Neamhdhíobhálach do spriocanna
weapon-role-28 = Paraitrooperí: buíon saighdiúirí le scaoileadh os cionn áite a ghabhann siad
employment-28 =
    Trí dhoirse an C-5 (dhá bhuíon) nó rampa an CH-47 (buíon amháin) os cionn an chriosa titime
    Léim idir 500 agus 1500 ft os cionn na talún, faoi 150 kt; ní mór don chuid is mó den bhuíon tuirlingt sa chrios
weapon-role-29 = Pod taicticiúil cur isteach: laghdaíonn sé na radair go dtí a raon dóite tríd
employment-29 =
    Socraithe ar an leathanach JAM: radar nó earnáil do gach pod, air nó as
    Le cur isteach feictear thú ó níos faide
weapon-role-30 = Dáileoir ionsaithe aerpháirce: leagann sé buamaí beaga crátair agus mianaigh frith-armúir ar pharaisiúit feadh stráice 500 m
employment-30 =
    Fanann sé ar an bpíolón agus dáileann sé ar feadh dhá shoicind; eitil go cothrom agus íseal os cionn na sprice
    Ó 1000 ft ar a mhéad os cionn na talún; dúnann trí chráitéar rúidbhealach, fanann na mianaigh le feithiclí
weapon-role-31 = Roicéid 70 mm gan treorú i bpota: ina bpéirí nó ina sraitheanna i gcoinne feithiclí agus trúpaí faoin aer
employment-31 =
    Dírigh le crosóg na roicéad (CCIP): taispeánann sí cá dtuirlingeoidh roicéad a scaoiltear anois
    Brúigh le haghaidh péire, coinnigh síos le haghaidh sraithe; is fearr ó thumadh éadomhain laistigh de 4 km
weapon-role-32 = Roicéid 70 mm faoi threorú léasair: téann gach ceann ar spota léasair an phota spriocdhírithe
employment-32 =
    Cuir an pota spriocdhírithe ar an sprioc agus scaoil feadh na srón; casann siad ar an spota
    Suas le 6 km; coinnigh an pota ar an sprioc go mbuaileann siad
weapon-role-33 = Buama titim shaor 1000 lb
weapon-role-34 = Buama titim shaor 2000 lb
weapon-role-35 = Diúracán frith-radair: radair agus láithreáin SAM, ar ghearr-raon
employment-35 =
    Raon: 9-20 km
    Lainseáil: 3,000-10,000 ft
weapon-role-36 = Roicéid 127 mm gan treorú i bpota: ina bpéirí nó ina sraitheanna i gcoinne feithiclí agus trúpaí faoin aer
employment-36 =
    Dírigh le crosóg na roicéad (CCIP): taispeánann sí cá dtuirlingeoidh roicéad a scaoiltear anois
    Brúigh le haghaidh péire, coinnigh síos le haghaidh sraithe; is fearr ó thumadh éadomhain laistigh de 6 km
weapon-role-37 = Diúracán frith-radair déanta as Sidewinder: radair agus láithreáin SAM, ó héileacaptar nó go híseal
employment-37 =
    Raon: 1-10 km
    Faoi 1,000 ft éiríonn sé suas agus tumann sé ar an radar ó thuas
# AIM-54C Phoenix
weapon-role-38 = Aer-go-haer, faoi stiúir radair, raon fada: suas le sé sprioc ag an am céanna
employment-38 =
    Raon: 2-76 km, níos faide ar aghaidh
    Stiúrann an radar é ar a rian; a lorgaire féin ó 10 mhuirmhíle (PH ACT: ón ráille)
# AIM-7M Sparrow
weapon-role-39 = Aer-go-haer, baile radair leathghníomhach, raon meánach
employment-39 =
    Raon: 1-31 km, níos faide ar aghaidh
    Coinnigh rianú sprice aonair an radair go mbuailfidh sé
# AIM-174B
weapon-role-40 = Aer-go-haer, faoi stiúir radair, raon fada
employment-40 = Raon: 3-112 km, níos faide ar aghaidh
# ALARM
weapon-role-41 = Diúracán frith-radair le mód fanachta: radair agus láithreáin SAM
employment-41 =
    Raon: 9-32 km ar radar faoi ghlas
    Seachas sin dreapann sé os cionn an phointe, crochann sé 30 s faoina pharaisiút agus tumann sé ar radar a lasann thíos
# MICA IR
weapon-role-42 = Aer-go-haer, baile infridhearg, raon meánach
employment-42 = Raon: 1-22 km, níos faide ar aghaidh
# MICA EM
weapon-role-43 = Aer-go-haer, baile radair, raon meánach
employment-43 = Raon: 1-36 km, níos faide ar aghaidh
# AASM Hammer
weapon-role-44 = Buama faoileála: faoileálann go dtí an pointe ainmnithe; méadaíonn a raon le hairde agus luas scaoilte
employment-44 =
    Dírithe ar phointe an phoid nó ar an nglas talún, nó ar an bpríomhsprioc
    Raon: thart ar 14 km íseal, suas le 55 km ó airde; is féidir leis an aerchosaint é a scaoileadh anuas
# Meteor
weapon-role-45 = Aer-go-haer, faoi stiúir radair, raon fada
employment-45 = Raon: 1-72 km, níos faide ar aghaidh
# ASRAAM
weapon-role-46 = Aer-go-haer, baile infridhearg, raon gearr
employment-46 = Raon: 1-27 km, níos faide ar aghaidh
loadout-wingmen = SCIATHÁNAITHE
    .facts = Éiríonn 1 go 3 sciathánaithe IS san aerárthach céanna leis an armlón céanna leat i gcéimeanna (nó tagann siad leat san aer) agus eitlíonn siad i bhfoirmiú V; tugann an roghchlár raidió ({ KEY("RadioMenu") }) orduithe dóibh

# F-117 bay reconnaissance equipment (fictional).
weapon-role-sigint = Faisnéis a bhailiú ar sprioc atá á rianú le DLIR
employment-sigint =
    Roghnaigh SIGINT POD; casann Enter an bailiú air agus as.
    Oscail an bhá agus coinnigh an sprioc taiscéalaíochta faoi ghlas sa DLIR, laistigh de raon bailithe.
    Cuireann ceilt, cuimhne, rianú caillte, aimsir agus doirse dúnta an bailiú ar sos; coinnítear an dul chun cinn do gach sprioc.
    Braitheann an raon agus an t-am riachtanach ar an deacracht; taispeánann an MFD láir an dul chun cinn.
