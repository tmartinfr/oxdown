mod builder;
mod config;
mod finder;
mod generator;
mod models;
mod parser;
mod server;
mod watcher;

use clap::Parser;
use std::env;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process;
use std::thread;

#[derive(Parser)]
#[command(name = "oxdown")]
#[command(about = "Opinionated static site generator for markdown articles", long_about = None)]
struct Cli {
    /// Path to config file (or set OXDOWN_CONFIG environment variable, defaults to $HOME/.config/oxdown.json)
    #[arg(value_name = "CONFIG")]
    config: Option<PathBuf>,

    /// Keep running and rebuild the site when files change
    #[arg(short, long)]
    watch: bool,

    /// Serve the generated site on http://127.0.0.1:<PORT>
    #[arg(short, long)]
    serve: bool,

    /// Port used by --serve
    #[arg(short, long, default_value_t = 8080)]
    port: u16,
}

fn main() {
    let cli = Cli::parse();

    // Determine config file path from CLI arg, environment variable or default location
    let config_path = cli
        .config
        .or_else(|| env::var("OXDOWN_CONFIG").ok().map(PathBuf::from))
        .or_else(|| {
            env::var("HOME")
                .ok()
                .map(|home| PathBuf::from(home).join(".config/oxdown.json"))
        });

    let config_path = match config_path {
        Some(path) => path,
        None => {
            eprintln!("Error: No config file specified.");
            eprintln!(
                "Provide a config file as the first argument, set OXDOWN_CONFIG environment variable or set HOME to use $HOME/.config/oxdown.json."
            );
            eprintln!("\nUsage: oxdown <CONFIG>");
            eprintln!("   or: OXDOWN_CONFIG=config.json oxdown");
            process::exit(1);
        }
    };

    // Load config
    let config = match config::Config::load_from_file(&config_path) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!(
                "Error loading config file '{}': {}",
                config_path.display(),
                e
            );
            process::exit(1);
        }
    };

    println!("Using config from: {}", config_path.display());
    println!("Input directory: {}", config.input_directory.display());
    println!("Output directory: {}", config.output_directory.display());

    // Build the site once, then keep going in watch mode even if it failed
    if let Err(e) = builder::build_site(&config) {
        eprintln!("Error {e}");
        if !cli.watch {
            process::exit(1);
        }
    }

    // shortcut: serves the startup output_directory, a config reload pointing elsewhere needs a restart
    let server = if cli.serve {
        let listener = match TcpListener::bind(("127.0.0.1", cli.port)) {
            Ok(listener) => listener,
            Err(e) => {
                eprintln!("Error binding port {}: {e}", cli.port);
                process::exit(1);
            }
        };
        println!("Serving on http://127.0.0.1:{}", cli.port);
        let root = config.output_directory.clone();
        Some(thread::spawn(move || server::serve(listener, root)))
    } else {
        None
    };

    if cli.watch {
        println!();
        if let Err(e) = watcher::watch(&config_path, config) {
            eprintln!("Error watching for changes: {e}");
            process::exit(1);
        }
    }

    if let Some(server) = server {
        let _ = server.join();
    }
}
