//! Y86-64 Assembler
//! 
//! This module provides functionality to assemble Y86-64 assembly code into bytecode.
//! It supports all Y86-64 instructions and directives like `.pos` and `.quad`.
//!
//! # Example
//! 
//! ```
//! use vm_core::assember::{compile, compile_to_memory};
//! 
//! // Compile to hex string
//! let code = "irmovq $42, $rax\nhalt";
//! let bytecode = compile(code.to_string());
//! 
//! // Compile to memory state with entry point
//! let memory = compile_to_memory(code.to_string());
//! println!("Entry point: 0x{:X}", memory.entry_point);
//! ```

mod register;
mod opcode;
mod parser;
mod memory;
mod labels;
mod compiler;

#[cfg(test)]
mod tests;

// Re-export public API
pub use memory::{MemoryState, MemorySegment, AssembledProgram};
pub use compiler::{compile, compile_to_memory, compile_parallel};

