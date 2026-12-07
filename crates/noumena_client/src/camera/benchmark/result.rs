//! Record the measured frame rate in the performance harness's JSON format.

use std::fs;
use std::path::Path;
use std::time::Duration;

use bevy::prelude::*;
use serde_json::json;

use super::CameraState;

pub(super) fn write_result(
    output: Option<&Path>,
    elapsed: Duration,
    frames: u64,
    viewport: UVec2,
    state: &CameraState,
    (min, max): (IVec3, IVec3),
    chunks: IVec2,
) -> Result<(), String> {
    let seconds = elapsed.as_secs_f64();
    let result = json!([{
        "scenario": "client-default-view",
        "ticks": 0,
        "elapsed_ms": seconds * 1000.0,
        "ticks_per_second": 0.0,
        "fps": frames as f64 / seconds,
        "details": {
            "frames": frames,
            "width_px": viewport.x, "height_px": viewport.y,
            "zoom_milli": (state.zoom * 1000.0).round() as u64,
            "min_x": min.x, "min_y": min.y, "min_z": min.z,
            "max_x": max.x, "max_y": max.y, "max_z": max.z,
            "chunk_columns": chunks.x, "chunk_rows": chunks.y,
            "seed": state.seed.unwrap_or_default(),
        }
    }]);
    if let Some(path) = output {
        fs::write(path, result.to_string() + "\n")
            .map_err(|error| format!("Could not write {}. {error}", path.display()))
    } else {
        println!("{result}");
        Ok(())
    }
}
