//! Dispatcher for the 168 head, facial, and hair override variants.

mod face;
mod hair;

use super::HeadCanvas;
use crate::render::character::catalog::{CharacterSpec, parts::RenderOptions};
use crate::render::character::rig::Pose;

pub fn draw(
    part: &str,
    i: usize,
    spec: &CharacterSpec,
    p: &Pose,
    opts: &RenderOptions,
    g: &mut HeadCanvas<'_, '_>,
) {
    match part {
        "eyes" | "nose" | "mouth" | "ears" | "forehead" | "teeth" => {
            face::draw(part, i.min(11), spec, p, opts, g);
        }
        "hair_front" | "hair_back" | "hair_side" | "hair_top" | "beard" | "moustache"
        | "eyebrows" => {
            hair::draw(part, i.min(11), p, g);
        }
        _ => {}
    }
}
