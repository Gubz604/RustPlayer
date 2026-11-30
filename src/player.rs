use std::path::Path;

use gstreamer as gst;
use gst::prelude::*;

pub(crate) fn play_media(path: &Path) -> Result<(), String> {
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
