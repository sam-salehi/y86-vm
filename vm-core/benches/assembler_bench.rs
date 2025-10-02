use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use vm_core::assember::{compile, compile_parallel, compile_auto};
use std::fs::OpenOptions;
use std::io::Write;

fn generate_large_program(num_instructions: usize) -> String {
    let mut program = String::new();
    
    for i in 0..num_instructions {
        match i % 10 {
            0 => program.push_str(&format!("irmovl ${}, $rax\n", i)),
            1 => program.push_str("addl $rax, $rbx\n"),
            2 => program.push_str("rrmovl $rax, $rcx\n"),
            3 => program.push_str(&format!("mrmovl {}($rsp), $rdx\n", i * 4)),
            4 => program.push_str(&format!("rmmovl $rax, {}($rbp)\n", i * 4)),
            5 => program.push_str("pushl $rax\n"),
            6 => program.push_str("popl $rbx\n"),
            7 => program.push_str(&format!("jne ${}\n", i * 10)),
            8 => program.push_str(&format!("call ${}\n", i * 100)),
            9 => program.push_str("subl $rbx, $rax\n"),
            _ => unreachable!(),
        }
    }
    
    program.push_str("halt\n");
    program
}

fn log_benchmark_result(test_name: &str, mode: &str, size: usize, time_ns: f64) {
    let log_file = "benchmark_results.txt";
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_file)
        .expect("Failed to open log file");
    
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    let datetime = chrono::DateTime::from_timestamp(timestamp as i64, 0)
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| format!("timestamp_{}", timestamp));
    
    writeln!(
        file,
        "{} | {} | {} | {} instr | {:.2} ns/call | {:.2} μs/call",
        datetime,
        test_name,
        mode,
        size,
        time_ns,
        time_ns / 1000.0
    ).expect("Failed to write to log file");
}

fn bench_sequential_vs_parallel(c: &mut Criterion) {
    let mut group = c.benchmark_group("sequential_vs_parallel");
    
    // Write header to log file if it doesn't exist
    if !std::path::Path::new("benchmark_results.txt").exists() {
        let mut file = std::fs::File::create("benchmark_results.txt")
            .expect("Failed to create log file");
        writeln!(file, "=== Y86 Assembler Benchmark Results ===").unwrap();
        writeln!(file, "Date Time | Test | Mode | Size | Time/call (ns) | Time/call (μs)").unwrap();
        writeln!(file, "---").unwrap();
    }
    
    for size in [100, 1000, 5000, 10000].iter() {
        let program = generate_large_program(*size);
        
        // Sequential benchmark
        group.bench_with_input(
            BenchmarkId::new("sequential", size),
            size,
            |b, _| {
                b.iter(|| compile(black_box(program.clone())))
            }
        );
        
        // Parallel benchmark
        group.bench_with_input(
            BenchmarkId::new("parallel", size),
            size,
            |b, _| {
                b.iter(|| compile_parallel(black_box(program.clone())))
            }
        );

        
        // Log results
        let start = std::time::Instant::now();
        for _ in 0..100 {
            black_box(compile(black_box(program.clone())));
        }
        let seq_time = start.elapsed().as_nanos() as f64 / 100.0;
        log_benchmark_result("compile", "sequential", *size, seq_time);
        
        let start = std::time::Instant::now();
        for _ in 0..100 {
            black_box(compile_parallel(black_box(program.clone())));
        }
        let par_time = start.elapsed().as_nanos() as f64 / 100.0;
        log_benchmark_result("compile", "parallel", *size, par_time);
        
        let speedup = seq_time / par_time;
        println!("{} instructions: Sequential {:.2}μs, Parallel {:.2}μs, Speedup: {:.2}x", 
                 size, seq_time / 1000.0, par_time / 1000.0, speedup);
    }
    
    group.finish();
}

criterion_group!(benches, bench_sequential_vs_parallel);
criterion_main!(benches);
