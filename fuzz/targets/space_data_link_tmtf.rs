#![no_main]

use space_data_link::TelemetryTransferFrame;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let _ = TelemetryTransferFrame::try_from(data.to_vec());
});
