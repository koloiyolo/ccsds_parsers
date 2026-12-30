#![no_main]

use spacepacket::SpacePacket;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let _ = SpacePacket::try_from(data);
});
