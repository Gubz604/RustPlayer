use std::process::ExitCode;
use std::path::PathBuf;

fn main() -> ExitCode {
    let mut args = std::env::args_os();
    
    if args.len() != 2 {
        println!("Usage: rust_player <video_file>");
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

    match std::fs::metadata(&path) {
        Ok(metadata) => {
            if !metadata.is_file() {
                eprintln!("The path is not a file");
                return ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("Cannot access '{}': {error}", path.display());
            return ExitCode::FAILURE
        }
    }

    println!("Selected file: {}", path.display());
    ExitCode::SUCCESS
}
