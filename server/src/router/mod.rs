use axum::{
    middleware,
    routing::get,
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{
    handlers::{health, hibp, kdbx},
    middleware::require_auth,
    state::AppState,
};

pub fn build(state: AppState) -> Router {
    let authed = Router::new()
        .route("/kdbx",   get(kdbx::get_kdbx)
                              .put(kdbx::put_kdbx)
                              .delete(kdbx::delete_kdbx))
        .route("/status",       get(kdbx::get_status))
        .route("/hibp/:prefix", get(hibp::hibp_proxy))
        // Module info for the web UI (demo flag).
        .route("/settings", get(|axum::extract::State(s): axum::extract::State<AppState>| async move {
            axum::Json(serde_json::json!({ "module": "keestore", "demo": s.settings.demo_mode }))
        }))
        .layer(middleware::from_fn_with_state(state.clone(), crate::demo::demo_guard))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth))
        .with_state(state.clone());

    let system = Router::new()
        .route("/health", get(health::health))
        .with_state(state);

    Router::new()
        .merge(system)
        .nest("/", authed)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}
