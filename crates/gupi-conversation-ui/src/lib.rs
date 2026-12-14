//! Gupi internal conversation-ui capability.
mod camera;
pub mod chrome;
pub mod command_palette;
pub mod components;
pub mod composer;
pub mod diagnostic;
pub mod home;
pub mod host;
#[cfg(feature = "performance")]
pub mod performance;

mod tool_icon;
