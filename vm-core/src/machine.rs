use std::collections::HashSet;

// registers.
// memory.
// pc
// stages.

struct Machine {
    registers: [i32; 16],
    memory: MemoryState,
    pc: usize,
    pipeline: Pipeline,
    register_flags: HashSet, // push variables that can lead to data hazards here. can check for
    // data hazard in significant code stages.
    control_hazard: bool, // set to true when operating on a flag.
    retired_executions: usize,
    cycles: usize,
}

impl Machine {
    fn step(&mut self) {
        self.writeback();
        self.memory();
        self.execute();
        self.decode();
        self.execute();
    }

    fn writeback(&mut self) {}

    fn memory(&mut self) {}

    fn execute(&mut self) {}

    fn decode(&mut self) {}

    fn execute(&mut self) {}
}

struct Pipeline {
    fetch: Option<Instruction>,
    decode: Option<DecodedInstr>,
    execute: Option<ExecutionResult>,
    memory: Option<MemAccess>,
    writeback: Option<Writeback>,
}

struct Instruction {}

struct DecodedInstr {}

struct ExecutionResult {}

struct MemAccess {}

struct Writeback {}

// TODO: dynamic terminal printing.
