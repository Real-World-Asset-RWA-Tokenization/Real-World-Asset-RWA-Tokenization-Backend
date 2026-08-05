#![no_std]
// Soroban SDK generates contract interfaces with many parameters
// (e.g. initialize with 13 args), which trips clippy::too_many_arguments.
#![allow(clippy::too_many_arguments)]

mod storage;
mod contract;
mod test;
mod integration;

pub use contract::*;
