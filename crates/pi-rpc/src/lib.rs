#![doc = include_str!("../README.md")]
mod client;
mod error;
mod jsonl;
pub mod probe;
pub mod protocol;
pub use client::{
    BashRequest, Client, CloseReport, ConnectionState, EventStream, LaunchOptions, Limits,
};
pub use error::Error;

mod process;
#[cfg(windows)]
pub mod windows_job;
