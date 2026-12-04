//! Guards every guest call passes: which phase may reach which import, and bounded diagnostics
//! that guest-chosen names cannot inflate or steer; and the engine's own failures, never a
//! rule's.
mod diagnostics;
mod engine;
mod phases;
