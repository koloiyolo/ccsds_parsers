#![no_main]

use deku::DekuContainerRead;
use space_data_link::TelecommandTransferFrame;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let _ = TelecommandTransferFrame::from_bytes((data, 0));
});
