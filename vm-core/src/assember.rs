use std::fs;

mod compiler;
mod labels;
mod memory;
mod opcode;
mod parser;
mod register;

#[cfg(test)]
mod tests;

// Re-export public API
pub use compiler::{compile, compile_parallel, compile_to_memory};
pub use memory::{AssembledProgram, MemorySegment, MemoryState};

pub fn compilte_y86(path: String) -> Result<MemoryState, Box<dyn std::error::Error>> {
    // TODO: Compiltes txt file.
    let y86_content = fs::read_to_string(path)?;

    let state = compile_to_memory(y86_content);
    Ok(state)
}
