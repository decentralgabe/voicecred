//! Logging middleware

use tower_http::trace::TraceLayer;

/// Create logging/tracing layer
pub fn logging_layer(
) -> TraceLayer<tower_http::classify::SharedClassifier<tower_http::classify::ServerErrorsAsFailures>>
{
    TraceLayer::new_for_http()
}
