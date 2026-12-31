use anyhow::Result;
use axum::{Router, routing::get};
use test_gitapp::add;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    let listener = TcpListener::bind("0.0.0.0:9000").await?;
    let app = Router::new().route("/", get(async || "hello world!"));
    println!("Hello, world!");

    let result = add(12, 33);
    println!("result: {result}");
    axum::serve(listener, app).await?;

    Ok(())
}
