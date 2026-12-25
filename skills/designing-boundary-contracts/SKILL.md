---
name: designing-boundary-contracts
description: Use when specifying or changing the contract across a runtime boundary — frontend to backend, service to service, plugin to host, CLI to machine consumer, or worker to queue — where two sides evolve or deploy independently. Covers single-source schemas, consumer-driven contract verification, unknown-field tolerance, explicit null vs absent semantics, error envelope stability, and preventing silent wire drift.
---

# Designing boundary contracts

## Overview

Most integration failures happen in the thin space between two working programs that each pass their own unit tests. One side renames a field, turns a string into an array, treats missing and null identically, or starts emitting an undocumented status code — and the other side silently drops data or crashes in production. Treat every cross-process or cross-language boundary as a versioned, mechanically checked contract.

## When to use

- Defining payloads between UI and server, microservices, plugins and hosts, CLI `--json` outputs, or event producers and consumers
- Seeing mock-backed unit tests stay green while real integration calls fail (`grounding-test-doubles`)
- Preparing to change a field, enum, status code, or error body consumed by code deployed on a different cadence
- **Not for:** general library/function ergonomics (`designing-apis`) or rolling database/storage migrations (`schema-evolution`).

## Five contract invariants

1. **One authoritative schema generates or validates both sides.** Derive types, serializers, and validators from a single schema definition (OpenAPI, JSON Schema, Protobuf, Thrift, WIT, or shared crate/package) rather than hand-mirroring structs in two languages (`keeping-copies-in-sync`).
2. **Distinguish absent, null, and empty explicitly.** On write/patch payloads, missing means "leave unchanged", explicit `null` means "clear" (only where nullable), and `""`/`[]` means "set empty". On read payloads, document whether consumers must tolerate unknown fields and unknown enum variants without crashing (`schema-evolution`).
3. **Stabilize error envelopes alongside happy payloads.** Callers branch on machine-readable error codes, retryability flags, and structured field errors — never on human-readable English error prose (`modeling-errors`). Changing an error shape is a breaking contract change.
4. **Verify contracts with captured real fixtures and round-trip tests.** Test both producer serialization and consumer deserialization against the exact same golden wire payloads, including unknown extra fields, missing optional fields, extreme numeric values (`validating-numeric-input`), and error responses.
5. **Make breaking changes impossible to miss.** Add a CI diff check over the published schema or golden contract fixtures so removing a required field, narrowing an enum, or changing a field type fails the build unless a new version/endpoint is explicitly introduced.

## Common mistakes

| Symptom | Real cause |
|---|---|
| Backend and frontend unit tests both passed; prod broke on deploy | Each side tested against its own hand-written mock instead of a shared contract |
| Mobile or older client crashed when server added a new enum value | Consumer used exhaustive deserialization with no unknown-variant fallback |
| PATCH request wiped optional profile fields | Deserializer collapsed omitted JSON keys into `null` / zero defaults |
| Client broke when error message wording was polished | Client parsed error prose instead of a stable machine error code |

## Red flags

- Hand-maintaining duplicate request/response types in two languages with no schema check between them.
- Testing a client solely against hand-typed JSON stubs that were never produced by the real server.
- Returning raw framework exception text as the API error contract.
