# SDKWork Search App SDK

This SDK family is generated from the `sdkwork-search-app-api` authority contract for `/app/v3/api`.

## Contract

- SDK family: `sdkwork-search-app-sdk`
- API authority: `sdkwork-search-app-api`
- API prefix: `/app/v3/api`
- Audience: app, desktop, mobile, H5, and user-facing clients
- Auth mode: `Authorization: Bearer <auth_token>` plus `Access-Token: <access_token>` for protected operations
- Request context: server middleware resolves `AppRequestContext`; clients must not send `X-Request-Id`

## Generation

Run from the `sdkwork-search` repository root:

```powershell
node .\sdks\materialize-search-v3-openapi-boundaries.mjs
.\sdks\sdkwork-search-app-sdk\bin\generate-sdk.ps1 -Languages typescript
```

The wrapper calls `..\sdkwork-sdk-generator\bin\sdkgen.js` with `--standard-profile sdkwork-v3`.


## SDKWork Documentation Contract

Domain: intelligence
Capability: search-app-sdk
Package type: sdk-family
Status: standard

### Public API

Public exports are declared in `specs/component.spec.json` under `contracts.publicExports`.

### Required SDK Surface

- None declared in `specs/component.spec.json`.

### Configuration

Configuration keys and runtime entrypoints are declared in `specs/component.spec.json`.

### SaaS/Private/Local Behavior

This module follows the canonical standards linked from `specs/component.spec.json`, including deployment and runtime configuration rules where applicable.

### Security

Do not add secrets, live tokens, manual auth headers, or app-local credential handling to this module.

### Extension Points

Extension points are limited to declared public exports, runtime entrypoints, SDK clients, events, and config keys.

### Verification

- `powershell -NoProfile -Command "Get-Content specs/component.spec.json -Raw | ConvertFrom-Json | Out-Null"`

### Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=32e438a57178b2e6d37e92853944c0184d47c8997da10d5bb9c49ba036fd2369 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Search App API |
| SDK family | `sdkwork-search-app-sdk` |
| SDK owner | `sdkwork-search` |
| API authority | `sdkwork-search-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `search.queries` | `create` | `POST /app/v3/api/search/queries` | dual-token | `search.queries.create` | Create a search query. |
| `search.indexes` | `list` | `GET /app/v3/api/search/indexes` | dual-token | `search.indexes.list` | List search indexes visible to the current app principal. |
| `search.suggestions` | `list` | `GET /app/v3/api/search/suggestions` | dual-token | `search.suggestions.list` | List search suggestions for app clients. |
| `search.recommendations` | `create` | `POST /app/v3/api/search/recommendations` | dual-token | `search.recommendations.create` | Create an explainable recommendation response. |
| `search.promotions` | `create` | `POST /app/v3/api/search/promotions` | dual-token | `search.promotions.create` | Create a promotion delivery response for an app placement. |
| `search.events` | `create` | `POST /app/v3/api/search/events` | dual-token | `search.events.create` | Record a search or recommendation feedback event. |
| `search.recentQueries` | `list` | `GET /app/v3/api/search/recent_queries` | dual-token | `search.recentQueries.list` | List recent search queries for the current app principal. |
| `search.semanticQueries` | `create` | `POST /app/v3/api/search/semantic_queries` | dual-token | `search.semanticQueries.create` | Create a semantic search query with lexical fallback. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/search-app-sdk` | `npm install @sdkwork/search-app-sdk` | `sdkwork-search-app-sdk-typescript` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [search-app-sdk-integration/SKILL.md](skills/search-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-search-app-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
