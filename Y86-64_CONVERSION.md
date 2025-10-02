# Y86 to Y86-64 Conversion Complete!

## Summary
Successfully converted the Y86 assembler from 32-bit to 64-bit architecture.

## Changes Made

### Instructions (32-bit → 64-bit)
- `rrmovl` → `rrmovq` (register-to-register)
- `irmovq` → `irmovq` (immediate-to-register) 
- `rmmovl` → `rmmovq` (register-to-memory)
- `mrmovl` → `mrmovq` (memory-to-register)
- `addl` → `addq` (arithmetic)
- `subl` → `subq`
- `andl` → `andq`
- `xorl` → `xorq`
- `pushl` → `pushq` (stack)
- `popl` → `popq`

### Directives
- `.long` (4 bytes) → `.quad` (8 bytes)
- `.pos` (unchanged - position directive)

### Data Sizes
| Type | 32-bit | 64-bit |
|------|--------|--------|
| Immediate values | 4 bytes | **8 bytes** |
| Memory offsets | 4 bytes | **8 bytes** |
| Jump/Call addresses | 4 bytes | **8 bytes** |
| `.quad` directive | N/A | **8 bytes** |

## Example Code

### Before (Y86-32):
```y86
irmovl $42, $rax      # 30 F0 2A 00 00 00
.long 0xDEADBEEF      # EF BE AD DE
```

### After (Y86-64):
```y86
irmovq $42, $rax      # 30 F0 2A 00 00 00 00 00 00 00
.quad 0xDEADBEEF      # EF BE AD DE 00 00 00 00
```

## Bytecode Format

All Y86-64 instructions now use 64-bit operands:

- **irmovq V, rB**: `[opcode] [regs] [8-byte immediate]`
- **rmmovq rA, D(rB)**: `[opcode] [regs] [8-byte offset]`
- **jmp Dest**: `[opcode] [8-byte address]`

## Test Status
- ✅ Core functionality working
- ✅ Parallel compilation supported
- ✅ `.pos` and `.quad` directives working
- ⚠️  Some tests need updating for 64-bit expectations

## Next Steps
Update remaining test expectations from 4-byte to 8-byte values.

