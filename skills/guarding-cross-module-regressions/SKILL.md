---
name: guarding-cross-module-regressions
description: Use when changing a shared type, utility, schema, config key, hook, or cross-cutting invariant that multiple modules, crates, packages, or services depend on — finding every direct and indirect consumer, checking non-obvious runtime/string/config coupling, verifying downstream builds and tests, and preventing "fixed module A, silently broke module B" regressions before landing.
---

# Guarding cross-module regressions

## Overview

Single-module unit tests only see the module you edited. The nastiest regressions happen when a clean, well-tested change in a shared core alters a default, ordering, error variant, serialization format, or side effect that a distant sibling module quietly depended on. Before changing shared code, map its real blast radius and verify downstream consumers — not just the edited package.

## When to use

- Editing a shared library, common utility, domain type, enum, parser, config loader, schema, or build script (`mapping-dependencies`)
- Modifying a contract consumed by multiple packages, workspaces, apps, or platforms
- Seeing a regression appear in an untouched module after a seemingly local change
- **Not for:** refactoring strictly private internals inside one encapsulated module (`refactoring-safely`) or finding which past commit broke something (`bisecting-failures`).

## Cross-module guard protocol

1. **Map both compile-time and runtime consumers first.** Use static dependency graphs and compiler references to find direct importers, then run a repository-wide text search for string keys, config names, CLI flags, env vars, wire field names, and dynamic dispatch paths that compilers cannot see (`orienting-in-unfamiliar-code`).
2. **Classify the kind of change by hidden blast radius:**
   - **Signature / type change:** compiler catches typed callers; audit untyped/FFI/JSON/template callers manually.
   - **Behavioral / semantic change (ordering, defaults, rounding, error shape, timing):** compiler catches *nothing*; inspect every caller's assumptions explicitly.
   - **Enum / union expansion:** locate every wildcard match (`_ =>`, `default:`, `else:`) that will silently swallow the new variant (`mapping-dependencies`).
3. **Run the workspace / downstream test suite, not just the local crate or package.** If full workspace verification is expensive, run at minimum: (a) the changed module's tests, (b) every direct dependent module's tests, and (c) one end-to-end integration boundary crossing them (`choosing-test-scope`).
4. **Pin the cross-module invariant with a contract or integration test.** Whenever a distant consumer broke because of an undocumented assumption, add a small test asserting that cross-module contract explicitly (`designing-boundary-contracts`) so the next edit fails loudly on the first run.

## Common mistakes

| Symptom | Real cause |
|---|---|
| `cargo test -p core` passed; CI failed on `app` and `web` | Only tested the edited crate instead of workspace dependents |
| New enum variant silently hit a wildcard `default:` branch in billing | Compiler did not flag non-exhaustive catch-all match in a sibling module |
| Renamed JSON field updated backend and unit tests; mobile client broke | Only checked compile-time callers inside one language |

## Red flags

- Changing a shared helper's return ordering, error message, or default value and running only that helper's own unit tests.
- Assuming "it compiled" means cross-module behavior is preserved.
- Leaving a wildcard fallback branch unaudited after adding a new variant to a shared enum.
