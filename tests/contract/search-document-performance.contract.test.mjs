#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const baseline = readFileSync(
  path.join(ROOT, 'database/ddl/baseline/postgres/0001_search_baseline.sql'),
  'utf8',
);
const migration = readFileSync(
  path.join(
    ROOT,
    'database/migrations/postgres/0002_search_document_performance_indexes.up.sql',
  ),
  'utf8',
);
const provider = readFileSync(
  path.join(
    ROOT,
    'crates/sdkwork-search-provider-postgresql/src/provider.rs',
  ),
  'utf8',
);

// Full-text search requires the derived search_vector trigger; both the fresh
// baseline and the deployed upgrade path must provision it.
for (const sql of [baseline, migration]) {
  assert.match(sql, /CREATE OR REPLACE FUNCTION search_document_update_search_vector\(\)/);
  assert.match(sql, /CREATE TRIGGER search_document_search_vector_trigger/);
  assert.match(sql, /BEFORE INSERT OR UPDATE OF title, body_text ON search_document/);
  assert.match(sql, /idx_search_document_body_trgm/);
  assert.match(sql, /idx_search_document_payload_gin/);
  assert.match(sql, /idx_search_document_scope_updated_active/);
}

// The payload GIN index serves `?` key-existence facet predicates, which
// jsonb_path_ops cannot accelerate.
assert.match(baseline, /ON search_document USING GIN \(payload_json\);/);
assert.doesNotMatch(baseline, /payload_json jsonb_path_ops/);
assert.match(baseline, /SET search_path = pg_catalog/);

// Search must not compute page totals with a window over the entire filtered
// set: total counting is a separate indexed count query.
assert.doesNotMatch(provider, /COUNT\(\*\) OVER\(\) AS/);
assert.match(provider, /SELECT COUNT\(\*\) FROM search_document WHERE \{where_clause\}/);
assert.match(provider, /ORDER BY updated_at DESC, id DESC/);
assert.match(provider, /ORDER BY rank DESC, id DESC/);
assert.match(provider, /filter_keys\.sort\(\)/);

process.stdout.write('search-document-performance.contract.test.mjs passed\n');
