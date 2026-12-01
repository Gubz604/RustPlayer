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

    println!("Instructions:\nEnter 'pause' to pause playback\nEnter 'resume' to resume playback\nEnter 'quit' to stop playback\nEnter 'volume <0-100>' to adjust volume");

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

            let command = match parse_playback_command(&line) {
                Ok(command) => command,
                Err(error) => {
                    eprintln!("{error}");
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

fn parse_playback_command(input: &str) -> Result<PlaybackCommand, String> {
    let parts: Vec<&str> = input.split_whitespace().collect();

    match parts.as_slice() {
        ["pause"] => Ok(PlaybackCommand::Pause),
        ["resume"] => Ok(PlaybackCommand::Resume),
        ["quit"] => Ok(PlaybackCommand::Quit),
        ["volume", amount] => {
            let percent = amount
                .parse::<u8>()
                .map_err(|_| "Volume must be a whole number from 0 to 100".to_owned())?;

            if percent > 100 {
                return Err("Volume cannot exceed 100".to_owned());
            }
            
            Ok(PlaybackCommand::Volume(percent))
        },
        _ => {
            Err("Commands: pause, resume, quit, volume <percent>".to_owned())
        }
    }
}

#[cfg(test)] 
mod tests {
    use super::{validate_media_path, parse_playback_command};
    use std::path::Path;
    use crate::player::PlaybackCommand;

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

    #[test]
    fn parses_volume_command() {
        assert_eq!(
            parse_playback_command("volume 25"),
            Ok(PlaybackCommand::Volume(25))
        );
    }

    #[test]
    fn parses_pause_command() {
        assert_eq!(
            parse_playback_command("pause"),
            Ok(PlaybackCommand::Pause)
        );
    
    }

    #[test]
    fn parses_resume_command() {
        assert_eq!(
            parse_playback_command("resume"),
            Ok(PlaybackCommand::Resume)
        );
    }

    #[test]
    fn parses_quit_command() {
        assert_eq!(
            parse_playback_command("quit"),
            Ok(PlaybackCommand::Quit)
        );
    }

    #[test]
    fn parses_volume_command_zero_percent() {
        assert_eq!(
            parse_playback_command("volume 0"),
            Ok(PlaybackCommand::Volume(0))
        );
    }

    #[test]
    fn parses_volume_command_one_hundred_percent() {
        assert_eq!(
            parse_playback_command("volume 100"),
            Ok(PlaybackCommand::Volume(100))
        );
    }

    #[test]
    fn parses_volume_with_extra_whitespace() {
        assert_eq!(
            parse_playback_command("  volume  25  "),
            Ok(PlaybackCommand::Volume(25))
        )
    }

    #[test]
    fn fails_to_parse_volume_101() {
        assert_eq!(
            parse_playback_command("volume 101"),
            Err("Volume cannot exceed 100".to_owned())
        );
    }

    #[test]
    fn fails_to_parse_volume_negative_1() {
        assert_eq!(
            parse_playback_command("volume -1"),
            Err("Volume must be a whole number from 0 to 100".to_owned())
        );
    }

    #[test]
    fn fails_to_parse_volume_loud() {
        assert_eq!{
            parse_playback_command("volume loud"),
            Err("Volume must be a whole number from 0 to 100".to_owned())
        }
    }

    #[test]
    fn fails_to_parse_volume_fraction() {
        assert_eq!{
            parse_playback_command("volume 2.5"),
            Err("Volume must be a whole number from 0 to 100".to_owned())
        }
    }

    #[test]
    fn fails_to_parse_volume_no_percent() {
        assert_eq!{
            parse_playback_command("volume"),
            Err("Commands: pause, resume, quit, volume <percent>".to_owned())
        }
    }

    #[test]
    fn fails_to_parse_volume_extra_command() {
        assert_eq!{
            parse_playback_command("volume 25 extra"),
            Err("Commands: pause, resume, quit, volume <percent>".to_owned())
        }
    }

    #[test]
    fn fails_to_parse_empty_command() {
        assert_eq!{
            parse_playback_command(""),
            Err("Commands: pause, resume, quit, volume <percent>".to_owned())
        }
    }

    #[test]
    fn fails_to_parse_unknown_command() {
        assert_eq!{
            parse_playback_command("unknown"),
            Err("Commands: pause, resume, quit, volume <percent>".to_owned())
        }
    }
}