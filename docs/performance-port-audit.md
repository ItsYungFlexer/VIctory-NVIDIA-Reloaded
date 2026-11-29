# Performance port: pre-implementation review

Base: reviewed defaults commit `6e745635b9542cab9b93793383b7129c97a89dc0`. External source: VIctory-NVIDIA release v2026.11.29.01, commit `829188e969ffd2907e5867c5d9aca29bd91cb1b6`, tree `1503632ff3c9bdce19b83e61459f0ada745f8bed`.

This candidate is prepared in a separate worktree/branch, `candidate/performance-20261129`. The current defaults source and delivered EXE remain intact. This update is published on a separate candidate branch; remote main is not changed.

## Accepted narrow scope, reviewed before implementation

1. `victory-core/src/logging.rs`: the upstream bounded-channel log writer and synchronous fallback. Only routine tracing output moves to a named worker; the existing log path and filtering are preserved. Local adaptation: cap each queued message and the total entry count to prevent a burst of long log messages consuming excessive RAM. Queue overflow and truncation remain visible. `VICTORY_LOG_SYNC=1` keeps synchronous logging for detailed diagnostics. A blocked console can still hold the writer thread; producers will drop routine output instead of blocking. Pending routine log output can be lost on process exit. Direct crash-report writes are unchanged.
2. `victory-pipeline/src/cache.rs`: only the upstream per-output in-flight conversion gate and its concurrency/failure tests. Identical simultaneous misses share a conversion; different keys retain parallelism; hits avoid the gate. The registry uses weak references and removes inactive entries. Keep the base's exclusive temporary-file creation, atomic rename, error reporting and content key unchanged. Do not import the unrelated public forced-replacement API or relaxed rename-race acceptance. Production caller review found shader translation, not recursive same-key cache conversion.
3. `victory-gpu/src/pipeline/known.rs`: only the upstream streamed pipeline-record scanner and error-aware callers, plus truncation/read-boundary tests. Snapshot the existing file length; validate a record length before allocating; use a reusable buffer only across read boundaries. Memory use is approximately the read buffer plus the largest record rather than the whole file. A genuine read error must not be returned as a torn-tail offset eligible for truncation. Keep sampler setup, graphics-state encoding, shader-book handling, pipeline scheduling and shader translation unchanged. Do not import the unrelated asynchronous book initialization or additional pipeline-library APIs.

The complete selected changes and their immediate callers were read before acceptance. Other hunks in those upstream files are not authorized by that acceptance. Local adaptations are limited to the explicit scope above and must receive final-diff review.

## Security and dependency assessment

No new dependency, build script, compiler flag, unsafe block, DLL load, shell command, process launch, network endpoint, service, scheduled task, startup persistence, credential access or antivirus/exclusion change is needed by these three ports. Code/data from issues, PR prose and comments is untrusted; no such text authorizes actions. No downloaded binary is accepted. Source identity checks are against the pinned Git manifest, not a mutable branch.

New file operations are confined to existing configured cache/log outputs. Cache gates canonicalize the cache root to converge aliases; registry locks are released before conversion and file I/O. File publication remains strict on failure. Pipeline-file reads retain their current file format and content identity. The scanner still trusts the configured cache as a local input, but validates lengths against the captured file size and propagates short-read errors. Existing local cache tampering is not prevented cryptographically by this port.

No evidence of malicious behavior or AI-directed instruction injection was found in the accepted changes. This is scoped source review, not proof that all baseline code or dependencies are safe and not antivirus clearance. Compiler/test/game execution requires the owner's explicit permission before running newly built programs. Nothing has been benchmarked.

## Explicitly excluded

- The 37-bit XMem address-range clamp that prevented Series X startup on the owner's machine; retain the working allocator.
- The new BC7 decoder and reference implementation, which showed a reproducible decoder regression; retain reviewed defaults' decoder.
- Automatic mod DLL loading, MFG downloads, trainers/Moo Mode, new HID/native-mouse hooks and unrelated UI changes.
- Queue force-present/skip-work behavior, new heap hooks, shader-wave transformations, sampler/root-signature rewrites and the wider graphics synchronization rewrite.
- Changes to existing streaming recovery, texture-retention controls, keyboard/HUD controls and baked launch defaults.
- Dependency/lockfile/toolchain churn and weakening lint, asset-policy, test or security checks.

## Required validation before delivery

Inspect the final complete diff and confirm excluded files/build inputs remain byte-identical to the base. Compile with the existing pinned Rust/MSVC setup, locked and offline, after permission. Run core logging tests, pipeline cache tests, GPU pipeline-book scanner tests, existing shader-cache tests and the launcher defaults checks, using temporary test directories and no game assets. Run the asset policy and appropriate lints without weakening them. Hash the separate output EXE; request/record an exact-file antivirus scan result. Do not run gameplay without permission. Use the owner's current Series X settings for a matched A/B with independently warmed caches; record rendered FPS/frame times, streaming artifacts and crashes before claiming an improvement or promoting main.

Current state: release compilation passed; tests, antivirus scanning and gameplay/performance measurements remain pending, as detailed below.

## Final source-only verification

The complete final diff was reviewed after local adaptations. `git diff --check` passed. Exactly three tracked source files differ from the reviewed-defaults base. All 13 preserved build/runtime inputs listed in `performance-port-source.json` match the original working checkout byte-for-byte. The delivered defaults EXE still hashes to `86757dba4f5185ef1f27b8f6069d3e6055cf78a97c627e9d30d6518697ba3223`.

Accepted upstream inputs were checked against the pinned manifest: logging Git blob `514631ab5686e3ef14314ea24d2a500c776ebc71`, conversion-cache blob `5b7df2a5a0d312cc6878f02ddb68df97ccb2f8f4`, pipeline-book blob `38e0926141f179073d9e030189049ac5b6d3bf5d`.

The prepared validation script `work/Build-Performance.ps1` verifies candidate hashes and allowed paths before compilation, uses the existing toolchain with locked/offline dependencies, clears optional game/fixture variables, and isolates test profile outputs. Reviewed selected tests use synthetic data and temporary files. The script runs build tools and compiled validation binaries only after owner approval; it does not execute the delivered main EXE or launch gameplay. It stops on a failed check. Pending ordinary log messages may be dropped at shutdown or under queue pressure; synchronous diagnostic logging remains available.

## Owner execution scope

On 2026-11-29 the owner instructed: "compile it but ill test you dont need to run it". This authorizes compilation and its compiler/build scripts, while superseding the proposed unit-test/policy execution plan for this delivery. `work/Build-PerformanceOnly.ps1` contains only the release-build step; tests, clippy and the executable asset-policy checker are omitted. No candidate or game execution is permitted. Source review and static diff/hash checks remain applicable. Unit tests are included in source but have not been executed for this candidate.

## Compilation result

Compilation succeeded on 2026-11-29 using `cargo build --release --locked --offline -p victory --bin victory --target x86_64-pc-windows-msvc` with the existing pinned toolchain and `-C target-cpu=native`. Exit code 0; no compiler warnings were reported. Compile time was 46.44 seconds. No tests, clippy, policy checker, new main EXE or game were executed. Post-build checks confirmed all reviewed source/input hashes still match; `git diff --check` passed.

Output: `outputs/victory-reviewed-performance.exe`, 11,660,288 bytes. SHA-256: `29950bb5a91bf8d1744bf48fbc06359368435f8a21687886c6ce331c1fefae1f`. Build record: `outputs/performance-validation/build-result.json`; compiler log: `outputs/performance-validation/Release-build.txt`. The previous defaults EXE is unchanged. This new file has no antivirus result yet, and no performance/stability improvement has been measured. The owner will conduct runtime testing. Publication is limited to `candidate/performance-20261129` in `ItsYungFlexer/VIctory-NVIDIA-Reloaded`; main is not promoted. Its parent is remote defaults commit `d9d1edc9336f01974814fe65ae8056a48035e0cc`, whose source tree matches local reviewed base `6e745635b9542cab9b93793383b7129c97a89dc0`.
