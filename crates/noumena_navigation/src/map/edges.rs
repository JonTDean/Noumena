use super::NavigationMap;
use bevy_math::IVec3;
use noumena_world::Shape;

pub(crate) const CARDINAL: [IVec3; 4] = [IVec3::NEG_Y, IVec3::X, IVec3::Y, IVec3::NEG_X];
const MAX_DROP: i32 = 4;

fn ramp(shape: Shape) -> Option<IVec3> {
    match shape {
        Shape::RampN => Some(IVec3::NEG_Y),
        Shape::RampE => Some(IVec3::X),
        Shape::RampS => Some(IVec3::Y),
        Shape::RampW => Some(IVec3::NEG_X),
        _ => None,
    }
}

fn up(shape: Shape) -> bool {
    matches!(shape, Shape::StairsUp | Shape::StairsBoth)
}
fn down(shape: Shape) -> bool {
    matches!(shape, Shape::StairsDown | Shape::StairsBoth)
}

impl NavigationMap {
    /// A single legal movement under this snapshot, including a directed drop as one edge.
    pub fn can_step(&self, from: IVec3, to: IVec3) -> bool {
        let mut found = false;
        self.exits(from, |p| found |= p == to);
        found
    }

    /// Visits every legal outgoing edge from a standing tile in this snapshot.
    pub fn exits(&self, p: IVec3, mut visit: impl FnMut(IVec3)) {
        if !self.is_walkable(p) {
            return;
        }
        let here = self.shape(p);
        for step in CARDINAL {
            let side = p + step;
            match self.shape(side) {
                Shape::Open => {
                    for depth in 1..=MAX_DROP {
                        let landing = side - IVec3::Z * depth;
                        match self.shape(landing) {
                            Shape::Open => continue,
                            Shape::Solid => break,
                            _ => {
                                visit(landing);
                                break;
                            }
                        }
                    }
                }
                Shape::Solid => {}
                _ => visit(side),
            }
            if ramp(here) == Some(step) && self.is_walkable(side + IVec3::Z) {
                visit(side + IVec3::Z);
            }
            if ramp(self.shape(side - IVec3::Z)) == Some(-step) {
                visit(side - IVec3::Z);
            }
        }
        if up(here) && down(self.shape(p + IVec3::Z)) {
            visit(p + IVec3::Z);
        }
        if down(here) && up(self.shape(p - IVec3::Z)) {
            visit(p - IVec3::Z);
        }
    }
}
