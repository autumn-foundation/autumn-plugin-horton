# Verification

These Verus specs are mathematical models of the plugin's pure core. Each
exec fn is equivalent to the runtime fn of the same name in `src/`. Unit
tests and property tests check the runtime fns against the same rules.

| Spec | Runtime | What it proves |
|---|---|---|
| `ttl.rs` | `src/ttl.rs` | A TTL never gives expiry 0. A value lives at least its TTL. The clock never goes back. A purge never removes a value a later read can see, also after a restart |
| `keys.rs` | `src/keys.rs` | App keys and plugin keys are disjoint. Plugin keys sort below app keys and below the scan floor. `check_app_key` and `app_floor` give the modelled results |
| `group.rs` | `src/group.rs` | The group-commit check is exact and does not overflow |
| `read_cache.rs` | `src/read_cache.rs` | Each step of the store thread (put, delete, forget, fill, range delete, clear, clock step) keeps every cache entry equal to horton's answer. Thus a cache hit gives the same value as a horton get |

Run all specs:

```sh
cargo xtask verus                         # builds the pinned Verus
VERUS=/path/to/verus VERUS_Z3_PATH=/path/to/z3 cargo xtask verus
```

CI runs the same script in the `verus` job of `.github/workflows/ci.yml`. It uses the pinned Verus release while that release exists. Verus deletes old rolling releases; CI then uses the newest one and prints a warning to move the pin.
