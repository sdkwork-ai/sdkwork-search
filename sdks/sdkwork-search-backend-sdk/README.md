# SDKWork Search Backend SDK

This SDK family is generated from the `sdkwork-search-backend-api` authority contract for `/backend/v3/api`.

## Contract

- SDK family: `sdkwork-search-backend-sdk`
- API authority: `sdkwork-search-backend-api`
- API prefix: `/backend/v3/api`
- Audience: backend console, operators, control plane, and admin integrations
- Auth mode: `Authorization: Bearer <auth_token>` plus `Access-Token: <access_token>` for protected operations
- Request context: server middleware resolves `BackendRequestContext`; clients must not send `X-Request-Id`

## Generation

Run from the `sdkwork-search` repository root:

```powershell
node .\sdks\materialize-search-v3-openapi-boundaries.mjs
.\sdks\sdkwork-search-backend-sdk\bin\generate-sdk.ps1 -Languages typescript
```

The wrapper calls `..\sdkwork-sdk-generator\bin\sdkgen.js` with `--standard-profile sdkwork-v3`.


## SDKWork Documentation Contract

Domain: intelligence
Capability: search-backend-sdk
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
<!-- sdkwork-docs:hash=edab1706311f8273a89a920a43f6ef027cb64a9962bfecbdef4f5983f4816244 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Search Backend API |
| SDK family | `sdkwork-search-backend-sdk` |
| SDK owner | `sdkwork-search` |
| API authority | `sdkwork-search-backend-api` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `search.indexes` | `list` | `GET /backend/v3/api/search/indexes` | dual-token | `search.indexes.list` | List search indexes for backend administration. |
| `search.indexes` | `create` | `POST /backend/v3/api/search/indexes` | dual-token | `search.indexes.create` | Create a search index. |
| `search.indexes` | `update` | `PATCH /backend/v3/api/search/indexes/{indexId}` | dual-token | `search.indexes.update` | Update a search index. |
| `search.indexes` | `delete` | `DELETE /backend/v3/api/search/indexes/{indexId}` | dual-token | `search.indexes.delete` | Delete a search index. |
| `search.documents` | `update` | `PUT /backend/v3/api/search/indexes/{indexId}/documents/{documentId}` | dual-token | `search.documents.update` | Upsert a document into a search index. |
| `search.documents` | `delete` | `DELETE /backend/v3/api/search/indexes/{indexId}/documents/{documentId}` | dual-token | `search.documents.delete` | Delete a document from a search index. |
| `search.documents` | `bulkUpsert` | `POST /backend/v3/api/search/indexes/{indexId}/documents/bulk_upsert` | dual-token | `search.documents.bulkUpsert` | Bulk upsert documents into a search index. |
| `search.synonyms` | `list` | `GET /backend/v3/api/search/synonyms` | dual-token | `search.synonyms.list` | List search synonyms for backend administration. |
| `search.synonyms` | `create` | `POST /backend/v3/api/search/synonyms` | dual-token | `search.synonyms.create` | Create a search synonym. |
| `search.synonyms` | `delete` | `DELETE /backend/v3/api/search/synonyms/{synonymId}` | dual-token | `search.synonyms.delete` | Delete a search synonym. |
| `search.rankingProfiles` | `list` | `GET /backend/v3/api/search/ranking_profiles` | dual-token | `search.rankingProfiles.list` | List search ranking profiles. |
| `search.rankingProfiles` | `create` | `POST /backend/v3/api/search/ranking_profiles` | dual-token | `search.rankingProfiles.create` | Create a search ranking profile. |
| `search.rankingProfiles` | `update` | `PATCH /backend/v3/api/search/ranking_profiles/{profileId}` | dual-token | `search.rankingProfiles.update` | Update a search ranking profile. |
| `search.recommendationStrategies` | `list` | `GET /backend/v3/api/search/recommendation_strategies` | dual-token | `search.recommendationStrategies.list` | List search recommendation strategies. |
| `search.recommendationStrategies` | `create` | `POST /backend/v3/api/search/recommendation_strategies` | dual-token | `search.recommendationStrategies.create` | Create a search recommendation strategy. |
| `search.recommendationStrategies` | `update` | `PATCH /backend/v3/api/search/recommendation_strategies/{strategyId}` | dual-token | `search.recommendationStrategies.update` | Update a search recommendation strategy. |
| `search.promotions` | `list` | `GET /backend/v3/api/search/promotions` | dual-token | `search.promotions.list` | List search promotions. |
| `search.promotions` | `create` | `POST /backend/v3/api/search/promotions` | dual-token | `search.promotions.create` | Create a search promotion. |
| `search.promotions` | `update` | `PATCH /backend/v3/api/search/promotions/{promotionId}` | dual-token | `search.promotions.update` | Update a search promotion. |
| `search.promotions` | `delete` | `DELETE /backend/v3/api/search/promotions/{promotionId}` | dual-token | `search.promotions.delete` | Delete a search promotion. |
| `search.embeddingJobs` | `list` | `GET /backend/v3/api/search/embedding_jobs` | dual-token | `search.embeddingJobs.list` | List semantic embedding jobs. |
| `search.embeddingJobs` | `create` | `POST /backend/v3/api/search/embedding_jobs` | dual-token | `search.embeddingJobs.create` | Create a semantic embedding job. |
| `search.embeddingJobs` | `retry` | `POST /backend/v3/api/search/embedding_jobs/{jobId}/retry` | dual-token | `search.embeddingJobs.retry` | Retry a semantic embedding job. |
| `search.abExperiments` | `list` | `GET /backend/v3/api/search/ab_experiments` | dual-token | `search.abExperiments.list` | List search A/B experiments. |
| `search.abExperiments` | `create` | `POST /backend/v3/api/search/ab_experiments` | dual-token | `search.abExperiments.create` | Create a search A/B experiment. |
| `search.abExperiments` | `update` | `PATCH /backend/v3/api/search/ab_experiments/{experimentId}` | dual-token | `search.abExperiments.update` | Update a search A/B experiment. |
| `search.abExperiments` | `create` | `POST /backend/v3/api/search/ab_experiments/{experimentId}/assignments` | dual-token | `search.abExperiments.create` | Assign a subject to a search A/B experiment variant. |
| `search.jobs.rebuild` | `rebuild` | `POST /backend/v3/api/search/jobs/rebuild` | dual-token | `search.jobs.rebuild.rebuild` | Create a search index rebuild job. |
| `search.analytics.overview` | `retrieve` | `GET /backend/v3/api/search/analytics/overview` | dual-token | `search.analytics.overview.retrieve` | Retrieve search analytics overview. |
| `search.providers` | `list` | `GET /backend/v3/api/search/providers` | dual-token | `search.providers.list` | List configured search providers. |
| `search.providers` | `create` | `POST /backend/v3/api/search/providers` | dual-token | `search.providers.create` | Create a search provider configuration. |
| `search.providers` | `update` | `PATCH /backend/v3/api/search/providers/{providerId}` | dual-token | `search.providers.update` | Update a search provider configuration. |
| `search.providers.healthChecks` | `create` | `POST /backend/v3/api/search/providers/{providerId}/health_checks` | dual-token | `search.providers.healthChecks.create` | Run a search provider health check. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/search-backend-sdk` | `npm install @sdkwork/search-backend-sdk` | `sdkwork-search-backend-sdk-typescript` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [search-backend-sdk-integration/SKILL.md](skills/search-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-search-backend-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
