---
name: auditing-web-perimeters
description: Use when auditing or hardening a web application's external security perimeter — HTTP security headers, Content Security Policy, CORS, cookie attributes, CSRF defenses, authentication and session lifecycle, rate limits, file uploads, SSRF protections, or reverse-proxy trust boundaries. Covers defense-in-depth verification against live responses and static config, eliminating misconfiguration gaps before launch.
---

# Auditing web perimeters

## Overview

Web perimeter bugs are rarely exotic exploits — they are missing or misconfigured browser and proxy contracts: an overly permissive CORS reflection, a missing `HttpOnly` or `SameSite` cookie attribute, a CSP weakened by `unsafe-inline`, an `X-Forwarded-For` header trusted from the open internet, or a state-changing route missing CSRF verification. Check both the configuration source and the actual HTTP responses emitted at the edge.

## When to use

- Hardening a web app, API gateway, BFF, or static/WASM frontend before release (`auditing-production-readiness`)
- Reviewing changes to auth middleware, reverse proxies, CDNs, cookies, CORS, or upload endpoints
- Investigating a security header report, cross-origin failure, or session/CSRF defect
- **Not for:** general system threat modeling (`threat-modeling`) or parser/SQL/shell injection inside internal logic (`handling-untrusted-input`).

## Perimeter checklist

| Control | What holds when right | Common failure mode |
|---|---|---|
| Transport & TLS | HTTPS enforced, HSTS set on production origins, secure redirects preserve host allowlist | Open redirect via unvalidated `next`/`returnTo` query parameter |
| CSP & framing | Default-src restrictive, no `unsafe-inline`/`unsafe-eval` scripts unless strictly justified, `frame-ancestors` set | Permissive `*` or `data:` script sources; clickjackable sensitive pages |
| CORS | Explicit origin allowlist; `Access-Control-Allow-Credentials: true` never paired with reflected arbitrary `Origin` or `*` | Regex matching `example.com` unanchored (`evil-example.com` passes) |
| Cookies & sessions | `HttpOnly`, `Secure`, `SameSite=Lax` or `Strict`, session ID rotated on privilege change, bounded expiry | Session token in `localStorage` exposed to any XSS; stale session survives password reset |
| CSRF & Origin | State-changing cookie-authenticated endpoints verify `Origin`/`Referer` and anti-CSRF token; GET/HEAD stay strictly safe | State mutation exposed over GET or missing Origin check on JSON/form POST |
| Proxy trust boundary | Forwarded IP/proto/host headers trusted only from verified proxy hops, stripped at edge | Clients spoof `X-Forwarded-For` to bypass IP rate limits or `X-Forwarded-Host` to poison password-reset links |
| Uploads & downloads | Size caps enforced before buffering, content type validated from bytes not filename, served from isolated origin or `Content-Disposition: attachment` + `X-Content-Type-Options: nosniff` | Uploaded SVG/HTML executed in app origin (stored XSS) |
| Edge rate limits & errors | Auth, password reset, and expensive endpoints rate-limited (`rate-limiting-and-backpressure`); errors return opaque IDs, never stack traces | Unlimited credential stuffing; verbose debug errors leaking internal paths or SQL |

## Verify the live edge, not just application code

Middleware in app code is routinely overridden or stripped by a CDN, ingress controller, load balancer, or static host. Confirm headers, cookies, redirect targets, and error responses against the actual deployed or locally proxied HTTP responses (`confirming-before-claiming-done`).

## Common mistakes

| Symptom | Real cause |
|---|---|
| Security headers present in local dev, missing in production | Reverse proxy or CDN replaced or dropped upstream response headers |
| CORS allowlist accepted attacker domains | Substring or unanchored regex matched `trusted.com.attacker.tld` |
| Rate limiter trivially bypassed | App trusted raw `X-Forwarded-For` header from untrusted external clients |
| Uploaded image executed JavaScript | Allowed SVG uploads rendered inline on the primary app origin |

## Red flags

- Reflecting the request's `Origin` header directly into `Access-Control-Allow-Origin` alongside credentials.
- Auth or payment routes trusting `X-Forwarded-Host` to build external callback URLs.
- Marking a perimeter audit passed from reading middleware code without inspecting actual HTTP response headers.
