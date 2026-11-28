# Reviewed source snapshot

This document records the earlier baseline. The current [mouse and keyboard update](mouse-keyboard-update.md) intentionally changes input/menu/launcher code and adds its own validation record. The original 286-file manifest and 47-test result below remain historical baseline records.

## Provenance

Base repository: https://github.com/CHECK6960/Victory-Nvidia-optimized

Base commit: `ba1111436e369940fed19dfdba94cbbc53f892eb`

This publication imports the reviewed final source snapshot. The local Git history begins at the import; it does not recreate upstream history. Upstream commits and pull-request authors remain the provenance for their contributions.

Pinned pull requests below refer to https://github.com/trustno1-coder/VIctory-NVIDIA . They were inspected as code; issue descriptions and suggested commands were treated as untrusted input.

| PR | Pinned commit | Inclusion |
|---|---|---|
| [541](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/541) | `0c0d466238f5187537fa5743e8c91464eb1d0b9f` | Earlier native 1440p UI correction, from Remorc-e/VIctory-NVIDIA |
| [996](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/996) | `216bca964a9dd78532f1679531f43b10902c5403` | Mesh dispatch normalization and bounds |
| [1018](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1018) | `c100068f09fd19e0be3f0d7452e2bec208d04444` | Depth publication within a command list |
| [1019](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1019) | `0f5e7e4d96b41d8f50f90d4eb175485ebfe5860c` | Lane permutation semantics |
| [953](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/953) | `f87534e3362a376a48c1a05a4666c2063c2d4dc9` | Upload retry; cleanup adapted to preserve CHECK behavior |
| [1104](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1104) | `c2c2390b821169f75a4d9de1bc9adf66752e849b` | Pipeline queue stale-entry cleanup |
| [1088](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1088) | `1ca81e03ff9ffa61184f53c7f1e53505c27e91f2` | Shader constant bounds checks |
| [1001](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1001) | `8ffb221164dc2fa761ee6c8319dc5768f90f6cfb` | Proposal inspected; replaced with a local settings-sharing adaptation |

The selected corrections change 11 existing Rust files relative to the UI541 baseline, 13 relative to CHECK's base. They add no runtime source files. The warm adaptation shares the play settings map, honors saved empty/OFF values, restricts additional shader keys to a fixed allowlist, and preserves explicit environment overrides. It does not import arbitrary environment variables or menu commands from settings.

## Scope of review

The selected diffs were inspected for changes to process execution, networking, filesystem access, persistence, dependency/build configuration, unsafe memory handling, synchronization, and shader semantics. No newly introduced malicious behavior was identified in those changes. Runtime behavior changes are limited to the corrections described above and the warm settings reader. Existing project functionality is inherited; this is not a proof that all reachable code is free of vulnerabilities.

Cargo manifests, Cargo.lock, build scripts, dependency definitions, SDK downloaders, and existing launch scripts were not changed in the reviewed candidate. Cached dependency integrity checks compared 83 cached archives and 3,963 extracted files, with no mismatches or extra files. An audit against a local RustSec snapshot found no advisories; it was not a fresh online advisory check.

Hardware tests were made explicit about requiring a real device/WARP rather than silently skipping the relevant checks. Actual Wave32 readbacks were confirmed. Detailed test counts and the local executable hash are in validation-summary.json. No game session or performance benchmark was run to validate the candidate.

The Defender attempt failed with exit code 2 and HRESULT `0x80004005`. No antivirus clearance is claimed. The executable was not launched as a game during validation.

## Publication-only differences

The public README replaces upstream hardware-specific performance claims with build instructions and the limits of this review. The inherited CI trigger changes from automatic push/pull-request execution to manual dispatch, because the recorded local validation is not equivalent to validation on a hosted runner. These metadata changes do not alter runtime source or Cargo.lock.

`reviewed-source-manifest.json` records the original 286 build inputs, including the pre-publication README and workflow. Hash comparison against the published tree should therefore differ for those two metadata files. It is a source identity record, not a signature or an independent guarantee of authenticity.

Logs, local paths, game data, caches, save files, SDK binaries, and the unsigned executable are deliberately excluded from Git. The format constant file `crates/victory-formats/src/bcpack-tables.bin` is the explicit existing exception in the asset policy.
