//! Web API that generates dungeon floors, a port of the FastAPI controller
//! of the Python generator.

mod routes;

use std::io;
use std::net::IpAddr;

use axum::ServiceExt;
use axum::extract::Request;
use clap::Parser;
use tokio::net::TcpListener;

// The allocator of musl is slow with many threads, which the static Docker build uses
#[cfg(target_env = "musl")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Parser, Debug)]
#[command(about = "Web API that generates dungeon floors as json.")]
struct Args {
    /// Address to listen on, use 0.0.0.0 to accept connections from other machines
    #[arg(long, default_value = "127.0.0.1")]
    host: IpAddr,

    /// Port to listen on
    #[arg(short, long, default_value_t = 8000)]
    port: u16,
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let args = Args::parse();
    let listener = TcpListener::bind((args.host, args.port)).await?;
    println!("Listening on http://{}", listener.local_addr()?);
    let app = ServiceExt::<Request>::into_make_service(routes::app());
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
}

/// Waits for Ctrl+C or SIGTERM, which `docker stop` sends.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Ctrl+C can be handled");
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("SIGTERM can be handled")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}
