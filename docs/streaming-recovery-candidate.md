# Streaming recovery candidate

The vehicle-window candidate was reported to worsen black flicker. This candidate branches from the preceding HUD build (`a26462ceca64456ab81f0619d5b2472073572322`) and does not contain the window extension. The reported runs are not a controlled benchmark: the latest restart also reverted from normal retention to the previous checked default. Normal retention is now the launch and menu fallback default; CHECKED remains an opt-in experiment.

## Accepted changes and audit

Before source application, the complete descriptor diff of [PR1551](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1551) at `409d3a7c241096b4c73ee2e71f992d768cc03406`, both files of [PR1506](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1506) at `d7df0d99389ec852529047401b4d338a8f5d66ee`, and the corresponding local queue, descriptor lifetime, batch/drop and launcher paths were reviewed.

- After the existing streamed-out grace period, a supported texture slot uses the renderer's existing initialized neutral fallback instead of sampling a black null descriptor. It still releases the old resource as before. This fallback is not the original texture, and can still cause temporary pop-in.
- When memory returns under that slot, it enters the queue's retry group ahead of fresh uploads. The local adaptation uses a separate priority flag, not missing-memory retry counts. Repeated mapping notifications preserve this priority; a descriptor rewrite resets it.
- One ordinary speculative recheck owns a slot until its batch result has returned. A competing pass leaves it to the owner; stale snapshots are rejected by write generation, due frame and fingerprint. RAII releases abandoned claims. Required synchronous bake rechecks retain their existing behavior.
- Cumulative recovery/claim counters are printed with the existing 5-second queue telemetry. They allow the next real run to distinguish neutral fallbacks, priority recoveries, competing rechecks and obsolete snapshots.

Only launcher/menu defaults, descriptor queue recovery, speculative draw rechecks and the existing log line change. There are no new dependencies, build inputs, unsafe blocks, downloads, network destinations, process launches, credential access, persistence, security-setting changes or external file access. Existing upload fences and resource retirement remain in place. Source review found no malicious behavior in these accepted changes; it is not antivirus clearance or proof about every baseline component. No commands, scripts or executable attachments from external posts were executed.

The broader PR1551 pool/eviction/sweep changes, heap remapping, mip reduction, new WC_BAR behavior and other upstream bundles are excluded. Existing memory and frame-generation budgets remain. Gone-slot markers are removed when remap recovery takes them, and otherwise die with the heap; the set is bounded by heap slots. Cleanup is deliberately not added to every descriptor write or successful texture lookup, avoiding extra hot-path locks. A stale marker can at worst prioritize another texture later bound to the same slot; it cannot authorize an upload or bypass descriptor generation checks.

## Evidence and limits

The latest captured log had 60 made slots found unmapped and nulled, thousands of queued uploads, and capped changed-after-upload warnings. No rapid duplicate pair was found among the capped warning sample; the recheck change fixes a source-level race and does not establish that duplicate uploads caused this user's flicker. No FPS improvement or complete flicker elimination is claimed. Unsupported pipelines, shader errors, aliasing of GPU writes, memory pressure and frame generation can require separate work.

The game is not launched by validation. Compare the same scene and camera route against the older HUD executable with normal retention, then inspect real frame times and these new counters.

```powershell
& '.\victory-reviewed-streaming.exe' play --set VICTORY_KEEP_SHOWN=1 --set VICTORY_GONE_NEUTRAL=1 --set VICTORY_TEXTURE_RECHECK_CLAIMS=1 --set VICTORY_MNK=1 --set VICTORY_MNK_HUD=1
```

For an isolated comparison in this executable, restart with `VICTORY_GONE_NEUTRAL=0` and `VICTORY_TEXTURE_RECHECK_CLAIMS=0`, keeping other options the same. The original `victory-reviewed-hud.exe` is also preserved. No shader translation or cache-format changes are made, so this patch alone needs no extra shader warm-up or cache deletion.
