#![warn(clippy::all, clippy::pedantic)]
#![recursion_limit = "256"]

//! A discord bot written in rust for fun

mod client;
mod logging;

use std::process::Command;

use chrono::Duration;
use client::{file_operations, global_data, markov, start, tags};
use logging::setup_logging;
use rustls::crypto::{CryptoProvider, aws_lc_rs};
use tokio::{spawn, time::interval};
use tracing::{error, info, info_span};

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    CryptoProvider::install_default(aws_lc_rs::default_provider()).unwrap();
    _ = dotenvy::dotenv();
    setup_logging();
    file_operations::create_data_folders();

    spawn(update_ytdlp_loop());

    start().await;
}

async fn update_ytdlp_loop() -> ! {
    let mut interval = interval(Duration::days(1).to_std().unwrap());
    loop {
        interval.tick().await;
        info_span!("updating_ytdlp").in_scope(|| {
            match Command::new("yt-dlp").args(["--update"]).output() {
                Ok(o) => {
                    let stdout =
                        String::from_utf8(o.stdout).unwrap_or(String::from("invalid stdout bytes"));
                    let stderr =
                        String::from_utf8(o.stderr).unwrap_or(String::from("invalid stderr bytes"));
                    if !stdout.is_empty() {
                        info!(stdout);
                    }
                    if !stderr.is_empty() {
                        error!(stderr);
                    }
                }
                Err(e) => error!(?e),
            }
        });
    }
}
