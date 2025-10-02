//! Parsing utilities for Y86-64 assembly

use super::register::Register;

/// Parse immediate value (supports decimal and hex formats)
pub fn parse_imm(s: &str) -> Result<i64, String> {
    let t = s.trim_start_matches('$').trim_end_matches(',');
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16).map_err(|e| e.to_string())
    } else {
        t.parse::<i64>().map_err(|e| e.to_string())
    }
}

/// Parse a single register operand
#[allow(non_snake_case)]
pub fn parse_reg(s: &str) -> u8 {
    s.parse::<Register>()
        .expect("Bad register")
        .code()
}

/// Parse two register operands
#[allow(non_snake_case)]
pub fn parse_two_regs(parts: &[&str]) -> (u8, u8) {
    let rA = parse_reg(parts.get(1).expect("missing rA"));
    let rB = parse_reg(parts.get(2).expect("missing rB"));
    (rA, rB)
}

/// Parse memory operand format: offset(register)
pub fn parse_mem_operand(operand: &str, error_msg: &str) -> (i64, Register) {
    let operand = operand.trim_end_matches(',');
    if !operand.contains('(') {
        panic!("{}", error_msg);
    }
    
    let mut split = operand.split('(');
    let offset_str = split.next().unwrap();
    let reg_str = split.next().unwrap().trim_end_matches(')');
    
    let offset = parse_imm(offset_str).unwrap_or_else(|e| panic!("Bad offset: {}", e));
    let reg = reg_str.trim_end_matches(',').parse::<Register>().expect("Bad register");
    (offset, reg)
}

