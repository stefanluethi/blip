//! The widgets: the look they share, the time range all of them show with its controls
//! and timeline, and the views.

pub mod memory;
pub mod theme;
pub mod time;
pub mod view;

#[cfg(any(test, all(feature = "test-util", not(target_arch = "wasm32"))))]
#[doc(hidden)]
pub mod testing;
