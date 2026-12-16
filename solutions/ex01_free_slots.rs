//! One more job needs a free slot. Equality means they are all occupied.

pub fn has_room(busy: u32, slots: u32) -> bool {
    busy < slots
}
