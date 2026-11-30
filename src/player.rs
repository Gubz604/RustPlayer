use std::{path::Path};

use gstreamer as gst;
use gst::prelude::*;

pub(crate) struct Player {
    pipeline: gst::Element,
}

impl Player {
    pub(crate) fn new(path: &Path) -> Result<Self, String> {
        let absolute_path = std::path::absolute(path)
            .map_err(|err| format!("Could not resolve file path: {err}"))?;

        let uri = gst::glib::filename_to_uri(&absolute_path, None)
            .map_err(|err| format!("Could not create file URI: {err}"))?;

        let player = gst::ElementFactory::make("playbin")
            .property("uri", uri.as_str())
            .build()
            .map_err(|err| format!("Could not create playbin: {err}"))?;

        Ok(Self {
            pipeline: player,
        })
    }

    pub(crate) fn play_media(&self) -> Result<(), String> {
        if let Err(error) = self.play() {
            let _ = self.stop();
            return Err(error);
        }

        let playback_result = self.wait_until_finished();
        let cleanup_result = self.stop();

        playback_result.and(cleanup_result)
    }

    pub(crate) fn play(&self) -> Result<(), String> {
        self.pipeline
            .set_state(gst::State::Playing)
            .map(|_| ())
            .map_err(|err| format!("Could not start playback: {err}"))?;

        Ok(())
    }

    pub(crate) fn stop(&self) -> Result<(), String> {
        self.pipeline
            .set_state(gst::State::Null)
            .map(|_| ())
            .map_err(|err| format!("Could not stop playback: {err}"))?;

        Ok(())
    }

    pub(crate) fn pause(&self) -> Result<(), String> {
        self.pipeline
            .set_state(gst::State::Paused)
            .map(|_| ())
            .map_err(|err| format!("Could not pause playback: {err}"))?;

        Ok(())
    }

    pub(crate) fn wait_until_finished(&self) -> Result<(), String> {
        let bus = self.pipeline.bus().ok_or_else(|| "Player has no messag bus".to_owned())?;

        for message in bus.iter_timed(gst::ClockTime::NONE) {
            match message.view() {
                gst::MessageView::Eos(..) => return Ok(()),
                gst::MessageView::Error(error) => {
                    return Err(format!("Playback failed: {}", error.error()));
                }
                _ => {}
            }
        }

        Err("Message bus stopped before playback finished".to_owned())
    }
}
