//! Demo mode (`KUBUNO_DEMO_MODE=1`, set by the core on a public demo instance).
//!
//! The vault is end-to-end encrypted (a KDBX file the server cannot read), so
//! no sample entries can be seeded server side. The only outbound call of the
//! module is the breach check (`/hibp/:prefix`, HaveIBeenPwned): in the demo it
//! is refused with 403 `DEMO_DISABLED` and `AppState::instance` reports
//! `enable_hibp = false`.

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use crate::state::AppState;

/// Message shown by every refusal.
pub const DEMO_DISABLED_MESSAGE: &str = "Disabled in the demo";

/// `true` when the demo forbids `path` (path as the module routes it).
pub fn is_blocked(path: &str) -> bool {
    let p = path
        .strip_prefix("/api/v1/keestore")
        .or_else(|| path.strip_prefix("/keestore").filter(|r| r.starts_with('/')))
        .unwrap_or(path);
    p == "/hibp" || p.starts_with("/hibp/")
}

/// Layer refusing the requests of [`is_blocked`] when the demo is on.
pub async fn demo_guard(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if state.settings.demo_mode && is_blocked(req.uri().path()) {
        tracing::info!(path = %req.uri().path(), "Demo mode: request refused");
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "DEMO_DISABLED", "message": DEMO_DISABLED_MESSAGE, "demo": true })),
        )
            .into_response();
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breach_check_is_refused() {
        assert!(is_blocked("/hibp/ABCDE"));
        assert!(is_blocked("/api/v1/keestore/hibp/ABCDE"));
    }

    #[test]
    fn vault_stays_open() {
        assert!(!is_blocked("/kdbx"));
        assert!(!is_blocked("/status"));
        assert!(!is_blocked("/hibpx"));
    }
}
