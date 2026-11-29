//! A sparse spatial tree of slices already delivered within the current subscription.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use super::{Bounds, Region, Slice};

#[derive(Default)]
pub(super) enum Coverage {
    #[default]
    Empty,
    Full,
    Branch(Box<[Self; 2]>),
}

impl Coverage {
    pub fn mark(&mut self, extent: Bounds, slice: Slice) {
        let Some(parts) = extent.bisect() else {
            *self = Self::Full;
            return;
        };
        let side = usize::from(parts[1].contains(slice));
        self.children()[side].mark(parts[side], slice);
        self.collapse();
    }

    pub fn retain_inside(&mut self, extent: Bounds, view: Bounds) {
        let Some(overlap) = extent.intersection(view) else {
            *self = Self::Empty;
            return;
        };
        if overlap == extent || matches!(self, Self::Empty) {
            return;
        }
        let parts = extent
            .bisect()
            .expect("partially intersecting box can split");
        for (child, bounds) in self.children().iter_mut().zip(parts) {
            child.retain_inside(bounds, overlap);
        }
        self.collapse();
    }

    /// Returns a free box whose nearest slice attains the minimum view distance.
    pub fn nearest_pending_box(&self, region: Region) -> Option<Bounds> {
        let mut queue = BinaryHeap::new();
        queue.extend(Visit::new(self, region.extent, region).map(Reverse));
        while let Some(Reverse(visit)) = queue.pop() {
            match visit.coverage {
                Self::Empty => return Some(visit.visible),
                Self::Full => unreachable!("full boxes are never queued"),
                Self::Branch(children) => {
                    let parts = visit.extent.bisect().expect("branch has two spatial parts");
                    queue.extend(children.iter().zip(parts).filter_map(|(child, extent)| {
                        Visit::new(child, extent, region).map(Reverse)
                    }));
                }
            }
        }
        None
    }

    fn children(&mut self) -> &mut [Self; 2] {
        match self {
            Self::Empty => *self = Self::Branch(Box::new([Self::Empty, Self::Empty])),
            Self::Full => *self = Self::Branch(Box::new([Self::Full, Self::Full])),
            Self::Branch(_) => {}
        }
        let Self::Branch(children) = self else {
            unreachable!()
        };
        children
    }

    fn collapse(&mut self) {
        if let Self::Branch(children) = self {
            if matches!(**children, [Self::Empty, Self::Empty]) {
                *self = Self::Empty;
            } else if matches!(**children, [Self::Full, Self::Full]) {
                *self = Self::Full;
            }
        }
    }
}

struct Visit<'a> {
    coverage: &'a Coverage,
    extent: Bounds,
    visible: Bounds,
    distance: i128,
}

impl<'a> Visit<'a> {
    fn new(coverage: &'a Coverage, extent: Bounds, region: Region) -> Option<Self> {
        if matches!(coverage, Coverage::Full) {
            return None;
        }
        let visible = extent.intersection(region.bounds)?;
        let distance = visible.min_distance_squared(region.tile_centre_twice);
        Some(Self {
            coverage,
            extent,
            visible,
            distance,
        })
    }

    fn key(&self) -> (i128, Bounds) {
        (self.distance, self.visible)
    }
}

impl Ord for Visit<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key().cmp(&other.key())
    }
}

impl PartialOrd for Visit<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Visit<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Visit<'_> {}
