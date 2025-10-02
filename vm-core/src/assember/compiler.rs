//! Core compilation logic for Y86-64 assembly

use std::collections::BTreeMap;
use rayon::prelude::*;
use super::opcode::opcode_for;
use super::parser::{parse_imm, parse_reg, parse_two_regs, parse_mem_operand};
use super::memory::{ByteCode, MemoryState};
use super::labels::{LabelTable, is_label_definition, extract_label_name, is_label_reference, resolve_label};

/// Compile Y86-64 assembly to flat bytecode string
/// 
/// # Arguments
/// * `code` - Assembly source code as a String
/// 
/// # Returns
/// * Hex-formatted bytecode string (e.g., "30 F0 0A 00 00 00 00 00 00 00")
pub fn compile(code: String) -> String {
    let memory = compile_to_memory(code);
    
    if memory.memory.is_empty() {
        return String::new();
    }
    
    let min_addr = *memory.memory.keys().min().unwrap();
    let max_addr = *memory.memory.keys().max().unwrap();
    
    let bytes: Vec<u8> = (min_addr..=max_addr)
        .filter_map(|addr| memory.get(addr))
        .collect();
    
    ByteCode(bytes).to_string()
}

/// Compile Y86-64 assembly to complete memory state with entry point
/// 
/// This function handles `.pos` directives and label resolution.
/// Uses a two-pass approach:
/// - Pass 1: Collect label addresses
/// - Pass 2: Compile instructions with resolved labels
/// 
/// # Arguments
/// * `code` - Assembly source code as a String
/// 
/// # Returns
/// * `MemoryState` - Complete memory state with entry point
pub fn compile_to_memory(code: String) -> MemoryState {
    // First pass: collect labels
    let labels = collect_labels(&code);
    
    // Second pass: compile with label resolution
    compile_with_labels(&code, &labels)
}

/// First pass: collect all label definitions and their addresses
fn collect_labels(code: &str) -> LabelTable {
    let mut labels = LabelTable::new();
    let mut current_pos: usize = 0;
    
    for line in code.lines() {
        let line = line.trim();
        
        // Skip empty lines and comments
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        
        // Handle .pos directive
        if line.starts_with(".pos") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            let addr_str = parts.get(1).expect("Missing address for .pos");
            current_pos = if let Some(hex) = addr_str.strip_prefix("0x").or_else(|| addr_str.strip_prefix("0X")) {
                usize::from_str_radix(hex, 16).expect("Invalid hex address")
            } else {
                addr_str.parse().expect("Invalid address")
            };
            continue;
        }
        
        // Handle .quad directive
        if line.starts_with(".quad") {
            current_pos += 8;
            continue;
        }
        
        // Check for label definition
        if is_label_definition(line) {
            let label_name = extract_label_name(line);
            labels.insert(label_name, current_pos);
            continue;
        }
        
        // Skip other directives
        if line.starts_with('.') {
            continue;
        }
        
        // Calculate instruction size
        let mut temp_bytes = Vec::new();
        // Use placeholder 0 for all label references during size calculation
        let mut dummy_labels = LabelTable::new();
        // Pre-fill with placeholder for size calculation
        compile_instruct_for_size(line, &mut temp_bytes);
        current_pos += temp_bytes.len();
    }
    
    labels
}

/// Second pass: compile with label resolution
fn compile_with_labels(code: &str, labels: &LabelTable) -> MemoryState {
    let mut segments: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
    let mut current_pos: usize = 0;
    let mut current_segment: Vec<u8> = Vec::new();
    let mut segment_start = 0;
    let mut entry_point = 0;
    let mut first_instruction = true;

    for line in code.lines() {
        let line = line.trim();
        
        // Skip empty lines and comments
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        
        // Skip label definitions
        if is_label_definition(line) {
            continue;
        }
        
        // Handle directives
        if line.starts_with('.') {
            let parts: Vec<&str> = line.split_whitespace().collect();
            let directive = parts[0];
            
            match directive {
                ".pos" => {
                    // Save current segment if it has data
                    if !current_segment.is_empty() {
                        segments.insert(segment_start, current_segment.clone());
                        current_segment.clear();
                    }
                    
                    // Set new position
                    let addr_str = parts.get(1).expect("Missing address for .pos");
                    current_pos = if let Some(hex) = addr_str.strip_prefix("0x").or_else(|| addr_str.strip_prefix("0X")) {
                        usize::from_str_radix(hex, 16).expect("Invalid hex address")
                    } else {
                        addr_str.parse().expect("Invalid address")
                    };
                    segment_start = current_pos;
                }
                ".quad" => {
                    // Insert 8-byte constant (data, not instruction)
                    let val_str = parts.get(1).expect("Missing value for .quad");
                    let value: u64 = if let Some(hex) = val_str.strip_prefix("0x").or_else(|| val_str.strip_prefix("0X")) {
                        u64::from_str_radix(hex, 16).expect("Invalid hex value for .quad")
                    } else if let Some(stripped) = val_str.strip_prefix("$0x").or_else(|| val_str.strip_prefix("$0X")) {
                        u64::from_str_radix(stripped, 16).expect("Invalid hex value for .quad")
                    } else {
                        val_str.trim_start_matches('$').parse().expect("Invalid .quad value")
                    };
                    current_segment.extend_from_slice(&value.to_le_bytes());
                    current_pos += 8;
                }
                _ => {
                    // Skip unknown directives
                    continue;
                }
            }
        } else {
            // Regular instruction
            let mut temp_bytes = Vec::new();
            compile_instruct_with_labels(line, &mut temp_bytes, labels);
            
            // Track first instruction as entry point
            if first_instruction {
                entry_point = current_pos;
                first_instruction = false;
            }
            
            current_pos += temp_bytes.len();
            current_segment.extend(temp_bytes);
        }
    }
    
    // Save final segment
    if !current_segment.is_empty() {
        segments.insert(segment_start, current_segment);
    }
    
    // Build memory state from segments
    let mut memory = MemoryState::new();
    memory.entry_point = entry_point;
    
    for (start_addr, bytes) in segments {
        for (offset, &byte) in bytes.iter().enumerate() {
            memory.set(start_addr + offset, byte);
        }
    }
    
    memory
}

/// Compile Y86-64 assembly using parallel processing
/// 
/// Note: Does not support `.pos` or `.quad` directives (use `compile` for those)
/// 
/// # Arguments
/// * `code` - Assembly source code as a String
/// 
/// # Returns
/// * Hex-formatted bytecode string
pub fn compile_parallel(code: String) -> String {
    let lines: Vec<&str> = code
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("//"))
        .collect();
    
    let instruction_bytes: Vec<Vec<u8>> = lines
        .par_iter()
        .map(|line| {
            let mut temp_bytes = Vec::new();
            compile_instruct(line, &mut temp_bytes);
            temp_bytes
        })
        .collect();
    
    let mut final_bytes = Vec::new();
    for bytes in instruction_bytes {
        final_bytes.extend_from_slice(&bytes);
    }
    
    ByteCode(final_bytes).to_string()
}

/// Compile a single instruction line into bytecode (without label support)
#[allow(non_snake_case)]
pub fn compile_instruct(line: &str, byte_code: &mut Vec<u8>) {
    compile_instruct_with_labels(line, byte_code, &LabelTable::new());
}

/// Compile instruction for size calculation only (labels resolve to 0)
#[allow(non_snake_case)]
fn compile_instruct_for_size(line: &str, byte_code: &mut Vec<u8>) {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let opcode = opcode_for(parts[0]).expect("Instruction not found!");
    
    byte_code.push(opcode);
    
    match opcode {
        // halt, nop, ret - no operands
        0x00 | 0x10 | 0x90 => {},
        
        // rrmovq, cmovXX, OPq - two registers  
        0x20..=0x26 | 0x60..=0x63 => {
            byte_code.push(0);  // placeholder
        }
        
        // irmovq - register + 8-byte immediate
        0x30 => {
            byte_code.push(0xF0);  // placeholder (0xF for no src, any dst)
            byte_code.extend_from_slice(&[0; 8]); // placeholder immediate
        }
        
        // jXX, call - 8-byte address
        0x70..=0x76 | 0x80 => {
            byte_code.extend_from_slice(&[0; 8]); // placeholder address
        }
        
        // rmmovq, mrmovq - register + 8-byte offset
        0x40 | 0x50 => {
            byte_code.push(0);  // placeholder
            byte_code.extend_from_slice(&[0; 8]); // placeholder offset
        }
        
        // pushq, popq - single register
        0xA0 | 0xB0 => {
            byte_code.push(0);  // placeholder
        }
        
        _ => panic!("Opcode not implemented"),
    }
}

/// Compile a single instruction line into bytecode with label resolution
#[allow(non_snake_case)]
fn compile_instruct_with_labels(line: &str, byte_code: &mut Vec<u8>, labels: &LabelTable) {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let opcode = opcode_for(parts[0]).expect("Instruction not found!");

    byte_code.push(opcode);
    
    match opcode {
        // halt, nop, ret - no operands
        0x00 | 0x10 | 0x90 => {},
        
        // rrmovq, cmovXX, OPq - two registers
        0x20..=0x26 | 0x60..=0x63 => {
            let (rA, rB) = parse_two_regs(&parts);
            byte_code.push((rA << 4) | rB);
        }
        
        // irmovq - immediate + register
        0x30 => {
            let imm_str = parts.get(1).expect("Missing immediate");
            let reg_str = parts.get(2).expect("Missing register");
            
            let imm = if is_label_reference(imm_str) {
                resolve_label(imm_str, labels).unwrap_or_else(|e| panic!("{}", e))
            } else {
                parse_imm(imm_str).unwrap_or_else(|e| panic!("Bad immediate: {}", e))
            };
            let rB = parse_reg(reg_str);
            
            byte_code.push(0xF0 | rB);
            byte_code.extend_from_slice(&imm.to_le_bytes());
        }
        
        // rmmovq - register to memory
        0x40 => {
            let reg_str = parts.get(1).expect("Missing register");
            let mem_str = parts.get(2).expect("Missing memory operand");
            
            let rA = parse_reg(reg_str);
            let (offset, base_reg) = parse_mem_operand(mem_str, "Bad rmmovq format");
            let rB = base_reg.code();
            
            byte_code.push((rA << 4) | rB);
            byte_code.extend_from_slice(&offset.to_le_bytes());
        }
        
        // mrmovq - memory to register
        0x50 => {
            let mem_str = parts.get(1).expect("Missing memory operand");
            let reg_str = parts.get(2).expect("Missing register");
            
            let (offset, base_reg) = parse_mem_operand(mem_str, "Bad mrmovq format");
            let rA = base_reg.code();
            let rB = parse_reg(reg_str);
            
            byte_code.push((rA << 4) | rB);
            byte_code.extend_from_slice(&offset.to_le_bytes());
        }
        
        // jXX, call - destination address
        0x70..=0x76 | 0x80 => {
            let dest_str = parts.get(1).expect("Missing destination");
            let dest = if is_label_reference(dest_str) {
                resolve_label(dest_str, labels).unwrap_or_else(|e| panic!("{}", e))
            } else {
                parse_imm(dest_str).unwrap_or_else(|e| panic!("Bad destination: {}", e))
            };
            byte_code.extend_from_slice(&dest.to_le_bytes());
        }
        
        // pushq, popq - single register
        0xA0 | 0xB0 => {
            let reg_str = parts.get(1).expect("Missing register");
            let rA = parse_reg(reg_str);
            byte_code.push((rA << 4) | 0xF);
        }
        
        _ => panic!("Opcode not implemented"),
    }
}

