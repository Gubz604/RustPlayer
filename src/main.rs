use std::eprintln;
use std::process::ExitCode;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use gstreamer as gst;

mod player;

use crate::player::{Player, PlaybackCommand};

fn main() -> ExitCode {
    let mut args = std::env::args_os();
    
    if args.len() != 2 {
        eprintln!("Usage: rust_player <video_file>");
        return ExitCode::FAILURE
    }

    args.next(); // Skip executable's name
    let path_name = args.next();
    let path = match path_name {
        Some(os_str) => {
            PathBuf::from(os_str)
        },
        None => {
            eprintln!("Error in retrieving OS String");
            return ExitCode::FAILURE
        }
    };

    if let Err(err) = validate_media_path(&path) {
        eprintln!("{err}");
        return ExitCode::FAILURE
    }

    if let Err(err) = gst::init() {
        eprintln!("Could not initialize GStreamer: {err}");
        return ExitCode::FAILURE
    }
    println!("GStreamer initialized successfully");

    let player = match Player::new(&path) {
        Ok(player) => player,
        Err(error) => {
            eprintln!("Error creating player: {error}");
            return ExitCode::FAILURE
        }
    };

    println!("Instructions:\nEnter 'pause' to pause playback\nEnter 'resume' to resume playback\nEnter 'quit' to stop playback");

    let (sender, receiver) = mpsc::channel::<PlaybackCommand>();
    std::thread::spawn(move || {
        loop {
            let mut line = String::new();

            match std::io::stdin().read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {},
                Err(error) => {
                    eprintln!("Could not read input: {error}");
                    break;
                }
            }

            let command = match line.trim() {
                "pause" => PlaybackCommand::Pause,
                "resume" => PlaybackCommand::Resume,
                "quit" => PlaybackCommand::Quit,
                _ => {
                    eprintln!("Commands: pause, resume, quit");
                    continue;
                }
            };

            let should_quit = matches!(&command, PlaybackCommand::Quit);

            if sender.send(command).is_err() {
                break;
            }

            if should_quit {
                break;
            }
        }
    });

    println!("Selected file: {}", path.display());

    if let Err(err) = player.play_media(&receiver) {
        eprintln!("{err}");
        return ExitCode::FAILURE
    }

    ExitCode::SUCCESS
}

fn validate_media_path(path: &Path) -> Result<(), String> {
    let metadata = std::fs::metadata(path)
        .map_err(|err| format!("Cannot access '{}': {err}", path.display()))?;

    if !metadata.is_file() {
        return Err("The path is not a file".to_owned());
    }

    Ok(())
}

#[cfg(test)] 
mod tests {
    use super::validate_media_path;
    use std::path::Path;

    #[test]
    fn rejects_a_directory() {
        let result = validate_media_path(Path::new("."));

        assert!(result.is_err());
    }

    #[test]
    fn accepts_existing_file() {
        let result = validate_media_path(Path::new("Cargo.toml"));

        assert!(result.is_ok());
    }

    #[test]
    fn rejects_missing_path() {
        let result = validate_media_path(Path::new("does_not_exist.file"));

        assert!(result.is_err());
    }
}