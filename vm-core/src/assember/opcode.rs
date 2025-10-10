//! Y86-64 Opcode mappings

pub fn opcode_for(mnemonic: &str) -> Option<u8> {
    match mnemonic {
        "halt" => Some(0x00),
        "nop" => Some(0x10),
        "rrmovq" => Some(0x20),
        "cmovle" => Some(0x21),
        "cmovl" => Some(0x22),
        "cmove" => Some(0x23),
        "cmovne" => Some(0x24),
        "cmovge" => Some(0x25),
        "cmovg" => Some(0x26),
        "irmovq" => Some(0x30),
        "rmmovq" => Some(0x40),
        "mrmovq" => Some(0x50),
        "addq" => Some(0x60),
        "subq" => Some(0x61),
        "andq" => Some(0x62),
        "xorq" => Some(0x63),
        "jmp" => Some(0x70),
        "jle" => Some(0x71),
        "jl" => Some(0x72),
        "je" => Some(0x73),
        "jne" => Some(0x74),
        "jge" => Some(0x75),
        "jg" => Some(0x76),
        "call" => Some(0x80),
        "ret" => Some(0x90),
        "pushq" => Some(0xA0),
        "popq" => Some(0xB0),
        _ => None,
    }
}
