# Storage isolation runtime scaffold

This document describes the **CI-safe storage isolation scaffold** for ephemeral browser session profiles, CEF cache paths, download metadata policy, and New Identity best-effort cleanup planning.

## Goals

- Plan per-session temporary profile/cache directories under gitignored `build/` output
- Default to ephemeral storage with persistence disabled
- Wire New Identity cleanup planning without claiming secure deletion
- Keep action gates compatible with `session_wipe_in_progress`

## Storage modes

| Mode | Meaning |
|------|---------|
| `ephemeral_session` | Default — temporary profile/cache paths planned for the session |
| `persistent_disabled` | Persistent profile storage is not enabled |
| `cleanup_pending` | New Identity or session wipe cleanup is in progress |
| `cleanup_complete` | Best-effort cleanup finished (placeholder) |
| `cleanup_failed` | Cleanup failed (placeholder) |

## Rust model

`StorageIsolationAdapter` in `crates/ltor-native-bridge/src/storage_isolation.rs` reports:

- profile/cache path **labels** (not raw sensitive paths in default reports)
- cookies, localStorage, history, download metadata, and session resume policies
- `cleanup_method: best_effort_remove_dir`
- `secure_deletion_claimed: false` always

Default session paths:

```text
build/local-storage-demo/sessions/ltor-session-<pid>/profile
build/local-storage-demo/sessions/ltor-session-<pid>/cache
```

Path guardrails refuse cleanup outside:

- `build/local-storage-demo/` or `build/local-cef-demo/` under the repository
- system temp directories containing `ltor-storage-` or `ltor-session-` prefixes

## New Identity integration

`NativeNewIdentitySummary` includes storage isolation fields and planned cleanup steps from `NewIdentityPlanner`. Cleanup is **best-effort temporary profile removal** only.

While cleanup is active (`cleanup_pending` / `session_wipe_in_progress`), navigation, download, permission, and protocol gates defer or block with `session_wipe_in_progress`.

## CEF local scaffold

`apps/desktop/cef/include/ltor_cef/cef_storage_settings.hpp` mirrors Rust summaries for local `ltor-cef-runtime` builds when `LTOR_CEF_STORAGE_SETTINGS_WIRED=1`.

Intended Chromium flags (not applied yet):

- `--user-data-dir=build/local-cef-demo/sessions/<session>/profile`
- `--disk-cache-dir=build/local-cef-demo/sessions/<session>/cache`

Default CEF storage policy in the scaffold:

- `persist_session_cookies: false`
- `persist_user_preferences: false`
- `download_metadata_persistence: false`

## CI-safe checks

```bash
./scripts/run-local-storage-demo.sh --check-only
./scripts/ltor-prototype.sh storage
cargo run -p ltor-native-bridge --bin ltor-storage-isolation-demo
```

Integration report fields are validated by `./scripts/run-local-runtime-integration.sh --check-only`.

## Privacy note

Best-effort cleanup removes temporary profile directories when allowed by path guardrails. It does **not** claim secure deletion or guaranteed anonymity.

## Related docs

- `docs/runtime-integration.md`
- `docs/local-demo.md`
- `docs/cef-local-build.md`
- `docs/runtime-leak-validation.md` — storage leak checks in manual plan
