//! Tests for the Y86-64 assembler

use super::compiler::{compile, compile_to_memory, compile_parallel};

// Basic Instruction Tests

#[test]
fn test_halt() {
    let code = "halt".to_string();
    let result = compile(code);
    assert_eq!(result, "00");
}

#[test]
fn test_rrmovq() {
    let code = "rrmovq $rax, $rbx".to_string();
    let result = compile(code);
    // opcode 0x20, rA=0 (rax), rB=3 (rbx)
    assert_eq!(result, "20 03");
}

#[test]
fn test_irmovq() {
    let code = "irmovq $42, $rax".to_string();
    let result = compile(code);
    // opcode 0x30, rA=F, rB=0, then 8-byte immediate (little endian)
    assert_eq!(result, "30 F0 2A 00 00 00 00 00 00 00");
}

#[test]
fn test_irmovq_hex() {
    let code = "irmovq $0xFF, $rdx".to_string();
    let result = compile(code);
    // 0xFF = 255, rdx=2, 8-byte immediate
    assert_eq!(result, "30 F2 FF 00 00 00 00 00 00 00");
}

#[test]
fn test_mrmovq() {
    let code = "mrmovq 8($rsp), $rax".to_string();
    let result = compile(code);
    // opcode 0x50, rA=4 (rsp), rB=0 (rax), 8-byte offset
    assert_eq!(result, "50 40 08 00 00 00 00 00 00 00");
}

#[test]
fn test_multiline() {
    let code = r#"
        irmovq $10, $rax
        rrmovq $rax, $rbx
        halt
    "#.to_string();
    let result = compile(code);
    // irmovq: 30 F0 0A 00 00 00 00 00 00 00 (10 bytes)
    // rrmovq: 20 03 (2 bytes)
    // halt: 00 (1 byte)
    assert_eq!(result, "30 F0 0A 00 00 00 00 00 00 00 20 03 00");
}

#[test]
fn test_comments_and_blank_lines() {
    let code = r#"
        # This is a comment
        irmovq $5, $rcx
        
        // Another comment
        halt
    "#.to_string();
    let result = compile(code);
    // irmovq $5, $rcx: 30 F1 05 00 00 00 00 00 00 00 (rcx=1)
    // halt: 00
    assert_eq!(result, "30 F1 05 00 00 00 00 00 00 00 00");
}

// Test some bad code. 
#[test]
#[should_panic(expected = "Invalid register")]
fn test_bad_register() {
    let code = "rrmovq $rax, $invalid".to_string();
    compile(code);
}

#[test]
#[should_panic(expected = "Invalid register")]
fn test_register_without_dollar() {
    let code = "rrmovq rax, rbx".to_string();
    compile(code);
}

// Error Handling Tests

#[test]
#[should_panic(expected = "Instruction not found")]
fn test_invalid_instruction() {
    let code = "invalid $rax, $rbx".to_string();
    compile(code);
}

#[test]
#[should_panic(expected = "missing rB")]
fn test_missing_operand() {
    let code = "rrmovq $rax".to_string();
    compile(code);
}

    #[test]
    #[should_panic(expected = "Bad immediate")]
    fn test_invalid_immediate() {
        let code = "irmovq $0xZZZ, $rax".to_string();
        compile(code);
    }

#[test]
#[should_panic(expected = "Bad mrmovq format")]
fn test_mrmovq_bad_format() {
    let code = "mrmovq $rsp, $rax".to_string();
    compile(code);
}

#[test]
#[should_panic(expected = "Bad offset")]
fn test_mrmovq_bad_offset() {
    let code = "mrmovq xyz($rsp), $rax".to_string();
    compile(code);
}

// Parallel Compilation Tests
#[test]
fn test_parallel_vs_sequential() {
    let code = r#"
        irmovq $10, $rax
        irmovq $20, $rbx
        addq $rbx, $rax
        rmmovq $rax, 8($rbp)
        popq $rbp
        ret
    "#.to_string();
    
    let sequential = compile(code.clone());
    let parallel = compile_parallel(code);
    
    assert_eq!(sequential, parallel, "Parallel compilation should match sequential");
}

#[test]
fn test_parallel_large_program() {
    let mut code = String::new();
    for i in 0..1000 {
        code.push_str(&format!("irmovq ${}, $rax\n", i));
        code.push_str("addq $rax, $rbx\n");
    }
    code.push_str("halt\n");
    
    let sequential = compile(code.clone());
    let parallel = compile_parallel(code.clone());
    
    assert_eq!(sequential, parallel, "Large parallel program should match sequential");
}


// Test new instructions
#[test]
fn test_nop() {
    let code = "nop".to_string();
    let result = compile(code);
    assert_eq!(result, "10");
}

#[test]
fn test_conditional_moves() {
    let code = "cmovle $rax, $rbx".to_string();
    assert_eq!(compile(code), "21 03");
    
    let code = "cmovl $rcx, $rdx".to_string();
    assert_eq!(compile(code), "22 12");
    
    let code = "cmove $rsi, $rdi".to_string();
    assert_eq!(compile(code), "23 67");
    
    let code = "cmovne $r8, $r9".to_string();
    assert_eq!(compile(code), "24 89");
    
    let code = "cmovge $r10, $r11".to_string();
    assert_eq!(compile(code), "25 AB");
    
    let code = "cmovg $r12, $r13".to_string();
    assert_eq!(compile(code), "26 CD");
}

#[test]
fn test_rmmovq() {
    let code = "rmmovq $rax, 16($rbp)".to_string();
    let result = compile(code);
    // opcode 0x40, rA=0 (rax), rB=5 (rbp), 8-byte offset=16
    assert_eq!(result, "40 05 10 00 00 00 00 00 00 00");
}

#[test]
fn test_arithmetic() {
    let code = "addq $rax, $rbx".to_string();
    assert_eq!(compile(code), "60 03");
    
    let code = "subq $rcx, $rdx".to_string();
    assert_eq!(compile(code), "61 12");
    
    let code = "andq $rsi, $rdi".to_string();
    assert_eq!(compile(code), "62 67");
    
    let code = "xorq $r8, $r9".to_string();
    assert_eq!(compile(code), "63 89");
}

#[test]
fn test_jumps() {
    let code = "jmp $100".to_string();
    assert_eq!(compile(code), "70 64 00 00 00 00 00 00 00");
    
    let code = "jle $0x20".to_string();
    assert_eq!(compile(code), "71 20 00 00 00 00 00 00 00");
    
    let code = "jl $50".to_string();
    assert_eq!(compile(code), "72 32 00 00 00 00 00 00 00");
    
    let code = "je $0".to_string();
    assert_eq!(compile(code), "73 00 00 00 00 00 00 00 00");
    
    let code = "jne $200".to_string();
    assert_eq!(compile(code), "74 C8 00 00 00 00 00 00 00");
    
    let code = "jge $-10".to_string();
    assert_eq!(compile(code), "75 F6 FF FF FF FF FF FF FF");
    
    let code = "jg $1000".to_string();
    assert_eq!(compile(code), "76 E8 03 00 00 00 00 00 00");
}

#[test]
fn test_call_ret() {
    let code = "call $0x100".to_string();
    assert_eq!(compile(code), "80 00 01 00 00 00 00 00 00");
    
    let code = "ret".to_string();
    assert_eq!(compile(code), "90");
}

#[test]
fn test_stack_ops() {
    let code = "pushq $rax".to_string();
    assert_eq!(compile(code), "A0 0F");
    
    let code = "popq $rbx".to_string();
    assert_eq!(compile(code), "B0 3F");
}

#[test]
fn test_complete_program() {
    let code = r#"
        # Function prologue
        pushq $rbp
        rrmovq $rsp, $rbp
        
        # Load values
        irmovq $10, $rax
        irmovq $20, $rbx
        
        # Arithmetic
        addq $rbx, $rax
        
        # Store result
        rmmovq $rax, 8($rbp)
        
        # Function epilogue
        popq $rbp
        ret
    "#.to_string();
    let result = compile(code);
    // pushq: A0 5F
    // rrmovq: 20 45
    // irmovq $10: 30 F0 0A 00 00 00 00 00 00 00
    // irmovq $20: 30 F3 14 00 00 00 00 00 00 00
    // addq: 60 30
    // rmmovq: 40 05 08 00 00 00 00 00 00 00
    // popq: B0 5F
    // ret: 90
    assert_eq!(result, "A0 5F 20 45 30 F0 0A 00 00 00 00 00 00 00 30 F3 14 00 00 00 00 00 00 00 60 30 40 05 08 00 00 00 00 00 00 00 B0 5F 90");
}

// ========================================================================
// Directive Tests (.pos, .quad)
// ========================================================================

#[test]
fn test_pos_directive_simple() {
    let code = r#"
        .pos 0x1000
        irmovq $42, $rax
        halt
    "#.to_string();
    
    // .pos is skipped in simple compile, but instructions work
    let result = compile(code);
    assert_eq!(result, "30 F0 2A 00 00 00 00 00 00 00 00");
}

#[test]
fn test_reverse_order_simple() {
    let code = r#"
        .pos 0x2000
        irmovq $42, $rax
        halt
        .pos 0x1000 
        rrmovq $rax, $rbx 
        nop
        nop
    "#.to_string();

    let result = compile(code);
    // Should be ordered by position: 0x1000 segment first, then 0x2000 segment
    // 0x1000: rrmovq (20 03) + nop (10) + nop (10)
    // 0x2000: irmovq (30 F0 2A 00 00 00 00 00 00 00) + halt (00)
    assert_eq!(result, "20 03 10 10 30 F0 2A 00 00 00 00 00 00 00 00");
}

#[test]
fn test_long_directive() {
    let code = r#"
        .quad 0x12345678
        halt
    "#.to_string();
    
    let result = compile(code);
    // 0x12345678 in little-endian (8 bytes) + halt
    assert_eq!(result, "78 56 34 12 00 00 00 00 00");
}

#[test]
fn test_long_with_instructions() {
    let code = r#"
        irmovq $10, $rax
        .quad 0xDEADBEEF
        halt
    "#.to_string();
    
    let result = compile(code);
    // irmovq: 30 F0 0A 00 00 00 00 00 00 00 (10 bytes)
    // .quad: EF BE AD DE 00 00 00 00 (8 bytes, little-endian)
    // halt: 00 (1 byte)
    assert_eq!(result, "30 F0 0A 00 00 00 00 00 00 00 EF BE AD DE 00 00 00 00 00");
}

#[test]
fn test_multiple_longs() {
    let code = r#"
        .quad 0x11111111
        .quad 0x22222222
        .quad 0x33333333
    "#.to_string();
    
    let result = compile(code);
    // Each .quad is 8 bytes in little-endian
    assert_eq!(result, "11 11 11 11 00 00 00 00 22 22 22 22 00 00 00 00 33 33 33 33 00 00 00 00");
}

// ========================================================================
// Memory State Tests
// ========================================================================

#[test]
fn test_memory_state() {
    let code = r#"
        .pos 0x1000
        irmovq $42, $rax
        halt
        
        .pos 0x2000
        .quad 0xDEADBEEF
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // Check instruction at 0x1000
    assert_eq!(memory.get(0x1000), Some(0x30)); // irmovq opcode
    assert_eq!(memory.get(0x1001), Some(0xF0)); // register byte
    assert_eq!(memory.get(0x1002), Some(42));   // immediate value
    assert_eq!(memory.get(0x100A), Some(0x00)); // halt
    
    // Check .quad at 0x2000
    assert_eq!(memory.get(0x2000), Some(0xEF)); // DEADBEEF little-endian
    assert_eq!(memory.get(0x2001), Some(0xBE));
    assert_eq!(memory.get(0x2002), Some(0xAD));
    assert_eq!(memory.get(0x2003), Some(0xDE));
    
    // Check empty space returns None
    assert_eq!(memory.get(0x1500), None);
    
    // Test get_range
    let instruction = memory.get_range(0x1000, 11);
    assert_eq!(instruction.len(), 11);
    assert_eq!(instruction[0], 0x30); // opcode
    assert_eq!(instruction[10], 0x00); // halt
}

#[test]
fn test_memory_dump() {
    let code = r#"
        .pos 0x100
        nop
        halt
        .pos 0x200
        .quad 0x1234
    "#.to_string();
    
    let memory = compile_to_memory(code);
    let dump = memory.dump(0x100, 0x210);
    
    // Should contain formatted output
    assert!(dump.contains("0x0100:"));
    assert!(dump.contains("10")); // nop
    assert!(dump.contains("00")); // halt
    assert!(dump.contains("0x0200:"));
    assert!(dump.contains("34 12")); // 0x1234 little-endian
}

#[test]
fn test_entry_point() {
    // Entry point should be at first instruction
    let code = "irmovq $42, $rax\nhalt";
    let memory = compile_to_memory(code.to_string());
    assert_eq!(memory.entry_point, 0);

    // Entry point should be at .pos address if that's where first instruction is
    let code2 = ".pos 0x1000\nirmovq $42, $rax\nhalt";
    let memory2 = compile_to_memory(code2.to_string());
    assert_eq!(memory2.entry_point, 0x1000);

    // Entry point should skip .quad directives
    let code3 = ".pos 0x100\n.quad 0xDEAD\nirmovq $42, $rax";
    let memory3 = compile_to_memory(code3.to_string());
    assert_eq!(memory3.entry_point, 0x108); // After the 8-byte quad
}

// ========================================================================
// Advanced Memory State Tests with .pos
// ========================================================================

#[test]
fn test_pos_memory_addresses() {
    let code = r#"
        .pos 0x0
        halt
        .pos 0x100
        nop
        .pos 0x200
        irmovq $42, $rax
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // Check each instruction is at the correct address
    assert_eq!(memory.get(0x0), Some(0x00), "halt should be at 0x0");
    assert_eq!(memory.get(0x100), Some(0x10), "nop should be at 0x100");
    assert_eq!(memory.get(0x200), Some(0x30), "irmovq should be at 0x200");
    
    // Verify gaps in memory return None
    assert_eq!(memory.get(0x50), None, "gap should return None");
    assert_eq!(memory.get(0x150), None, "gap should return None");
}

#[test]
fn test_pos_with_data_and_code() {
    let code = r#"
        .pos 0x1000
        .quad 0xCAFEBABE
        .pos 0x2000
        irmovq $0x1000, $rax
        mrmovq 0($rax), $rbx
        halt
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // Check data at 0x1000
    assert_eq!(memory.get(0x1000), Some(0xBE), "first byte of CAFEBABE");
    assert_eq!(memory.get(0x1001), Some(0xBA));
    assert_eq!(memory.get(0x1002), Some(0xFE));
    assert_eq!(memory.get(0x1003), Some(0xCA));
    
    // Check code at 0x2000
    assert_eq!(memory.get(0x2000), Some(0x30), "irmovq opcode");
    assert_eq!(memory.get(0x200A), Some(0x50), "mrmovq opcode");
    
    // Entry point should be first instruction (0x2000)
    assert_eq!(memory.entry_point, 0x2000);
}

#[test]
fn test_multiple_pos_segments() {
    let code = r#"
        .pos 0x500
        nop
        nop
        .pos 0x100
        halt
        .pos 0x300
        irmovq $1, $rax
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // Check all segments
    assert_eq!(memory.get(0x500), Some(0x10), "nop at 0x500");
    assert_eq!(memory.get(0x501), Some(0x10), "nop at 0x501");
    assert_eq!(memory.get(0x100), Some(0x00), "halt at 0x100");
    assert_eq!(memory.get(0x300), Some(0x30), "irmovq at 0x300");
    
    // Entry point should be first instruction in source (0x500)
    assert_eq!(memory.entry_point, 0x500);
}

#[test]
fn test_pos_sequential_placement() {
    let code = r#"
        .pos 0x1000
        irmovq $1, $rax
        irmovq $2, $rbx
        irmovq $3, $rcx
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // Each irmovq is 10 bytes
    assert_eq!(memory.get(0x1000), Some(0x30), "first irmovq at 0x1000");
    assert_eq!(memory.get(0x100A), Some(0x30), "second irmovq at 0x100A");
    assert_eq!(memory.get(0x1014), Some(0x30), "third irmovq at 0x1014");
    
    // Check immediate values
    assert_eq!(memory.get(0x1002), Some(1), "value 1");
    assert_eq!(memory.get(0x100C), Some(2), "value 2");
    assert_eq!(memory.get(0x1016), Some(3), "value 3");
}

#[test]
fn test_pos_with_mixed_directives() {
    let code = r#"
        .pos 0x0
        irmovq $0x1000, $rsp
        call $0x100
        halt
        
        .pos 0x100
        pushq $rbp
        rrmovq $rsp, $rbp
        popq $rbp
        ret
        
        .pos 0x1000
        .quad 0
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // Check code segment at 0x0
    assert_eq!(memory.get(0x0), Some(0x30), "irmovq at 0x0");
    assert_eq!(memory.get(0x0A), Some(0x80), "call at 0x0A");
    assert_eq!(memory.get(0x13), Some(0x00), "halt at 0x13");
    
    // Check main function at 0x100
    assert_eq!(memory.get(0x100), Some(0xA0), "pushq at 0x100");
    assert_eq!(memory.get(0x102), Some(0x20), "rrmovq at 0x102");
    assert_eq!(memory.get(0x104), Some(0xB0), "popq at 0x104");
    assert_eq!(memory.get(0x106), Some(0x90), "ret at 0x106");
    
    // Check stack data at 0x1000
    assert_eq!(memory.get(0x1000), Some(0x00), "stack .quad at 0x1000");
    
    // Entry point should be at 0x0
    assert_eq!(memory.entry_point, 0x0);
}

#[test]
fn test_pos_overwrite_prevention() {
    // Segments should not overwrite each other
    let code = r#"
        .pos 0x100
        irmovq $1, $rax
        .pos 0x200
        irmovq $2, $rbx
        .pos 0x100
        halt
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // The last .pos 0x100 creates a new segment that replaces the previous one
    // (segments are stored in BTreeMap by address, so last wins)
    assert_eq!(memory.get(0x100), Some(0x00), "halt overwrites irmovq at 0x100");
    assert_eq!(memory.get(0x200), Some(0x30), "irmovq at 0x200 unchanged");
}

#[test]
fn test_pos_get_range_across_segments() {
    let code = r#"
        .pos 0x100
        halt
        .pos 0x200
        nop
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // get_range should fill gaps with zeros
    let range = memory.get_range(0x100, 257);  // 0x100 to 0x200
    
    assert_eq!(range[0], 0x00, "halt at start");
    assert_eq!(range[1], 0x00, "gap filled with 0");
    assert_eq!(range[256], 0x10, "nop at end");
}

#[test]
fn test_pos_large_addresses() {
    let code = r#"
        .pos 0x10000
        irmovq $42, $rax
        .pos 0x20000
        halt
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // Check memory at large addresses
    assert_eq!(memory.get(0x10000), Some(0x30), "irmovq at 0x10000");
    assert_eq!(memory.get(0x20000), Some(0x00), "halt at 0x20000");
    
    // Check gaps
    assert_eq!(memory.get(0x0), None);
    assert_eq!(memory.get(0x15000), None);
}

#[test]
fn test_pos_memory_dump_format() {
    let code = r#"
        .pos 0x1000
        irmovq $0xAB, $rax
        .pos 0x1020
        halt
    "#.to_string();
    
    let memory = compile_to_memory(code);
    let dump = memory.dump(0x1000, 0x1020);
    
    // Check dump contains proper formatting
    assert!(dump.contains("0x1000:"), "dump should show address 0x1000");
    assert!(dump.contains("30"), "dump should show irmovq opcode");
    assert!(dump.contains("AB"), "dump should show immediate value");
    assert!(dump.contains("0x1020:"), "dump should show address 0x1020");
    assert!(dump.contains("00"), "dump should show halt");
}

#[test]
fn test_pos_entry_point_with_multiple_segments() {
    // Entry point should be the first INSTRUCTION, not first .pos
    let code1 = r#"
        .pos 0x2000
        .quad 0xDEAD
        .quad 0xBEEF
        irmovq $1, $rax
    "#.to_string();
    
    let memory1 = compile_to_memory(code1);
    assert_eq!(memory1.entry_point, 0x2010, "entry after two .quad (16 bytes)");
    
    let code2 = r#"
        .pos 0x5000
        halt
        .pos 0x1000
        .quad 0xFF
        .pos 0x3000
        nop
    "#.to_string();
    
    let memory2 = compile_to_memory(code2);
    assert_eq!(memory2.entry_point, 0x5000, "entry at first instruction (0x5000)");
}

// ========================================================================
// Label Support Tests
// ========================================================================

#[test]
fn test_simple_label() {
    let code = r#"
        main:
        halt
    "#.to_string();
    
    let memory = compile_to_memory(code);
    assert_eq!(memory.get(0x0), Some(0x00), "halt at 0x0");
    assert_eq!(memory.entry_point, 0x0);
}

#[test]
fn test_label_with_jump() {
    let code = r#"
        jmp $loop
        halt
        loop:
        nop
        halt
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // jmp to loop (address 0x0A)
    assert_eq!(memory.get(0x0), Some(0x70), "jmp opcode");
    assert_eq!(memory.get(0x1), Some(0x0A), "jump to address 0x0A (loop label)");
    
    // halt at 0x09
    assert_eq!(memory.get(0x9), Some(0x00), "halt");
    
    // loop: nop at 0x0A
    assert_eq!(memory.get(0xA), Some(0x10), "nop at loop");
}

#[test]
fn test_label_with_call() {
    let code = r#"
        call $function
        halt
        
        function:
        pushq $rbp
        rrmovq $rsp, $rbp
        popq $rbp
        ret
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // call function (address 0x0A)
    assert_eq!(memory.get(0x0), Some(0x80), "call opcode");
    assert_eq!(memory.get(0x1), Some(0x0A), "call to address 0x0A (function label)");
    
    // function starts at 0x0A
    assert_eq!(memory.get(0xA), Some(0xA0), "pushq at function");
}

#[test]
fn test_label_with_irmovq() {
    let code = r#"
        irmovq $data, $rax
        halt
        
        .pos 0x1000
        data:
        .quad 0x42
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // irmovq $data (0x1000), $rax
    assert_eq!(memory.get(0x0), Some(0x30), "irmovq opcode");
    assert_eq!(memory.get(0x2), Some(0x00), "low byte of 0x1000");
    assert_eq!(memory.get(0x3), Some(0x10), "high byte of 0x1000");
    
    // data at 0x1000
    assert_eq!(memory.get(0x1000), Some(0x42), "data value");
}

#[test]
fn test_multiple_labels() {
    let code = r#"
        start:
        call $func1
        call $func2
        halt
        
        func1:
        nop
        ret
        
        func2:
        nop
        nop
        ret
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // start at 0x0
    assert_eq!(memory.entry_point, 0x0);
    
    // call func1 (at 0x13)
    assert_eq!(memory.get(0x0), Some(0x80), "call opcode");
    assert_eq!(memory.get(0x1), Some(0x13), "call to func1 at 0x13");
    
    // call func2 (at 0x15)
    assert_eq!(memory.get(0x9), Some(0x80), "call opcode");
    assert_eq!(memory.get(0xA), Some(0x15), "call to func2 at 0x15");
    
    // func1 at 0x13
    assert_eq!(memory.get(0x13), Some(0x10), "nop at func1");
    assert_eq!(memory.get(0x14), Some(0x90), "ret at func1");
    
    // func2 at 0x15
    assert_eq!(memory.get(0x15), Some(0x10), "nop at func2");
    assert_eq!(memory.get(0x16), Some(0x10), "second nop");
    assert_eq!(memory.get(0x17), Some(0x90), "ret at func2");
}

#[test]
fn test_label_with_pos() {
    let code = r#"
        .pos 0x100
        start:
        jmp $loop
        halt
        
        .pos 0x200
        loop:
        nop
        jmp $start
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // start at 0x100, jmp to loop at 0x200
    assert_eq!(memory.get(0x100), Some(0x70), "jmp opcode");
    assert_eq!(memory.get(0x101), Some(0x00), "byte 0 of 0x200");
    assert_eq!(memory.get(0x102), Some(0x02), "byte 1 of 0x200");
    
    // loop at 0x200, jmp to start at 0x100
    assert_eq!(memory.get(0x200), Some(0x10), "nop");
    assert_eq!(memory.get(0x201), Some(0x70), "jmp opcode");
    assert_eq!(memory.get(0x202), Some(0x00), "byte 0 of 0x100");
    assert_eq!(memory.get(0x203), Some(0x01), "byte 1 of 0x100");
}

#[test]
fn test_forward_and_backward_labels() {
    let code = r#"
        jmp $forward
        backward:
        halt
        forward:
        jmp $backward
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // jmp forward (at 0x0A)
    assert_eq!(memory.get(0x0), Some(0x70), "jmp opcode");
    assert_eq!(memory.get(0x1), Some(0x0A), "jump to 0x0A");
    
    // backward label at 0x09
    // jmp backward from 0x0A
    assert_eq!(memory.get(0xA), Some(0x70), "jmp opcode");
    assert_eq!(memory.get(0xB), Some(0x09), "jump to 0x09");
}

#[test]
fn test_conditional_jumps_with_labels() {
    let code = r#"
        start:
        irmovq $1, $rax
        irmovq $2, $rbx
        subq $rax, $rbx
        jle $less_equal
        jmp $end
        
        less_equal:
        irmovq $100, $rcx
        
        end:
        halt
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // Entry point at start
    assert_eq!(memory.entry_point, 0x0);
    
    // Verify the program compiles without errors - specific addresses will vary
    // jle should be after two irmovq (20 bytes) and subq (2 bytes) = 0x16
    assert_eq!(memory.get(0x16), Some(0x71), "jle opcode");
}

#[test]
#[should_panic(expected = "Undefined label")]
fn test_undefined_label() {
    let code = r#"
        jmp $nonexistent
        halt
    "#.to_string();
    
    compile_to_memory(code);
}

#[test]
fn test_label_case_sensitive() {
    let code = r#"
        Main:
        jmp $main
        halt
        
        main:
        nop
        halt
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // Main at 0x0, main at 0x0A
    // Should jump from 0x0 to 0x0A
    assert_eq!(memory.get(0x1), Some(0x0A), "jump to main (lowercase)");
}

#[test]
fn test_label_with_underscores() {
    let code = r#"
        start_loop_1:
        irmovq $10, $rax
        jmp $end_program
        
        end_program:
        halt
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // jmp to end_program
    assert_eq!(memory.get(0xA), Some(0x70), "jmp opcode");
    assert_eq!(memory.get(0xB), Some(0x13), "jump to halt");
}

#[test]
fn test_realistic_program_with_labels() {
    let code = r#"
        .pos 0x0
        irmovq $stack, $rsp
        call $main
        halt
        
        main:
        pushq $rbp
        rrmovq $rsp, $rbp
        irmovq $10, $rax
        irmovq $20, $rbx
        call $add
        popq $rbp
        ret
        
        add:
        addq $rax, $rbx
        rrmovq $rbx, $rax
        ret
        
        .pos 0x1000
        stack:
        .quad 0
    "#.to_string();
    
    let memory = compile_to_memory(code);
    
    // Entry point at 0x0
    assert_eq!(memory.entry_point, 0x0);
    
    // irmovq $stack (0x1000), $rsp
    assert_eq!(memory.get(0x0), Some(0x30), "irmovq opcode");
    assert_eq!(memory.get(0x2), Some(0x00), "stack address low byte");
    assert_eq!(memory.get(0x3), Some(0x10), "stack address high byte");
    
    // Stack at 0x1000
    assert_eq!(memory.get(0x1000), Some(0x00), "stack .quad");
}

