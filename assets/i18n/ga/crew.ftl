## The AI crew in the other seat: the radio menu's crew station (src/radio_menu.rs,
## src/crew_orders.rs) and what the crew says on the intercom (src/crew_chatter.rs)

radio-station-crew = Criú
crew-name-pilot = Píolóta
crew-name-rio = RIO
crew-name-bn = B/N
crew-name-ewo = EWO
crew-name-wso = WSO
crew-name-cpg = CPG
crew-name-gunner = Gunnadóir

## The menu's lines: what the player says

radio-crew-route = Bealach...
radio-crew-altitude = Airde...
radio-crew-pattern = Patrún ionsaithe...
radio-crew-next-waypoint = An chéad waypoint eile
radio-crew-prev-waypoint = An waypoint roimhe
radio-crew-direct-primary = Díreach chuig an bpríomhchuspóir
radio-crew-direct-secondary = Díreach chuig an gcuspóir tánaisteach
radio-crew-home = Tabhair abhaile muid
radio-crew-orbit = Fithisigh anseo
radio-crew-noe = Tabhair síos go NOE muid
radio-crew-low = Téigh go híseal
radio-crew-medium = Téigh go meánairde
radio-crew-high = Téigh go hard
radio-crew-level = Ionsaí cothrom
radio-crew-dive = Ionsaí tumtha
radio-crew-popup = Ionsaí pop-up
radio-crew-laydown = Ionsaí íseal os a chionn
radio-crew-loft = Ionsaí loft
radio-crew-abort = Éirigh as an ionsaí
radio-crew-attack-primary = Ionsaigh an príomhchuspóir
radio-crew-attack-secondary = Ionsaigh an cuspóir tánaisteach
radio-crew-engage-air = Ionsaigh an bhagairt aeir is gaire
radio-crew-engage-ground = Ionsaigh an bhagairt talún is gaire
radio-crew-hold-fire = Ná scaoil
radio-crew-resume = Lean ar aghaidh

## The AI pilot's answers and calls

crew-ack-waypoint = Tuigthe, ag stiúradh chuig waypoint { $waypoint }
crew-ack-direct-primary = Tuigthe, díreach chuig an bpríomhchuspóir
crew-ack-direct-secondary = Tuigthe, díreach chuig an gcuspóir tánaisteach
crew-ack-home = Tuigthe, ag dul abhaile
crew-ack-orbit = Tuigthe, ag fithisiú anseo
crew-ack-noe = Tuigthe, síos linn go barr na talún
crew-ack-low = Tuigthe, ag dul go híseal
crew-ack-medium = Tuigthe, ag dreapadh go meánairde
crew-ack-high = Tuigthe, ag dul go hard
crew-ack-level = Tuigthe, ionsaí cothrom
crew-ack-dive = Tuigthe, tumfaimid air
crew-ack-popup = Tuigthe, ionsaí pop-up
crew-ack-laydown = Tuigthe, go híseal os a chionn
crew-ack-loft = Tuigthe, caithfimid le loft é
crew-ack-abort = Tuigthe, ag fágáil na sprice, ar ais ar an mbealach
crew-ack-resume = Tuigthe, ag leanúint ar aghaidh
crew-unable-no-point = Ní féidir, níl a leithéid de phointe ar an mbealach
crew-unable-no-attack = Níl ionsaí ar bith ar siúl
crew-say-reached = Waypoint { $waypoint }, ar aghaidh ar an mbealach
crew-say-taking-off = Ag éirí de thalamh
crew-say-landing = Ag teacht isteach le tuirlingt
crew-say-run-in = Ag déanamh ar an sprioc
crew-say-bombs-away = Buamaí scaoilte
crew-say-shrike-away = Shrike scaoilte
crew-say-again = Níor scaoileadh, ag teacht timpeall arís
crew-say-off-target = Ag fágáil na sprice, ar ais ar an mbealach
crew-say-target-destroyed = Sprioc scriosta, ar ais ar an mbealach
crew-say-engaging = Ag ionsaí an bandit
crew-say-fox-one = Fox one
crew-say-fox-two = Fox two
crew-say-fox-three = Fox three
crew-say-break-left = Diúracán, ag briseadh ar chlé
crew-say-break-right = Diúracán, ag briseadh ar dheis
crew-say-rolling-in = Ag rolladh isteach
crew-say-popping-up = Ag léim aníos
crew-say-pulling-up = Ag tarraingt suas

## The AI back-seater's answers and calls (src/crew_wso.rs)

crew-ack-attack-primary = Tuigthe, ag obair ar an bpríomhchuspóir
crew-ack-attack-secondary = Tuigthe, ag obair ar an gcuspóir tánaisteach
crew-ack-engage-air = Tuigthe, bandit ar a { $clock } a chlog, { $miles } míle
crew-ack-engage-ground = Tuigthe, bagairt ar a { $clock } a chlog, { $miles } míle
crew-ack-hold-fire = Ní scaoilfidh mé
crew-unable-primary-done = Tá an príomhchuspóir déanta
crew-unable-secondary-done = Tá an cuspóir tánaisteach déanta
crew-unable-no-bandit = Níl bandit ar bith ar an scáileán
crew-unable-no-threat = Níl bagairt talún ar bith le feiceáil
crew-say-designated = Sprioc marcáilte, { $clock } a chlog, { $miles } míle
crew-say-locked = Glasáilte, { $clock } a chlog, { $miles } míle
crew-say-primary-destroyed = Príomhchuspóir scriosta
crew-say-secondary-destroyed = Cuspóir tánaisteach scriosta
crew-say-splash = Splash one
crew-say-threat-destroyed = Sprioc scriosta
crew-say-good-kill = Leagan maith
crew-say-good-hits = Buillí maithe
wing-say-splash = Splash one, urchar maith, a cheannaire
wing-say-good-hits = Buillí maithe, a cheannaire
crew-say-resuming = Ag leanúint ar aghaidh
crew-say-rifle = Rifle
crew-say-guns = Guns
crew-say-winchester = Winchester
crew-say-no-gimbal = Lasmuigh den ghimbal, tabhair timpeall ar chlé í
crew-say-bandit = Bandit, { $clock } a chlog, { $miles } míle
crew-say-spike = Spike, { $label }, { $clock } a chlog
crew-say-launch = Lainseáil, { $clock } a chlog
crew-say-contact = Teagmháil, { $clock } a chlog, { $miles } míle, á cheistiú
crew-say-friendly = Deir an IFF gur cara é, á ligean uaim
