"""Geography of the Gulf of Finland theater (2027): Finland south of Kajaani, Estonia, Latvia, the
north of Lithuania and of Belarus, and the Russian north-west from Karelia and Lake Onega down
through St Petersburg, Novgorod and Pskov to Tver.

The theater is 1024 km square at true scale: 19.0-37.2 E, 55.1-64.3 N. Coordinates here are
(lon, lat) degrees; `ll` turns them into theater metres (x east, y north, 0..1024000).

Sides: Finland, Sweden, Estonia, Latvia and Lithuania (NATO) are the friendly side, Russia and
Belarus the enemy. The war has just broken out: the front line is the border, the Finnish-Russian
one from Kuhmo and Lieksa down to the coast at Vaalimaa, across the gulf to the Narva, through
Lake Peipus and on along the Estonian and Latvian borders with Russia and the Latvian and
Lithuanian ones with Belarus. Fighting flares on the Karelian Isthmus, at Narva and Pechory.
"""

import os
import re

# The south-west corner of the theater, the latitude the scale is taken at, and how many real
# km a theater km stands for.
PROJECTION = dict(lon0=19.0, lat0=55.1, lat_ref=59.7, squeeze=1.0)

# The theater is two 512 km blocks a side.
SPAN = 2

LIBRARY = "central_europe"
LAND_RUBBLE = 102

DATE = (4, 15, 2027)
GRID = ("VL", 0, 0)
SQUADRONS = 4

EXTRA_MODELS = ["npp", "ruins", "rubble"]

SAM_RADARS = ["sa10", "sa21", "sa17", "sa22"]
MOBILE_SAM_RADARS = ["sa17", "sa15"]
BOAT_RADARS = ["san7", "san5"]

CITY_SAMS = ["St Petersburg", "Pskov", "Novgorod", "Vyborg", "Kronstadt", "Tver", "Velikiye Luki", "Petrozavodsk",
             "Vitebsk"]

# The air forces: (aircraft, its air-to-air missile, task). Finnish Hornets and allied F-16s
# on the friendly side.
ORDER_OF_BATTLE = [
    ("an72", "none", "special"),
    ("su34", "aa8", "base"),
    ("su35", "aa10", "patrol"),
    ("su27", "aa10t", "patrol"),
    ("a50", "aa10", "patrol_wide"),
    ("mig31", "aa9", "patrol"),
    ("mig31", "aa9", "escort"),
    ("su35", "aa10t", "escort"),
    ("su34", "aa10t", "base"),
    ("f18", "none", "friendly"),
    ("f18", "none", "friendly"),
    ("f16", "none", "friendly"),
    ("f16", "none", "friendly"),
]


# ---------------------------------------------------------------------------------------------
# Land and water: everything outside `LANDS` is sea; the Curonian Lagoon and the White Sea are
# seas of their own.

LANDS = [
    # The mainland, coarse outside the theater: the southern Baltic coast and Kaliningrad, the
    # Curonian Spit, the Lithuanian and Latvian coasts, the Gulf of Riga, Estonia's west and north
    # coasts, the Russian coast to the Neva, the Karelian Isthmus and Vyborg Bay, the Finnish coast
    # west to Hanko and Turku and up the Gulf of Bothnia past Pori and Vaasa, then down the
    # Swedish coast from Umea.
    [
        (14.2, 53.9), (16.0, 54.3), (17.5, 54.75), (18.5, 54.8), (18.6, 54.45), (19.4, 54.35), (19.9, 54.6),
        (19.95, 54.95), (20.55, 54.96),
        # The Curonian Spit, Klaipeda, Palanga, Liepaja, Ventspils, Kolka
        (20.6, 54.98), (20.8, 55.1), (21.0, 55.3), (21.08, 55.55), (21.1, 55.72), (21.07, 55.92),
        (21.06, 56.07), (21.03, 56.3), (21.0, 56.5), (21.03, 56.75), (21.15, 56.88), (21.38, 57.03),
        (21.5, 57.25), (21.53, 57.4), (21.75, 57.58), (22.1, 57.65), (22.4, 57.72), (22.6, 57.76),
        # The Gulf of Riga: Roja, Engure, Jurmala, Riga, Saulkrasti, Ainazi, Parnu bay
        (22.65, 57.6), (22.8, 57.5), (22.98, 57.4), (23.13, 57.33), (23.2, 57.15), (23.4, 57.02), (23.65, 56.97),
        (23.9, 57.0), (24.03, 57.06), (24.25, 57.15), (24.38, 57.3), (24.38, 57.6), (24.37, 57.87),
        (24.45, 58.05), (24.52, 58.3), (24.5, 58.38), (24.3, 58.36), (24.05, 58.3), (23.8, 58.28),
        (23.65, 58.45), (23.5, 58.58),
        # Estonia's west coast past Haapsalu, the north coast past Paldiski, Tallinn and Kunda
        (23.6, 58.75), (23.48, 58.95), (23.4, 59.15), (23.6, 59.25), (23.95, 59.3), (24.0, 59.38),
        (24.3, 59.42), (24.55, 59.45), (24.75, 59.48), (24.85, 59.58), (25.05, 59.5), (25.4, 59.55),
        (25.65, 59.62), (25.95, 59.6), (26.3, 59.55), (26.55, 59.55), (26.9, 59.48), (27.3, 59.45),
        (27.75, 59.42), (28.04, 59.46),
        # The Russian coast: Luga Bay, Koporye Bay, Sosnovy Bor, Lomonosov, the Neva
        (28.12, 59.6), (28.05, 59.78), (28.25, 59.8), (28.42, 59.68), (28.6, 59.72), (28.75, 59.82),
        (28.95, 59.8), (29.1, 59.88), (29.4, 59.97), (29.77, 59.92), (30.05, 59.86), (30.2, 59.88),
        (30.24, 59.97),
        # The Neva Bay's north shore, the Karelian Isthmus, Vyborg Bay
        (30.15, 60.0), (29.95, 60.1), (29.7, 60.2), (29.4, 60.17), (29.0, 60.2), (28.75, 60.3),
        (28.62, 60.4), (28.75, 60.55), (28.78, 60.7), (28.68, 60.7), (28.55, 60.6), (28.35, 60.52),
        # The Finnish coast: Vaalimaa, Hamina, Kotka, Loviisa, Porvoo, Helsinki, Porkkala, Hanko
        (28.0, 60.52), (27.75, 60.5), (27.5, 60.52), (27.2, 60.53), (26.95, 60.45), (26.5, 60.42),
        (26.25, 60.42), (25.65, 60.33), (25.2, 60.2), (24.95, 60.15), (24.65, 60.12), (24.45, 60.0),
        (24.1, 60.02), (23.6, 59.95), (23.2, 59.85), (22.95, 59.82), (22.85, 59.95), (22.5, 60.05),
        (22.3, 60.25), (22.2, 60.42),
        # The west coast: Naantali, Uusikaupunki, Rauma, Olkiluoto, Pori, Kristinestad, Vaasa
        (22.05, 60.48), (21.8, 60.6), (21.45, 60.78), (21.38, 61.0), (21.48, 61.13), (21.42, 61.27),
        (21.5, 61.45), (21.48, 61.6), (21.55, 61.8), (21.42, 62.05), (21.35, 62.27), (21.2, 62.4),
        (21.12, 62.6), (21.2, 62.8), (21.42, 62.98), (21.55, 63.1),
        # The Ostrobothnian coast past Jakobstad and Kokkola to Kalajoki
        (21.75, 63.25), (22.1, 63.35), (22.4, 63.48), (22.7, 63.65), (23.0, 63.82), (23.3, 63.9),
        (23.65, 64.05), (23.95, 64.22), (24.3, 64.45), (24.6, 64.75), (25.3, 65.0), (25.2, 65.4),
        (24.6, 65.7), (24.15, 65.85),
        # Sweden: the Norrbotten coast, Umea and Holmsund, down to the High Coast and Roslagen
        (23.2, 65.8), (22.2, 65.6), (21.4, 65.0), (21.3, 64.55), (21.25, 64.25), (21.05, 64.05), (20.8, 63.9),
        (20.55, 63.8), (20.3, 63.68), (20.0, 63.6), (19.7, 63.47), (19.35, 63.38), (19.0, 63.25), (18.6, 63.2),
        (17.6, 62.5), (17.3, 61.7), (17.2, 61.0), (17.2, 60.65), (17.9, 60.4), (18.5, 60.3), (18.85, 60.12),
        (19.05, 59.85), (18.95, 59.6), (18.6, 59.35), (18.3, 59.35), (17.6, 58.9), (16.8, 58.6), (16.6, 57.9),
        (16.5, 57.2), (16.3, 56.65), (15.9, 56.2), (14.7, 56.1), (14.2, 55.4), (13.0, 55.4), (12.9, 55.9),
        (12.5, 56.3), (11.0, 58.0), (10.0, 59.0), (5.0, 59.0), (5.0, 72.0), (60.0, 72.0), (60.0, 45.0),
        (10.0, 45.0), (10.0, 53.9),
    ],
    # Saaremaa, Muhu, Hiiumaa, Vormsi, Kihnu, Ruhnu
    [(21.8, 58.45), (22.1, 58.6), (22.6, 58.62), (23.0, 58.58), (23.05, 58.4), (22.75, 58.25), (22.5, 58.22),
     (22.25, 58.1), (22.1, 57.92), (22.0, 58.05), (22.05, 58.25), (21.9, 58.3)],
    [(23.1, 58.55), (23.35, 58.65), (23.4, 58.55), (23.2, 58.5)],
    [(22.05, 58.95), (22.45, 59.05), (22.9, 58.98), (23.0, 58.85), (22.75, 58.75), (22.5, 58.7), (22.2, 58.8)],
    [(23.05, 59.0), (23.3, 59.05), (23.25, 58.95)],
    [(23.95, 58.1), (23.97, 58.16), (24.02, 58.14), (24.0, 58.09)],
    [(23.22, 57.78), (23.25, 57.83), (23.3, 57.8), (23.27, 57.77)],
    # Kotlin (Kronstadt) and Gogland in the gulf
    [(29.62, 59.99), (29.75, 60.03), (29.83, 60.0), (29.7, 59.975)],
    [(26.95, 60.03), (27.0, 60.12), (27.06, 60.05)],
    # Aland: the main island, Foglo, Kumlinge and Brando; the Turku archipelago: Korpo and Nagu,
    # Houtskar
    [(19.55, 60.15), (19.6, 60.25), (19.75, 60.38), (19.95, 60.43), (20.15, 60.38), (20.3, 60.25), (20.25, 60.1),
     (20.05, 59.98), (19.85, 60.0), (19.7, 60.07)],
    [(20.35, 60.0), (20.45, 60.06), (20.6, 60.03), (20.55, 59.96), (20.4, 59.95)],
    [(20.7, 60.3), (20.85, 60.42), (21.05, 60.42), (21.0, 60.32), (20.85, 60.26)],
    [(21.5, 60.12), (21.7, 60.22), (22.05, 60.25), (22.1, 60.15), (21.8, 60.1)],
    [(21.2, 60.2), (21.3, 60.3), (21.5, 60.3), (21.45, 60.2), (21.3, 60.16)],
    # Replot in the Kvarken, Holmon off Umea
    [(21.05, 63.2), (21.2, 63.32), (21.45, 63.32), (21.45, 63.18), (21.25, 63.12)],
    [(20.75, 63.62), (20.82, 63.8), (20.95, 63.78), (20.9, 63.62)],
    # Gotland and Faro, Gotska Sandon, Oland
    [(18.1, 56.92), (18.12, 57.25), (18.2, 57.5), (18.25, 57.65), (18.45, 57.8), (18.7, 57.93), (19.05, 58.0),
     (19.35, 57.96), (19.15, 57.82), (18.85, 57.72), (18.92, 57.5), (18.75, 57.3), (18.55, 57.1), (18.3, 56.92)],
    [(19.15, 58.36), (19.22, 58.42), (19.3, 58.39), (19.24, 58.35)],
    [(16.4, 56.2), (16.95, 57.35), (17.1, 57.3), (16.6, 56.2)],
]

# The Curonian Lagoon behind the Curonian Spit, from Zelenogradsk to Klaipeda, and the White
# Sea's Onega Bay in the north-eastern corner.
CURONIAN_LAGOON = [
    (20.62, 54.98), (20.85, 55.14), (21.04, 55.32), (21.11, 55.52), (21.13, 55.69), (21.2, 55.69), (21.25, 55.5),
    (21.3, 55.3), (21.2, 55.1), (21.0, 54.97), (20.75, 54.93),
]
ONEGA_BAY = [
    (34.8, 64.55), (35.0, 64.42), (35.4, 64.3), (35.8, 64.2), (36.3, 64.05), (36.8, 63.93), (37.4, 63.88),
    (38.1, 63.92), (38.5, 64.6), (37.0, 65.0), (35.0, 64.8),
]
SEAS = [CURONIAN_LAGOON, ONEGA_BAY]

LAKES = [
    # Ladoga
    [(31.0, 59.98), (31.5, 60.08), (32.0, 60.1), (32.35, 60.15), (32.7, 60.35), (32.9, 60.55), (32.75, 60.85),
     (32.4, 61.05), (32.0, 61.3), (31.6, 61.55), (31.1, 61.68), (30.7, 61.7), (30.3, 61.55), (30.2, 61.25),
     (30.18, 61.08), (30.3, 60.8), (30.5, 60.5), (30.65, 60.25), (30.85, 60.05)],
    # Onega, round the Zaonezhye peninsula: Petrozavodsk and Kondopoga on the west shore,
    # Medvezhyegorsk and Povenets at the northern bays
    [(35.45, 61.0), (35.9, 61.02), (36.3, 61.1), (36.45, 61.35), (36.4, 61.65), (36.1, 61.9), (35.85, 62.1),
     (35.7, 62.3), (35.55, 62.55), (35.3, 62.75), (35.0, 62.88), (34.82, 62.86), (34.95, 62.7), (35.2, 62.5),
     (35.35, 62.25), (35.2, 62.05), (34.9, 62.1), (34.7, 62.35), (34.55, 62.6), (34.5, 62.85), (34.38, 62.75),
     (34.42, 62.4), (34.3, 62.2), (34.42, 62.0), (34.45, 61.8), (34.75, 61.55), (35.1, 61.4), (35.3, 61.15)],
    # Karelia: Vygozero, Segozero, Syamozero, Vodlozero
    [(34.6, 63.3), (34.95, 63.4), (35.1, 63.6), (35.0, 63.85), (34.75, 63.75), (34.5, 63.55)],
    [(33.45, 63.3), (33.8, 63.45), (34.2, 63.4), (34.05, 63.2), (33.65, 63.15)],
    [(33.1, 61.9), (33.3, 62.0), (33.45, 61.95), (33.25, 61.88)],
    [(36.65, 62.25), (36.95, 62.45), (37.1, 62.35), (36.85, 62.2)],
    # Peipus, Lammijarv and Pskov lake
    [(27.05, 58.92), (27.4, 59.0), (27.75, 58.98), (28.0, 58.88), (27.9, 58.6), (27.65, 58.38), (27.6, 58.2),
     (27.8, 58.05), (28.0, 57.95), (28.12, 57.86), (27.95, 57.84), (27.75, 57.92), (27.55, 58.1),
     (27.45, 58.25), (27.15, 58.42), (26.98, 58.68), (26.98, 58.85)],
    # Ilmen, Seliger, the Ivankovo reservoir on the Volga
    [(31.05, 58.3), (31.25, 58.43), (31.6, 58.38), (31.75, 58.25), (31.5, 58.1), (31.2, 58.12)],
    [(32.95, 57.1), (33.0, 57.3), (33.25, 57.35), (33.2, 57.12)],
    [(36.3, 56.85), (36.6, 56.79), (37.1, 56.76), (37.25, 56.73), (37.1, 56.7), (36.6, 56.73), (36.3, 56.8)],
    # The Saimaa: round Lappeenranta, Pihlajavesi below Savonlinna, Haukivesi, Orivesi and
    # Pyhaselka, Puruvesi
    [(28.0, 61.13), (28.35, 61.11), (28.6, 61.22), (28.55, 61.38), (28.35, 61.5), (28.1, 61.45), (27.95, 61.25)],
    [(28.45, 61.55), (28.75, 61.6), (28.8, 61.8), (28.6, 61.85), (28.45, 61.7)],
    [(28.3, 62.0), (28.65, 62.0), (28.85, 62.15), (28.6, 62.25), (28.3, 62.15)],
    [(29.2, 62.2), (29.5, 62.25), (29.75, 62.45), (29.7, 62.55), (29.45, 62.5), (29.25, 62.35)],
    [(29.3, 61.8), (29.6, 61.9), (29.7, 62.0), (29.45, 61.98), (29.3, 61.88)],
    # North Karelia and Savo: Pielinen, Hoytiainen, Juojarvi, Kallavesi
    [(29.2, 63.5), (29.45, 63.45), (29.75, 63.3), (29.95, 63.2), (30.1, 62.98), (29.95, 62.95), (29.75, 63.05),
     (29.5, 63.25), (29.25, 63.4)],
    [(29.55, 62.75), (29.7, 62.92), (29.92, 62.93), (29.8, 62.75)],
    [(28.4, 62.7), (28.65, 62.8), (28.75, 62.72), (28.5, 62.62)],
    [(27.72, 62.78), (27.78, 62.92), (27.95, 62.95), (28.1, 62.85), (27.9, 62.72)],
    # Central Finland: Paijanne, Puula, Kyyvesi, Keitele, Nilakka, Konnevesi, Kivijarvi
    [(25.45, 61.05), (25.6, 61.25), (25.75, 61.6), (25.8, 62.0), (25.7, 62.2), (25.58, 62.15), (25.55, 61.8),
     (25.4, 61.4), (25.35, 61.15)],
    [(26.6, 61.7), (26.8, 61.95), (26.95, 61.9), (26.8, 61.65)],
    [(27.0, 61.92), (27.15, 62.05), (27.25, 62.0), (27.1, 61.88)],
    [(25.95, 62.75), (26.1, 62.95), (26.2, 63.15), (26.3, 63.1), (26.2, 62.9), (26.05, 62.72)],
    [(26.4, 63.05), (26.55, 63.15), (26.65, 63.1), (26.5, 63.0)],
    [(26.45, 62.55), (26.65, 62.68), (26.75, 62.6), (26.55, 62.5)],
    [(25.0, 62.95), (25.1, 63.15), (25.2, 63.1), (25.1, 62.9)],
    # Oulujarvi below Kajaani
    [(26.6, 64.2), (27.0, 64.35), (27.5, 64.45), (27.7, 64.35), (27.3, 64.25), (26.9, 64.15)],
    # Tampere's lakes: Nasijarvi and Pyhajarvi, Vanajavesi, Langelmavesi; Lappajarvi, Sakyla's
    # Pyhajarvi, Lohjanjarvi
    [(23.72, 61.52), (23.85, 61.65), (23.9, 61.8), (24.0, 61.78), (23.95, 61.6), (23.8, 61.51)],
    [(23.55, 61.44), (23.7, 61.49), (23.76, 61.48), (23.68, 61.44)],
    [(24.0, 61.1), (24.2, 61.2), (24.35, 61.17), (24.15, 61.05)],
    [(24.3, 61.45), (24.45, 61.6), (24.55, 61.55), (24.4, 61.42)],
    [(23.55, 63.15), (23.6, 63.3), (23.75, 63.28), (23.7, 63.13)],
    [(22.2, 60.95), (22.25, 61.05), (22.35, 61.03), (22.3, 60.93)],
    [(23.88, 60.18), (23.95, 60.28), (24.03, 60.25), (23.98, 60.16)],
    # Vortsjarv; Burtnieks, Lubans and Razna in Latvia; Druksiai on the Lithuanian-Belarusian
    # border, Osveya in Belarus
    [(25.95, 58.4), (26.1, 58.35), (26.15, 58.2), (26.05, 58.05), (25.9, 58.15)],
    [(25.2, 57.65), (25.25, 57.75), (25.35, 57.73), (25.32, 57.65)],
    [(26.78, 56.73), (26.85, 56.82), (27.0, 56.8), (26.95, 56.72)],
    [(27.4, 56.3), (27.45, 56.35), (27.55, 56.34), (27.5, 56.29)],
    [(26.5, 55.58), (26.55, 55.67), (26.7, 55.65), (26.65, 55.57)],
    [(28.02, 56.02), (28.05, 56.08), (28.15, 56.07), (28.12, 56.01)],
]

RIVERS = [
    # Neva from Shlisselburg to St Petersburg
    [(31.0, 59.96, 0.35), (30.75, 59.85, 0.35), (30.55, 59.83, 0.35), (30.45, 59.88, 0.35), (30.35, 59.95, 0.4),
     (30.22, 59.95, 0.5)],
    # Narva from Peipus through the Narva reservoir to Narva-Joesuu
    [(28.0, 58.97, 0.15), (28.05, 59.1, 0.15), (28.0, 59.2, 1.0), (28.08, 59.27, 0.8), (28.205, 59.37, 0.15),
     (28.12, 59.42, 0.15), (28.04, 59.47, 0.2)],
    # Volkhov from Ilmen past Novgorod, Kirishi and Volkhov to Ladoga
    [(31.3, 58.42, 0.15), (31.27, 58.52, 0.15), (31.6, 58.9, 0.15), (32.0, 59.45, 0.15), (32.33, 59.92, 0.15),
     (32.32, 60.08, 0.2)],
    # Svir from Onega to Ladoga
    [(35.5, 61.0, 0.2), (34.8, 61.0, 0.2), (34.17, 60.91, 0.25), (33.55, 60.73, 0.2), (33.2, 60.6, 0.2),
     (32.88, 60.52, 0.25)],
    # Luga
    [(30.5, 58.5, 0.08), (29.85, 58.73, 0.1), (29.2, 59.05, 0.1), (28.65, 59.35, 0.1), (28.45, 59.55, 0.12),
     (28.42, 59.67, 0.15)],
    # Velikaya past Opochka, Ostrov and Pskov
    [(29.1, 56.35, 0.06), (28.8, 56.55, 0.08), (28.65, 56.71, 0.08), (28.5, 57.0, 0.1), (28.35, 57.35, 0.12),
     (28.33, 57.82, 0.12), (28.1, 57.86, 0.15)],
    # Lovat from Velikiye Luki past Kholm to Ilmen
    [(30.4, 56.0, 0.05), (30.53, 56.34, 0.06), (30.75, 56.8, 0.07), (31.15, 57.15, 0.08), (31.25, 57.6, 0.09),
     (31.4, 58.0, 0.1), (31.35, 58.15, 0.12)],
    # Kymijoki through Kouvola to Kotka
    [(26.25, 61.05, 0.1), (26.6, 60.9, 0.1), (26.75, 60.75, 0.1), (26.85, 60.55, 0.1), (26.92, 60.46, 0.12)],
    # Vuoksi from Imatra to Ladoga
    [(28.6, 61.22, 0.15), (28.8, 61.17, 0.15), (29.2, 61.1, 0.15), (29.6, 60.95, 0.15), (29.85, 61.0, 0.15),
     (30.18, 61.03, 0.2)],
    # Kokemaenjoki to Pori
    [(23.0, 61.32, 0.08), (22.6, 61.28, 0.09), (22.3, 61.26, 0.1), (21.95, 61.4, 0.12), (21.8, 61.48, 0.14),
     (21.55, 61.58, 0.16)],
    # Msta to Ilmen
    [(34.5, 57.65, 0.06), (34.3, 58.0, 0.08), (33.92, 58.39, 0.08), (33.0, 58.55, 0.08), (32.2, 58.5, 0.08),
     (31.7, 58.36, 0.08)],
    # The Volga from its source past Rzhev, Staritsa and Tver to the Ivankovo reservoir; the
    # Tvertsa from Vyshny Volochyok past Torzhok to Tver
    [(32.47, 57.25, 0.05), (33.0, 57.05, 0.06), (33.5, 56.85, 0.08), (34.0, 56.45, 0.12), (34.33, 56.26, 0.15),
     (34.93, 56.51, 0.18), (35.4, 56.75, 0.2), (35.9, 56.86, 0.25), (36.32, 56.83, 0.3)],
    [(34.56, 57.59, 0.05), (34.8, 57.3, 0.06), (34.96, 57.04, 0.07), (35.4, 56.95, 0.08), (35.88, 56.88, 0.1)],
    # The Western Dvina and Daugava from Andreapol past Velizh, Vitebsk, Polotsk, Daugavpils and
    # Jekabpils to Riga
    [(32.27, 56.65, 0.08), (32.07, 56.26, 0.1), (31.6, 55.85, 0.12), (31.2, 55.6, 0.12), (30.73, 55.42, 0.15),
     (30.2, 55.19, 0.18), (29.5, 55.35, 0.2), (28.8, 55.49, 0.2), (28.3, 55.6, 0.2), (27.94, 55.78, 0.2),
     (27.5, 55.82, 0.2), (27.17, 55.9, 0.2), (26.8, 55.85, 0.2), (26.53, 55.87, 0.22), (26.2, 56.2, 0.22),
     (25.86, 56.5, 0.25), (25.6, 56.62, 0.3), (25.2, 56.65, 0.3), (24.6, 56.8, 0.3), (24.1, 56.95, 0.35),
     (24.03, 57.04, 0.4)],
    # Lielupe from Bauska past Jelgava to the sea at Jurmala, Venta past Kuldiga to Ventspils,
    # Gauja past Valmiera and Sigulda
    [(24.19, 56.41, 0.06), (23.95, 56.55, 0.08), (23.72, 56.65, 0.08), (23.65, 56.85, 0.1), (23.75, 56.96, 0.12),
     (23.93, 57.02, 0.15)],
    [(22.6, 56.0, 0.05), (22.34, 56.31, 0.06), (22.1, 56.55, 0.07), (21.97, 56.97, 0.08), (21.75, 57.2, 0.09),
     (21.57, 57.39, 0.1)],
    [(26.0, 57.3, 0.05), (25.75, 57.6, 0.06), (25.43, 57.54, 0.07), (25.27, 57.31, 0.07), (24.86, 57.15, 0.08),
     (24.5, 57.2, 0.09), (24.25, 57.14, 0.1)],
    # The Neman past Sovetsk to its delta
    [(23.2, 55.05, 0.22), (22.77, 55.08, 0.25), (22.2, 55.07, 0.28), (21.87, 55.08, 0.3), (21.5, 55.2, 0.4),
     (21.28, 55.3, 0.6)],
    # Emajogi from Vortsjarv past Tartu to Peipus, Parnu river
    [(26.12, 58.38, 0.06), (26.72, 58.38, 0.07), (27.0, 58.36, 0.08), (27.3, 58.36, 0.08)],
    [(25.6, 58.85, 0.05), (25.2, 58.6, 0.06), (24.85, 58.45, 0.07), (24.5, 58.39, 0.08)],
]


# ---------------------------------------------------------------------------------------------
# Sides

# Front line, north to south: (lon, lat, intensity). The hop across the gulf is quiet.
FRONT = [
    # The Finnish-Russian border from Kuhmo past Lieksa and Ilomantsi to the gulf
    (30.1, 64.5, 0.1), (30.25, 64.2, 0.1), (30.55, 63.95, 0.1), (30.85, 63.55, 0.1), (31.25, 63.2, 0.1),
    (31.45, 62.9, 0.1), (31.0, 62.6, 0.1), (30.6, 62.4, 0.15), (30.15, 62.2, 0.15), (29.95, 61.95, 0.15),
    (29.65, 61.65, 0.2), (29.3, 61.35, 0.25), (28.95, 61.18, 0.35), (28.7, 61.05, 0.4), (28.45, 60.9, 0.45),
    (28.1, 60.72, 0.5), (27.82, 60.56, 0.5), (27.75, 60.48, 0.0), (27.9, 60.0, 0.0),
    # The Narva, Lake Peipus, the Estonian and Latvian borders with Russia
    (28.04, 59.46, 0.5), (28.205, 59.375, 0.5), (28.06, 59.2, 0.4), (28.0, 59.0, 0.1), (27.65, 58.85, 0.1),
    (27.5, 58.5, 0.1), (27.55, 58.15, 0.1), (27.7, 57.95, 0.3), (27.62, 57.85, 0.35), (27.75, 57.75, 0.35),
    (27.55, 57.6, 0.25), (27.35, 57.52, 0.2), (27.7, 57.3, 0.15), (27.85, 57.1, 0.15), (28.15, 56.85, 0.15),
    (28.2, 56.55, 0.1),
    # The Latvian and Lithuanian borders with Belarus
    (28.17, 56.17, 0.1), (27.8, 56.02, 0.15), (27.2, 55.85, 0.15), (26.63, 55.68, 0.2), (26.8, 55.4, 0.2),
    (26.62, 55.15, 0.2), (26.2, 54.98, 0.2),
]

# Finland, Sweden, Estonia, Latvia, Lithuania and the open Baltic west of the front; the bit of
# Kaliningrad north of the Neman stays Russian.
BLUE = (
    [(15.0, 70.0), (29.0, 70.0), (29.6, 66.0)]
    + [(lon, lat) for lon, lat, _ in FRONT]
    + [(26.0, 54.6), (22.85, 54.8), (22.8, 55.07), (21.87, 55.1), (21.27, 55.27), (20.95, 55.28), (20.6, 55.0),
       (15.0, 55.0)]
)


# ---------------------------------------------------------------------------------------------
# Places

TOWNS = [
    # Finland: the south
    ("Helsinki", 24.94, 60.19, 2, 3000, 0.0, True),
    ("Espoo", 24.66, 60.21, 2, 1800, 0.0, False),
    ("Tampere", 23.76, 61.50, 2, 2200, 0.0, True),
    ("Turku", 22.27, 60.46, 2, 2000, 0.0, True),
    ("Lahti", 25.66, 60.98, 2, 1600, 0.0, True),
    ("Jyvaskyla", 25.75, 62.24, 2, 1500, 0.0, False),
    ("Kotka", 26.93, 60.48, 1, 1200, 0.0, True),
    ("Hamina", 27.20, 60.57, 1, 900, 0.05, False),
    ("Kouvola", 26.70, 60.87, 1, 1200, 0.0, True),
    ("Lappeenranta", 28.19, 61.06, 1, 1400, 0.05, True),
    ("Imatra", 28.76, 61.18, 1, 1100, 0.1, True),
    ("Mikkeli", 27.27, 61.69, 1, 1100, 0.0, True),
    ("Savonlinna", 28.88, 61.87, 1, 900, 0.0, False),
    ("Joensuu", 29.76, 62.60, 1, 1200, 0.0, True),
    ("Porvoo", 25.66, 60.40, 1, 900, 0.0, False),
    ("Loviisa", 26.23, 60.46, 0, 700, 0.0, False),
    ("Hanko", 22.97, 59.84, 0, 700, 0.0, False),
    ("Hameenlinna", 24.46, 61.00, 1, 1100, 0.0, False),
    ("Riihimaki", 24.77, 60.74, 1, 900, 0.0, False),
    ("Hyvinkaa", 24.86, 60.63, 1, 900, 0.0, False),
    ("Lohja", 24.07, 60.25, 1, 900, 0.0, False),
    ("Salo", 23.13, 60.39, 1, 900, 0.0, False),
    ("Forssa", 23.62, 60.81, 0, 800, 0.0, False),
    ("Loimaa", 23.06, 60.85, 0, 700, 0.0, False),
    ("Valkeakoski", 24.03, 61.27, 1, 900, 0.0, False),
    ("Heinola", 26.03, 61.20, 0, 700, 0.0, False),
    ("Parikkala", 29.50, 61.55, 0, 500, 0.1, False),
    ("Mariehamn", 19.94, 60.10, 0, 800, 0.0, False),
    # Finland: the west coast, Savo, Karelia and Kainuu
    ("Pori", 21.80, 61.48, 2, 1700, 0.0, False),
    ("Rauma", 21.51, 61.13, 1, 1200, 0.0, False),
    ("Uusikaupunki", 21.41, 60.80, 0, 700, 0.0, False),
    ("Kankaanpaa", 22.40, 61.80, 0, 700, 0.0, False),
    ("Kristinestad", 21.38, 62.27, 0, 500, 0.0, False),
    ("Vaasa", 21.62, 63.10, 2, 1600, 0.0, False),
    ("Seinajoki", 22.84, 62.79, 1, 1300, 0.0, False),
    ("Kauhava", 23.07, 63.10, 0, 600, 0.0, False),
    ("Jakobstad", 22.70, 63.67, 0, 900, 0.0, False),
    ("Kokkola", 23.13, 63.84, 1, 1200, 0.0, False),
    ("Ahtari", 24.07, 62.55, 0, 500, 0.0, False),
    ("Mantta", 24.62, 62.03, 0, 600, 0.0, False),
    ("Orivesi", 24.36, 61.68, 0, 500, 0.0, False),
    ("Jamsa", 25.19, 61.86, 0, 700, 0.0, False),
    ("Saarijarvi", 25.26, 62.70, 0, 500, 0.0, False),
    ("Viitasaari", 25.86, 63.07, 0, 500, 0.0, False),
    ("Kuopio", 27.68, 62.89, 2, 1700, 0.0, True),
    ("Iisalmi", 27.19, 63.56, 1, 900, 0.0, False),
    ("Varkaus", 27.87, 62.32, 1, 1000, 0.0, False),
    ("Pieksamaki", 27.16, 62.30, 0, 800, 0.0, False),
    ("Kajaani", 27.73, 64.22, 1, 1100, 0.0, False),
    ("Kuhmo", 29.52, 64.13, 0, 600, 0.05, False),
    ("Nurmes", 29.14, 63.54, 0, 700, 0.0, False),
    ("Lieksa", 30.02, 63.32, 0, 700, 0.05, False),
    ("Outokumpu", 29.02, 62.73, 0, 700, 0.0, False),
    ("Ilomantsi", 30.93, 62.67, 0, 500, 0.1, False),
    ("Kitee", 30.14, 62.10, 0, 600, 0.05, False),
    # Sweden
    ("Umea", 20.26, 63.83, 1, 1500, 0.0, False),
    ("Holmsund", 20.35, 63.70, 0, 500, 0.0, False),
    # Estonia
    ("Tallinn", 24.75, 59.43, 2, 2600, 0.0, True),
    ("Tartu", 26.72, 58.38, 2, 1600, 0.0, True),
    ("Narva", 28.19, 59.38, 1, 1400, 0.15, True),
    ("Parnu", 24.50, 58.39, 1, 1200, 0.0, True),
    ("Kohtla-Jarve", 27.27, 59.40, 1, 1100, 0.05, False),
    ("Sillamae", 27.76, 59.40, 0, 800, 0.1, False),
    ("Johvi", 27.41, 59.36, 0, 700, 0.0, False),
    ("Rakvere", 26.36, 59.35, 1, 900, 0.0, True),
    ("Viljandi", 25.59, 58.36, 1, 900, 0.0, False),
    ("Voru", 27.00, 57.83, 0, 800, 0.0, False),
    ("Polva", 27.07, 58.06, 0, 500, 0.0, False),
    ("Jogeva", 26.39, 58.75, 0, 500, 0.0, False),
    ("Valga", 26.05, 57.78, 0, 800, 0.0, False),
    ("Paide", 25.56, 58.89, 0, 600, 0.0, False),
    ("Haapsalu", 23.54, 58.94, 0, 700, 0.0, False),
    ("Kuressaare", 22.48, 58.25, 0, 800, 0.0, False),
    ("Kardla", 22.75, 58.99, 0, 500, 0.0, False),
    ("Paldiski", 24.06, 59.34, 0, 600, 0.0, False),
    ("Rapla", 24.79, 59.00, 0, 600, 0.0, False),
    # Latvia
    ("Riga", 24.11, 56.95, 2, 3000, 0.0, True),
    ("Jurmala", 23.77, 56.97, 1, 1000, 0.0, False),
    ("Daugavpils", 26.53, 55.87, 2, 1800, 0.05, True),
    ("Liepaja", 21.01, 56.51, 1, 1300, 0.0, False),
    ("Ventspils", 21.57, 57.39, 1, 1100, 0.0, False),
    ("Jelgava", 23.72, 56.65, 1, 1300, 0.0, False),
    ("Rezekne", 27.33, 56.51, 1, 1000, 0.05, True),
    ("Jekabpils", 25.86, 56.49, 1, 900, 0.0, False),
    ("Valmiera", 25.43, 57.54, 1, 900, 0.0, False),
    ("Cesis", 25.27, 57.31, 0, 700, 0.0, False),
    ("Sigulda", 24.86, 57.15, 0, 600, 0.0, False),
    ("Adazi", 24.33, 57.08, 0, 500, 0.0, False),
    ("Ogre", 24.60, 56.82, 0, 700, 0.0, False),
    ("Aizkraukle", 25.25, 56.60, 0, 600, 0.0, False),
    ("Bauska", 24.19, 56.41, 0, 600, 0.0, False),
    ("Dobele", 23.28, 56.63, 0, 600, 0.0, False),
    ("Tukums", 23.16, 56.97, 0, 700, 0.0, False),
    ("Talsi", 22.59, 57.25, 0, 600, 0.0, False),
    ("Kuldiga", 21.97, 56.97, 0, 600, 0.0, False),
    ("Saldus", 22.49, 56.66, 0, 600, 0.0, False),
    ("Madona", 26.22, 56.85, 0, 600, 0.0, False),
    ("Gulbene", 26.75, 57.18, 0, 600, 0.0, False),
    ("Aluksne", 27.05, 57.42, 0, 600, 0.05, False),
    ("Balvi", 27.27, 57.13, 0, 600, 0.05, False),
    ("Smiltene", 25.90, 57.42, 0, 500, 0.0, False),
    ("Ludza", 27.72, 56.55, 0, 600, 0.1, False),
    ("Kraslava", 27.17, 55.90, 0, 600, 0.05, False),
    ("Livani", 26.18, 56.35, 0, 600, 0.0, False),
    ("Preili", 26.73, 56.29, 0, 500, 0.0, False),
    # Lithuania
    ("Klaipeda", 21.15, 55.71, 2, 1800, 0.0, False),
    ("Siauliai", 23.32, 55.93, 2, 1700, 0.0, True),
    ("Panevezys", 24.36, 55.73, 2, 1600, 0.0, False),
    ("Palanga", 21.07, 55.92, 0, 700, 0.0, False),
    ("Kretinga", 21.24, 55.89, 0, 600, 0.0, False),
    ("Plunge", 21.85, 55.91, 0, 700, 0.0, False),
    ("Telsiai", 22.25, 55.98, 0, 800, 0.0, False),
    ("Mazeikiai", 22.34, 56.31, 1, 900, 0.0, False),
    ("Silute", 21.48, 55.35, 0, 700, 0.0, False),
    ("Taurage", 22.29, 55.25, 1, 900, 0.0, False),
    ("Raseiniai", 23.12, 55.37, 0, 700, 0.0, False),
    ("Kedainiai", 23.97, 55.29, 1, 900, 0.0, False),
    ("Ukmerge", 24.75, 55.25, 1, 900, 0.0, False),
    ("Birzai", 24.75, 56.20, 0, 600, 0.0, False),
    ("Anyksciai", 25.10, 55.53, 0, 500, 0.0, False),
    ("Moletai", 25.42, 55.23, 0, 500, 0.0, False),
    ("Utena", 25.60, 55.50, 1, 900, 0.0, False),
    ("Rokiskis", 25.58, 55.96, 0, 600, 0.0, False),
    ("Zarasai", 26.25, 55.73, 0, 500, 0.05, False),
    ("Visaginas", 26.43, 55.60, 1, 800, 0.05, False),
    ("Ignalina", 26.17, 55.34, 0, 500, 0.05, False),
    # Russia: St Petersburg and the Leningrad region
    ("St Petersburg", 30.32, 59.94, 2, 5000, 0.0, True),
    ("Kronstadt", 29.77, 60.00, 1, 900, 0.0, True),
    ("Vyborg", 28.75, 60.72, 1, 1400, 0.05, True),
    ("Sestroretsk", 29.97, 60.10, 0, 800, 0.0, False),
    ("Zelenogorsk", 29.70, 60.20, 0, 700, 0.0, False),
    ("Primorsk", 28.61, 60.37, 0, 600, 0.0, False),
    ("Lomonosov", 29.77, 59.90, 0, 700, 0.0, False),
    ("Sosnovy Bor", 29.10, 59.89, 1, 900, 0.0, True),
    ("Ust-Luga", 28.42, 59.65, 0, 600, 0.0, False),
    ("Kingisepp", 28.60, 59.37, 1, 900, 0.0, True),
    ("Ivangorod", 28.22, 59.37, 0, 700, 0.1, False),
    ("Slantsy", 28.09, 59.12, 0, 700, 0.0, False),
    ("Gatchina", 30.13, 59.57, 1, 1100, 0.0, True),
    ("Pushkin", 30.40, 59.72, 1, 1000, 0.0, False),
    ("Kolpino", 30.60, 59.75, 1, 900, 0.0, False),
    ("Tosno", 30.88, 59.54, 0, 700, 0.0, False),
    ("Shlisselburg", 31.03, 59.94, 0, 600, 0.0, False),
    ("Luga", 29.85, 58.74, 1, 900, 0.0, True),
    ("Kirishi", 32.02, 59.45, 1, 900, 0.0, True),
    ("Volkhov", 32.34, 59.92, 1, 900, 0.0, False),
    ("Tikhvin", 33.60, 59.64, 1, 900, 0.0, True),
    ("Boksitogorsk", 33.85, 59.47, 0, 600, 0.0, False),
    ("Pikalyovo", 34.15, 59.51, 0, 600, 0.0, False),
    ("Lodeynoye Pole", 33.55, 60.73, 0, 700, 0.0, True),
    ("Podporozhye", 34.17, 60.91, 0, 600, 0.0, False),
    ("Priozersk", 30.13, 61.04, 0, 700, 0.0, False),
    ("Svetogorsk", 28.88, 61.11, 0, 700, 0.1, False),
    ("Kamennogorsk", 29.13, 60.95, 0, 500, 0.0, False),
    # Russia: Karelia and the Vologda region's west
    ("Petrozavodsk", 34.35, 61.78, 2, 1800, 0.0, True),
    ("Sortavala", 30.70, 61.71, 0, 700, 0.0, True),
    ("Lakhdenpokhya", 30.20, 61.52, 0, 500, 0.0, False),
    ("Olonets", 32.96, 60.98, 0, 600, 0.0, False),
    ("Pitkyaranta", 31.57, 61.57, 0, 600, 0.0, False),
    ("Suoyarvi", 32.36, 62.08, 0, 500, 0.0, False),
    ("Pryazha", 33.62, 61.69, 0, 400, 0.0, False),
    ("Kondopoga", 34.26, 62.21, 1, 900, 0.0, False),
    ("Medvezhyegorsk", 34.46, 62.91, 0, 700, 0.0, False),
    ("Povenets", 34.83, 62.85, 0, 400, 0.0, False),
    ("Segezha", 34.31, 63.74, 1, 900, 0.0, False),
    ("Nadvoitsy", 34.33, 63.89, 0, 400, 0.0, False),
    ("Pudozh", 36.53, 61.81, 0, 500, 0.0, False),
    ("Vytegra", 36.43, 61.01, 0, 600, 0.0, False),
    ("Babayevo", 35.94, 59.38, 0, 500, 0.0, False),
    ("Chagoda", 35.33, 59.16, 0, 500, 0.0, False),
    ("Kaduy", 37.15, 59.20, 0, 500, 0.0, False),
    ("Ustyuzhna", 36.43, 58.84, 0, 500, 0.0, False),
    ("Pestovo", 35.78, 58.60, 0, 600, 0.0, False),
    # Russia: Pskov and Novgorod
    ("Pskov", 28.33, 57.82, 2, 1800, 0.0, True),
    ("Pechory", 27.61, 57.81, 0, 600, 0.15, False),
    ("Gdov", 27.76, 58.74, 0, 500, 0.05, False),
    ("Ostrov", 28.35, 57.35, 0, 800, 0.0, True),
    ("Pytalovo", 27.92, 57.07, 0, 500, 0.1, False),
    ("Opochka", 28.65, 56.71, 0, 600, 0.0, False),
    ("Novorzhev", 29.33, 57.03, 0, 400, 0.0, False),
    ("Sebezh", 28.49, 56.29, 0, 500, 0.05, False),
    ("Pustoshka", 29.37, 56.34, 0, 400, 0.0, False),
    ("Nevel", 29.92, 56.02, 0, 600, 0.0, False),
    ("Velikiye Luki", 30.53, 56.34, 2, 1500, 0.0, True),
    ("Loknya", 30.15, 56.83, 0, 400, 0.0, False),
    ("Porkhov", 29.56, 57.77, 0, 600, 0.0, False),
    ("Dno", 29.97, 57.83, 0, 600, 0.0, False),
    ("Kholm", 31.18, 57.15, 0, 400, 0.0, False),
    ("Novgorod", 31.27, 58.53, 2, 1900, 0.0, True),
    ("Chudovo", 31.68, 59.12, 0, 600, 0.0, False),
    ("Malaya Vishera", 32.24, 58.85, 0, 500, 0.0, False),
    ("Okulovka", 33.29, 58.39, 0, 500, 0.0, False),
    ("Staraya Russa", 31.36, 57.99, 1, 900, 0.0, False),
    ("Demyansk", 32.47, 57.64, 0, 400, 0.0, False),
    ("Borovichi", 33.92, 58.39, 1, 900, 0.0, False),
    ("Valday", 33.24, 57.98, 0, 600, 0.0, False),
    # Russia: Tver and the north of the Smolensk region
    ("Tver", 35.90, 56.86, 2, 2600, 0.0, True),
    ("Konakovo", 36.77, 56.70, 0, 700, 0.0, False),
    ("Torzhok", 34.96, 57.04, 1, 900, 0.0, False),
    ("Vyshny Volochyok", 34.56, 57.59, 1, 1000, 0.0, False),
    ("Bologoye", 34.05, 57.88, 0, 700, 0.0, False),
    ("Udomlya", 34.98, 57.87, 0, 600, 0.0, False),
    ("Maksatikha", 35.88, 57.80, 0, 400, 0.0, False),
    ("Bezhetsk", 36.69, 57.78, 0, 700, 0.0, False),
    ("Krasny Kholm", 37.12, 58.06, 0, 400, 0.0, False),
    ("Kuvshinovo", 34.17, 57.03, 0, 400, 0.0, False),
    ("Ostashkov", 33.11, 57.15, 0, 600, 0.0, False),
    ("Rzhev", 34.33, 56.26, 1, 1200, 0.0, True),
    ("Staritsa", 34.93, 56.51, 0, 500, 0.0, False),
    ("Zubtsov", 34.58, 56.17, 0, 400, 0.0, False),
    ("Nelidovo", 32.78, 56.22, 0, 700, 0.0, False),
    ("Bely", 32.89, 55.83, 0, 400, 0.0, False),
    ("Andreapol", 32.27, 56.65, 0, 500, 0.0, False),
    ("Zapadnaya Dvina", 32.07, 56.26, 0, 500, 0.0, False),
    ("Toropets", 31.63, 56.50, 0, 600, 0.0, False),
    ("Velizh", 31.20, 55.60, 0, 400, 0.0, False),
    ("Demidov", 31.51, 55.27, 0, 400, 0.0, False),
    # Belarus
    ("Vitebsk", 30.20, 55.19, 2, 2200, 0.0, True),
    ("Polotsk", 28.80, 55.49, 1, 1300, 0.0, True),
    ("Navapolatsk", 28.60, 55.53, 1, 1100, 0.0, False),
    ("Haradok", 30.00, 55.46, 0, 500, 0.0, False),
    ("Verkhnyadzvinsk", 27.94, 55.78, 0, 500, 0.05, False),
    ("Rasony", 28.81, 55.91, 0, 400, 0.0, False),
    ("Miory", 27.62, 55.62, 0, 400, 0.0, False),
    ("Braslaw", 27.04, 55.64, 0, 500, 0.05, False),
]

# Airbases: (name, lon, lat, friendly).
AIRBASES = [
    ("Helsinki", 24.96, 60.32, True),
    ("Tampere", 23.60, 61.42, True),
    ("Utti", 26.94, 60.90, True),
    ("Lappeenranta", 28.14, 61.04, True),
    ("Mikkeli", 27.20, 61.69, True),
    ("Turku", 22.28, 60.51, True),
    ("Pori", 21.80, 61.46, True),
    ("Halli", 24.79, 61.86, True),
    ("Jyvaskyla", 25.68, 62.40, True),
    ("Kuopio", 27.80, 63.01, True),
    ("Joensuu", 29.61, 62.66, True),
    ("Amari", 23.97, 59.26, True),
    ("Tallinn", 24.83, 59.41, True),
    ("Tartu", 26.69, 58.31, True),
    ("Parnu", 24.47, 58.42, True),
    ("Lielvarde", 24.85, 56.77, True),
    ("Siauliai", 23.40, 55.89, True),
    ("Levashovo", 30.20, 60.09, False),
    ("Pushkin", 30.35, 59.69, False),
    ("Siverskiy", 30.04, 59.36, False),
    ("Vyborg", 28.85, 60.55, False),
    ("Pskov", 28.39, 57.78, False),
    ("Ostrov", 28.33, 57.30, False),
    ("Novgorod", 31.37, 58.62, False),
    ("Lodeynoye Pole", 33.58, 60.71, False),
    ("Besovets", 34.16, 61.88, False),
    ("Khotilovo", 34.10, 57.65, False),
    ("Migalovo", 35.76, 56.82, False),
    ("Velikiye Luki", 30.61, 56.38, False),
]

# Nuclear power plants: the Leningrad plant at Sosnovy Bor (RBMK and VVER-1200), Loviisa,
# Olkiluoto, the Kalinin plant at Udomlya.
NPPS = [
    ("Leningrad NPP", 29.05, 59.82, "kursk"),
    ("Loviisa NPP", 26.32, 60.42, "south"),
    ("Olkiluoto NPP", 21.50, 61.24, "south"),
    ("Kalinin NPP", 35.06, 57.92, "novovoronezh"),
]

# Attack drone (Geran) launch sites.
LAUNCH_SITES = [
    ("Pskov", 28.6, 57.6),
    ("Luga", 29.6, 58.55),
    ("Lodeynoye Pole", 33.3, 60.6),
    ("Velikiye Luki", 30.75, 56.15),
    ("Petrozavodsk", 33.9, 61.55),
]

SITES = [
    ("hq", 30.55, 60.05, "St Petersburg"), ("hq", 28.45, 57.9, "Pskov"), ("hq", 31.15, 58.62, "Novgorod"),
    ("hq", 28.95, 60.78, "Vyborg"), ("hq", 34.45, 61.72, "Petrozavodsk"), ("hq", 30.45, 56.42, "Velikiye Luki"),
    ("hq", 30.1, 55.25, "Vitebsk"), ("hq", 35.8, 56.95, "Tver"),
    ("depot", 29.95, 58.7, "Luga"), ("depot", 28.72, 59.33, "Kingisepp"), ("depot", 30.05, 59.53, "Gatchina"),
    ("depot", 28.45, 57.42, "Ostrov"), ("depot", 33.5, 59.6, "Tikhvin"), ("depot", 29.15, 60.9, "Kamennogorsk"),
    ("depot", 34.3, 62.15, "Kondopoga"), ("depot", 30.0, 56.08, "Nevel"), ("depot", 28.9, 55.55, "Polotsk"),
    ("depot", 34.25, 56.32, "Rzhev"), ("depot", 32.45, 62.0, "Suoyarvi"), ("depot", 34.2, 57.75, "Bologoye"),
    ("tankfarm", 32.08, 59.42, "Kirishi"), ("tankfarm", 28.45, 59.62, "Ust-Luga"),
    ("tankfarm", 30.45, 59.85, "St Petersburg"), ("tankfarm", 28.68, 60.38, "Primorsk"),
    ("tankfarm", 28.52, 55.56, "Navapolatsk"), ("tankfarm", 36.05, 56.8, "Tver"),
    ("armor", 28.32, 59.33, "Ivangorod"), ("armor", 29.3, 60.55, "Vyborg"), ("armor", 27.78, 57.85, "Pechory"),
    ("armor", 28.98, 61.05, "Svetogorsk"), ("armor", 28.2, 57.2, "Ostrov"), ("armor", 28.6, 56.3, "Sebezh"),
    ("armor", 28.15, 55.75, "Verkhnyadzvinsk"), ("armor", 31.65, 62.45, "Suoyarvi"),
    ("armor", 31.55, 63.4, "Muyezersky"),
    ("ss", 29.75, 58.66, "Luga"), ("ss", 28.42, 57.22, "Ostrov"), ("ss", 30.75, 56.5, "Velikiye Luki"),
    ("oth", 30.62, 60.28, "Lekhtusi"),
    ("bridge", 28.2, 59.375, "Narva"), ("bridge", 32.3, 59.9, "Volkhov"), ("bridge", 28.62, 59.37, "Kingisepp"),
    ("bridge", 30.95, 59.92, "Shlisselburg"), ("bridge", 28.8, 55.49, "Polotsk"), ("bridge", 35.9, 56.86, "Tver"),
    ("bridge", 34.33, 56.26, "Rzhev"), ("bridge", 34.17, 60.91, "Podporozhye"),
    ("msam", 29.6, 59.92, "Kronstadt"), ("msam", 28.6, 60.65, "Vyborg"), ("msam", 28.15, 57.7, "Pskov"),
    ("msam", 28.75, 59.45, "Kingisepp"), ("msam", 31.0, 58.65, "Novgorod"), ("msam", 30.3, 56.25, "Velikiye Luki"),
    ("msam", 29.0, 55.56, "Polotsk"), ("msam", 32.45, 62.2, "Suoyarvi"), ("msam", 28.75, 56.45, "Sebezh"),
    ("pow", 31.9, 59.1, "Chudovo"), ("pow", 29.6, 57.72, "Porkhov"), ("pow", 32.8, 56.25, "Nelidovo"),
]

# Patrol boats: (lon, lat), off Kronstadt, Ust-Luga and Vyborg Bay.
BOATS = [(29.55, 60.02), (29.9, 59.97), (28.35, 59.78), (28.5, 60.35), (29.2, 60.05)]

# Forest regions: (lon, lat, radius theater km, density 0..1). Boreal everywhere.
FORESTS = [
    # Finland
    (23.5, 61.0, 34, 0.65), (25.0, 61.3, 40, 0.7), (26.5, 61.5, 40, 0.7), (27.8, 62.0, 40, 0.75),
    (29.5, 62.4, 40, 0.75), (24.5, 62.2, 34, 0.7), (26.2, 62.4, 34, 0.75), (23.4, 60.6, 20, 0.5),
    (25.8, 60.7, 20, 0.5), (29.3, 61.4, 20, 0.7), (22.8, 61.5, 27, 0.6),
    (22.3, 61.3, 30, 0.6), (22.6, 62.2, 40, 0.6), (23.8, 62.6, 40, 0.65), (24.8, 63.2, 40, 0.7),
    (26.0, 63.6, 40, 0.75), (27.3, 63.3, 40, 0.75), (28.5, 63.6, 40, 0.8), (29.6, 63.9, 35, 0.8),
    (28.8, 63.0, 35, 0.75), (26.5, 62.8, 35, 0.7), (25.0, 64.0, 35, 0.7), (26.0, 64.1, 30, 0.7),
    (22.0, 60.7, 20, 0.5), (20.0, 60.2, 12, 0.45),
    # Sweden
    (19.8, 63.6, 25, 0.7),
    # The Karelian Isthmus and Karelia
    (29.5, 60.6, 34, 0.7), (30.0, 60.9, 20, 0.65), (31.5, 62.2, 34, 0.75), (33.0, 61.4, 40, 0.75),
    (32.0, 62.6, 45, 0.8), (33.0, 63.6, 45, 0.85), (34.0, 63.0, 35, 0.8), (35.6, 63.5, 40, 0.85),
    (36.5, 62.8, 40, 0.8), (32.0, 61.7, 30, 0.75), (36.6, 61.8, 35, 0.8),
    # The Leningrad, Vologda, Novgorod and Pskov regions
    (33.5, 60.2, 40, 0.75), (32.5, 59.0, 40, 0.7), (31.0, 59.2, 34, 0.65), (29.5, 59.2, 34, 0.6),
    (30.5, 58.5, 40, 0.65), (33.5, 58.8, 40, 0.65), (29.0, 58.2, 34, 0.6), (32.5, 57.8, 34, 0.6),
    (33.6, 57.2, 34, 0.55), (30.3, 57.2, 34, 0.55),
    (35.0, 60.0, 45, 0.8), (36.5, 60.3, 40, 0.8), (36.3, 59.3, 40, 0.75), (35.0, 58.6, 40, 0.7),
    (36.6, 58.2, 35, 0.65), (29.5, 56.7, 30, 0.55),
    # The Tver region and the north of the Smolensk region
    (32.5, 56.6, 40, 0.7), (31.0, 56.5, 35, 0.6), (33.0, 56.0, 30, 0.6), (34.0, 56.6, 30, 0.55),
    (36.0, 57.3, 30, 0.55), (35.5, 58.0, 30, 0.6),
    # Belarus
    (28.0, 55.4, 25, 0.5), (29.5, 55.65, 25, 0.55), (31.0, 55.5, 25, 0.55),
    # Estonia
    (25.5, 59.1, 27, 0.55), (26.5, 58.8, 27, 0.6), (27.6, 59.15, 16, 0.6), (23.9, 58.75, 20, 0.5),
    (25.0, 58.2, 24, 0.55), (26.8, 57.75, 20, 0.5), (22.6, 58.4, 14, 0.45), (22.7, 58.9, 11, 0.5),
    # Latvia
    (26.0, 57.0, 27, 0.55), (24.5, 57.4, 20, 0.5), (26.8, 57.5, 20, 0.55),
    (22.5, 57.2, 35, 0.6), (21.7, 56.8, 25, 0.55), (23.5, 56.9, 20, 0.45), (26.0, 56.5, 25, 0.5),
    (27.4, 56.9, 25, 0.55), (27.5, 56.15, 20, 0.5),
    # Lithuania
    (22.5, 55.6, 25, 0.5), (25.5, 55.4, 25, 0.6), (26.2, 55.25, 20, 0.6), (24.0, 55.9, 20, 0.4),
]


# ---------------------------------------------------------------------------------------------
# Palette


def palette(root):
    """Central Europe's palettes with a darker, cooler (boreal) green ground."""
    src = open(os.path.join(root, "assets", "palettes", "tod_central_europe.ron")).read()
    colour = re.compile(r"\((\d+), (\d+), (\d+)\)")
    starts = [src.index(k) for k in ("day:", "dusk:", "night:")] + [len(src)]
    blocks = [src[starts[k]:starts[k + 1]] for k in range(3)]

    def fix(block):
        cols = [tuple(int(v) for v in c) for c in colour.findall(block)]
        out = list(cols)
        for i in range(0x70, 0x80):
            r, g, b = cols[i]
            out[i] = (round(r * 0.85), round(g * 0.94), min(63, round(b * 1.08 + 1)))
        it = iter(out)
        return colour.sub(lambda m: "(%d, %d, %d)" % next(it), block)

    text = src[:starts[0]] + "".join(fix(b) for b in blocks)
    open(os.path.join(root, "assets", "palettes", "tod_gulf_of_finland.ron"), "w").write(text)
