use itertools::Itertools;
use std::fmt;
/// Wrapper for bytecode with hex formatting
pub struct ByteCode(pub Vec<u8>);

impl ByteCode {
    #[allow(dead_code)]
    pub fn new() -> Self {
        ByteCode(Vec::new())
    }

    #[allow(dead_code)]
    pub fn with_capacity(cap: usize) -> Self {
        ByteCode(Vec::with_capacity(cap))
    }
}

impl fmt::Display for ByteCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, byte) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, " ")?;
            }
            write!(f, "{:02X}", byte)?;
        }
        Ok(())
    }
}

/// Assembled program with position information
#[derive(Debug)]
pub struct AssembledProgram {
    pub start_address: usize,
    pub segments: Vec<MemorySegment>,
}

/// A contiguous segment of assembled bytes at a specific address
#[derive(Debug)]
pub struct MemorySegment {
    pub address: usize,
    pub bytes: Vec<u8>,
}

/// Complete memory state with address-to-byte mapping and entry point
#[derive(Debug, Clone)]
pub struct MemoryState {
    /// Sparse memory representation (address -> byte)
    pub memory: std::collections::HashMap<usize, u8>,
    /// Program counter start address (first instruction)
    pub entry_point: usize,
}

impl MemoryState {
    pub fn new() -> Self {
        MemoryState {
            memory: std::collections::HashMap::new(),
            entry_point: 0,
        }
    }

    /// Get a byte at a specific address
    pub fn get(&self, address: usize) -> Option<u8> {
        self.memory.get(&address).copied()
    }

    /// Set a byte at a specific address
    pub fn set(&mut self, address: usize, value: u8) {
        self.memory.insert(address, value);
    }

    /// Get a range of bytes (returns 0 for unmapped addresses)
    pub fn get_range(&self, start: usize, len: usize) -> Vec<u8> {
        (start..start + len)
            .map(|addr| self.get(addr).unwrap_or(0))
            .collect()
    }

    // dumps all memory in hexadecimal format:
    pub fn dump(&self) -> String {
        let mut result = String::new();
        // get maximum address from Hasmap
        for address in self.memory.keys().sorted() {
            let val = self.memory.get(address).unwrap();
            result.push_str(&format!("{:04x}: {}\n", address, val));
        }
        result
    }
}

impl AssembledProgram {
    pub fn to_hex_string(&self) -> String {
        let mut result = String::new();
        for segment in &self.segments {
            result.push_str(&ByteCode(segment.bytes.clone()).to_string());
        }
        result
    }

    pub fn to_flat_bytes(&self) -> Vec<u8> {
        let mut all_bytes = Vec::new();
        for segment in &self.segments {
            all_bytes.extend_from_slice(&segment.bytes);
        }
        all_bytes
    }
}
