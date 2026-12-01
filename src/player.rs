use std::{path::Path};
use std::sync::mpsc::{Receiver, TryRecvError};

use gstreamer as gst;
use gst::prelude::*;

pub(crate) struct Player {
    pipeline: gst::Element,
}

#[derive(Debug, PartialEq)]
pub(crate) enum PlaybackCommand {
    Pause,
    Resume,
    Quit,
    Volume(u8),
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

    pub(crate) fn play_media(&self, commands: &Receiver<PlaybackCommand>) -> Result<(), String> {
        if let Err(error) = self.play() {
            let _ = self.stop();
            return Err(error);
        }

        let playback_result = self.run_until_finished(commands);
        let cleanup_result = self.stop();

        playback_result.and(cleanup_result)
    }

    pub(crate) fn play(&self) -> Result<(), String> {
        self.pipeline
            .set_state(gst::State::Playing)
            .map(|_| ())
            .map_err(|err| format!("Could not start playback: {err}"))
    }

    pub(crate) fn stop(&self) -> Result<(), String> {
        self.pipeline
            .set_state(gst::State::Null)
            .map(|_| ())
            .map_err(|err| format!("Could not stop playback: {err}"))
    }

    pub(crate) fn pause(&self) -> Result<(), String> {
        self.pipeline
            .set_state(gst::State::Paused)
            .map(|_| ())
            .map_err(|err| format!("Could not pause playback: {err}"))
    }

    pub(crate) fn run_until_finished(&self, commands: &Receiver<PlaybackCommand>) -> Result<(), String> {
        let bus = self.pipeline.bus().ok_or_else(|| "Player has no message bus".to_owned())?;

        loop {
            match commands.try_recv() {
                Ok(PlaybackCommand::Pause) => self.pause()?,
                Ok(PlaybackCommand::Resume) => self.play()?,
                Ok(PlaybackCommand::Quit) => return Ok(()),
                Ok(PlaybackCommand::Volume(percent)) => {
                    self.set_volume(percent)?;
                }
                Err(TryRecvError::Empty) => {},
                Err(TryRecvError::Disconnected) => return Ok(()),
            }

            if let Some(message) = bus.timed_pop(gst::ClockTime::from_mseconds(50)) {
                match message.view() {
                    gst::MessageView::Eos(..) => return Ok(()),
                    gst::MessageView::Error(error) => {
                        return Err(format!("Playback failed: {}", error.error()));
                    }
                    _ => {}
                }
            }
        }
    }

    pub(crate) fn set_volume(&self, percent: u8) -> Result<(), String> {
        if percent > 100 {
            return Err("Volume must be a whole number between 0 and 100".to_owned());
        }

        let volume = f64::from(percent) / 100.0;
        self.pipeline.set_property("volume", volume);

        Ok(())
    }
}
