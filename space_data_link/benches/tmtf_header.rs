use std::hint::black_box;
use std::time::Instant;

use space_data_link::telemetry::primary_header::TransferFramePrimaryHeader as TMTFPrimaryHeader;

const ITERATIONS: usize = 10_000_000;
const NANOS_IN_SECOND: f64 = 1_000_000_000.0;

fn main() {
    let packet = vec![0xa5, 0xb3, 0x12, 0x34, 0xab, 0xcd];

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let _ = TMTFPrimaryHeader::try_from(black_box(packet.as_slice()));
    }
    let declarative_elapsed = start.elapsed();

    println!("\nTelemetry Transfer Frame Primary Header parsing throughput p/s");
    let header = "|    Type     | Throughput (p/s) \t| Total \t| Iteration \t| ";
    println!("{header}");
    let width = header.chars().fold(0, |column, ch| {
        if ch == '\t' {
            (column / 8 + 1) * 8
        } else {
            column + 1
        }
    });
    println!("{:-<width$}", "", width = width);
    println!(
        "| Declarative | {:.3} p/s\t\t| {declarative_elapsed:?}\t| {:.3}ns\t|",
        ITERATIONS as f64 / declarative_elapsed.as_nanos() as f64 * NANOS_IN_SECOND,
        declarative_elapsed.as_nanos() as f64 / ITERATIONS as f64
    );
    println!();
}
