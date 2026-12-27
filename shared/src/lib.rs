//! Data types used by both the agent and the server.

mod cpu;
mod disk;
mod memory;
mod report;

pub use cpu::CpuTimes;
pub use disk::Disk;
pub use memory::Memory;
pub use report::Report;
