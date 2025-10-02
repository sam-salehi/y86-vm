//! Y86-64 Opcode mappings

/// Map instruction mnemonic to opcode
pub fn opcode_for(mnemonic: &str) -> Option<u8> {
    match mnemonic {
        "halt" => Some(0x00),
        "nop" => Some(0x10),
        // Conditional moves (64-bit)
        "rrmovq" => Some(0x20),
        "cmovle" => Some(0x21),
        "cmovl" => Some(0x22),
        "cmove" => Some(0x23),
        "cmovne" => Some(0x24),
        "cmovge" => Some(0x25),
        "cmovg" => Some(0x26),
        // Immediate move (64-bit)
        "irmovq" => Some(0x30),
        // Memory moves (64-bit)
        "rmmovq" => Some(0x40),
        "mrmovq" => Some(0x50),
        // Arithmetic operations (64-bit)
        "addq" => Some(0x60),
        "subq" => Some(0x61),
        "andq" => Some(0x62),
        "xorq" => Some(0x63),
        // Jumps
        "jmp" => Some(0x70),
        "jle" => Some(0x71),
        "jl" => Some(0x72),
        "je" => Some(0x73),
        "jne" => Some(0x74),
        "jge" => Some(0x75),
        "jg" => Some(0x76),
        // Call and return
        "call" => Some(0x80),
        "ret" => Some(0x90),
        // Stack operations (64-bit)
        "pushq" => Some(0xA0),
        "popq" => Some(0xB0),
        _ => None,
    }
}

