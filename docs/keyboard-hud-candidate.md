# Native keyboard HUD candidate, first attempt

This candidate changes nine common button-prompt sprites in the game's own Scaleform UI, using the primary key from the same parser as gameplay input. It runs on the reviewed mouse/keyboard and checked-texture-retention snapshot. No external overlay is drawn.

| Controller prompt | Current primary key | Drawn glyph |
|---|---|---|
| A | Shift | Upward Shift arrow |
| B | R | R |
| X | Space | Spacebar symbol |
| Y | F | F |
| LB | Tab | TAB |
| LT | Mouse2 | M2 |
| RB | Q | Q |
| RT | Mouse1 | M1 |
| View | V | V |

The profile is read at startup; a rebind requires restarting the game to refresh its glyphs. Alternate bindings still work, but only the first is displayed. Other profiles use their own primary keys; named modifiers and function keys are recognized. Other virtual keys use their hexadecimal key code as a short label. An unbound action is labelled NONE.

This first attempt covers the nine prompt symbols above. Stick/D-pad/Menu icons, literal controller wording, tutorials using other assets, and the full Settings controller diagram can remain. It is not a complete keyboard conversion of every screen.

## Use

Keep the previous executable. Copy `victory-reviewed-hud.exe` beside it in the game folder and run:

```powershell
& ".\victory-reviewed-hud.exe" play --set VICTORY_MNK=1 --set VICTORY_MNK_HUD=1
```

F1 also offers KEYBOARD HUD PROMPTS, ON/OFF, applied after save and restart. To disable explicitly, use the same command with `VICTORY_MNK_HUD=0`, or launch the previous executable. The HUD change does not require shader rewarming: dependency manifests, Cargo.lock, the toolchain, the shader compiler and its settings are unchanged. Checked texture retention remains available separately; use `VICTORY_KEEP_SHOWN=1` for normal retention when comparing HUD behavior alone.

The first start finds the prompt movie in this copy's `data.rpf`. Its location is cached; replacement bytes are rebuilt from the actual archive and current bindings at every start. The candidate's `keyboard-hud` command builds/verifies an SVG preview without running the title:

```powershell
& ".\victory-reviewed-hud.exe" keyboard-hud --game "YOUR-GAME-FOLDER"
```

`--bindings` selects a profile for that preview; `--out` selects its output folder. Preview images are generated glyph sheets, not in-game captures. The active runtime logs both successful source verification and the first substituted prompt read.

## Audit and implementation

The mechanism was examined at upstream PR #937 head `812e721da6fe0e0aec99a40f1c8c66ab42d5627f`. Its SWF reader/writer and exact-length zlib helpers were adapted from work originally credited to anoyarou, Marvisak/VIctory PR #3399, GPL-3.0-or-later. GitHub posts, source comments, linked files and suggested commands were treated as untrusted data. No contributor command or executable was run.

The accepted implementation was reviewed before repository application. It excludes the upstream generic patch-list interpreter, PNG/BC7 decoder, PlayStation art, download paths, and added dependencies. It adds no networking, process launch, startup registration, credential access or security-setting changes. The only new writes are a small location cache and an explicitly generated preview under the existing output/cache policy. The game archive is opened read-only.

- The DirectStorage hook accepts programmatically generated prompt ranges, not user-supplied arbitrary-file instructions. Only `data.rpf` of the expected length, with the exact original compressed bytes in every affected range, gets substitutions. Other files and mismatches remain stock.
- Movie and stream sizes are bounded to 1 MiB each, with at most eight prompt ranges. Binding and location-file reads are bounded. Ranges use checked arithmetic and cannot overlap.
- Nested SWF tags cannot escape their container. Coordinate/style arithmetic is checked. All non-shape tags, scripts, symbols, sprites and placements are compared byte-for-byte after rebuilding; shape IDs are preserved.
- Neutral keycaps simplify background art used exclusively by these nine prompts. Art shared with other sprites is preserved. Shift and Space use compact keyboard symbols; other labels use a local vector font. There are no downloaded assets.
- Both uncompressed and compressed archive entry lengths remain exact. The existing pinned zlib-rs encoder is used. Locally added empty DEFLATE blocks fill a length gap without changing the decoded payload; the result is verified by the independent zlib-rs inflater before registration.
- Substitutions apply only to intersections with successful file reads, before decompression. No per-frame input polling or overlay rendering is added. Any preparation/verification failure keeps the original controller prompts and does not abort startup.

Review found no malicious additions in the accepted diff. This bounded source review is not antivirus certification or a guarantee about existing game files, dependencies, frame rate or stability. The repository's audit-before-patching requirement remains in force.

## Validation and limits

See `keyboard-hud-validation.json` for the executable hash, targeted test results, native-asset verification, and archive identity. The current profile and a separate profile changing A/Y/LB/RT were both rebuilt and independently verified against the local game archive. Its SHA-256 was unchanged before and after these operations.

Gameplay was not executed. Actual screen coverage, placement, clipping, small-text readability and frame-time cost still require a user gameplay test. A sufficiently elaborate profile may exceed the fixed asset budget; preparation then fails soft to the original prompts. There is no completed antivirus clearance; Defender's scan failed with 0x80004005. The earlier VirusTotal CAPTCHA concerns the previous mouse/keyboard executable, not this candidate.
