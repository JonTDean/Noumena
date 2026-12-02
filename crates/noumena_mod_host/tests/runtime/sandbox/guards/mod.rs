//! Guards every guest call passes: which phase may reach which import, and bounded diagnostics
//! that guest-chosen names cannot inflate or steer.
mod diagnostics;
mod phases;
