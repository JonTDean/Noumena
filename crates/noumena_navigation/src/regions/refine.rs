use crate::{NavigationMap, PathError, map::CARDINAL, path::Budget};
use bevy_math::IVec3;
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord};
use std::collections::VecDeque;

const AREA: usize = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize;

impl NavigationMap {
    /// Search from the fixed exit. Its parent directions give the same continuation when an
    /// animal resumes from any later tile on the route.
    pub(crate) fn refine(
        &self,
        start: IVec3,
        end: IVec3,
        budget: &mut Budget,
        path: &mut Vec<IVec3>,
    ) -> Result<(), PathError> {
        if start == end {
            return Ok(());
        }
        let region = self.regions.at(self, end);
        let local = |p| ChunkCoord::local_index(p) % AREA;
        let mut toward_exit = [u8::MAX; AREA];
        toward_exit[local(end)] = 4;
        let mut queue = VecDeque::from([end]);
        while let Some(p) = queue.pop_front() {
            budget.expand()?;
            if p == start {
                let mut current = start;
                while current != end {
                    current += CARDINAL[toward_exit[local(current)] as usize];
                    path.push(current);
                }
                return Ok(());
            }
            for (i, step) in CARDINAL.iter().enumerate() {
                let n = p + *step;
                let index = local(n);
                if toward_exit[index] == u8::MAX && self.regions.at(self, n) == region {
                    toward_exit[index] = ((i + 2) % 4) as u8;
                    queue.push_back(n);
                }
            }
        }
        unreachable!("endpoints have the same cardinal component label")
    }
}
