use std::{env, net::SocketAddr, path::PathBuf, sync::Arc};

use axum::{
    Router,
    extract::Request,
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::Response as HttpResponse,
    routing::get,
};
use connectrpc::{
    ConnectError, Encodable, RequestContext, Response, ServiceRequest, ServiceResult,
};
use greet_rpc::{GreetRequest, GreetResponse, GreetService};
use tower_http::{
    compression::CompressionLayer,
    services::{ServeDir, ServeFile},
};

struct Greeter;

impl GreetService for Greeter {
    async fn greet<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, GreetRequest>,
    ) -> ServiceResult<impl Encodable<GreetResponse> + Send + use<'a>> {
        let name = request.name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(ConnectError::invalid_argument(
                "Enter a name with 1 to 80 characters.",
            ));
        }

        Response::ok(GreetResponse {
            greeting: format!("Hello, {name}!"),
            ..Default::default()
        })
    }
}

async fn asset_headers(request: Request, next: Next) -> HttpResponse {
    let immutable = request.uri().path().split('/').any(|segment| {
        let mut parts = segment.split('.');
        matches!(parts.next(), Some(name) if name == "nsh" || name == "browser" || name.starts_with("nsh-"))
            && parts.next().is_some_and(|digest| {
                digest.len() == 10 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
    });
    let mut response = next.run(request).await;
    if response.status().is_success() || response.status() == StatusCode::NOT_MODIFIED {
        response
            .headers_mut()
            .append(header::VARY, HeaderValue::from_static("accept-encoding"));
        let cache = if immutable {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    }
    response
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr: SocketAddr = env::var("APP_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".into())
        .parse()?;
    let web_dir = env::var_os("APP_WEB_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("dist/NetCare AI"));

    let rpc = connectrpc::Router::new()
        .add_service(Arc::new(Greeter))
        .into_axum_service();
    let assets = Router::new()
        .route_service(
            "/demoui",
            ServeFile::new(web_dir.join("index.html"))
                .precompressed_br()
                .precompressed_gzip(),
        )
        .fallback_service(
            ServeDir::new(&web_dir)
                .precompressed_br()
                .precompressed_gzip(),
        )
        .layer(middleware::from_fn(asset_headers));
    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .merge(assets)
        .merge(
            Router::new()
                .route("/ssr", get(ssr::messages))
                .with_state(web_dir)
                .layer(CompressionLayer::new()),
        )
        .route_service(greet_rpc::GREET_PATH, rpc);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("Listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
mod ssr;
