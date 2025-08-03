//! Minimal Express.js-like web server for Rust
//! Usage: see example in src/main.rs

use std::convert::Infallible;
use std::sync::Arc;
use tokio::sync::Mutex;
use hyper::{Body, Request, Response, Method, StatusCode};
use futures::future::BoxFuture;
use mime_guess::from_path;
use tokio::fs::File;
use tokio::io::AsyncReadExt;
use serde::Deserialize;

pub type Middleware = Arc<dyn Fn(Request<Body>, Arc<dyn Fn(Request<Body>) -> BoxFuture<'static, Response<Body>> + Send + Sync>) -> BoxFuture<'static, Response<Body>> + Send + Sync>;

pub struct Router {
    pub routes: Arc<Mutex<Vec<(Method, String, Arc<dyn Fn(Request<Body>) -> BoxFuture<'static, Response<Body>> + Send + Sync>)>>>,
    pub middlewares: Arc<Mutex<Vec<Middleware>>>,
}

impl Router {
    pub async fn new() -> Self {
        Self {
            routes: Arc::new(Mutex::new(Vec::new())),
            middlewares: Arc::new(Mutex::new(Vec::new())),
        }
    }
    pub async fn add_route<F>(&self, method: Method, path: &str, handler: F)
    where
        F: Fn(Request<Body>) -> BoxFuture<'static, Response<Body>> + Send + Sync + 'static,
    {
        let mut routes = self.routes.lock().await;
        routes.push((method, path.to_string(), Arc::new(handler)));
    }
    pub async fn add_middleware(&self, mw: Middleware) {
        let mut middlewares = self.middlewares.lock().await;
        middlewares.push(mw);
    }
    pub async fn handle(&self, req: Request<Body>) -> Result<Response<Body>, Infallible> {
        let method = req.method().clone();
        let path = req.uri().path().to_string();
        let routes = self.routes.lock().await;
        for (m, p, handler) in routes.iter() {
            if *m == method && *p == path {
                let mut next = handler.clone();
                let middlewares = self.middlewares.lock().await;
                for mw in middlewares.iter().rev() {
                    let prev = next.clone();
                    let mw = mw.clone();
                    next = Arc::new(move |req| mw(req, prev.clone()));
                }
                return Ok(next(req).await);
            }
        }
        Ok(Response::builder().status(StatusCode::NOT_FOUND).body(Body::from("Not Found")).unwrap())
    }
}

pub async fn serve_static_file(path: &str) -> Response<Body> {
    match File::open(path).await {
        Ok(mut file) => {
            let mut buf = Vec::new();
            if let Err(_) = file.read_to_end(&mut buf).await {
                return Response::builder().status(StatusCode::INTERNAL_SERVER_ERROR).body(Body::from("Error reading file")).unwrap();
            }
            let mime = from_path(path).first_or_octet_stream();
            Response::builder().header("Content-Type", mime.as_ref()).body(Body::from(buf)).unwrap()
        }
        Err(_) => Response::builder().status(StatusCode::NOT_FOUND).body(Body::from("File not found")).unwrap(),
    }
}

pub fn parse_query(req: &Request<Body>) -> std::collections::HashMap<String, String> {
    req.uri().query().map(|q| {
        url::form_urlencoded::parse(q.as_bytes()).into_owned().collect()
    }).unwrap_or_default()
}

pub async fn parse_json<T: for<'de> Deserialize<'de>>(req: Request<Body>) -> Result<T, Response<Body>> {
    let whole_body = hyper::body::to_bytes(req.into_body()).await.map_err(|_| Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Bad Request")).unwrap())?;
    serde_json::from_slice(&whole_body).map_err(|_| Response::builder().status(StatusCode::BAD_REQUEST).body(Body::from("Invalid JSON")).unwrap())
}
