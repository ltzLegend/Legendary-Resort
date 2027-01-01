// Stable fixture order. Values here are visibility distances, priorities and phase offsets only.
const TABLE:core::ops::Range<usize>=0..16;
const VIP:core::ops::Range<usize>=16..22;
const SLOT:core::ops::Range<usize>=22..42;
const SALON:core::ops::Range<usize>=42..48;
const CASH:core::ops::Range<usize>=48..51;
const DESK:core::ops::Range<usize>=51..53;
const AISLE:core::ops::Range<usize>=53..63;
const LOBBY:core::ops::Range<usize>=63..71;
const GALLERY:core::ops::Range<usize>=71..79;
const BAY:core::ops::Range<usize>=79..87;
const SPA:core::ops::Range<usize>=87..99;
const GYM:core::ops::Range<usize>=99..109;
const UPLINK:core::ops::Range<usize>=109..123;
const TV:core::ops::Range<usize>=123..132;
const TOWER:core::ops::Range<usize>=132..152;
const GROUNDS:core::ops::Range<usize>=152..171;
const GARDEN:core::ops::Range<usize>=171..177;
const STREET:core::ops::Range<usize>=302..314;
const FOYER:core::ops::Range<usize>=314..322;
const HALL:core::ops::Range<usize>=322..334;   // the grand entrance between the drive and the lobby
// Resort-Rooms-55: the new pendants of the lobby, spa and gym, the two dining bays, the upper lounge, the suite on the wing's top floor, the terraces.
const SUN:core::ops::Range<usize>=334..338;
const THERMAL:core::ops::Range<usize>=338..341;
const PULSE:core::ops::Range<usize>=341..344;
const DINE:core::ops::Range<usize>=344..346;
const SKY:core::ops::Range<usize>=346..347;
const SUITE:core::ops::Range<usize>=347..358;
const DECK:core::ops::Range<usize>=358..360;
// The upper lounge, the swim-up bar under its roof (and a coloured one over the DJ), the penthouse's balcony, the lift doors in the lobby.
const LOUNGE:core::ops::Range<usize>=360..366;
const SWIMBAR:core::ops::Range<usize>=366..370;
const LOGGIA:core::ops::Range<usize>=370..372;
const LIFTS:core::ops::Range<usize>=372..374;
// Under the roofs of the five round bars on the pool deck, and before the three doors of the beach club.
const BARS:core::ops::Range<usize>=374..382;
// The penthouse: under the shades over the pool table, over the bar, at the fire, over the shower; its terrace: the spa and four lanterns.
const PENT:core::ops::Range<usize>=382..390;
const TERRACE:core::ops::Range<usize>=390..395;
// The street side: both gate signs, the planters at the casino's foot, the palm garden, the west platform, the east verge, the valet canopy.
const ARRIVAL:core::ops::Range<usize>=395..435;
// The pool side of the casino: before its seven windows, at the posts of the deck, under the wing's balconies.
const FRONT:core::ops::Range<usize>=435..474;
// The rattan lamps of the five round bars under thatch.
const TIKI:core::ops::Range<usize>=474..494;
// The penthouse bath: over the washstand between its two mirrors, and in the middle of the room, so that he sees himself after dark too (27 Dec 2026).
const BATH:core::ops::Range<usize>=494..496;
// Warm light over the lawns between the bars, along the promenade's garden and before the bridge to the lanes: at night they were black (27 Dec 2026).
const LAWN:core::ops::Range<usize>=496..507;
const COUNT:usize=507;
static IDS:[&[u8];COUNT]=[b"Table-01",
b"Table-02",
b"Table-03",
b"Table-04",
b"Table-05",
b"Table-06",
b"Table-07",
b"Table-08",
b"Table-09",
b"Table-10",
b"Table-11",
b"Table-12",
b"Table-13",
b"Table-14",
b"Table-15",
b"Table-16",
b"Table-T01",
b"Table-T02",
b"Table-T03",
b"Table-T04",
b"Table-T05",
b"Table-T06",
b"Bank-01",
b"Bank-02",
b"Bank-03",
b"Bank-04",
b"Bank-05",
b"Bank-06",
b"Bank-07",
b"Bank-08",
b"Bank-09",
b"Bank-10",
b"Bank-11",
b"Bank-12",
b"Bank-13",
b"Bank-14",
b"Bank-15",
b"Bank-16",
b"Bank-17",
b"Bank-18",
b"Bank-19",
b"Bank-20",
b"Bank-21",
b"Bank-22",
b"Bank-23",
b"Bank-24",
b"Bank-25",
b"Bank-26",
b"Cashier-1",
b"Cashier-2",
b"Cashier-3",
b"Reception-1",
b"Reception-2",
b"Aisle-01",
b"Aisle-02",
b"Aisle-03",
b"Aisle-04",
b"Aisle-05",
b"Aisle-06",
b"Aisle-07",
b"Aisle-08",
b"Aisle-09",
b"Aisle-10",
b"Lobby-01",
b"Lobby-02",
b"Lobby-03",
b"Lobby-04",
b"Lobby-05",
b"Lobby-06",
b"Lobby-07",
b"Lobby-08",
b"Gallery-01",
b"Gallery-02",
b"Gallery-03",
b"Gallery-04",
b"Gallery-05",
b"Gallery-06",
b"Gallery-07",
b"Gallery-08",
b"Bay-01",
b"Bay-02",
b"Bay-03",
b"Bay-04",
b"Bay-05",
b"Bay-06",
b"Bay-07",
b"Bay-08",
b"Spa-01",
b"Spa-02",
b"Spa-03",
b"Spa-04",
b"Spa-05",
b"Spa-06",
b"Spa-07",
b"Spa-08",
b"Spa-09",
b"Spa-10",
b"Spa-11",
b"Spa-12",
b"Gym-01",
b"Gym-02",
b"Gym-03",
b"Gym-04",
b"Gym-05",
b"Gym-06",
b"Gym-07",
b"Gym-08",
b"Gym-09",
b"Gym-10",
b"Uplink-01",
b"Uplink-02",
b"Uplink-03",
b"Uplink-04",
b"Uplink-05",
b"Uplink-06",
b"Uplink-07",
b"Uplink-08",
b"Uplink-09",
b"Uplink-10",
b"Uplink-11",
b"Uplink-12",
b"Uplink-13",
b"Uplink-14",
b"Tv-01",
b"Tv-02",
b"Tv-03",
b"Tv-04",
b"Tv-05",
b"Tv-06",
b"Tv-07",
b"Tv-08",
b"Tv-09",
b"Tower-01",
b"Tower-02",
b"Tower-03",
b"Tower-04",
b"Tower-05",
b"Tower-06",
b"Tower-07",
b"Tower-08",
b"Tower-09",
b"Tower-10",
b"Tower-11",
b"Tower-12",
b"Tower-13",
b"Tower-14",
b"Tower-15",
b"Tower-16",
b"Tower-17",
b"Tower-18",
b"Tower-19",
b"Tower-20",
b"Grounds-01",
b"Grounds-02",
b"Grounds-03",
b"Grounds-04",
b"Grounds-05",
b"Grounds-06",
b"Grounds-07",
b"Grounds-08",
b"Grounds-09",
b"Grounds-10",
b"Grounds-11",
b"Grounds-12",
b"Grounds-13",
b"Grounds-14",
b"Grounds-15",
b"Grounds-16",
b"Grounds-17",
b"Grounds-18",
b"Grounds-19",
b"Garden-01",
b"Garden-02",
b"Garden-03",
b"Garden-04",
b"Garden-05",
b"Garden-06",
b"Bridge-01",
b"Bridge-02",
b"Bridge-03",
b"Bridge-04",
b"Bridge-05",
b"Bridge-06",
b"Bridge-07",
b"Bridge-08",
b"Bridge-09",
b"Bridge-10",
b"Bridge-11",
b"Bridge-12",
b"Bridge-13",
b"Bridge-14",
b"Bridge-15",
b"Bridge-16",
b"Bridge-17",
b"Bridge-18",
b"Bridge-19",
b"Bridge-20",
b"Bridge-21",
b"Bridge-22",
b"Bridge-23",
b"Bridge-24",
b"Bridge-25",
b"Bridge-26",
b"Bridge-27",
b"Bridge-28",
b"Bridge-29",
b"Bridge-30",
b"Bridge-31",
b"Bridge-32",
b"Bridge-33",
b"Bridge-34",
b"Bridge-35",
b"Bridge-36",
b"Bridge-37",
b"Bridge-38",
b"Bridge-39",
b"Bridge-40",
b"Bridge-41",
b"Bridge-42",
b"Bridge-43",
b"Bridge-44",
b"Bridge-45",
b"Bridge-46",
b"Bridge-47",
b"Bridge-48",
b"Bridge-49",
b"Bridge-50",
b"Bridge-51",
b"Bridge-52",
b"Bridge-53",
b"Bridge-54",
b"Bridge-55",
b"Bridge-56",
b"Bridge-57",
b"Bridge-58",
b"Bridge-59",
b"Shore-01",
b"Shore-02",
b"Shore-03",
b"Shore-04",
b"Shore-05",
b"Shore-06",
b"Shore-07",
b"Shore-08",
b"Shore-09",
b"Shore-10",
b"Shore-11",
b"Shore-12",
b"Shore-13",
b"Shore-14",
b"Shore-15",
b"Shore-16",
b"Shore-17",
b"Shore-18",
b"Shore-19",
b"Shore-20",
b"Shore-21",
b"Shore-22",
b"Shore-23",
b"Shore-24",
b"Shore-25",
b"Shore-26",
b"Shore-27",
b"Shore-28",
b"Shore-29",
b"Shore-30",
b"Shore-31",
b"Shore-32",
b"Shore-33",
b"Shore-34",
b"Shore-35",
b"Shore-36",
b"Shore-37",
b"Shore-38",
b"Shore-39",
b"Shore-40",
b"Shore-41",
b"Shore-42",
b"Shore-43",
b"Shore-44",
b"Shore-45",
b"Shore-46",
b"Shore-47",
b"Shore-48",
b"Shore-49",
b"Shore-50",
b"Shore-51",
b"Shore-52",
b"Shore-53",
b"Shore-54",
b"Shore-55",
b"Shore-56",
b"Shore-57",
b"Shore-58",
b"Shore-59",
b"Shore-60",
b"Shore-61",
b"Shore-62",
b"Columns-01",
b"Columns-02",
b"Columns-03",
b"Columns-04",
b"Street-01",
b"Street-02",
b"Street-03",
b"Street-04",
b"Street-05",
b"Street-06",
b"Street-07",
b"Street-08",
b"Street-09",
b"Street-10",
b"Street-11",
b"Street-12",
b"Foyer-01",
b"Foyer-02",
b"Foyer-03",
b"Foyer-04",
b"Foyer-05",
b"Foyer-06",
b"Foyer-07",
b"Foyer-08",
b"Hall-01",
b"Hall-02",
b"Hall-03",
b"Hall-04",
b"Hall-05",
b"Hall-06",
b"Hall-07",
b"Hall-08",
b"Hall-09",
b"Hall-10",
b"Hall-11",
b"Hall-12",
b"Room55a-01",
b"Room55a-02",
b"Room55a-03",
b"Room55a-04",
b"Room55b-01",
b"Room55b-02",
b"Room55b-03",
b"Room55c-01",
b"Room55c-02",
b"Room55c-03",
b"Room55d-01",
b"Room55d-02",
b"Room55d-03",
b"Room55e-01",
b"Room55e-02",
b"Room55e-03",
b"Room55e-04",
b"Room55e-05",
b"Room55e-06",
b"Room55e-07",
b"Room55e-08",
b"Room55e-09",
b"Room55e-10",
b"Room55e-11",
b"Room55f-01",
b"Room55f-02",
b"Lounge56-01",
b"Lounge56-02",
b"Lounge56-03",
b"Lounge56-04",
b"Lounge56-05",
b"Lounge56-06",
b"SwimBar56-01",
b"SwimBar56-02",
b"SwimBar56-03",
b"SwimBar56-04",
b"Loggia56-01",
b"Loggia56-02",
b"Lift56-01",
b"Lift56-02",
b"DeckBar57-01",
b"DeckBar57-02",
b"DeckBar57-03",
b"DeckBar57-04",
b"DeckBar57-05",
b"Club57-01",
b"Club57-02",
b"Club57-03",
b"Pent62-Pool-1",
b"Pent62-Pool-2",
b"Pent62-Pool-3",
b"Pent62-Bar-1",
b"Pent62-Bar-2",
b"Pent62-Fire",
b"Pent62-Shower-1",
b"Pent62-Shower-2",
b"Terr62-Spa",
b"Terr62-Lantern-1",
b"Terr62-Lantern-2",
b"Terr62-Lantern-3",
b"Terr62-Lantern-4",
b"Arrival-01",
b"Arrival-02",
b"Arrival-03",
b"Arrival-04",
b"Arrival-05",
b"Arrival-06",
b"Arrival-07",
b"Arrival-08",
b"Arrival-09",
b"Arrival-10",
b"Arrival-11",
b"Arrival-12",
b"Arrival-13",
b"Arrival-14",
b"Arrival-15",
b"Arrival-16",
b"Arrival-17",
b"Arrival-18",
b"Arrival-19",
b"Arrival-20",
b"Arrival-21",
b"Arrival-22",
b"Arrival-23",
b"Arrival-24",
b"Arrival-25",
b"Arrival-26",
b"Arrival-27",
b"Arrival-28",
b"Arrival-29",
b"Arrival-30",
b"Arrival-31",
b"Arrival-32",
b"Arrival-33",
b"Arrival-34",
b"Arrival-35",
b"Arrival-36",
b"Arrival-37",
b"Arrival-38",
b"Arrival-39",
b"Arrival-40",
b"Front-01",
b"Front-02",
b"Front-03",
b"Front-04",
b"Front-05",
b"Front-06",
b"Front-07",
b"Front-08",
b"Front-09",
b"Front-10",
b"Front-11",
b"Front-12",
b"Front-13",
b"Front-14",
b"Front-15",
b"Front-16",
b"Front-17",
b"Front-18",
b"Front-19",
b"Front-20",
b"Front-21",
b"Front-22",
b"Front-23",
b"Front-24",
b"Front-25",
b"Front-26",
b"Front-27",
b"Front-28",
b"Front-29",
b"Front-30",
b"Front-31",
b"Front-32",
b"Front-33",
b"Front-34",
b"Front-35",
b"Front-36",
b"Front-37",
b"Front-38",
b"Front-39",
b"Tiki137-11",
b"Tiki137-12",
b"Tiki137-13",
b"Tiki137-14",
b"Tiki137-21",
b"Tiki137-22",
b"Tiki137-23",
b"Tiki137-24",
b"Tiki137-31",
b"Tiki137-32",
b"Tiki137-33",
b"Tiki137-34",
b"Tiki137-41",
b"Tiki137-42",
b"Tiki137-43",
b"Tiki137-44",
b"Tiki137-51",
b"Tiki137-52",
b"Tiki137-53",
b"Tiki137-54",
b"Bath138-1",
b"Bath138-2",
b"Lawn138-01",
b"Lawn138-02",
b"Lawn138-03",
b"Lawn138-04",
b"Lawn138-05",
b"Lawn138-06",
b"Lawn138-07",
b"Lawn138-08",
b"Lawn138-09",
b"Lawn138-10",
b"Lawn138-11",
];
static META:[Meta;COUNT]=[
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-01
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-02
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-03
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-04
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-05
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-06
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-07
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-08
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-09
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-10
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-11
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-12
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-13
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-14
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-15
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-16
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-T01
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-T02
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-T03
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-T04
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-T05
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Table-T06
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-01
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-02
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-03
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-04
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-05
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-06
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-07
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-08
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-09
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-10
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-11
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-12
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-13
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-14
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-15
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-16
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-17
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-18
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-19
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-20
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-21
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-22
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-23
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-24
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-25
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bank-26
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Cashier-1
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Cashier-2
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Cashier-3
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Reception-1
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Reception-2
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Aisle-01
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Aisle-02
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Aisle-03
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Aisle-04
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Aisle-05
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Aisle-06
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Aisle-07
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Aisle-08
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Aisle-09
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Aisle-10
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Lobby-01
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Lobby-02
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Lobby-03
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Lobby-04
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Lobby-05
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Lobby-06
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Lobby-07
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Lobby-08
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gallery-01
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gallery-02
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gallery-03
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gallery-04
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gallery-05
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gallery-06
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gallery-07
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gallery-08
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bay-01
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bay-02
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bay-03
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bay-04
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bay-05
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bay-06
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bay-07
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Bay-08
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-01
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-02
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-03
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-04
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-05
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-06
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-07
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-08
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-09
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-10
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-11
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Spa-12
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gym-01
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gym-02
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gym-03
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gym-04
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gym-05
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gym-06
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gym-07
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gym-08
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gym-09
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Gym-10
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-01
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-02
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-03
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-04
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-05
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-06
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-07
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-08
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-09
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-10
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-11
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-12
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-13
    Meta{far:128.000,weight:0.000,hero:false,lag:0}, // Uplink-14
    Meta{far:24.000,weight:0.000,hero:false,lag:0}, // Tv-01
    Meta{far:24.000,weight:0.000,hero:false,lag:0}, // Tv-02
    Meta{far:24.000,weight:0.000,hero:false,lag:0}, // Tv-03
    Meta{far:24.000,weight:0.000,hero:false,lag:0}, // Tv-04
    Meta{far:24.000,weight:0.000,hero:false,lag:0}, // Tv-05
    Meta{far:24.000,weight:0.000,hero:false,lag:0}, // Tv-06
    Meta{far:24.000,weight:0.000,hero:false,lag:0}, // Tv-07
    Meta{far:24.000,weight:0.000,hero:false,lag:0}, // Tv-08
    Meta{far:24.000,weight:0.000,hero:false,lag:0}, // Tv-09
    Meta{far:440.000,weight:0.000,hero:false,lag:0}, // Tower-01
    Meta{far:440.000,weight:0.000,hero:false,lag:0}, // Tower-02
    Meta{far:440.000,weight:0.000,hero:false,lag:0}, // Tower-03
    Meta{far:440.000,weight:0.000,hero:false,lag:0}, // Tower-04
    Meta{far:440.000,weight:0.000,hero:false,lag:0}, // Tower-05
    Meta{far:440.000,weight:0.000,hero:false,lag:1000}, // Tower-06
    Meta{far:440.000,weight:0.000,hero:false,lag:1000}, // Tower-07
    Meta{far:440.000,weight:0.000,hero:false,lag:1000}, // Tower-08
    Meta{far:440.000,weight:0.000,hero:false,lag:2000}, // Tower-09
    Meta{far:440.000,weight:0.000,hero:false,lag:2000}, // Tower-10
    Meta{far:440.000,weight:0.000,hero:false,lag:2000}, // Tower-11
    Meta{far:440.000,weight:0.000,hero:false,lag:3000}, // Tower-12
    Meta{far:440.000,weight:0.000,hero:false,lag:3000}, // Tower-13
    Meta{far:440.000,weight:0.000,hero:false,lag:3000}, // Tower-14
    Meta{far:440.000,weight:0.000,hero:false,lag:4000}, // Tower-15
    Meta{far:440.000,weight:0.000,hero:false,lag:4000}, // Tower-16
    Meta{far:440.000,weight:0.000,hero:false,lag:4000}, // Tower-17
    Meta{far:440.000,weight:0.000,hero:false,lag:5000}, // Tower-18
    Meta{far:440.000,weight:0.000,hero:false,lag:5000}, // Tower-19
    Meta{far:440.000,weight:0.000,hero:false,lag:6000}, // Tower-20
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-01
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-02
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-03
    Meta{far:320.000,weight:0.000,hero:false,lag:0}, // Grounds-04
    Meta{far:320.000,weight:0.000,hero:false,lag:0}, // Grounds-05
    Meta{far:340.000,weight:0.000,hero:false,lag:0}, // Grounds-06
    Meta{far:340.000,weight:0.000,hero:false,lag:0}, // Grounds-07
    Meta{far:340.000,weight:0.000,hero:false,lag:0}, // Grounds-08
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-09
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-10
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-11
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-12
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-13
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-14
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-15
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-16
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-17
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-18
    Meta{far:360.000,weight:0.000,hero:false,lag:0}, // Grounds-19
    Meta{far:260.000,weight:63.000,hero:false,lag:0}, // Garden-01
    Meta{far:260.000,weight:63.000,hero:false,lag:0}, // Garden-02
    Meta{far:260.000,weight:63.000,hero:false,lag:0}, // Garden-03
    Meta{far:260.000,weight:63.000,hero:false,lag:0}, // Garden-04
    Meta{far:285.000,weight:63.000,hero:false,lag:0}, // Garden-05
    Meta{far:285.000,weight:63.000,hero:false,lag:0}, // Garden-06
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-01
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-02
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-03
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-04
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-05
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-06
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-07
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-08
    Meta{far:285.000,weight:35.000,hero:true,lag:0}, // Bridge-09
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-10
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-11
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-12
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-13
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-14
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-15
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-16
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-17
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-18
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-19
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-20
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-21
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-22
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-23
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-24
    Meta{far:285.000,weight:35.000,hero:true,lag:0}, // Bridge-25
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-26
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-27
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-28
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-29
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-30
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-31
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-32
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-33
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-34
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-35
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-36
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-37
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-38
    Meta{far:285.000,weight:94.000,hero:true,lag:0}, // Bridge-39
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-40
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-41
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-42
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-43
    Meta{far:285.000,weight:94.000,hero:true,lag:0}, // Bridge-44
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-45
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-46
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-47
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-48
    Meta{far:285.000,weight:94.000,hero:true,lag:0}, // Bridge-49
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-50
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-51
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-52
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-53
    Meta{far:285.000,weight:94.000,hero:true,lag:0}, // Bridge-54
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-55
    Meta{far:72.000,weight:32.000,hero:false,lag:0}, // Bridge-56
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-57
    Meta{far:135.000,weight:44.000,hero:false,lag:0}, // Bridge-58
    Meta{far:285.000,weight:94.000,hero:true,lag:0}, // Bridge-59
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-01
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-02
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-03
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-04
    Meta{far:285.000,weight:61.000,hero:true,lag:0}, // Shore-05
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-06
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-07
    Meta{far:285.000,weight:61.000,hero:true,lag:0}, // Shore-08
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-09
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-10
    Meta{far:285.000,weight:61.000,hero:true,lag:0}, // Shore-11
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-12
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-13
    Meta{far:285.000,weight:61.000,hero:true,lag:0}, // Shore-14
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-15
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-16
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-17
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-18
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-19
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-20
    Meta{far:285.000,weight:61.000,hero:true,lag:0}, // Shore-21
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-22
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-23
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-24
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-25
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-26
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-27
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-28
    Meta{far:285.000,weight:61.000,hero:true,lag:0}, // Shore-29
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-30
    Meta{far:115.000,weight:61.000,hero:false,lag:0}, // Shore-31
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-32
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-33
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-34
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-35
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-36
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-37
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-38
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-39
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-40
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-41
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-42
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-43
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-44
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-45
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-46
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-47
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-48
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-49
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-50
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-51
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-52
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-53
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-54
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-55
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-56
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-57
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-58
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-59
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-60
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-61
    Meta{far:15.000,weight:17.000,hero:false,lag:0}, // Shore-62
    Meta{far:62.000,weight:113.000,hero:false,lag:0}, // Columns-01
    Meta{far:62.000,weight:113.000,hero:false,lag:0}, // Columns-02
    Meta{far:62.000,weight:113.000,hero:false,lag:0}, // Columns-03
    Meta{far:62.000,weight:113.000,hero:false,lag:0}, // Columns-04
    Meta{far:82.000,weight:112.000,hero:false,lag:0}, // Street-01
    Meta{far:82.000,weight:112.000,hero:false,lag:0}, // Street-02
    Meta{far:82.000,weight:112.000,hero:false,lag:0}, // Street-03
    Meta{far:82.000,weight:112.000,hero:false,lag:0}, // Street-04
    Meta{far:78.000,weight:112.000,hero:false,lag:0}, // Street-05
    Meta{far:82.000,weight:112.000,hero:false,lag:0}, // Street-06
    Meta{far:78.000,weight:112.000,hero:false,lag:0}, // Street-07
    Meta{far:78.000,weight:112.000,hero:false,lag:0}, // Street-08
    Meta{far:78.000,weight:112.000,hero:false,lag:0}, // Street-09
    Meta{far:78.000,weight:112.000,hero:false,lag:0}, // Street-10
    Meta{far:78.000,weight:112.000,hero:false,lag:0}, // Street-11
    Meta{far:78.000,weight:112.000,hero:false,lag:0}, // Street-12
    Meta{far:18.000,weight:128.000,hero:false,lag:0}, // Foyer-01
    Meta{far:18.000,weight:128.000,hero:false,lag:0}, // Foyer-02
    Meta{far:21.000,weight:128.000,hero:false,lag:0}, // Foyer-03
    Meta{far:14.000,weight:128.000,hero:false,lag:0}, // Foyer-04
    Meta{far:34.000,weight:128.000,hero:false,lag:0}, // Foyer-05
    Meta{far:34.000,weight:128.000,hero:false,lag:0}, // Foyer-06
    Meta{far:34.000,weight:128.000,hero:false,lag:0}, // Foyer-07
    Meta{far:34.000,weight:128.000,hero:false,lag:0}, // Foyer-08
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-01
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-02
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-03
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-04
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-05
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-06
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-07
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-08
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-09
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-10
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-11
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Hall-12
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55a-01
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55a-02
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55a-03
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55a-04
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55b-01
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55b-02
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55b-03
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55c-01
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55c-02
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55c-03
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55d-01
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55d-02
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55d-03
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-01
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-02
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-03
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-04
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-05
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-06
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-07
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-08
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-09
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-10
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55e-11
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55f-01
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Room55f-02
    Meta{far:70.000,weight:0.000,hero:false,lag:0}, // Lounge56-01
    Meta{far:70.000,weight:0.000,hero:false,lag:0}, // Lounge56-02
    Meta{far:70.000,weight:0.000,hero:false,lag:0}, // Lounge56-03
    Meta{far:70.000,weight:0.000,hero:false,lag:0}, // Lounge56-04
    Meta{far:70.000,weight:0.000,hero:false,lag:0}, // Lounge56-05
    Meta{far:70.000,weight:0.000,hero:false,lag:0}, // Lounge56-06
    Meta{far:70.000,weight:0.000,hero:false,lag:0}, // SwimBar56-01
    Meta{far:70.000,weight:0.000,hero:false,lag:0}, // SwimBar56-02
    Meta{far:70.000,weight:0.000,hero:false,lag:0}, // SwimBar56-03
    Meta{far:70.000,weight:0.000,hero:false,lag:0}, // SwimBar56-04
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Loggia56-01
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Loggia56-02
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Lift56-01
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Lift56-02
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // DeckBar57-01
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // DeckBar57-02
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // DeckBar57-03
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // DeckBar57-04
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // DeckBar57-05
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Club57-01
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Club57-02
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Club57-03
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Pent62-Pool-1
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Pent62-Pool-2
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Pent62-Pool-3
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Pent62-Bar-1
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Pent62-Bar-2
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Pent62-Fire
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Pent62-Shower-1
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Pent62-Shower-2
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Terr62-Spa
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Terr62-Lantern-1
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Terr62-Lantern-2
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Terr62-Lantern-3
    Meta{far:60.000,weight:0.000,hero:false,lag:0}, // Terr62-Lantern-4
    Meta{far:85.000,weight:0.000,hero:false,lag:0}, // Arrival-01
    Meta{far:85.000,weight:0.000,hero:false,lag:0}, // Arrival-02
    Meta{far:85.000,weight:0.000,hero:false,lag:0}, // Arrival-03
    Meta{far:85.000,weight:0.000,hero:false,lag:0}, // Arrival-04
    Meta{far:90.000,weight:0.000,hero:false,lag:0}, // Arrival-05
    Meta{far:90.000,weight:0.000,hero:false,lag:0}, // Arrival-06
    Meta{far:90.000,weight:0.000,hero:false,lag:0}, // Arrival-07
    Meta{far:90.000,weight:0.000,hero:false,lag:0}, // Arrival-08
    Meta{far:90.000,weight:0.000,hero:false,lag:0}, // Arrival-09
    Meta{far:90.000,weight:0.000,hero:false,lag:0}, // Arrival-10
    Meta{far:90.000,weight:0.000,hero:false,lag:0}, // Arrival-11
    Meta{far:90.000,weight:0.000,hero:false,lag:0}, // Arrival-12
    Meta{far:90.000,weight:0.000,hero:false,lag:0}, // Arrival-13
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-14
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-15
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-16
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-17
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-18
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-19
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-20
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-21
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-22
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-23
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-24
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-25
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-26
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-27
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-28
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-29
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-30
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-31
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-32
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-33
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-34
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-35
    Meta{far:71.000,weight:0.000,hero:false,lag:0}, // Arrival-36
    Meta{far:71.000,weight:0.000,hero:false,lag:0}, // Arrival-37
    Meta{far:71.000,weight:0.000,hero:false,lag:0}, // Arrival-38
    Meta{far:71.000,weight:0.000,hero:false,lag:0}, // Arrival-39
    Meta{far:91.000,weight:0.000,hero:false,lag:0}, // Arrival-40
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Front-01
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Front-02
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Front-03
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Front-04
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Front-05
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Front-06
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Front-07
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-08
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-09
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-10
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-11
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-12
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-13
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-14
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-15
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-16
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-17
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-18
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-19
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-20
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-21
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-22
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-23
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-24
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-25
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-26
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-27
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-28
    Meta{far:90.000,weight:60.000,hero:false,lag:0}, // Front-29
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-30
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-31
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-32
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-33
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-34
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-35
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-36
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-37
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-38
    Meta{far:85.000,weight:60.000,hero:false,lag:0}, // Front-39
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-11
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-12
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-13
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-14
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-21
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-22
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-23
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-24
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-31
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-32
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-33
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-34
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-41
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-42
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-43
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-44
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-51
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-52
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-53
    Meta{far:46.000,weight:0.000,hero:false,lag:0}, // Tiki137-54
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Bath138-1
    Meta{far:45.000,weight:0.000,hero:false,lag:0}, // Bath138-2
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-01
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-02
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-03
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-04
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-05
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-06
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-07
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-08
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-09
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-10
    Meta{far:95.000,weight:60.000,hero:false,lag:0}, // Lawn138-11
];
