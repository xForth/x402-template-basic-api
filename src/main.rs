use axum::{
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load environment variables
    dotenv::dotenv().ok();

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "{{ port }}".to_string())
        .parse()
        .expect("PORT must be a valid port number");

    // Build router
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/process", post(process_payment))
        .route("/test", post(test_endpoint))
        .layer(TraceLayer::new_for_http());

    // Run server
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind to address");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}

/// Health check endpoint
async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "x402-payment-api".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// Payment processing endpoint
async fn process_payment(Json(payload): Json<PaymentRequest>) -> impl IntoResponse {
    tracing::info!("Received payment request: {:?}", payload);

    // This is a placeholder - in production, you would:
    // 1. Validate the x402 payment
    // 2. Process the business logic
    // 3. Settle the payment
    // 4. Return the result

    (
        StatusCode::OK,
        Json(json!({
            "success": true,
            "message": "Payment processed successfully",
            "request_id": uuid::Uuid::new_v4().to_string()
        })),
    )
}

/// Simple test endpoint (no payment required)
async fn test_endpoint(Json(payload): Json<TestRequest>) -> impl IntoResponse {
    tracing::info!("Test request received: {:?}", payload);

    (
        StatusCode::OK,
        Json(json!({
            "success": true,
            "echo": payload.message,
            "timestamp": chrono::Local::now().to_rfc3339()
        })),
    )
}

// Request/Response types
#[derive(Debug, Deserialize)]
struct PaymentRequest {
    message: String,
}

#[derive(Debug, Deserialize)]
struct TestRequest {
    message: String,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: String,
    service: String,
    version: String,
}
