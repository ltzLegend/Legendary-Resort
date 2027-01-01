# V1.0 build comparison

All 41 active plugins compiled on Windows x64 with Rust 1.98.1 (48a229cea), rust-lld and the Windows SDK. **35 matched the release byte for byte.** The remaining six compiled successfully but produced different hashes. The [17 launcher files](release/scripts.sha256.json) match the release exactly.

The guest counter for PoolBar and Walkers is a documented replacement for a missing external include. For Spa, Valet, Telly and Venues125 the available sources have not reproduced the original binaries. Treat those four as unverified. No rebuilt binaries were installed or substituted in the V1.0 download.

## Offline checks

Across the 40 plugin suites with tests, 1,037 tests passed and one failed, including a complete pass on 480 casino floor tests with the release slot fixtures. The additional standalone guest counter test passed. The outstanding failure is the penthouse billiards test **whole_games_against_a_lazy_player**. It reported a player stance at [-0.6124624, 0.92967904] during aim, inside the test's 12 cm clearance. This is an offline finding. It has not been visually confirmed in game.

## Plugin results

The table shows the first 12 characters of each SHA-256. [expected.json](Live/expected.json) contains full published hashes and [rebuild.json](rebuild.json) contains the full local hashes. Use [verify.py](verify.py) for strict comparison.

| Target and source | Plugin | Build result | V1.0 ZIP | Local build |
| --- | --- | --- | --- | --- |
| [arcade](Live/plugins/arcade/src/arcade.rs) | LegendaryArcade99.asi | Exact | 3dbf8ea32cb3 | 3dbf8ea32cb3 |
| [art](Live/plugins/art/art.rs) | LegendaryArt41.asi | Exact | bc5154fcf328 | bc5154fcf328 |
| [asks](Live/plugins/asks/src/asks.rs) | LegendaryAsk139.asi | Exact | 13ef4245d221 | 13ef4245d221 |
| [boutique](Live/plugins/boutique/src/bou.rs) | LegendaryBoutique95.asi | Exact | 97543175e0df | 97543175e0df |
| [cabin](Live/plugins/cabin/src/lift.rs) | LegendaryLift114.asi | Exact | a3fcbd4f620a | a3fcbd4f620a |
| [cabinets](Live/plugins/cabinets/cab.rs) | LegendaryCabinets49.asi | Exact | b28327ecb032 | b28327ecb032 |
| [club](Live/plugins/club/src/club.rs) | LegendaryClub86.asi | Exact | 39c8fc3e042c | 39c8fc3e042c |
| [company](Live/plugins/company/src/company.rs) | LegendaryCompany84.asi | Exact | 06a973c9457d | 06a973c9457d |
| [doors](Live/plugins/doors/doors.rs) | LegendaryDoors41.asi | Exact | 825a1e93e135 | 825a1e93e135 |
| [finaltable](Live/plugins/finaltable/src/final.rs) | LegendaryFinal87.asi | Exact | 718cebca9536 | 718cebca9536 |
| [floor](Live/plugins/floor/code/guests.rs) | LegendaryFloor41.asi | Exact | 961b88980099 | 961b88980099 |
| [fountains](Live/plugins/fountains/fountains.rs) | LegendaryFountains68.asi | Exact | 21d5e32c7982 | 21d5e32c7982 |
| [lanes](Live/plugins/lanes/src/lan.rs) | LegendaryLanes96.asi | Exact | 2e3266a99655 | 2e3266a99655 |
| [lights](Live/plugins/lights/source/lights.rs) | LegendaryLights41.asi | Exact | dc241b8e7c2c | dc241b8e7c2c |
| [loadlog](Live/plugins/loadlog/src/load.rs) | LegendaryLoad139.asi | Exact | edabb4290364 | edabb4290364 |
| [midnight](Live/plugins/midnight/src/midnight.rs) | LegendaryMidnight93.asi | Exact | c0d9f3d17688 | c0d9f3d17688 |
| [moves](Live/plugins/moves/moves.rs) | LegendaryMoves78.asi | Exact | f24c03b56714 | f24c03b56714 |
| [neon](Live/plugins/neon/neon.rs) | LegendaryNeonSlots48.asi | Exact | 0287f227cd05 | 0287f227cd05 |
| [party](Live/plugins/party/src/party.rs) | LegendaryParty82.asi | Exact | 7fb82ee8d350 | 7fb82ee8d350 |
| [penthouse](Live/plugins/penthouse/penthouse.rs) | LegendaryPenthouse62.asi | Exact | 9d544d3a26c9 | 9d544d3a26c9 |
| [places](Live/plugins/places/src/venues.rs) | LegendaryVenues125.asi | Different | 5a3f6cb26e92 | 36d38eb19d68 |
| [poolbar](Live/plugins/poolbar/source/pool.rs) | LegendaryPoolBar43.asi | Different | 58c9475d1e52 | 29a09d773313 |
| [pooldeck](Live/plugins/pooldeck/src/oasis.rs) | LegendaryOasis91.asi | Exact | 552d9751b068 | 552d9751b068 |
| [promenade](Live/plugins/promenade/src/prom.rs) | LegendaryPromenade88.asi | Exact | 913a2e0a4d23 | 913a2e0a4d23 |
| [revolvingdoor](Live/plugins/revolvingdoor/src/rotor.rs) | LegendaryRotor41.asi | Exact | 23aad2692220 | 23aad2692220 |
| [room](Live/plugins/room/room.rs) | LegendaryRoom49.asi | Exact | 08a35be5f875 | 08a35be5f875 |
| [roulette](Live/plugins/roulette/roulette.rs) | LegendaryRoulette47.asi | Exact | 2919ad622679 | 2919ad622679 |
| [shopdoors](Live/plugins/shopdoors/src/shops.rs) | LegendaryShopDoors136.asi | Exact | f70c1a226593 | f70c1a226593 |
| [skybar](Live/plugins/skybar/src/sky.rs) | LegendarySky107.asi | Exact | 2647aff2e14b | 2647aff2e14b |
| [slots](Live/plugins/slots/slots.rs) | LegendarySlots45.asi | Exact | 5f6a52fb42a2 | 5f6a52fb42a2 |
| [slotsounds](Live/plugins/slotsounds/source/floor.rs) | LegendaryFloor76.asi | Exact | 06f034a6df54 | 06f034a6df54 |
| [sound](Live/plugins/sound/source/sound.rs) | LegendarySound76.asi | Exact | d0b5939b4151 | d0b5939b4151 |
| [spa](Live/plugins/spa/src/spa.rs) | LegendarySpa94.asi | Different | 433c4c2eab9e | 58af258a6026 |
| [sportsbook](Live/plugins/sportsbook/src/board.rs) | LegendaryBoard88.asi | Exact | aa5fff89aef7 | aa5fff89aef7 |
| [steakhouse](Live/plugins/steakhouse/src/steak.rs) | LegendaryHeadliner89.asi | Exact | 85a2c4c674e8 | 85a2c4c674e8 |
| [suites](Live/plugins/suites/src/suites.rs) | LegendarySuites85.asi | Exact | 6d182fd59d4b | 6d182fd59d4b |
| [telly](Live/plugins/telly/src/telly.rs) | LegendaryTelly138.asi | Different | 003c5d8f29d1 | a118215b18d9 |
| [valet](Live/plugins/valet/valet.rs) | LegendaryValet57.asi | Different | 2d3baa2ffb1a | 1d676e0dc76e |
| [vault](Live/plugins/vault/src/vault.rs) | LegendaryVault92.asi | Exact | 0640a9e62c89 | 0640a9e62c89 |
| [venues](Live/plugins/venues/src/venues.rs) | LegendaryVenues114.asi | Exact | 9b9e8d107a36 | 9b9e8d107a36 |
| [walkers](Live/plugins/walkers/source/cast.rs) | LegendaryWalkers76.asi | Different | 5ba5798eb6e3 | da4b1f927d22 |
