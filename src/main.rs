use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).expect("usage: y86-vm <path-to-text>");
    let contents = vm_core::assember::compilte_y86(path)?;
    let mem = contents.dump();
    print!("{mem}");
    Ok(())
}
