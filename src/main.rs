use std::eprintln;
use std::process::ExitCode;
use std::path::{Path, PathBuf};

use gstreamer as gst;
use gst::prelude::*;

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

    println!("Selected file: {}", path.display());

    if let Err(err) = play_media(&path) {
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

fn play_media(path: &Path) -> Result<(), String> {
    let absolute_path = std::path::absolute(path)
        .map_err(|err| format!("Could not resolve file path: {err}"))?;

    let uri = gst::glib::filename_to_uri(&absolute_path, None)
        .map_err(|err| format!("Could not create file URI: {err}"))?;

    let player = gst::ElementFactory::make("playbin")
        .property("uri", uri.as_str())
        .build()
        .map_err(|err| format!("Could not create playbin: {err}"))?;

    let bus = player.bus().ok_or_else(|| "Player has no message bus".to_owned())?;

    match player.set_state(gst::State::Playing) {
        Ok(_) => {
            let mut playback_result: Result<(), String> = Ok(());

            for message in bus.iter_timed(gst::ClockTime::NONE) {
                match message.view() {
                    gst::MessageView::Eos(..) => break,
                    gst::MessageView::Error(error) => {
                        playback_result = Err(format!(
                            "Playback failed: {}",
                            error.error()
                        ));
                        break;
                    },
                    _ => {}
                }
            }

            let cleanup_result = player
                .set_state(gst::State::Null)
                .map(|_| ())
                .map_err(|err| format!("Could not stop playback: {err}"));

            playback_result.and(cleanup_result)?;

        },
        Err(err) => {
            let _ = player.set_state(gst::State::Null);
            return Err(format!("Could not start playback: {err}"));
        }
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