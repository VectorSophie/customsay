mod cli;
mod frames;
mod display;
mod presets;

use crate::cli::{Cli, Commands};
use crate::display::{display_animation_once, check_terminal_size, setup_terminal, cleanup_terminal, spawn_exit_listener, Screen};
use clap::Parser;
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let text = match cli.command {
        Commands::Presets => {
            print!("{}", presets::list_text(presets::presets_root().as_deref()));
            return;
        }
        Commands::Say { text } => Some(text),
        Commands::Animate { text } => text,
    };

    let resolved = match (&cli.frames, &cli.preset) {
        (Some(dir), _) => presets::resolve_dir(dir),
        (None, name) => presets::find(name.as_deref().unwrap_or(presets::DEFAULT_PRESET))
            .and_then(|p| presets::resolve(p, presets::presets_root().as_deref())),
    };
    let resolved = match resolved {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };

    run(&resolved, text.as_deref()).await;
}

async fn run(resolved: &presets::Resolved, text: Option<&str>) {
    let frames = &resolved.frames;
    let layout = &resolved.layout;

    if !check_terminal_size(layout).unwrap_or(false) {
        println!("{}", resolved.too_small_message);
        return;
    }

    let session = match setup_terminal() {
        Ok(session) => session,
        Err(e) => {
            eprintln!("Error setting up terminal: {e}");
            std::process::exit(1);
        }
    };
    let mut screen = Screen::new();

    // Create broadcast channel for exit signals
    let (exit_tx, _) = broadcast::channel::<()>(1);

    // Spawn the exit listener
    spawn_exit_listener(exit_tx.clone());

    loop {
        let exit_rx = exit_tx.subscribe();
        match display_animation_once(frames, layout, text, &mut screen, exit_rx).await {
            Ok(should_exit) => {
                if should_exit {
                    break;
                }
            }
            Err(e) => {
                eprintln!("Error during animation: {e}");
                break;
            }
        }
    }

    if let Err(e) = cleanup_terminal(session) {
        eprintln!("Error cleaning up terminal: {e}");
        std::process::exit(1);
    }
}
