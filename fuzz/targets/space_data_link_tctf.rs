#![no_main]

use space_data_link::TelecommandTransferFrame;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let _ = TelecommandTransferFrame::try_from(data);
});
