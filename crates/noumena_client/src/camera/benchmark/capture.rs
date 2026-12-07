//! Capture the warmed frame before starting the measurement clock.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};

use super::Run;

pub(super) enum Capture {
    Unrequested,
    Requested(PathBuf),
    Capturing,
    Complete(Result<(), String>),
}

impl Capture {
    pub(super) fn new(path: Option<PathBuf>) -> Self {
        path.map_or(Self::Unrequested, Self::Requested)
    }

    pub(super) fn advance(&mut self, commands: &mut Commands) -> Result<bool, String> {
        match self {
            Self::Unrequested => Ok(true),
            Self::Capturing => Ok(false),
            Self::Complete(result) => result.clone().map(|()| true),
            Self::Requested(path) => {
                let path = std::mem::take(path);
                commands.spawn(Screenshot::primary_window()).observe(
                    move |event: On<ScreenshotCaptured>, mut run: ResMut<Run>| {
                        run.capture = Self::Complete(save_image(&event.image, &path));
                    },
                );
                *self = Self::Capturing;
                Ok(false)
            }
        }
    }
}

fn save_image(image: &Image, path: &Path) -> Result<(), String> {
    let image = image
        .clone()
        .try_into_dynamic()
        .map_err(|error| format!("Could not convert the benchmark screenshot. {error}"))?;
    image.to_rgb8().save(path).map_err(|error| {
        format!(
            "Could not save the benchmark screenshot to {}. {error}",
            path.display()
        )
    })
}
