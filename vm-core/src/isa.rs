#[derive(Debug, Clone, PartialEq)]
pub struct Instr {
    pub icode: u8,
    pub ifun: u8,
    pub rA: Option<RegId>,
    pub rB: Option<RegId>,
    pub valC: Option<i64>,
}

