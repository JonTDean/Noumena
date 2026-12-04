//! The bytes a navigation map holds as it is built, at most a limit at its peak. Each item is
//! charged a fixed size and growing vectors a fixed capacity, not what the target lays out or
//! the allocator grants, so a map's charge is the same on every platform and allocator.
use super::MapError;
use bevy_math::IVec3;
use noumena_world::Shape;

/// A type the meter charges, at a fixed size: its size on a 64-bit target, as a 64-bit build
/// checks, and no less than its size on any other.
pub(crate) trait Charged {
    const BYTES: usize;
}

impl Charged for Shape {
    const BYTES: usize = 1;
}

impl Charged for u32 {
    const BYTES: usize = 4;
}

impl Charged for IVec3 {
    const BYTES: usize = 12;
}

/// A chunk slice's revision.
impl Charged for (IVec3, u64) {
    const BYTES: usize = 24;
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(
    size_of::<Shape>() == Shape::BYTES
        && size_of::<u32>() == u32::BYTES
        && size_of::<IVec3>() == IVec3::BYTES
        && size_of::<(IVec3, u64)>() == <(IVec3, u64)>::BYTES
);

/// The logical capacity of a vector that has held at most `len` items: none for an empty one,
/// else the least power of two at least `len`, and at least four.
pub(crate) fn capacity(len: usize) -> usize {
    match len {
        0 => 0,
        _ => len.next_power_of_two().max(4),
    }
}

#[derive(Debug)]
pub(crate) struct Meter {
    limit: usize,
    held: usize,
    peak: usize,
}

impl Meter {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            held: 0,
            peak: 0,
        }
    }

    /// Charges `count` items of `T` held from now on.
    pub fn hold<T: Charged>(&mut self, count: usize) -> Result<(), MapError> {
        let bytes = count.checked_mul(T::BYTES);
        let held = bytes.and_then(|bytes| self.held.checked_add(bytes));
        self.held = held
            .filter(|&held| held <= self.limit)
            .ok_or(MapError::Memory)?;
        self.peak = self.peak.max(self.held);
        Ok(())
    }

    /// Returns `count` items of `T` held until now.
    pub fn release<T: Charged>(&mut self, count: usize) {
        self.held -= count * T::BYTES;
    }

    /// Pushes `item` onto `items`, which only grows, first charging any growth: the grown
    /// buffer is held beside the old one as the items are copied.
    pub fn push<T: Charged>(&mut self, items: &mut Vec<T>, item: T) -> Result<(), MapError> {
        let (old, new) = (capacity(items.len()), capacity(items.len() + 1));
        if new > old {
            self.hold::<T>(new)?;
            self.release::<T>(old);
            items.reserve_exact(new - items.len());
        }
        items.push(item);
        Ok(())
    }

    /// The bytes held, and the most held at once.
    pub fn bytes(&self) -> (usize, usize) {
        (self.held, self.peak)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growth_holds_both_buffers_at_its_peak_and_refuses_past_the_limit() {
        assert_eq!(
            (1..=9).map(capacity).collect::<Vec<_>>(),
            [4, 4, 4, 4, 8, 8, 8, 8, 16]
        );
        let mut meter = Meter::new(12 * 4);
        let mut items = Vec::new();
        for item in 0..8u32 {
            meter.push(&mut items, item).unwrap();
        }
        // Growing from four to eight held twelve at once, then eight.
        assert_eq!(meter.bytes(), (8 * 4, 12 * 4));
        assert_eq!(meter.push(&mut items, 8), Err(MapError::Memory));
        assert_eq!(items.len(), 8);
        assert_eq!(meter.hold::<IVec3>(usize::MAX), Err(MapError::Memory));
        assert_eq!(meter.bytes(), (8 * 4, 12 * 4));
        meter.release::<u32>(8);
        assert_eq!(meter.bytes(), (0, 12 * 4));
    }
}
