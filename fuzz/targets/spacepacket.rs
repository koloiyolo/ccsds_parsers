#![no_main]

use deku::DekuContainerRead;
use spacepacket::SpacePacket;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let _ = SpacePacket::from_bytes((data, 0));
});
