//! Y86-64 Register definitions and operations

/// Y86-64 Register enumeration
#[derive(Debug, Clone, Copy)]
#[allow(non_camel_case_types)]
pub enum Register {
    rax,
    rcx,
    rdx,
    rbx,
    rsp,
    rbp,
    rsi,
    rdi,
    r8,
    r9,
    r10,
    r11,
    r12,
    r13,
    r14,
    None,
}

impl Register {
    /// Returns the 4-bit register code for this register
    pub fn code(&self) -> u8 {
        match self {
            Register::rax => 0,
            Register::rcx => 1,
            Register::rdx => 2,
            Register::rbx => 3,
            Register::rsp => 4,
            Register::rbp => 5,
            Register::rsi => 6,
            Register::rdi => 7,
            Register::r8  => 8,
            Register::r9  => 9,
            Register::r10 => 10,
            Register::r11 => 11,
            Register::r12 => 12,
            Register::r13 => 13,
            Register::r14 => 14,
            Register::None => 0xF,
        }
    }
}

impl std::str::FromStr for Register {
    type Err = String;
    
    /// Parse a register from assembly syntax (e.g., "$rax", "$rbx")
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_end_matches(',');
        match s {
            "$rax" => Ok(Register::rax),
            "$rcx" => Ok(Register::rcx),
            "$rdx" => Ok(Register::rdx),
            "$rbx" => Ok(Register::rbx),
            "$rsp" => Ok(Register::rsp),
            "$rbp" => Ok(Register::rbp),
            "$rsi" => Ok(Register::rsi),
            "$rdi" => Ok(Register::rdi),
            "$r8" => Ok(Register::r8),
            "$r9" => Ok(Register::r9),
            "$r10" => Ok(Register::r10),
            "$r11" => Ok(Register::r11),
            "$r12" => Ok(Register::r12),
            "$r13" => Ok(Register::r13),
            "$r14" => Ok(Register::r14),
            "$none" => Ok(Register::None),
            _ => Err(format!("Invalid register: {}", s)),
        }
    }
}

