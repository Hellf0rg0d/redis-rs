mod db;
use http_body_util::{BodyExt, Empty, Full, combinators::BoxBody};
use hyper::body::Bytes;
use hyper::body::Frame;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, StatusCode};
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Mutex;
async fn redis(
    req: Request<hyper::body::Incoming>,
    ptr: Arc<Mutex<Box<HashMap<String, String>>>>,
) -> Result<Response<BoxBody<Bytes, hyper::Error>>, hyper::Error> {
    match (req.method(), req.uri().path()) {
        (&Method::GET, "/redis-rs") => Ok(Response::new(full("Welcome to Redis but in Rust!"))),
        (&Method::POST, "/redis-rs/set-key") => {
            let mut data = ptr.lock().await;
            let b = req.collect().await?.to_bytes();
            let params = form_urlencoded::parse(b.as_ref())
                .into_owned()
                .collect::<HashMap<String, String>>();
            let key = if let Some(n) = params.get("key") {
                n
            } else {
                return Ok(Response::builder()
                    .status(StatusCode::UNPROCESSABLE_ENTITY)
                    .body(full("MISSING Parameter : key"))
                    .expect("constant status won't error"));
            };
            let value = if let Some(n) = params.get("value") {
                n
            } else {
                return Ok(Response::builder()
                    .status(StatusCode::UNPROCESSABLE_ENTITY)
                    .body(full("MISSING Parameter : value"))
                    .expect("constant status won't error"));
            };
            db::setKeyValue(&mut data, key.to_string(), value.to_string());
            let mut solid = Response::new(empty());
            *solid.status_mut() = StatusCode::OK;
            Ok(solid)
            // Ok(Response::new(empty())
        }
        (&Method::POST, "/redis-rs/delete-key") => {
            let mut data = ptr.lock().await;
            let b = req.collect().await?.to_bytes();
            let params = form_urlencoded::parse(b.as_ref())
                .into_owned()
                .collect::<HashMap<String, String>>();
            let key = if let Some(n) = params.get("key") {
                n
            } else {
                return Ok(Response::builder()
                    .status(StatusCode::UNPROCESSABLE_ENTITY)
                    .body(full("MISSING Parameter : key"))
                    .expect("constant status won't error"));
            };
            db::deleteKeyValue(&mut data, key.to_string());
            let mut solid = Response::new(empty());
            *solid.status_mut() = StatusCode::OK;
            Ok(solid)
            // Ok(Response::new(empty())
        }

        (&Method::GET, "/redis-rs/get-key") => {
            let mut data = ptr.lock().await;
            let b = req.collect().await?.to_bytes();
            let params = form_urlencoded::parse(b.as_ref())
                .into_owned()
                .collect::<HashMap<String, String>>();
            let key = if let Some(n) = params.get("key") {
                n
            } else {
                return Ok(Response::builder()
                    .status(StatusCode::UNPROCESSABLE_ENTITY)
                    .body(full("MISSING Parameter : key"))
                    .expect("constant status won't error"));
            };
            let value = db::getKeyValue(&mut data, key);
            let response_text = match value {
                Some(actual_string) => actual_string.to_string(),
                None => "Key not found in database".to_string(),
            };
            Ok(Response::new(full(response_text))) // Ok(Response::new(empty())
        } // Return 404 Not Found for other routes.
        _ => {
            let mut not_found = Response::new(empty());
            *not_found.status_mut() = StatusCode::NOT_FOUND;
            Ok(not_found)
        }
    }
}
fn empty() -> BoxBody<Bytes, hyper::Error> {
    Empty::<Bytes>::new()
        .map_err(|never| match never {})
        .boxed()
}
fn full<T: Into<Bytes>>(chunk: T) -> BoxBody<Bytes, hyper::Error> {
    Full::new(chunk.into())
        .map_err(|never| match never {})
        .boxed()
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut map = Arc::new(Mutex::new(db::init()));
    println!("HashMap created!");
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));

    let listener = TcpListener::bind(addr).await?;

    loop {
        let map_clone = map.clone();
        let (stream, _) = listener.accept().await?;

        let io = TokioIo::new(stream);

        tokio::task::spawn(async move {
            let service = service_fn(move |req| redis(req, map_clone.clone()));
            if let Err(err) = http1::Builder::new().serve_connection(io, service).await {
                eprintln!("Error serving connection: {:?}", err);
            }
        });
    }
}
