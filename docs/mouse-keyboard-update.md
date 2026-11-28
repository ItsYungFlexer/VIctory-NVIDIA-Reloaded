# Mouse and keyboard update

This update ports the new input features introduced between upstream v2026.11.28.01 and v2026.11.28.03 onto the reviewed CHECK-based snapshot. It preserves that snapshot's renderer optimizations, UI541 correction, six selected renderer/compiler fixes, and adapted warm settings reader. It is a selective integration, not a wholesale replacement with upstream's renderer.

## Pinned source and attribution

Upstream repository: https://github.com/trustno1-coder/VIctory-NVIDIA

Baseline examined: `63b902fe1720a5188ee79d94a88c8de0470f6349` (v2026.11.28.01).

Release examined: `f4608f0c5d139e0da4f9a47ecfd4be833d264a39` (v2026.11.28.03).

| Commit | Accepted change |
|---|---|
| `4715a4286792fb1bf4159b6e64abb426cb8003ec` | Mouse and keyboard mapped to the controller, from ItsMK1/VIctory-MnK-patches, GPL-3.0 |
| `2a66ef1b78895e4de1c9d64567f69cc7bd6b25c1` | F1 enable switch and initial default bindings profile |
| `f4608f0c5d139e0da4f9a47ecfd4be833d264a39` | F1 releases the mouse, suppresses game input, and edits bindings and sensitivity live |

The fourth intervening commit changes only upstream's MFG Unlocker documentation; it introduces no runtime improvement to port. Existing optional SDK/mod download helpers are unchanged. Credits to ItsMK1, upstream maintainers and contributors, and the baseline contributors listed in README.md.

## Use

1. Open F1, set MOUSE AND KEYBOARD to ON, then SAVE AND RESTART NOW.
2. WASD moves, the mouse controls the camera, Mouse1 shoots/accelerates, Mouse2 aims/brakes, and F enters/exits a vehicle. Shift/Enter confirm, R/Backspace go back, Space maps to X, and Esc opens the game menu.
3. F1 frees the cursor. At the bottom, KEY BINDINGS (MOUSE AND KEYBOARD) opens the remapping screen. Enter starts capture; a new key or mouse button replaces that action's mapping. Esc cancels. Left/Right adjusts MOUSE SENSITIVITY.
4. Bindings are stored in the launcher's settings folder (normally `%LOCALAPPDATA%\victory\bindings.ini`). Changes made in F1 apply immediately. An explicit `--set VICTORY_MNK_BINDINGS=...` uses a custom file. Physical gamepads are bypassed while the mouse/keyboard profile is enabled.

This maps input to controller axes/buttons; controller prompts and controller look limits can remain. In-game input feel and real Alt-Tab/F1 behavior require a user gameplay check.

## Local adaptations and security review

The complete accepted patch, including tests and local adaptations, was reviewed for input scope, file access, process launches, networking, persistence, credentials, dependency/build changes, and unrelated functionality. Review found no malicious additions in that patch. This is a bounded source review, not a malware-free certification of all existing code, dependencies, SDKs or game files.

- Rebinding is cancelled when this process loses foreground focus. No background keys are polled by the rebinding screen after that focus check. Normal input sampling also checks foreground ownership and suppresses game input while F1 is open. No keyboard hook or keystroke-history log is added.
- A failed bindings-file write preserves the previously displayed binding; successful writes notify the input module to reload.
- The first profile is created with exclusive create semantics. An existing custom profile is never overwritten by initialization. Explicit user-supplied profile paths are preserved.
- MnK owns mouse recentering while enabled; the CHECK snapshot's separate clipping/warp path is disabled to prevent trapping or fighting the cursor.
- Only the filename `bindings.ini` is added to the repository asset-policy allowlist. Existing size/content checks still apply.
- Cargo.lock, every Cargo.toml, build scripts, dependency versions, toolchain pins, SDK downloaders, and existing launch scripts remain unchanged. No new network destination, shell/process launch, startup registration, credential-file access, or security-setting change is introduced.
- The shipped input module and profile were checked against the pinned upstream Git blob hashes before local regression tests were added. Untouched publication files were compared with the reviewed baseline. Final publication is checked by Git tree and blob identities.

Validation results for this update are in [mouse-keyboard-validation.json](mouse-keyboard-validation.json). The previous [validation-summary.json](validation-summary.json) and [reviewed-source-manifest.json](reviewed-source-manifest.json) describe the earlier build, not this updated executable. Neither a source match nor passing tests replaces runtime security isolation or antivirus analysis.
