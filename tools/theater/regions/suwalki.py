"""Geography of the Suwalki Gap theater (2027): Poland, Kaliningrad, Lithuania, Latvia and the south
of Estonia, Belarus, the Russian Pskov region and the north-west of Ukraine, with Gotland and
the Swedish coast round Kalmar across the Baltic.

The theater is 1024 km square at true scale: 15.6-31.4 E, 49.8-59.0 N, so the gap between
Kaliningrad and Belarus stays as narrow as it is. Coordinates here are (lon, lat) degrees; `ll`
turns them into theater metres (x east, y north, 0..1024000).

Sides: Poland, Lithuania, Latvia, Estonia, Sweden (NATO) and Ukraine are the friendly side;
Kaliningrad, Belarus and Russia the enemy. A few days into the incursion, Russian pincers have
pushed out of Kaliningrad past Goldap and Vistytis and out of Belarus past Druskininkai, Lazdijai
and Sejny, leaving a corridor of about 30 km round Suwalki and Kalvarija. Elsewhere the front
still runs along the borders: Estonia's and Latvia's with Russia, Latvia's, Lithuania's,
Poland's and Ukraine's with Belarus.
"""

import os
import re

# The south-west corner of the theater, the latitude the scale is taken at, and how many real
# km a theater km stands for.
PROJECTION = dict(lon0=15.6, lat0=49.8, lat_ref=54.4, squeeze=1.0)

# The theater is two 512 km blocks a side.
SPAN = 2

LIBRARY = "central_europe"
LAND_RUBBLE = 102

DATE = (6, 1, 2027)
GRID = ("FE", 0, 0)
SQUADRONS = 4

EXTRA_MODELS = ["npp", "ruins", "rubble"]

SAM_RADARS = ["sa10", "sa21", "sa17", "sa22"]
MOBILE_SAM_RADARS = ["sa17", "sa15"]
BOAT_RADARS = ["san7", "san5"]

CITY_SAMS = ["Kaliningrad", "Baltiysk", "Grodno", "Lida", "Chernyakhovsk", "Minsk", "Pskov", "Mogilev"]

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
    ("f16", "none", "friendly"),
    ("f16", "none", "friendly"),
    ("f16", "none", "friendly"),
    ("f16", "none", "friendly"),
]


# ---------------------------------------------------------------------------------------------
# Land and water: everything outside `LANDS` is sea; the lagoons are seas of their own.

LANDS = [
    # The mainland, coarse outside the theater: the Polish coast from Kolobrzeg, the Hel
    # peninsula and the Bay of Gdansk, the Vistula Spit, Sambia, the Curonian Spit, the
    # Lithuanian and Latvian coasts, the Gulf of Riga, Estonia, the Gulf of Finland, Finland and
    # Sweden, whose east coast runs down past Nykoping, Vastervik and Kalmar.
    [
        (14.2, 53.92), (15.0, 54.05), (15.58, 54.18), (16.0, 54.27), (16.4, 54.45), (16.85, 54.6), (17.3, 54.73),
        (17.55, 54.77), (17.9, 54.82), (18.33, 54.84),
        # Hel and the Bay of Puck, Gdynia, Gdansk, the Vistula's mouth
        (18.42, 54.8), (18.6, 54.72), (18.82, 54.6), (18.8, 54.585), (18.58, 54.7), (18.43, 54.76), (18.4, 54.72),
        (18.48, 54.65), (18.55, 54.52), (18.6, 54.42), (18.7, 54.38), (18.95, 54.36),
        # The Vistula Spit, Sambia, the Curonian Spit, Klaipeda, Liepaja, Ventspils, Kolka
        (19.3, 54.4), (19.6, 54.5), (19.88, 54.62), (19.92, 54.8), (19.92, 54.95), (20.3, 54.96), (20.55, 54.96),
        (20.6, 54.98), (20.8, 55.1), (21.0, 55.3), (21.08, 55.55), (21.1, 55.72), (21.07, 55.92), (21.06, 56.07),
        (21.03, 56.3), (21.0, 56.5), (21.03, 56.75), (21.15, 56.88), (21.38, 57.03), (21.5, 57.25), (21.53, 57.4),
        (21.75, 57.58), (22.1, 57.65), (22.4, 57.72), (22.6, 57.76),
        # The Gulf of Riga: Roja, Engure, Jurmala, Riga, Saulkrasti, Ainazi, Parnu bay
        (22.65, 57.6), (22.8, 57.5), (22.98, 57.4), (23.13, 57.33), (23.2, 57.15), (23.4, 57.02), (23.65, 56.97),
        (23.9, 57.0), (24.03, 57.06), (24.25, 57.15), (24.38, 57.3), (24.38, 57.6), (24.37, 57.87),
        (24.45, 58.05), (24.52, 58.3), (24.5, 58.38), (24.3, 58.36), (24.05, 58.3), (23.8, 58.28),
        (23.65, 58.45), (23.5, 58.58),
        # Estonia's west coast past Haapsalu, the north coast; the Gulf of Finland, Finland
        (23.6, 58.75), (23.48, 58.95), (23.4, 59.15), (23.6, 59.25), (24.75, 59.47), (26.5, 59.55),
        (28.05, 59.46), (29.1, 59.9), (30.2, 59.9), (29.7, 60.2), (28.6, 60.4), (27.2, 60.55), (25.0, 60.15),
        (23.0, 59.85), (22.2, 60.4), (21.4, 60.8), (21.3, 62.0), (25.4, 65.0), (24.15, 65.85), (22.2, 65.6),
        (20.3, 63.8), (17.6, 62.5), (17.2, 60.65), (18.9, 59.9),
        # Sweden: the Stockholm archipelago, Nynashamn, Oxelosund, Vastervik, Oskarshamn, Kalmar
        (18.6, 59.3), (18.3, 59.1), (17.9, 58.88), (17.5, 58.8), (17.1, 58.62), (16.85, 58.4), (16.75, 58.1),
        (16.65, 57.76), (16.6, 57.5), (16.45, 57.26), (16.45, 56.95), (16.36, 56.66), (16.2, 56.5), (16.0, 56.25),
        (15.85, 56.08), (15.5, 56.15), (14.7, 56.1), (14.2, 55.4), (13.0, 55.4), (12.9, 55.9), (12.5, 56.3),
        (11.0, 58.0), (10.0, 59.0), (5.0, 59.0), (5.0, 72.0), (60.0, 72.0), (60.0, 45.0), (10.0, 45.0),
        (10.0, 53.9),
    ],
    # Saaremaa, Muhu, Hiiumaa, Vormsi, Kihnu, Ruhnu
    [(21.8, 58.45), (22.1, 58.6), (22.6, 58.62), (23.0, 58.58), (23.05, 58.4), (22.75, 58.25), (22.5, 58.22),
     (22.25, 58.1), (22.1, 57.92), (22.0, 58.05), (22.05, 58.25), (21.9, 58.3)],
    [(23.1, 58.55), (23.35, 58.65), (23.4, 58.55), (23.2, 58.5)],
    [(22.05, 58.95), (22.45, 59.05), (22.9, 58.98), (23.0, 58.85), (22.75, 58.75), (22.5, 58.7), (22.2, 58.8)],
    [(23.05, 59.0), (23.3, 59.05), (23.25, 58.95)],
    [(23.95, 58.1), (23.97, 58.16), (24.02, 58.14), (24.0, 58.09)],
    [(23.22, 57.78), (23.25, 57.83), (23.3, 57.8), (23.27, 57.77)],
    # Gotland and Faro, Gotska Sandon, Oland, Bornholm
    [(18.1, 56.92), (18.12, 57.25), (18.2, 57.5), (18.25, 57.65), (18.45, 57.8), (18.7, 57.93), (19.05, 58.0),
     (19.35, 57.96), (19.15, 57.82), (18.85, 57.72), (18.92, 57.5), (18.75, 57.3), (18.55, 57.1), (18.3, 56.92)],
    [(19.15, 58.36), (19.22, 58.42), (19.3, 58.39), (19.24, 58.35)],
    [(16.38, 56.2), (16.45, 56.55), (16.6, 56.85), (16.82, 57.15), (16.95, 57.37), (17.12, 57.33), (16.98, 57.0),
     (16.85, 56.7), (16.65, 56.35), (16.5, 56.2)],
    [(14.7, 55.0), (14.75, 55.3), (15.15, 55.15), (15.1, 55.0)],
]

# The Vistula Lagoon behind its spit, from Elblag to the Pregolya's mouth, and the Curonian
# Lagoon behind the Curonian Spit, from Zelenogradsk to Klaipeda.
VISTULA_LAGOON = [
    (19.3, 54.33), (19.6, 54.44), (19.85, 54.57), (20.05, 54.65), (20.3, 54.69), (20.35, 54.66), (20.15, 54.57),
    (19.95, 54.46), (19.68, 54.36), (19.4, 54.24), (19.3, 54.27),
]
CURONIAN_LAGOON = [
    (20.62, 54.98), (20.85, 55.14), (21.04, 55.32), (21.11, 55.52), (21.13, 55.69), (21.2, 55.69), (21.25, 55.5),
    (21.3, 55.3), (21.2, 55.1), (21.0, 54.97), (20.75, 54.93),
]
SEAS = [VISTULA_LAGOON, CURONIAN_LAGOON]

LAKES = [
    # Masuria: Sniardwy, Mamry; Jeziorak by Ilawa
    [(21.6, 53.7), (21.65, 53.8), (21.85, 53.8), (21.85, 53.7), (21.7, 53.67)],
    [(21.72, 54.05), (21.75, 54.15), (21.85, 54.17), (21.83, 54.05)],
    [(19.55, 53.62), (19.6, 53.8), (19.65, 53.75), (19.6, 53.6)],
    # Wigry by Suwalki, Vistytis on the Kaliningrad border
    [(23.04, 54.0), (23.05, 54.08), (23.15, 54.08), (23.12, 54.0)],
    [(22.67, 54.42), (22.71, 54.47), (22.8, 54.44), (22.75, 54.4)],
    # Narach, Druksiai, Lukoml, the Vileyka reservoir, Osveya
    [(26.65, 54.82), (26.7, 54.9), (26.85, 54.9), (26.82, 54.82)],
    [(26.5, 55.58), (26.55, 55.67), (26.7, 55.65), (26.65, 55.57)],
    [(29.0, 54.65), (29.03, 54.72), (29.12, 54.72), (29.1, 54.65)],
    [(26.7, 54.48), (26.9, 54.55), (27.05, 54.52), (26.9, 54.47)],
    [(28.02, 56.02), (28.05, 56.08), (28.15, 56.07), (28.12, 56.01)],
    # The Kyiv reservoir on the Dnipro
    [(30.25, 50.65), (30.3, 50.95), (30.45, 51.2), (30.6, 51.1), (30.55, 50.85), (30.45, 50.65)],
    # Latvia: Lubans, Razna, Burtnieks
    [(26.78, 56.73), (26.85, 56.82), (27.0, 56.8), (26.95, 56.72)],
    [(27.4, 56.3), (27.45, 56.35), (27.55, 56.34), (27.5, 56.29)],
    [(25.2, 57.65), (25.25, 57.75), (25.35, 57.73), (25.32, 57.65)],
    # Peipus, Lammijarv and Pskov lake; Vortsjarv; Ilmen at the north-eastern corner
    [(27.05, 58.92), (27.4, 59.0), (27.75, 58.98), (28.0, 58.88), (27.9, 58.6), (27.65, 58.38), (27.6, 58.2),
     (27.8, 58.05), (28.0, 57.95), (28.12, 57.86), (27.95, 57.84), (27.75, 57.92), (27.55, 58.1),
     (27.45, 58.25), (27.15, 58.42), (26.98, 58.68), (26.98, 58.85)],
    [(25.95, 58.4), (26.1, 58.35), (26.15, 58.2), (26.05, 58.05), (25.9, 58.15)],
    [(31.05, 58.3), (31.25, 58.43), (31.6, 58.38), (31.75, 58.25), (31.5, 58.1), (31.2, 58.12)],
]

RIVERS = [
    # Neman: Stowbtsy, Grodno, Druskininkai, Alytus, the Kaunas reservoir, Kaunas, Jurbarkas,
    # Sovetsk, its delta into the Curonian Lagoon
    [(26.74, 53.48, 0.12), (26.06, 53.75, 0.12), (25.32, 53.65, 0.15), (24.53, 53.41, 0.15), (24.2, 53.5, 0.15),
     (23.83, 53.68, 0.18), (23.95, 53.9, 0.18), (23.97, 54.02, 0.18), (24.08, 54.25, 0.18), (24.05, 54.4, 0.18),
     (24.08, 54.6, 0.2), (24.25, 54.8, 0.7), (24.1, 54.88, 0.8), (23.95, 54.9, 0.2), (23.6, 54.95, 0.2),
     (23.2, 55.05, 0.22), (22.77, 55.08, 0.25), (22.2, 55.07, 0.28), (21.87, 55.08, 0.3), (21.5, 55.2, 0.4),
     (21.28, 55.3, 0.6)],
    # Neris through Vilnius to Kaunas
    [(26.6, 54.95, 0.08), (25.8, 54.9, 0.1), (25.28, 54.69, 0.12), (24.9, 54.75, 0.12), (24.27, 55.08, 0.12),
     (23.93, 54.9, 0.15)],
    # Pregolya through Chernyakhovsk and Kaliningrad to the Vistula Lagoon
    [(22.2, 54.6, 0.07), (21.8, 54.63, 0.08), (21.08, 54.65, 0.1), (20.5, 54.71, 0.12), (20.33, 54.67, 0.15)],
    # Narew past Lomza and Ostroleka, Biebrza
    [(23.52, 52.91, 0.07), (22.95, 52.95, 0.08), (22.66, 53.21, 0.08), (22.38, 53.2, 0.09), (22.07, 53.18, 0.1),
     (21.57, 53.08, 0.1), (21.4, 52.88, 0.1), (21.08, 52.7, 0.1), (21.07, 52.52, 0.12)],
    [(23.45, 53.75, 0.06), (23.05, 53.6, 0.06), (22.7, 53.45, 0.06), (22.4, 53.22, 0.07)],
    # Bug: from Sokal down the Ukrainian and Belarusian borders past Brest, to the Narew
    [(24.28, 50.48, 0.08), (24.1, 50.85, 0.08), (23.9, 51.15, 0.09), (23.65, 51.5, 0.1), (23.65, 51.75, 0.1),
     (23.8, 51.95, 0.1), (23.65, 52.08, 0.1), (23.35, 52.25, 0.1), (23.0, 52.37, 0.1), (22.66, 52.4, 0.1),
     (22.2, 52.55, 0.1), (21.86, 52.7, 0.1), (21.47, 52.6, 0.1)],
    # Lyna through Olsztyn to the Pregolya
    [(20.45, 53.6, 0.05), (20.48, 53.78, 0.05), (20.55, 54.05, 0.05), (20.8, 54.25, 0.06), (21.0, 54.45, 0.06),
     (21.2, 54.6, 0.07)],
    # The Western Dvina and Daugava from Velizh past Vitebsk, Polotsk, Daugavpils and Jekabpils
    # to Riga
    [(31.2, 55.6, 0.12), (30.73, 55.42, 0.15), (30.2, 55.19, 0.18), (29.5, 55.35, 0.2), (28.8, 55.49, 0.2),
     (28.3, 55.6, 0.2), (27.94, 55.78, 0.2), (27.5, 55.82, 0.2), (27.17, 55.9, 0.2), (26.8, 55.85, 0.2),
     (26.53, 55.87, 0.22), (26.2, 56.2, 0.22), (25.86, 56.5, 0.25), (25.6, 56.62, 0.3), (25.2, 56.65, 0.3),
     (24.6, 56.8, 0.3), (24.1, 56.95, 0.35), (24.03, 57.04, 0.4)],
    # The Vistula from Krakow past Sandomierz, Pulawy, Warsaw, Plock, Wloclawek, Torun and
    # Grudziadz to the Gulf of Gdansk
    [(19.6, 50.0, 0.15), (19.94, 50.05, 0.15), (20.5, 50.15, 0.2), (21.0, 50.3, 0.25), (21.45, 50.45, 0.25),
     (21.75, 50.68, 0.3), (21.85, 51.0, 0.3), (21.95, 51.42, 0.35), (21.85, 51.56, 0.35), (21.4, 51.9, 0.35),
     (21.1, 52.1, 0.4), (21.03, 52.25, 0.4), (20.85, 52.38, 0.4), (20.7, 52.43, 0.45), (20.2, 52.42, 0.45),
     (19.7, 52.55, 0.5), (19.3, 52.6, 0.9), (19.07, 52.65, 0.5), (18.75, 52.87, 0.45), (18.6, 53.01, 0.45),
     (18.5, 53.2, 0.45), (18.75, 53.48, 0.45), (18.87, 53.73, 0.45), (18.78, 54.09, 0.45), (18.95, 54.33, 0.45)],
    # The San from Przemysl to the Vistula
    [(22.75, 49.85, 0.08), (22.5, 50.2, 0.1), (22.1, 50.45, 0.12), (21.8, 50.68, 0.15)],
    # The Oder past Opole and Wroclaw to Glogow, the Warta past Sieradz, Konin and Poznan
    [(18.2, 50.1, 0.12), (17.93, 50.67, 0.15), (17.47, 50.86, 0.18), (17.04, 51.11, 0.2), (16.55, 51.25, 0.2),
     (16.08, 51.66, 0.22), (15.6, 51.95, 0.22)],
    [(19.1, 50.8, 0.06), (18.8, 51.3, 0.08), (18.73, 51.6, 0.09), (18.45, 52.0, 0.1), (18.25, 52.2, 0.1),
     (17.6, 52.2, 0.11), (16.93, 52.41, 0.12), (16.5, 52.6, 0.12), (15.6, 52.6, 0.14)],
    # The Dnipro from Orsha past Mogilev, Zhlobin and Rechytsa to the Kyiv reservoir and Kyiv; the
    # Desna to Kyiv
    [(30.6, 54.8, 0.15), (30.42, 54.5, 0.18), (30.3, 54.2, 0.2), (30.33, 53.9, 0.2), (30.25, 53.52, 0.22),
     (30.05, 53.1, 0.25), (30.03, 52.89, 0.25), (30.4, 52.37, 0.28), (30.8, 51.95, 0.3), (30.6, 51.45, 0.35),
     (30.45, 51.2, 0.4), (30.55, 50.6, 0.5), (30.55, 50.45, 0.5), (30.75, 50.1, 0.5), (31.1, 49.8, 0.6)],
    [(31.4, 51.55, 0.15), (31.29, 51.5, 0.15), (30.9, 51.1, 0.15), (30.6, 50.62, 0.18)],
    # The Pripyat past Pinsk, Turau and Mazyr to the Kyiv reservoir; the Berezina past Barysaw and
    # Babruysk; the Sozh past Gomel; the Styr from Lutsk
    [(24.2, 51.75, 0.06), (25.0, 51.9, 0.08), (26.1, 52.11, 0.1), (27.0, 52.1, 0.12), (27.73, 52.07, 0.12),
     (28.6, 52.0, 0.15), (29.25, 52.05, 0.15), (29.8, 51.6, 0.18), (30.2, 51.3, 0.2), (30.4, 51.15, 0.25)],
    [(28.1, 54.75, 0.06), (28.5, 54.23, 0.08), (28.75, 53.75, 0.09), (29.22, 53.14, 0.1), (29.73, 52.63, 0.11),
     (30.05, 52.3, 0.12), (30.3, 52.2, 0.14)],
    [(31.4, 53.0, 0.1), (31.0, 52.45, 0.12), (30.9, 52.1, 0.12), (30.8, 51.97, 0.14)],
    [(25.6, 50.3, 0.05), (25.34, 50.75, 0.06), (25.6, 51.3, 0.07), (25.95, 51.75, 0.08), (26.1, 52.05, 0.08)],
    # Velikaya past Ostrov and Pskov, Emajogi past Tartu
    [(28.8, 56.55, 0.08), (28.65, 56.71, 0.08), (28.5, 57.0, 0.1), (28.35, 57.35, 0.12), (28.33, 57.82, 0.12),
     (28.1, 57.86, 0.15)],
    [(26.12, 58.38, 0.06), (26.72, 58.38, 0.07), (27.0, 58.36, 0.08), (27.3, 58.36, 0.08)],
    # Lielupe past Jelgava, Venta past Kuldiga to Ventspils, Gauja past Valmiera and Sigulda
    [(24.19, 56.41, 0.06), (23.95, 56.55, 0.08), (23.72, 56.65, 0.08), (23.65, 56.85, 0.1), (23.75, 56.96, 0.12),
     (23.93, 57.02, 0.15)],
    [(22.6, 56.0, 0.05), (22.34, 56.31, 0.06), (22.1, 56.55, 0.07), (21.97, 56.97, 0.08), (21.75, 57.2, 0.09),
     (21.57, 57.39, 0.1)],
    [(26.0, 57.3, 0.05), (25.75, 57.6, 0.06), (25.43, 57.54, 0.07), (25.27, 57.31, 0.07), (24.86, 57.15, 0.08),
     (24.5, 57.2, 0.09), (24.25, 57.14, 0.1)],
]


# ---------------------------------------------------------------------------------------------
# Sides

# The Kaliningrad front, from the Vistula Spit east along the Polish border, the Goldap bulge,
# Vistytis, then north-west along the Lithuanian border and the Neman to the Curonian Spit.
KALININGRAD_FRONT = [
    (19.62, 54.46, 0.2), (19.85, 54.4, 0.2), (20.3, 54.39, 0.2), (20.8, 54.36, 0.25), (21.3, 54.33, 0.3),
    (21.7, 54.32, 0.4), (21.92, 54.3, 0.7), (22.02, 54.2, 0.9), (22.2, 54.12, 1.0), (22.45, 54.12, 1.0),
    (22.7, 54.2, 1.0), (22.85, 54.32, 1.0), (22.95, 54.42, 1.0), (22.9, 54.55, 0.7), (22.82, 54.65, 0.5),
    (22.87, 54.77, 0.4), (22.85, 54.92, 0.3), (22.6, 55.04, 0.3), (22.2, 55.07, 0.3), (21.87, 55.1, 0.3),
    (21.5, 55.2, 0.25), (21.27, 55.27, 0.2), (20.95, 55.28, 0.0),
]
# The Russian and Belarusian front, from the Gulf of Finland down the Estonian and Latvian
# borders with Russia, the Latvian and Lithuanian borders with Belarus, the Druskininkai-
# Lazdijai-Sejny bulge, the Polish border to Brest, then east along the Ukrainian border to
# the Dnipro.
BELARUS_FRONT = [
    (28.0, 59.1, 0.1), (27.65, 58.85, 0.1), (27.5, 58.5, 0.1), (27.55, 58.15, 0.1), (27.7, 57.95, 0.3),
    (27.62, 57.85, 0.35), (27.75, 57.75, 0.35), (27.55, 57.6, 0.25), (27.35, 57.52, 0.2), (27.7, 57.3, 0.15),
    (27.85, 57.1, 0.15), (28.15, 56.85, 0.15), (28.2, 56.55, 0.1), (28.17, 56.17, 0.15),
    (27.8, 56.02, 0.15), (27.2, 55.85, 0.15), (26.63, 55.68, 0.2), (26.8, 55.4, 0.2), (26.62, 55.15, 0.25),
    (26.2, 54.98, 0.3), (25.82, 54.8, 0.35), (25.72, 54.55, 0.35), (25.5, 54.25, 0.4), (25.0, 54.15, 0.5),
    (24.6, 54.1, 0.7), (24.3, 54.25, 0.9), (23.95, 54.35, 1.0), (23.65, 54.35, 1.0), (23.35, 54.25, 1.0), (23.2, 54.15, 1.0),
    (23.25, 54.0, 0.9), (23.4, 53.85, 0.6), (23.55, 53.7, 0.35), (23.65, 53.5, 0.3), (23.9, 53.2, 0.25),
    (23.88, 52.95, 0.2), (23.9, 52.7, 0.2), (23.6, 52.5, 0.2), (23.18, 52.33, 0.2), (23.45, 52.2, 0.25),
    (23.65, 52.08, 0.3), (23.65, 51.85, 0.2), (23.62, 51.52, 0.15),
    (24.0, 51.62, 0.1), (24.4, 51.88, 0.1), (25.0, 51.93, 0.1), (25.6, 51.92, 0.1), (26.0, 51.95, 0.1),
    (26.5, 51.8, 0.1), (27.2, 51.65, 0.1), (27.7, 51.48, 0.1), (28.2, 51.57, 0.1), (28.7, 51.43, 0.1),
    (29.2, 51.43, 0.1), (29.7, 51.48, 0.1), (30.2, 51.48, 0.15), (30.55, 51.28, 0.15), (30.62, 51.6, 0.1),
    (30.8, 51.95, 0.1), (31.2, 52.08, 0.1), (31.8, 52.1, 0.1),
]
# One line: the hop from the Curonian Spit across Lithuania and Latvia to the Gulf of Finland
# is quiet.
FRONT = KALININGRAD_FRONT + BELARUS_FRONT

# Poland, Lithuania, Latvia, Estonia, Ukraine and the open sea: one outline round Belarus and
# Russia, with Kaliningrad and its coastal waters (out to 19.45 E) a hole in it, joined to the
# northern edge by a slit.
BLUE = (
    [(15.0, 49.0), (32.5, 49.0), (32.5, 52.1)]
    + [(lon, lat) for lon, lat, _ in reversed(BELARUS_FRONT)]
    + [(28.0, 61.0), (19.45, 61.0), (19.45, 55.15)]
    + [(lon, lat) for lon, lat, _ in reversed(KALININGRAD_FRONT)]
    + [(19.45, 54.62), (19.45, 55.15), (19.45, 61.0), (15.0, 61.0)]
)


# ---------------------------------------------------------------------------------------------
# Places

TOWNS = [
    # Poland: the north-east
    ("Warsaw", 21.01, 52.23, 2, 4000, 0.0, True),
    ("Elblag", 19.40, 54.16, 2, 1500, 0.0, False),
    ("Olsztyn", 20.48, 53.78, 2, 1800, 0.0, True),
    ("Bialystok", 23.16, 53.13, 2, 2600, 0.0, True),
    ("Elk", 22.36, 53.83, 1, 1100, 0.0, True),
    ("Gizycko", 21.76, 54.04, 1, 900, 0.0, True),
    ("Suwalki", 22.93, 54.10, 1, 1300, 0.1, True),
    ("Augustow", 22.98, 53.84, 1, 1000, 0.05, True),
    ("Lomza", 22.07, 53.18, 1, 1300, 0.0, True),
    ("Siedlce", 22.29, 52.17, 1, 1300, 0.0, False),
    ("Ostroleka", 21.57, 53.09, 1, 1100, 0.0, False),
    ("Ciechanow", 20.62, 52.88, 1, 1000, 0.0, False),
    ("Grajewo", 22.45, 53.65, 0, 800, 0.0, False),
    ("Bartoszyce", 20.81, 54.25, 0, 800, 0.1, False),
    ("Ketrzyn", 21.38, 54.08, 1, 900, 0.0, False),
    ("Mragowo", 21.31, 53.87, 0, 800, 0.0, False),
    ("Olecko", 22.50, 54.03, 0, 800, 0.2, False),
    ("Szczytno", 20.99, 53.56, 0, 800, 0.0, False),
    ("Pisz", 21.81, 53.63, 0, 700, 0.0, False),
    ("Sokolka", 23.50, 53.41, 0, 800, 0.05, False),
    ("Hajnowka", 23.58, 52.74, 0, 700, 0.0, False),
    ("Bielsk Podlaski", 23.19, 52.77, 0, 800, 0.0, False),
    ("Siemiatycze", 22.88, 52.43, 0, 600, 0.0, False),
    ("Mlawa", 20.38, 53.11, 0, 800, 0.0, False),
    ("Ostroda", 19.97, 53.70, 0, 800, 0.0, False),
    ("Ilawa", 19.57, 53.60, 0, 800, 0.0, False),
    ("Braniewo", 19.83, 54.38, 0, 700, 0.1, False),
    ("Lidzbark Warminski", 20.58, 54.13, 0, 700, 0.0, False),
    ("Zambrow", 22.25, 52.98, 0, 700, 0.0, False),
    ("Minsk Mazowiecki", 21.56, 52.18, 1, 900, 0.0, False),
    ("Biala Podlaska", 23.12, 52.03, 1, 1000, 0.0, False),
    ("Pultusk", 21.08, 52.70, 0, 700, 0.0, False),
    ("Wyszkow", 21.47, 52.59, 0, 700, 0.0, False),
    # Poland: Pomerania and the lower Vistula
    ("Gdansk", 18.65, 54.35, 2, 2600, 0.0, False),
    ("Gdynia", 18.53, 54.50, 1, 1800, 0.0, False),
    ("Malbork", 19.03, 54.04, 1, 900, 0.0, False),
    ("Tczew", 18.78, 54.09, 0, 800, 0.0, False),
    ("Kwidzyn", 18.93, 53.73, 0, 800, 0.0, False),
    ("Grudziadz", 18.75, 53.48, 1, 1100, 0.0, False),
    ("Torun", 18.60, 53.01, 2, 1700, 0.0, False),
    ("Bydgoszcz", 18.00, 53.12, 2, 2000, 0.0, False),
    ("Inowroclaw", 18.26, 52.80, 1, 1000, 0.0, False),
    ("Wloclawek", 19.07, 52.65, 1, 1300, 0.0, False),
    ("Plock", 19.70, 52.55, 1, 1500, 0.0, False),
    ("Slupsk", 17.03, 54.46, 1, 1300, 0.0, False),
    ("Lebork", 17.75, 54.54, 0, 800, 0.0, False),
    ("Koszalin", 16.18, 54.19, 1, 1400, 0.0, False),
    ("Chojnice", 17.56, 53.70, 0, 900, 0.0, False),
    ("Szczecinek", 16.70, 53.71, 0, 800, 0.0, False),
    ("Pila", 16.74, 53.15, 1, 1100, 0.0, False),
    # Poland: Greater Poland, Silesia and the south
    ("Poznan", 16.93, 52.41, 2, 2800, 0.0, False),
    ("Gniezno", 17.60, 52.53, 1, 1100, 0.0, False),
    ("Konin", 18.25, 52.22, 1, 1100, 0.0, False),
    ("Kalisz", 18.09, 51.76, 1, 1300, 0.0, False),
    ("Ostrow Wielkopolski", 17.81, 51.65, 0, 900, 0.0, False),
    ("Leszno", 16.57, 51.84, 0, 900, 0.0, False),
    ("Glogow", 16.08, 51.66, 0, 900, 0.0, False),
    ("Legnica", 16.16, 51.21, 1, 1200, 0.0, False),
    ("Wroclaw", 17.04, 51.11, 2, 3000, 0.0, False),
    ("Walbrzych", 16.28, 50.77, 1, 1200, 0.0, False),
    ("Opole", 17.93, 50.67, 1, 1500, 0.0, False),
    ("Nysa", 17.33, 50.47, 0, 800, 0.0, False),
    ("Gliwice", 18.67, 50.29, 1, 1500, 0.0, False),
    ("Katowice", 19.02, 50.26, 2, 2800, 0.0, False),
    ("Czestochowa", 19.12, 50.81, 2, 1800, 0.0, False),
    ("Krakow", 19.94, 50.06, 2, 3000, 0.0, False),
    ("Tarnow", 20.99, 50.01, 1, 1300, 0.0, False),
    ("Kielce", 20.63, 50.87, 2, 1800, 0.0, False),
    ("Ostrowiec", 21.39, 50.93, 0, 900, 0.0, False),
    ("Skarzysko", 20.89, 51.12, 0, 800, 0.0, False),
    ("Sieradz", 18.73, 51.60, 0, 800, 0.0, False),
    ("Lodz", 19.46, 51.76, 2, 3000, 0.0, False),
    ("Kutno", 19.36, 52.23, 0, 900, 0.0, False),
    ("Piotrkow", 19.70, 51.40, 1, 1100, 0.0, False),
    ("Tomaszow Mazowiecki", 20.02, 51.53, 0, 900, 0.0, False),
    ("Radom", 21.15, 51.40, 2, 1700, 0.0, False),
    ("Pulawy", 21.97, 51.42, 1, 900, 0.0, False),
    ("Deblin", 21.85, 51.56, 0, 700, 0.0, False),
    ("Lublin", 22.57, 51.25, 2, 2200, 0.0, False),
    ("Chelm", 23.47, 51.14, 1, 1000, 0.0, False),
    ("Zamosc", 23.25, 50.72, 1, 1000, 0.0, False),
    ("Sandomierz", 21.75, 50.68, 0, 700, 0.0, False),
    ("Stalowa Wola", 22.05, 50.58, 1, 1000, 0.0, False),
    ("Mielec", 21.42, 50.29, 0, 900, 0.0, False),
    ("Rzeszow", 22.00, 50.04, 2, 1600, 0.0, False),
    # Lithuania
    ("Vilnius", 25.28, 54.69, 2, 3000, 0.02, True),
    ("Kaunas", 23.90, 54.90, 2, 2600, 0.0, True),
    ("Klaipeda", 21.15, 55.71, 2, 1800, 0.0, True),
    ("Siauliai", 23.32, 55.93, 2, 1700, 0.0, True),
    ("Panevezys", 24.36, 55.73, 2, 1600, 0.0, True),
    ("Alytus", 24.05, 54.40, 1, 1300, 0.0, True),
    ("Marijampole", 23.35, 54.56, 1, 1200, 0.0, True),
    ("Kalvarija", 23.22, 54.41, 0, 500, 0.2, False),
    ("Vilkaviskis", 23.03, 54.65, 0, 700, 0.1, False),
    ("Kybartai", 22.75, 54.64, 0, 600, 0.3, False),
    ("Jurbarkas", 22.77, 55.08, 0, 700, 0.2, False),
    ("Taurage", 22.29, 55.25, 1, 900, 0.1, False),
    ("Silute", 21.48, 55.35, 0, 700, 0.1, False),
    ("Jonava", 24.28, 55.08, 1, 900, 0.0, False),
    ("Kedainiai", 23.97, 55.29, 1, 900, 0.0, False),
    ("Ukmerge", 24.75, 55.25, 1, 900, 0.0, False),
    ("Utena", 25.60, 55.50, 1, 900, 0.0, False),
    ("Visaginas", 26.43, 55.60, 1, 800, 0.0, False),
    ("Ignalina", 26.17, 55.34, 0, 500, 0.0, False),
    ("Svencionys", 26.16, 55.13, 0, 600, 0.05, False),
    ("Salcininkai", 25.38, 54.31, 0, 600, 0.2, False),
    ("Varena", 24.57, 54.22, 0, 700, 0.1, False),
    ("Elektrenai", 24.67, 54.79, 0, 700, 0.0, False),
    ("Trakai", 24.93, 54.64, 0, 600, 0.0, False),
    ("Raseiniai", 23.12, 55.37, 0, 700, 0.0, False),
    ("Telsiai", 22.25, 55.98, 0, 800, 0.0, False),
    ("Palanga", 21.07, 55.92, 0, 700, 0.0, False),
    ("Rokiskis", 25.58, 55.96, 0, 600, 0.0, False),
    ("Mazeikiai", 22.34, 56.31, 1, 900, 0.0, False),
    ("Birzai", 24.75, 56.20, 0, 600, 0.0, False),
    # Taken in the incursion
    ("Druskininkai", 23.97, 54.02, 0, 800, 0.4, False),
    ("Lazdijai", 23.52, 54.23, 0, 600, 0.6, True),
    ("Sejny", 23.35, 54.11, 0, 700, 0.6, True),
    ("Vistytis", 22.72, 54.45, 0, 400, 0.7, False),
    ("Goldap", 22.31, 54.31, 0, 800, 0.6, True),
    # Latvia
    ("Daugavpils", 26.53, 55.87, 2, 1800, 0.0, True),
    ("Jekabpils", 25.86, 56.49, 1, 900, 0.0, False),
    ("Bauska", 24.19, 56.41, 0, 600, 0.0, False),
    ("Jelgava", 23.72, 56.65, 1, 1300, 0.0, False),
    ("Riga", 24.11, 56.95, 2, 3000, 0.0, False),
    ("Jurmala", 23.77, 56.97, 1, 1000, 0.0, False),
    ("Kraslava", 27.17, 55.90, 0, 600, 0.0, False),
    ("Liepaja", 21.01, 56.51, 1, 1300, 0.0, False),
    ("Ventspils", 21.57, 57.39, 1, 1100, 0.0, False),
    ("Saldus", 22.49, 56.66, 0, 600, 0.0, False),
    ("Kuldiga", 21.97, 56.97, 0, 600, 0.0, False),
    ("Tukums", 23.16, 56.97, 0, 700, 0.0, False),
    ("Talsi", 22.59, 57.25, 0, 600, 0.0, False),
    ("Dobele", 23.28, 56.63, 0, 600, 0.0, False),
    ("Ogre", 24.60, 56.82, 0, 700, 0.0, False),
    ("Aizkraukle", 25.25, 56.60, 0, 600, 0.0, False),
    ("Sigulda", 24.86, 57.15, 0, 600, 0.0, False),
    ("Cesis", 25.27, 57.31, 0, 700, 0.0, False),
    ("Valmiera", 25.43, 57.54, 1, 900, 0.0, False),
    ("Limbazi", 24.71, 57.51, 0, 500, 0.0, False),
    ("Smiltene", 25.90, 57.42, 0, 500, 0.0, False),
    ("Madona", 26.22, 56.85, 0, 600, 0.0, False),
    ("Gulbene", 26.75, 57.18, 0, 600, 0.0, False),
    ("Aluksne", 27.05, 57.42, 0, 600, 0.05, False),
    ("Balvi", 27.27, 57.13, 0, 600, 0.05, False),
    ("Rezekne", 27.33, 56.51, 1, 1000, 0.05, False),
    ("Ludza", 27.72, 56.55, 0, 600, 0.1, False),
    ("Preili", 26.73, 56.29, 0, 500, 0.0, False),
    ("Livani", 26.18, 56.35, 0, 600, 0.0, False),
    # Estonia
    ("Tartu", 26.72, 58.38, 2, 1600, 0.0, False),
    ("Parnu", 24.50, 58.39, 1, 1200, 0.0, False),
    ("Viljandi", 25.59, 58.36, 1, 900, 0.0, False),
    ("Voru", 27.00, 57.83, 0, 800, 0.0, False),
    ("Polva", 27.07, 58.06, 0, 500, 0.0, False),
    ("Valga", 26.05, 57.78, 0, 800, 0.0, False),
    ("Paide", 25.56, 58.89, 0, 600, 0.0, False),
    ("Jogeva", 26.39, 58.75, 0, 500, 0.0, False),
    ("Haapsalu", 23.54, 58.94, 0, 700, 0.0, False),
    ("Kuressaare", 22.48, 58.25, 0, 800, 0.0, False),
    # Sweden
    ("Visby", 18.29, 57.64, 0, 800, 0.0, False),
    ("Kalmar", 16.36, 56.66, 1, 1000, 0.0, False),
    ("Oskarshamn", 16.45, 57.26, 0, 700, 0.0, False),
    ("Vastervik", 16.64, 57.76, 0, 700, 0.0, False),
    ("Norrkoping", 16.18, 58.59, 1, 1500, 0.0, False),
    ("Nykoping", 17.01, 58.75, 1, 900, 0.0, False),
    # Ukraine
    ("Kyiv", 30.52, 50.45, 2, 4000, 0.0, False),
    ("Brovary", 30.79, 50.51, 1, 1000, 0.0, False),
    ("Chernihiv", 31.29, 51.50, 2, 1800, 0.0, False),
    ("Zhytomyr", 28.66, 50.25, 2, 1800, 0.0, False),
    ("Berdychiv", 28.58, 49.90, 0, 800, 0.0, False),
    ("Korosten", 28.64, 50.95, 1, 900, 0.0, False),
    ("Ovruch", 28.80, 51.32, 0, 600, 0.0, False),
    ("Malyn", 29.24, 50.77, 0, 600, 0.0, False),
    ("Zviahel", 27.62, 50.59, 0, 800, 0.0, False),
    ("Shepetivka", 27.06, 50.18, 0, 700, 0.0, False),
    ("Rivne", 26.25, 50.62, 2, 1800, 0.0, False),
    ("Sarny", 26.60, 51.34, 0, 700, 0.0, False),
    ("Varash", 25.85, 51.35, 0, 700, 0.0, False),
    ("Dubno", 25.73, 50.42, 0, 700, 0.0, False),
    ("Lutsk", 25.34, 50.75, 2, 1700, 0.0, False),
    ("Kovel", 24.72, 51.21, 1, 1100, 0.0, False),
    ("Volodymyr", 24.32, 50.85, 0, 800, 0.0, False),
    ("Sheptytskyi", 24.23, 50.39, 0, 900, 0.0, False),
    ("Brody", 25.15, 50.08, 0, 600, 0.0, False),
    ("Lviv", 24.03, 49.84, 2, 2600, 0.0, False),
    # Kaliningrad
    ("Kaliningrad", 20.51, 54.71, 2, 2800, 0.0, True),
    ("Baltiysk", 19.92, 54.65, 1, 900, 0.0, True),
    ("Sovetsk", 21.87, 55.07, 1, 1100, 0.1, True),
    ("Chernyakhovsk", 21.80, 54.63, 1, 1100, 0.0, True),
    ("Gusev", 22.20, 54.59, 1, 900, 0.05, True),
    ("Nesterov", 22.57, 54.63, 0, 600, 0.3, False),
    ("Zelenogradsk", 20.48, 54.95, 0, 700, 0.0, False),
    ("Svetly", 20.15, 54.67, 0, 700, 0.0, False),
    ("Gvardeysk", 21.08, 54.65, 0, 700, 0.0, False),
    ("Bagrationovsk", 20.64, 54.39, 0, 600, 0.15, False),
    ("Pravdinsk", 21.01, 54.44, 0, 500, 0.0, False),
    ("Polessk", 21.10, 54.86, 0, 600, 0.0, False),
    ("Neman", 22.03, 55.04, 0, 600, 0.1, False),
    ("Ozyorsk", 22.04, 54.41, 0, 500, 0.2, False),
    ("Krasnoznamensk", 22.49, 54.95, 0, 500, 0.1, False),
    ("Pionersky", 20.23, 54.95, 0, 600, 0.0, False),
    ("Mamonovo", 19.94, 54.46, 0, 600, 0.15, False),
    # Belarus: the west
    ("Minsk", 27.56, 53.90, 2, 4500, 0.0, True),
    ("Grodno", 23.83, 53.68, 2, 2400, 0.0, True),
    ("Lida", 25.30, 53.89, 1, 1400, 0.0, True),
    ("Shchuchyn", 24.74, 53.60, 0, 800, 0.0, True),
    ("Vawkavysk", 24.47, 53.15, 1, 1000, 0.0, True),
    ("Slonim", 25.32, 53.09, 1, 1000, 0.0, False),
    ("Baranovichi", 26.01, 53.13, 2, 1800, 0.0, True),
    ("Brest", 23.70, 52.10, 2, 2400, 0.0, True),
    ("Maladzyechna", 26.85, 54.31, 1, 1300, 0.0, True),
    ("Astravets", 25.95, 54.61, 0, 700, 0.0, False),
    ("Smarhon", 26.40, 54.48, 1, 900, 0.0, False),
    ("Ashmyany", 25.94, 54.42, 0, 600, 0.0, False),
    ("Navahrudak", 25.83, 53.60, 1, 900, 0.0, False),
    ("Masty", 24.54, 53.41, 0, 700, 0.0, False),
    ("Pastavy", 26.83, 55.12, 0, 700, 0.0, False),
    ("Hlybokaye", 27.69, 55.14, 0, 600, 0.0, False),
    ("Braslaw", 27.04, 55.64, 0, 500, 0.0, False),
    ("Pruzhany", 24.46, 52.56, 0, 700, 0.0, False),
    ("Kobryn", 24.36, 52.21, 1, 1000, 0.0, False),
    ("Biaroza", 24.98, 52.53, 0, 700, 0.0, False),
    ("Ivatsevichy", 25.34, 52.71, 0, 700, 0.0, False),
    ("Stowbtsy", 26.74, 53.48, 0, 600, 0.0, False),
    ("Dzyarzhynsk", 27.19, 53.68, 0, 700, 0.0, False),
    ("Valozhyn", 26.53, 54.09, 0, 600, 0.0, False),
    ("Vileyka", 26.92, 54.49, 0, 700, 0.0, False),
    # Belarus: the east and the south
    ("Vitebsk", 30.20, 55.19, 2, 2200, 0.0, True),
    ("Polotsk", 28.80, 55.49, 1, 1300, 0.0, False),
    ("Navapolatsk", 28.60, 55.53, 1, 1100, 0.0, False),
    ("Verkhnyadzvinsk", 27.94, 55.78, 0, 500, 0.05, False),
    ("Lepel", 28.69, 54.88, 0, 600, 0.0, False),
    ("Novolukoml", 29.15, 54.66, 0, 600, 0.0, False),
    ("Orsha", 30.42, 54.51, 1, 1400, 0.0, True),
    ("Horki", 30.98, 54.28, 0, 700, 0.0, False),
    ("Shklow", 30.29, 54.21, 0, 600, 0.0, False),
    ("Mogilev", 30.33, 53.90, 2, 2400, 0.0, True),
    ("Bykhaw", 30.25, 53.52, 0, 600, 0.0, False),
    ("Barysaw", 28.50, 54.23, 1, 1500, 0.0, False),
    ("Zhodzina", 28.33, 54.10, 0, 900, 0.0, False),
    ("Maryina Horka", 28.15, 53.51, 0, 700, 0.0, False),
    ("Asipovichy", 28.64, 53.30, 0, 700, 0.0, False),
    ("Babruysk", 29.22, 53.14, 2, 1800, 0.0, True),
    ("Rahachow", 30.05, 53.10, 0, 700, 0.0, False),
    ("Zhlobin", 30.03, 52.89, 1, 1000, 0.0, False),
    ("Svetlahorsk", 29.73, 52.63, 1, 900, 0.0, False),
    ("Slutsk", 27.56, 53.02, 1, 1000, 0.0, False),
    ("Salihorsk", 27.54, 52.79, 1, 1200, 0.0, False),
    ("Gomel", 31.00, 52.43, 2, 2600, 0.0, True),
    ("Rechytsa", 30.39, 52.36, 1, 900, 0.0, False),
    ("Mazyr", 29.25, 52.05, 1, 1300, 0.0, False),
    ("Kalinkavichy", 29.33, 52.13, 0, 800, 0.0, False),
    ("Khoiniki", 29.96, 51.89, 0, 500, 0.0, False),
    ("Pinsk", 26.10, 52.11, 1, 1500, 0.0, False),
    ("Luninets", 26.80, 52.25, 0, 700, 0.0, False),
    ("Stolin", 26.85, 51.89, 0, 500, 0.0, False),
    # Russia: the Pskov region
    ("Pskov", 28.33, 57.82, 2, 1800, 0.0, True),
    ("Pechory", 27.61, 57.81, 0, 600, 0.15, False),
    ("Gdov", 27.76, 58.74, 0, 500, 0.05, False),
    ("Ostrov", 28.35, 57.35, 0, 800, 0.0, False),
    ("Pytalovo", 27.92, 57.07, 0, 500, 0.1, False),
    ("Opochka", 28.65, 56.71, 0, 600, 0.0, False),
    ("Sebezh", 28.49, 56.29, 0, 500, 0.05, False),
    ("Pustoshka", 29.37, 56.34, 0, 400, 0.0, False),
    ("Nevel", 29.92, 56.02, 0, 600, 0.0, False),
    ("Velikiye Luki", 30.53, 56.34, 2, 1500, 0.0, False),
    ("Novorzhev", 29.33, 57.03, 0, 400, 0.0, False),
    ("Porkhov", 29.56, 57.77, 0, 600, 0.0, False),
    ("Dno", 29.97, 57.83, 0, 600, 0.0, False),
    ("Soltsy", 30.32, 58.12, 0, 500, 0.0, False),
    ("Kholm", 31.18, 57.15, 0, 400, 0.0, False),
    ("Velizh", 31.20, 55.60, 0, 400, 0.0, False),
]

AIRBASES = [
    ("Szymany", 20.94, 53.48, True),
    ("Bialystok", 23.17, 53.10, True),
    ("Minsk Mazowiecki", 21.66, 52.20, True),
    ("Modlin", 20.65, 52.45, True),
    ("Biala Podlaska", 23.13, 52.00, True),
    ("Deblin", 21.89, 51.55, True),
    ("Lask", 19.18, 51.55, True),
    ("Krzesiny", 16.97, 52.33, True),
    ("Malbork", 19.13, 54.03, True),
    ("Rzeszow", 22.02, 50.11, True),
    ("Siauliai", 23.40, 55.89, True),
    ("Kaunas", 24.08, 54.96, True),
    ("Vilnius", 25.29, 54.63, True),
    ("Palanga", 21.10, 55.97, True),
    ("Daugavpils", 26.66, 55.94, True),
    ("Lielvarde", 24.85, 56.77, True),
    ("Chkalovsk", 20.40, 54.77, False),
    ("Donskoye", 19.96, 54.94, False),
    ("Chernyakhovsk", 21.79, 54.60, False),
    ("Lida", 25.32, 53.88, False),
    ("Grodno", 24.05, 53.60, False),
    ("Shchuchyn", 24.75, 53.62, False),
    ("Baranovichi", 26.05, 53.10, False),
    ("Machulishchy", 27.58, 53.77, False),
    ("Brest", 23.90, 52.11, False),
    ("Babruysk", 29.21, 53.10, False),
    ("Balbasovo", 30.30, 54.44, False),
    ("Zyabrovka", 31.16, 52.30, False),
    ("Pskov", 28.39, 57.78, False),
    ("Ostrov", 28.33, 57.30, False),
]

# Nuclear power plants: the Belarusian plant at Astravets (VVER-1200), Ignalina (RBMK), the Rivne
# plant at Varash (VVER).
NPPS = [
    ("Astravets NPP", 26.09, 54.76, "novovoronezh"),
    ("Ignalina NPP", 26.55, 55.54, "kursk"),
    ("Rivne NPP", 25.89, 51.33, "south"),
]

LAUNCH_SITES = [
    ("Chernyakhovsk", 21.95, 54.7),
    ("Lida", 25.1, 53.75),
    ("Baranovichi", 25.8, 53.25),
    ("Mazyr", 29.0, 52.25),
    ("Pskov", 28.6, 57.6),
]

SITES = [
    ("hq", 20.62, 54.64, "Kaliningrad"), ("hq", 23.98, 53.58, "Grodno"), ("hq", 22.25, 54.53, "Gusev"),
    ("hq", 25.45, 53.95, "Lida"), ("hq", 27.45, 53.97, "Minsk"), ("hq", 30.22, 53.85, "Mogilev"),
    ("hq", 28.45, 57.9, "Pskov"), ("hq", 30.3, 55.25, "Vitebsk"), ("hq", 29.1, 53.2, "Babruysk"),
    ("depot", 21.9, 54.62, "Chernyakhovsk"), ("depot", 24.4, 53.2, "Vawkavysk"), ("depot", 25.2, 53.15, "Slonim"),
    ("depot", 21.0, 54.6, "Gvardeysk"), ("depot", 23.9, 52.2, "Brest"), ("depot", 24.6, 53.45, "Masty"),
    ("depot", 28.4, 54.2, "Barysaw"), ("depot", 30.5, 54.45, "Orsha"), ("depot", 29.4, 52.15, "Mazyr"),
    ("depot", 26.2, 52.15, "Pinsk"), ("depot", 30.9, 52.5, "Gomel"), ("depot", 28.45, 57.42, "Ostrov"),
    ("depot", 28.7, 55.58, "Polotsk"), ("depot", 27.6, 52.88, "Salihorsk"),
    ("tankfarm", 20.4, 54.68, "Kaliningrad"), ("tankfarm", 20.05, 54.73, "Baltiysk"),
    ("tankfarm", 26.1, 53.15, "Baranovichi"), ("tankfarm", 23.72, 53.75, "Grodno"),
    ("tankfarm", 28.5, 55.57, "Navapolatsk"), ("tankfarm", 29.4, 52.0, "Mazyr"), ("tankfarm", 27.4, 53.82, "Minsk"),
    ("armor", 22.35, 54.24, "Goldap"), ("armor", 22.86, 54.47, "Vistytis"), ("armor", 23.3, 54.13, "Sejny"),
    ("armor", 23.55, 54.2, "Lazdijai"), ("armor", 24.0, 54.1, "Druskininkai"), ("armor", 22.6, 54.58, "Nesterov"),
    ("armor", 24.85, 54.0, "Varena"), ("armor", 27.8, 57.85, "Pechory"), ("armor", 28.2, 57.2, "Ostrov"),
    ("armor", 28.6, 56.3, "Sebezh"), ("armor", 28.15, 55.75, "Verkhnyadzvinsk"), ("armor", 26.85, 52.0, "Stolin"),
    ("armor", 29.95, 51.8, "Khoiniki"),
    ("ss", 21.7, 54.55, "Chernyakhovsk"), ("ss", 20.05, 54.78, "Baltiysk"), ("ss", 26.0, 53.25, "Baranovichi"),
    ("ss", 28.7, 53.4, "Asipovichy"), ("ss", 28.5, 57.6, "Pskov"),
    ("oth", 20.23, 54.93, "Pionersky"),
    ("bridge", 21.87, 55.09, "Sovetsk"), ("bridge", 23.83, 53.68, "Grodno"), ("bridge", 20.5, 54.71, "Kaliningrad"),
    ("bridge", 25.32, 53.65, "Lida"), ("bridge", 30.33, 53.9, "Mogilev"), ("bridge", 28.5, 54.23, "Barysaw"),
    ("bridge", 26.1, 52.11, "Pinsk"), ("bridge", 28.8, 55.49, "Polotsk"),
    ("msam", 20.3, 54.85, "Kaliningrad"), ("msam", 21.5, 54.5, "Chernyakhovsk"), ("msam", 22.55, 54.25, "Goldap"),
    ("msam", 23.4, 54.03, "Sejny"), ("msam", 23.75, 53.55, "Grodno"), ("msam", 25.2, 53.75, "Lida"),
    ("msam", 23.75, 52.25, "Brest"), ("msam", 27.4, 54.08, "Minsk"), ("msam", 30.1, 53.98, "Mogilev"),
    ("msam", 28.5, 57.68, "Pskov"), ("msam", 29.15, 52.25, "Mazyr"), ("msam", 30.05, 55.1, "Vitebsk"),
    ("pow", 21.3, 54.7, "Gvardeysk"), ("pow", 25.6, 53.5, "Navahrudak"), ("pow", 27.95, 53.15, "Slutsk"),
]

# Patrol boats: (lon, lat), off Baltiysk and in the lagoons.
BOATS = [(19.75, 54.75), (19.85, 55.05), (20.9, 55.12), (19.9, 54.55), (19.55, 55.0)]

FORESTS = [
    # Poland
    (23.2, 53.85, 16, 0.75), (23.85, 52.72, 16, 0.8), (21.7, 53.55, 20, 0.7), (20.6, 53.5, 16, 0.6),
    (23.4, 53.3, 13, 0.65), (21.4, 53.3, 22, 0.6), (20.8, 53.85, 16, 0.5),
    (17.8, 53.7, 35, 0.75), (16.2, 52.75, 30, 0.7), (20.5, 52.33, 10, 0.6), (21.5, 51.55, 15, 0.6),
    (15.9, 51.5, 30, 0.65), (20.9, 50.95, 25, 0.55), (22.9, 50.4, 25, 0.65), (22.2, 50.45, 20, 0.55),
    (16.7, 54.0, 30, 0.55), (17.9, 54.2, 25, 0.5), (17.9, 50.9, 25, 0.5), (18.9, 50.5, 20, 0.45),
    (19.3, 51.2, 20, 0.4), (22.0, 51.9, 20, 0.45),
    # The Rominta heath on the Kaliningrad border, Kaliningrad's north
    (22.4, 54.35, 11, 0.7), (21.6, 54.95, 13, 0.5), (21.0, 55.4, 5, 0.6),
    # Lithuania
    (24.3, 54.1, 22, 0.75), (25.0, 54.4, 13, 0.6), (25.6, 55.2, 16, 0.6), (24.5, 55.6, 16, 0.45),
    (22.6, 55.5, 16, 0.5),
    # Belarus
    (26.3, 53.85, 22, 0.7), (25.5, 52.5, 27, 0.6), (26.8, 53.2, 22, 0.5), (24.4, 53.9, 16, 0.55),
    (27.0, 52.0, 50, 0.7), (28.5, 52.2, 45, 0.7), (29.5, 51.8, 40, 0.65), (25.8, 52.2, 35, 0.6),
    (28.0, 54.6, 35, 0.65), (29.0, 54.9, 30, 0.6), (29.8, 53.5, 35, 0.6), (30.6, 52.9, 30, 0.55),
    (30.0, 55.5, 30, 0.55), (28.5, 55.5, 30, 0.55), (27.5, 55.0, 25, 0.55),
    # Ukraine: Polissia and the Chornobyl zone
    (25.5, 51.4, 40, 0.7), (26.8, 51.3, 45, 0.75), (28.0, 51.0, 45, 0.7), (29.3, 51.0, 40, 0.7),
    (30.0, 51.5, 35, 0.7), (24.5, 51.4, 30, 0.6), (28.8, 50.5, 30, 0.5),
    # Russia: the Pskov region
    (29.5, 57.0, 35, 0.6), (30.5, 56.8, 35, 0.65), (29.0, 58.0, 30, 0.6), (30.5, 57.7, 30, 0.6),
    # Latvia
    (25.0, 56.2, 22, 0.5), (26.5, 56.3, 22, 0.55), (22.5, 57.2, 35, 0.6), (21.7, 56.8, 25, 0.55),
    (25.5, 57.3, 30, 0.55), (26.5, 57.6, 25, 0.6), (27.3, 56.9, 25, 0.55),
    # Estonia
    (25.0, 58.4, 25, 0.55), (26.8, 57.9, 20, 0.5), (24.0, 58.7, 20, 0.5), (26.0, 58.8, 25, 0.55),
    # Sweden and Gotland
    (16.0, 57.3, 35, 0.7), (16.2, 58.2, 30, 0.65), (15.9, 56.6, 25, 0.6), (18.5, 57.4, 15, 0.45),
]


# ---------------------------------------------------------------------------------------------
# Palette


def palette(root):
    """Central Europe's palettes, the ground ramp a touch lusher."""
    src = open(os.path.join(root, "assets", "palettes", "tod_central_europe.ron")).read()
    colour = re.compile(r"\((\d+), (\d+), (\d+)\)")
    starts = [src.index(k) for k in ("day:", "dusk:", "night:")] + [len(src)]
    blocks = [src[starts[k]:starts[k + 1]] for k in range(3)]

    def fix(block):
        cols = [tuple(int(v) for v in c) for c in colour.findall(block)]
        out = list(cols)
        for i in range(0x70, 0x80):
            r, g, b = cols[i]
            out[i] = (round(r * 0.95), g, b)
        it = iter(out)
        return colour.sub(lambda m: "(%d, %d, %d)" % next(it), block)

    text = src[:starts[0]] + "".join(fix(b) for b in blocks)
    open(os.path.join(root, "assets", "palettes", "tod_suwalki.ron"), "w").write(text)
