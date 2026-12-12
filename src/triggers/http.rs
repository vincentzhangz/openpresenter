use super::Action;
use axum::{
    Router,
    extract::{Path, State},
    response::Json,
    routing::{get, post},
};
use serde_json::{Value, json};
use tokio::sync::{mpsc::Sender, oneshot};

/// One HTTP route the remote control surface serves.
///
/// The triggers panel lists these so the operator can configure a controller
/// from the same list the server serves. The action is carried here as well:
/// the test that drives every route reads it, so a route that is listed but
/// not wired cannot pass.
#[derive(Debug, Clone, Copy)]
pub struct RouteInfo {
    pub method: &'static str,
    pub path: &'static str,
    pub what: &'static str,
    /// The action the route sends, or `None` for a route that only reports.
    pub action: Option<fn() -> Action>,
}

/// The HTTP routes served by [`serve`].
///
/// The long `/api/…` names are the app's own; the `/action/…` and short names
/// are the ones the configuration guide and a hand-written controller use, so
/// both are served. A route in this list is a route that works.
pub const ROUTES: &[RouteInfo] = &[
    RouteInfo {
        method: "GET",
        path: "/api/status",
        what: "Health check",
        action: None,
    },
    RouteInfo {
        method: "POST",
        path: "/api/slides/next",
        what: "Next slide",
        action: Some(|| Action::NextSlide),
    },
    RouteInfo {
        method: "POST",
        path: "/api/slides/prev",
        what: "Previous slide",
        action: Some(|| Action::PrevSlide),
    },
    RouteInfo {
        method: "POST",
        path: "/api/slides/goto/{index}",
        what: "Go to slide by index",
        action: Some(|| Action::GotoSlide(1)),
    },
    RouteInfo {
        method: "POST",
        path: "/api/black/{on}",
        what: "Black screen on/off",
        action: Some(|| Action::BlackScreen(true)),
    },
    RouteInfo {
        method: "POST",
        path: "/api/clear",
        what: "Clear output",
        action: Some(|| Action::ClearOutput),
    },
    RouteInfo {
        method: "POST",
        path: "/api/timer/start",
        what: "Start timer",
        action: Some(|| Action::StartTimer),
    },
    RouteInfo {
        method: "POST",
        path: "/api/timer/stop",
        what: "Stop timer",
        action: Some(|| Action::StopTimer),
    },
    RouteInfo {
        method: "POST",
        path: "/api/timer/reset",
        what: "Reset timer",
        action: Some(|| Action::ResetTimer),
    },
    // The names the configuration guide prints, and the short names a
    // controller is usually configured with.
    RouteInfo {
        method: "POST",
        path: "/action/next",
        what: "Next slide (alias)",
        action: Some(|| Action::NextSlide),
    },
    RouteInfo {
        method: "POST",
        path: "/action/prev",
        what: "Previous slide (alias)",
        action: Some(|| Action::PrevSlide),
    },
    RouteInfo {
        method: "POST",
        path: "/action/slide/{index}",
        what: "Go to slide (alias)",
        action: Some(|| Action::GotoSlide(1)),
    },
    RouteInfo {
        method: "POST",
        path: "/action/black/{on}",
        what: "Black screen (alias)",
        action: Some(|| Action::BlackScreen(true)),
    },
    RouteInfo {
        method: "POST",
        path: "/action/clear",
        what: "Clear output (alias)",
        action: Some(|| Action::ClearOutput),
    },
    RouteInfo {
        method: "POST",
        path: "/next",
        what: "Next slide (short)",
        action: Some(|| Action::NextSlide),
    },
    RouteInfo {
        method: "POST",
        path: "/prev",
        what: "Previous slide (short)",
        action: Some(|| Action::PrevSlide),
    },
    RouteInfo {
        method: "POST",
        path: "/slide/{index}",
        what: "Go to slide (short)",
        action: Some(|| Action::GotoSlide(1)),
    },
];

/// The router the remote control surface serves.
///
/// It is built here rather than inside [`serve`] so the test that drives every
/// listed route can ask the same router the listener uses.
pub fn router(tx: Sender<Action>) -> Router {
    Router::new()
        .route("/api/status", get(status))
        .route("/api/slides/next", post(next_slide))
        .route("/api/slides/prev", post(prev_slide))
        .route("/api/slides/goto/{index}", post(goto_slide))
        .route("/api/black/{on}", post(black_screen))
        .route("/api/clear", post(clear_output))
        .route("/api/timer/start", post(timer_start))
        .route("/api/timer/stop", post(timer_stop))
        .route("/api/timer/reset", post(timer_reset))
        .route("/action/next", post(next_slide))
        .route("/action/prev", post(prev_slide))
        .route("/action/slide/{index}", post(goto_slide))
        .route("/action/black/{on}", post(black_screen))
        .route("/action/clear", post(clear_output))
        .route("/next", post(next_slide))
        .route("/prev", post(prev_slide))
        .route("/slide/{index}", post(goto_slide))
        .with_state(tx)
}

/// Bind the listener before the server is spawned.
///
/// A port that is taken is reported to the operator here, while the panel can
/// still be told; a task that binds on its own would die after the panel had
/// already said the server was running.
pub fn bind(port: u16) -> std::io::Result<std::net::TcpListener> {
    let listener = std::net::TcpListener::bind(("0.0.0.0", port))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

/// Serve the remote control surface on an already-bound listener.
pub async fn serve(
    listener: std::net::TcpListener,
    tx: Sender<Action>,
    shutdown: oneshot::Receiver<()>,
) -> anyhow::Result<()> {
    let listener = tokio::net::TcpListener::from_std(listener)?;
    axum::serve(listener, router(tx))
        .with_graceful_shutdown(async move {
            let _ = shutdown.await;
        })
        .await?;
    Ok(())
}

async fn status() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

async fn next_slide(State(tx): State<Sender<Action>>) -> Json<Value> {
    let _ = tx.send(Action::NextSlide).await;
    Json(json!({"action": "next"}))
}

async fn prev_slide(State(tx): State<Sender<Action>>) -> Json<Value> {
    let _ = tx.send(Action::PrevSlide).await;
    Json(json!({"action": "prev"}))
}

async fn goto_slide(Path(index): Path<usize>, State(tx): State<Sender<Action>>) -> Json<Value> {
    let _ = tx.send(Action::GotoSlide(index)).await;
    Json(json!({"action": "goto", "index": index}))
}

fn parse_on_param(s: &str) -> bool {
    matches!(s, "true" | "1" | "on")
}

async fn black_screen(Path(on): Path<String>, State(tx): State<Sender<Action>>) -> Json<Value> {
    let black = parse_on_param(&on);
    let _ = tx.send(Action::BlackScreen(black)).await;
    Json(json!({"action": "black", "value": black}))
}

async fn clear_output(State(tx): State<Sender<Action>>) -> Json<Value> {
    let _ = tx.send(Action::ClearOutput).await;
    Json(json!({"action": "clear"}))
}

async fn timer_start(State(tx): State<Sender<Action>>) -> Json<Value> {
    let _ = tx.send(Action::StartTimer).await;
    Json(json!({"action": "timer_start"}))
}

async fn timer_stop(State(tx): State<Sender<Action>>) -> Json<Value> {
    let _ = tx.send(Action::StopTimer).await;
    Json(json!({"action": "timer_stop"}))
}

async fn timer_reset(State(tx): State<Sender<Action>>) -> Json<Value> {
    let _ = tx.send(Action::ResetTimer).await;
    Json(json!({"action": "timer_reset"}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use std::time::Duration;
    use tower::ServiceExt;

    /// A listed path with its placeholders filled in, so the route can be
    /// driven the way a controller drives it.
    fn concrete(path: &str) -> String {
        path.replace("{index}", "1").replace("{on}", "true")
    }

    #[tokio::test]
    async fn every_listed_route_is_served_and_sends_its_action() {
        for route in ROUTES {
            let (tx, mut rx) = tokio::sync::mpsc::channel(4);
            let path = concrete(route.path);
            let response = router(tx)
                .oneshot(
                    Request::builder()
                        .method(route.method)
                        .uri(&path)
                        .body(Body::empty())
                        .expect("the request builds"),
                )
                .await
                .expect("the router answers");

            assert_eq!(
                response.status(),
                StatusCode::OK,
                "{} {} is listed but not served",
                route.method,
                path
            );

            match route.action {
                Some(expected) => {
                    let action = tokio::time::timeout(Duration::from_millis(200), rx.recv())
                        .await
                        .unwrap_or_else(|_| panic!("{} {} sent no action", route.method, path))
                        .expect("the route sends an action");
                    assert_eq!(
                        action,
                        expected(),
                        "{} {} sends the wrong action",
                        route.method,
                        path
                    );
                }
                None => {
                    assert!(
                        rx.try_recv().is_err(),
                        "{} {} sends an action it should not",
                        route.method,
                        path
                    );
                }
            }
        }
    }

    #[tokio::test]
    async fn a_route_that_is_not_listed_is_not_served() {
        let (tx, _rx) = tokio::sync::mpsc::channel(1);
        let response = router(tx)
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/not/a/route")
                    .body(Body::empty())
                    .expect("the request builds"),
            )
            .await
            .expect("the router answers");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn parse_on_recognises_true_values() {
        assert!(parse_on_param("true"));
        assert!(parse_on_param("1"));
        assert!(parse_on_param("on"));
    }

    #[test]
    fn parse_on_rejects_false_values() {
        assert!(!parse_on_param("false"));
        assert!(!parse_on_param("0"));
        assert!(!parse_on_param("off"));
        assert!(!parse_on_param(""));
        assert!(!parse_on_param("yes"));
        assert!(!parse_on_param("TRUE"));
    }
}
