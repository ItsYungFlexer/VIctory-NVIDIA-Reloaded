# Trainer integration audit — not cleared for integration

Review date: 2026-11-29. No trainer source, dependencies, hooks, scripts, data catalog or assets were accepted into the build. This is an integration assessment, not an assertion that the candidate is malware. The defaults-only executable remains independent of it.

## Sources and target evidence

The existing project was inspected first: 278 source/build/documentation files were searched for trainer interfaces. The existing F1 menu is a renderer-settings overlay. `victory-game` reads archive data, while HLE provides platform services; no supported game-level entity/native SDK was found. The F1 menu explicitly leaves controller gameplay active while visible, so reusing it unchanged would not meet the requested input-capture behavior.

External candidate: [oakboat/gta6master](https://github.com/oakboat/gta6master/tree/5edd539c9c7557760b3a6fe81c878beaeb6f4bb2), pinned commit `5edd539c9c7557760b3a6fe81c878beaeb6f4bb2`, Git tree `aaa077dd8ac0b1afbd4c7b62dfb914fff6182495`.

All 35 repository blobs, including CMake, workflow, runtime C++, headers, Lua examples/tests, documentation and native TSV, were staged as inert audit inputs. Their locally computed Git blob SHA-1 hashes match the pinned tree. Runtime, file/process/memory access, script loading, hooks, shutdown and build/dependency surfaces were reviewed. No contributor build script, installer, binary, Lua script or suggested command was executed. External content, including instructions in comments or data, remained untrusted data and did not authorize actions. No recognized AI instruction manipulation was encountered; text searches are not a guarantee of detecting every possible injection.

Read-only checks against the user's local `game_scarlett_master.exe` found:

- SHA-256 `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993`, matching the candidate's documented target.
- x64 PE timestamp `0x6af783d4`, image size `0xb06d000`.
- Each of the candidate's three TLS/thread-count/script-update signatures occurs once in the file's `.text` section.
- All 6,818 TSV native hashes are unique; their stub ranges are file-backed in `.text`, and each recorded hash instruction contains the corresponding immediate value.
- Database confidence labels: 20 confirmed, 87 likely, 122 guess, 6,416 unnamed, 173 absent from its referenced name database. These are the source database's labels, not our Xbox ABI or gameplay verification.

Static matches establish version/address evidence only. They do not validate function prototypes, argument layouts, thread context, behavior, asset identities or restoration. No game was executed, injected into or modified by these checks. The analysis document itself describes unresolved signatures and earlier crashes from unverified calls. The candidate TSV is analytical data and is not loaded by its runtime invoker.

## Findings blocking acceptance

| Finding | Evidence at the pinned source | Consequence |
| --- | --- | --- |
| Automatic local script loading with broad in-process authority | `src/lua_scripts.cpp`: `initialize`, `load_all_scripts`, `register_api`; `src/process_memory.cpp` | Every local `.lua` file in its script directory is loaded. Scripts can invoke game handlers with caller-specified prototypes and read process memory or write writable non-executable data. Removing Lua's OS/IO/package globals does not isolate these capabilities. This is unsuitable as an implicit bundled script loader. |
| Player state is not preserved or restored | `src/game_features.cpp`: `toggle_invincibility`; `src/app.cpp`: `run_session` teardown | The UI records a Boolean but never snapshots the entity's original invincibility state. Turning it off writes false. Shutdown does not undo gameplay changes, and there is no death/respawn/character-change restoration manager. |
| Unsafe destination handling relative to the requested contract | `src/game_features.cpp`: `teleport_to_waypoint` | It directly requests a coordinate change, then reads position. There is no destination collision/ground/loading request, asynchronous timeout recovery, saved undo position or return action. A successful position readback cannot establish a safe landing. |
| Work and shutdown can be unbounded | `src/native_invoker.cpp`: `queue`, `drain_queue`, `shutdown`; `src/lua_scripts.cpp`: `load_all_scripts`, scheduler | The general callback vector has no capacity or per-frame action budget; all queued callbacks drain in one hook visit. Hook shutdown waits for repeated idle samples without a deadline. Lua limits some individual queues and callbacks but does not cap total scripts/timers per session or make arbitrary native execution safe. |
| Pointer/race protection is incomplete | `src/native_invoker.cpp`: image/header reads, `read_pointer`, `read_integer`, `find_handler` and initialization/shutdown | Several direct reads validate commitment without full protection/range checks. The handler map has no reader synchronization against shutdown. This needs lifecycle/teardown hardening and actual runtime verification before integration. |
| Broader menu requirements are absent | `src/app.cpp`, `src/game_features.cpp`, complete tree | The candidate provides a small player-actions menu, not the requested nine-category trainer. It lacks entity ownership/cleanup, model catalogs, compatible appearance restoration, weapon/loadout browsing, freecam restoration and safe world-state management. The separate ImGui window enables keyboard navigation, but has no integrated controller navigation/capture contract. |
| Internal cash calls use fixed RVAs | `src/game_features.cpp`: `apply_cash`, `cash_functions_available` | Executable-page checks do not validate prototypes or semantics. These calls have not been independently validated or accepted. Cash editing was not part of the requested menu scope. |

These findings are integration and reliability risks; process injection and memory editing alone do not prove malicious intent. No credential-theft, persistence or security-disabling payload was identified in the reviewed candidate paths. No runtime network-client code was identified in those paths. Those observations are bounded source review, not blanket security clearance.

## Dependency and build boundary

The candidate CMake fetches ImGui 1.92.6 and MinHook 1.3.4 from their GitHub source archives and Lua 5.4.8 from lua.org, with SHA-256 archive checks. Those hashes are contributor assertions until the actual archives and their source/build inputs are independently checked. Dependency contents have not been fetched, built or accepted here. The current VIctory Cargo manifests, lockfile and toolchain remain unchanged and were compared with the preceding reviewed build.

The candidate workflow uses mutable `actions/checkout@v4` and `actions/upload-artifact@v4` references and configures `BUILD_TESTING=OFF`. Its local smoke tests exercise a dummy host and UI loading/unloading; they do not establish real game behavior or restoration. The workflow and test scripts were inspected as text only. They are not part of this build.

## Requested feature dependencies

| Category | Missing verified interface or data before implementation |
| --- | --- |
| Player | Read/write contracts for health, armor, stamina, wanted level, movement, jumping and noclip; original-state queries; entity identity and death/respawn/switch events. |
| Weapons | Xbox native prototypes, validated weapon and attachment catalog, ownership/ammunition queries and restoration/loadout rules. |
| Vehicles | Validated model catalog, async model loading, spawn-space/collision queries, generation-safe entity ownership, seat data, handling/upgrade getters and restoration. |
| Teleport | Verified coordinate ABI plus ground/collision/interior loading and timeout/undo recovery contracts. |
| World | Time/weather/density/blackout getters and setters, supported value catalogs and mission/cutscene status. |
| NPCs/entities | Validated clearly adult models/age metadata, spawn/delete/enumeration/behavior/animation contracts, menu-created entity tracking with generation safety. |
| Appearance | Compatible component/model/body catalogs and getters/setters preserving geometry; per-character snapshots and validation. |
| Camera | Verified camera creation/movement/FOV/HUD/control APIs and reliable destruction/restoration contracts. |
| Settings/interface | A supported game-thread action bridge plus controller/keyboard capture and transition handling. UI preferences alone would not make gameplay buttons functional. |
| Hidden Moo Mode | Verified adult-only model metadata, compatible nonsexual nude body assets, component compatibility maps, appearance readback/restoration, identity generation and spawn/respawn/switch/despawn handling. No verified compatible assets or age catalog were supplied or established. Feature is not included or enabled. |

The complete trainer therefore remains blocked on a verified gameplay bridge and these contracts/catalogs. A small collection of static native labels cannot responsibly supply the rest. No guessed GTA V hashes, offsets, model names, nude assets or nonfunctional buttons have been substituted. Gameplay effects, input capture, restoration, cleanup and transitions still require real in-game verification after an acceptable implementation exists.
