# Preferred launch defaults

`victory-reviewed-defaults.exe` builds the user's preferred settings into the existing `play` launcher and double-click path:

| Parameter | Default |
| --- | --- |
| `VICTORY_KEEP_SHOWN` | `1` |
| `VICTORY_GONE_NEUTRAL` | `1` |
| `VICTORY_TEXTURE_RECHECK_CLAIMS` | `0` |
| `VICTORY_MNK` | `1` |
| `VICTORY_MNK_HUD` | `1` |

Run beside `game_scarlett_master.exe`, or pass its path explicitly:

```powershell
& '.\victory-reviewed-defaults.exe' play
```

Saved F1 preferences still override compiled defaults; explicit `--set NAME=VALUE` values override saved preferences. Custom `bindings.ini` profiles remain preserved. This is a launcher-only change on streaming candidate `c4c32eea0cade1b73e19a3ef543d812f0ff263a2`: no renderer, shader, cache format, streaming algorithm, HUD mapping, dependency or build-input change. Existing rendering and streaming work is inherited; this change does not claim to fix the remaining sign/material defects. No additional shader warm-up or cache deletion is required for this change.

## Audit and validation

The pre-application audit is recorded in `baked-defaults-audit.json`. The complete accepted code diff consists of three existing settings and an extension of the existing launch-default regression. Two other requested defaults were already present. There are no new unsafe blocks, game-memory operations, downloads, network destinations, process-execution paths, credentials, startup registration or security-setting changes. This scope review does not recertify all baseline code or provide antivirus clearance.

Locked offline release build succeeded; all 10 launcher tests passed, including saved-setting precedence and custom-binding preservation. The asset policy passed for 308 files, and `play --help` succeeded. The source has not been run in gameplay during this validation; performance, visual behavior and stability still require in-game checks.

Output: `outputs/victory-reviewed-defaults.exe` (relative to the task workspace, outside this source repository).

SHA-256: `86757dba4f5185ef1f27b8f6069d3e6055cf78a97c627e9d30d6518697ba3223`.

The preceding `victory-reviewed-streaming.exe` and `victory-reviewed-hud.exe` are preserved for rollback. The rejected vehicle-window experiment is not included.

## Trainer status

No third-party trainer, Lua runtime, injected DLL, native invoker or nude assets are included. See `trainer-integration-audit.md` for the pinned candidate review, actual target checks, unmet requirements and dependencies. The requested complete trainer is not implemented in this build; no nonfunctional menu shell is presented as a completed trainer.
