-- sdkwork:migration
-- id: 0002_search_document_performance_indexes
-- engine: postgres
-- module: sdkwork-search
-- purpose: Restore and harden search_document query performance on deployed
--   databases: auto-populate search_vector (full-text search was unmatched
--   without the trigger), add GIN indexes for body trigram/substring search
--   and payload presence facets, and add the partial scope order index for
--   the default list/count path. Also backfill derived search_vector values
--   for existing live rows.
-- reversible: false
-- rollback: forward-fix (recreate the trigger/indexes; search_vector is
--   derived data that can be rebuilt)
-- transactional: false
-- lock: share-update-exclusive (concurrent index builds; does not block
--   reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 30min
--
-- Run each statement outside a transaction (CREATE INDEX CONCURRENTLY is
-- rejected inside one). An interrupted build may leave an invalid index; drop
-- that exact invalid index and rerun instead of relying on IF NOT EXISTS.

SET lock_timeout = '5s';
SET statement_timeout = '30min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_search_document_payload_gin
    ON search_document USING GIN (payload_json);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_search_document_body_trgm
    ON search_document USING GIN (body_text gin_trgm_ops);

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_search_document_scope_updated_active
    ON search_document (tenant_id, organization_id, index_key, updated_at DESC, id DESC)
    WHERE deleted_at IS NULL;

CREATE OR REPLACE FUNCTION search_document_update_search_vector()
RETURNS TRIGGER AS $$
BEGIN
    NEW.search_vector :=
        to_tsvector('pg_catalog.english',
            coalesce(NEW.title, '') || ' ' || coalesce(NEW.body_text, ''));
    RETURN NEW;
END;
$$ LANGUAGE plpgsql
SET search_path = pg_catalog;

DROP TRIGGER IF EXISTS search_document_search_vector_trigger ON search_document;
CREATE TRIGGER search_document_search_vector_trigger
    BEFORE INSERT OR UPDATE OF title, body_text ON search_document
    FOR EACH ROW
    EXECUTE FUNCTION search_document_update_search_vector();

UPDATE search_document
SET search_vector = to_tsvector(
        'pg_catalog.english',
        coalesce(title, '') || ' ' || coalesce(body_text, '')
    )
WHERE search_vector IS NULL
  AND deleted_at IS NULL;
