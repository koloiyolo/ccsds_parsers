use deku::{DekuRead, DekuSize, DekuWrite};

pub const OCF_START_IDX_FROM_RIGHT: usize = 6;
pub const OCF_END_IDX_FROM_RIGHT: usize = 2;

/// https://ccsds.org/publications/bluebooks/entry/3259/
///
/// The FSR, which is the protocol data unit transmitted from the Recipient to the
/// Initiator of an SDLS secured TC, AOS, or USLP link, shall provide the systematic, real-time
/// mechanism by which the SDLS function at the receiving end reports the status of TC, AOS,
/// or USLP frame acceptance to the sending end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, DekuRead, DekuWrite, DekuSize)]
#[deku(endian = "big")]
pub struct SdlsFrameSecurityReport {
    #[deku(bits = 3)]
    pub fsr_version_number: u8,
    #[deku(bits = 1)]
    pub alarm_field: u8,
    #[deku(bits = 3)]
    pub security_event_flags: u8,
    pub last_spi_field: u16,
    pub arsn: u8,
}

impl std::fmt::Display for SdlsFrameSecurityReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "  SDLS Frame Security Report")?;
        writeln!(f, "    FSR Version Number: {:#b}", self.fsr_version_number)?;
        writeln!(f, "    Alarm Field: {:#b}", self.alarm_field)?;
        writeln!(
            f,
            "    Security Event Flags: {:#b}",
            self.security_event_flags
        )?;
        writeln!(
            f,
            "    Last SPI Field: {} ({:#x})",
            self.last_spi_field, self.last_spi_field
        )?;
        write!(f, "    ARSN: {} ({:#x})", self.arsn, self.arsn)
    }
}

/// https://ccsds.org/publications/bluebooks/entry/3279/
///
/// The Communications Link Control Word (CLCW), which is the protocol data unit
/// transmitted from the receiving end to the sending end, shall provide the mechanism by which
/// the FARM at the receiving end reports the status of frame acceptance to the Frame Operation
/// Procedure (FOP) at the sending end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, DekuRead, DekuWrite, DekuSize)]
#[deku(endian = "big")]
pub struct CommunicationLinkControlWord {
    #[deku(bits = 2)]
    version_number: u8,
    #[deku(bits = 3)]
    status_field: u8,
    #[deku(bits = 2)]
    cop_in_effect: u8,
    #[deku(bits = 6)]
    vcid: u8,
    #[deku(bits = 2)]
    rsvd_spare: u8,
    #[deku(bits = 1)]
    no_rf_available: u8,
    #[deku(bits = 1)]
    no_bit_lock: u8,
    #[deku(bits = 1)]
    lock_out: u8,
    #[deku(bits = 1)]
    wait: u8,
    #[deku(bits = 1)]
    retransmition: u8,
    #[deku(bits = 2)]
    farm_b_counter: u8,
    #[deku(bits = 1)]
    rsvd_spare_: u8,
    #[deku(bytes = 1)]
    report_value: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, DekuRead, DekuWrite, DekuSize)]
#[deku(bits = "1", id_type = "u8")]
pub enum OperationalControlField {
    #[deku(id = "0b0")]
    Clcw(CommunicationLinkControlWord),
    #[deku(id = "0b1")]
    SdlsFsr(SdlsFrameSecurityReport),
}

impl std::fmt::Display for OperationalControlField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Operational Control Field:")?;
        match self {
            Self::Clcw(clcw) => write!(f, "  CCSDS Clcw:\t{:?}", clcw),
            Self::SdlsFsr(value) => write!(f, "{}", value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operational_control_field_clcw() {
        let frame = [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x12, 0x34];
        let frame_len = frame.len();
        let ocf = OperationalControlField::try_from(
            &frame[frame_len - OCF_START_IDX_FROM_RIGHT..frame_len - OCF_END_IDX_FROM_RIGHT],
        )
        .unwrap();

        match ocf {
            OperationalControlField::Clcw(value) => {
                assert_eq!(value.version_number, 0);
                assert_eq!(value.status_field, 0);
                assert_eq!(value.cop_in_effect, 0);
                assert_eq!(value.vcid, 0);
                assert_eq!(value.rsvd_spare, 0);
                assert_eq!(value.no_rf_available, 0);
                assert_eq!(value.rsvd_spare, 0);
                assert_eq!(value.no_bit_lock, 0);
                assert_eq!(value.lock_out, 0);
                assert_eq!(value.wait, 0);
                assert_eq!(value.retransmition, 0);
                assert_eq!(value.report_value, 0);
                assert_eq!(value.farm_b_counter, 0)
            }
            _ => panic!("Expected Clcw variant"),
        }
    }
}
