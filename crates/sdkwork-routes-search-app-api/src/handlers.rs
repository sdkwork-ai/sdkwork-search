//! Thin HTTP adapters for search app-api (`WEB_BACKEND_SPEC.md` §2).
//!
//! Handlers 是薄适配器：解析请求 -> 调用 service -> 将结果/错误映射为 HTTP 响应。
//! 业务规则全部位于 service 层，handler 不持有任何业务逻辑。

use crate::state::SearchAppState;
use axum::extract::{Extension, Query, State};
use axum::http::StatusCode;
use axum::Json;
use sdkwork_search_provider_spi::{
    SearchProviderContext, SearchQuery, SearchSuggestionQuery, SemanticSearchQuery,
};
use sdkwork_search_provider_spi::context::SearchDataScope;
use sdkwork_search_recommendation_service::domain::RecommendationStrategyType;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// handler 统一返回类型：成功为 JSON body，失败为 (状态码, JSON error body)。
type HandlerResult = Result<Json<Value>, (StatusCode, Json<Value>)>;

fn provider_context(
    context: Option<&sdkwork_web_core::WebRequestContext>,
) -> Result<SearchProviderContext, (StatusCode, Json<Value>)> {
    let unauthorized = |message: &str| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": message })),
        )
    };
    let context = context.ok_or_else(|| unauthorized("authenticated request context is required"))?;
    let principal = context
        .principal
        .as_ref()
        .ok_or_else(|| unauthorized("authenticated principal is required"))?;
    let tenant_id: i64 = principal
        .tenant_id()
        .trim()
        .parse()
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(|| unauthorized("tenant scope is not numeric"))?;
    // Canonical numeric organization scope: string-plane enterprise ids
    // (`iamorg-<uuid>`) project deterministically to their own scope.
    let organization_id = sdkwork_utils_rust::organization_scope_id(principal.organization_id())
        .and_then(|value| i64::try_from(value).ok())
        .unwrap_or(0);
    let user_id = principal
        .user_id()
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|value| *value > 0);
    Ok(SearchProviderContext::builder()
        .tenant_id(tenant_id)
        .organization_id(organization_id)
        .user_id(user_id)
        .app_id(principal.app_id().to_string())
        .session_id(principal.session_id().unwrap_or_default().to_string())
        .request_id(context.request_id.0.clone())
        .trace_id(context.trace_id.clone().unwrap_or_default())
        .data_scope(if organization_id != 0 {
            SearchDataScope::Organization
        } else {
            SearchDataScope::Tenant
        })
        .permissions(principal.scopes.permission_scope.clone())
        .build())
}

/// 将 service 错误映射为 HTTP 500 响应，body 为 `{"error": message}`。
fn service_error<E: std::fmt::Display>(err: E) -> (StatusCode, Json<Value>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "error": err.to_string() })),
    )
}

/// 将可序列化结果包装为 JSON 成功响应。
fn ok_json<T: serde::Serialize>(value: T) -> Json<Value> {
    Json(serde_json::to_value(value).unwrap_or_else(|_| json!({})))
}

/// `POST /app/v3/api/search/queries` — 执行一次搜索查询。
pub(crate) async fn create_search_query(
    State(state): State<SearchAppState>,
    context: Option<Extension<sdkwork_web_core::WebRequestContext>>,

    Json(mut body): Json<SearchQuery>,
) -> HandlerResult {
    let ctx = provider_context(context.as_deref())?;
    // 租户/组织上下文来自 request context，而非请求体。
    body.tenant_id = ctx.tenant_id;
    body.organization_id = ctx.organization_id;
    let response = state
        .query_service
        .execute_query(&ctx, body)
        .await
        .map_err(service_error)?;
    Ok(ok_json(response))
}

/// `GET /app/v3/api/search/indexes` — 列出当前租户可用的索引。
pub(crate) async fn list_search_indexes(
    State(state): State<SearchAppState>,
    context: Option<Extension<sdkwork_web_core::WebRequestContext>>,
) -> HandlerResult {
    let ctx = provider_context(context.as_deref())?;
    let indexes = state
        .indexing_service
        .list_indexes(&ctx)
        .await
        .map_err(service_error)?;
    Ok(Json(json!({ "indexes": indexes })))
}

/// `GET /app/v3/api/search/suggestions` — 获取搜索补全建议。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SuggestionParams {
    index_key: String,
    prefix: String,
    #[serde(default = "default_suggestion_limit", rename = "page_size")]
    page_size: u32,
}

fn default_suggestion_limit() -> u32 {
    10
}

pub(crate) async fn list_search_suggestions(
    State(state): State<SearchAppState>,
    context: Option<Extension<sdkwork_web_core::WebRequestContext>>,

    Query(params): Query<SuggestionParams>,
) -> HandlerResult {
    let ctx = provider_context(context.as_deref())?;
    let query = SearchSuggestionQuery {
        tenant_id: ctx.tenant_id,
        organization_id: ctx.organization_id,
        index_key: params.index_key,
        prefix: params.prefix,
        page_size: params.page_size,
        filters: Default::default(),
    };
    let response = state
        .query_service
        .get_suggestions(&ctx, query)
        .await
        .map_err(service_error)?;
    Ok(ok_json(response))
}

/// `POST /app/v3/api/search/recommendations` — 创建推荐请求。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateRecommendationBody {
    strategy: RecommendationStrategyType,
    user_id: String,
    index_key: String,
    #[serde(default = "default_recommendation_limit", rename = "page_size")]
    page_size: u32,
}

fn default_recommendation_limit() -> u32 {
    10
}

pub(crate) async fn create_search_recommendation(
    State(state): State<SearchAppState>,
    context: Option<Extension<sdkwork_web_core::WebRequestContext>>,

    Json(body): Json<CreateRecommendationBody>,
) -> HandlerResult {
    let ctx = provider_context(context.as_deref())?;
    // The recommendation target user is the authenticated principal;
    // a body `userId` never widens the subject.
    let user_id = ctx.user_id.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "authenticated user scope is required" })),
        )
    })?;
    let response = state
        .recommendation_service
        .recommend(
            &ctx,
            body.strategy,
            user_id,
            &body.index_key,
            body.page_size,
        )
        .await
        .map_err(service_error)?;
    Ok(ok_json(response))
}

/// `POST /app/v3/api/search/promotions` — 投递一条 promotion。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreatePromotionDeliveryBody {
    promotion_id: String,
    user_id: String,
}

pub(crate) async fn create_search_promotion_delivery(
    State(state): State<SearchAppState>,
    context: Option<Extension<sdkwork_web_core::WebRequestContext>>,

    Json(body): Json<CreatePromotionDeliveryBody>,
) -> HandlerResult {
    let ctx = provider_context(context.as_deref())?;
    // The promotion delivery target is the authenticated principal.
    let user_id = ctx.user_id.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "authenticated user scope is required" })),
        )
    })?;
    let response = state
        .promotion_service
        .deliver_promotion(&ctx, &body.promotion_id, user_id)
        .await
        .map_err(service_error)?;
    Ok(ok_json(response))
}

/// `POST /app/v3/api/search/events` — 记录用户事件。
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SearchUserEventBody {
    event_type: String,
    index_id: Option<String>,
    document_id: Option<String>,
    query_text: Option<String>,
    result_position: Option<u32>,
    metadata: Option<serde_json::Value>,
}

pub(crate) async fn create_search_user_event(
    State(state): State<SearchAppState>,
    context: Option<Extension<sdkwork_web_core::WebRequestContext>>,

    Json(body): Json<SearchUserEventBody>,
) -> HandlerResult {
    let ctx = provider_context(context.as_deref())?;
    let payload = serde_json::to_value(&body).unwrap_or_default();
    state
        .query_service
        .record_user_event(&ctx, &body.event_type, &payload)
        .await
        .map_err(service_error)?;
    Ok(Json(json!({ "accepted": true })))
}

/// `GET /app/v3/api/search/recent_queries` — 列出最近查询记录。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecentQueriesParams {
    #[serde(default = "default_recent_limit", rename = "page_size")]
    page_size: u32,
}

fn default_recent_limit() -> u32 {
    10
}

pub(crate) async fn list_search_recent_queries(
    State(state): State<SearchAppState>,
    context: Option<Extension<sdkwork_web_core::WebRequestContext>>,

    Query(params): Query<RecentQueriesParams>,
) -> HandlerResult {
    let ctx = provider_context(context.as_deref())?;
    let queries = state
        .query_service
        .list_recent_queries(&ctx, params.page_size)
        .await
        .map_err(service_error)?;
    Ok(Json(json!({ "queries": queries })))
}

/// `POST /app/v3/api/search/semantic_queries` — 执行一次语义搜索。
pub(crate) async fn create_search_semantic_query(
    State(state): State<SearchAppState>,
    context: Option<Extension<sdkwork_web_core::WebRequestContext>>,

    Json(mut body): Json<SemanticSearchQuery>,
) -> HandlerResult {
    let ctx = provider_context(context.as_deref())?;
    body.tenant_id = ctx.tenant_id;
    body.organization_id = ctx.organization_id;
    let response = state
        .query_service
        .execute_semantic(&ctx, body)
        .await
        .map_err(service_error)?;
    Ok(ok_json(response))
}
