//! Data types used by both the agent and the server.

mod cpu;
mod disk;
mod memory;

pub use cpu::CpuTimes;
pub use disk::Disk;
pub use memory::Memory;
