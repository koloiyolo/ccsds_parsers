use deku::{DekuBitField, DekuContainerWrite, DekuRead, DekuSize, DekuWrite};

#[allow(unused)]
const TMTF_DATA_FIELD_STATUS_BIT_OFFSET: u16 = 32;

pub const TMTF_PRIMARY_HEADER_SIZE: usize = 6;

/// # Operational Control Field Flag
/// Bit 15 of the Transfer Frame Primary Header shall contain the Operational Control Field Flag.
///
/// The Operational Control Field Flag shall indicate the presence or absence of the
/// Operational Control Field. It shall be ‘1’ if the Operational Control Field is present; it shall
/// be ‘0’ if the Operational Control Field is not present.
///
/// The Operational Control Field Flag shall be static within the associated Master or
/// Virtual Channel throughout a Mission Phase.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, DekuRead, DekuWrite, DekuSize, DekuBitField,
)]
#[repr(u8)]
#[deku(
    bits = "1",
    id_type = "u8",
    ctx = "_: deku::ctx::Endian",
    ctx_default = "deku::ctx::Endian::Big"
)]
pub enum OperationalControlFieldFlag {
    #[deku(id = 0)]
    NotPresent,
    #[deku(id = 1)]
    Present,
}

impl std::fmt::Display for OperationalControlFieldFlag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotPresent => "Not present",
            Self::Present => "Present",
        })
    }
}

/// # Transfer Frame Secondary Header Flag
/// Bit 32 of the Transfer Frame Primary Header shall contain the Transfer Frame Secondary Header Flag.
/// CCSDS RECOMMENDED STANDARD FOR TM SPACE DATA LINK PROTOCOL CCSDS 132.0-B-3 Page 4-6 October 2021
///
///  The Transfer Frame Secondary Header Flag shall signal the presence or absence
/// of the Transfer Frame Secondary Header. It shall be ‘1’ if a Transfer Frame Secondary
/// Header is present; it shall be ‘0’ if a Transfer Frame Secondary Header is not present.
///
/// The Transfer Frame Secondary Header Flag shall be static within the associated Master or Virtual Channel throughout a Mission Phase.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, DekuRead, DekuWrite, DekuSize, DekuBitField,
)]
#[repr(u8)]
#[deku(
    bits = "1",
    id_type = "u8",
    ctx = "_: deku::ctx::Endian",
    ctx_default = "deku::ctx::Endian::Big"
)]
pub enum SecondaryHeaderFlag {
    #[deku(id = 0)]
    NotPresent,
    #[deku(id = 1)]
    Present,
}

impl std::fmt::Display for SecondaryHeaderFlag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotPresent => "Not present",
            Self::Present => "Present",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, DekuRead, DekuWrite, DekuSize)]
#[deku(endian = "big")]
pub struct MasterChannelIdentifier {
    #[deku(bits = 2)]
    pub transfer_frame_version_number: u8,
    #[deku(bits = 10)]
    pub spacecraft_id: u16,
}

impl std::fmt::Display for MasterChannelIdentifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "    Transfer Frame Version Number: {} ({:#x})",
            self.transfer_frame_version_number, self.transfer_frame_version_number,
        )?;
        write!(
            f,
            "    Spacecraft ID: {} ({:#x})",
            self.spacecraft_id, self.spacecraft_id
        )
    }
}

/// # Transfer Frame Data Field Status
/// This 16-bit field shall be sub-divided into five sub-fields, as follows:
///
/// * Transfer Frame Secondary Header Flag (1 bit, mandatory);
/// * Synchronization Flag (1 bit, mandatory);
/// * Packet Order Flag (1 bit, mandatory);
/// * Segment Length Identifier (2 bits, mandatory);
/// * First Header Pointer (11 bits, mandatory).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, DekuRead, DekuWrite, DekuSize)]
#[deku(endian = "big")]
pub struct TransferFrameDataFieldStatus {
    pub secondary_header_flag: SecondaryHeaderFlag,
    #[deku(bits = 1)]
    pub synchronization_flag: u8,
    #[deku(bits = 1)]
    pub packet_order_flag: u8,
    #[deku(bits = 2)]
    pub segment_length_id: u8,
    #[deku(bits = 11)]
    pub first_header_pointer: u16,
}

impl std::fmt::Display for TransferFrameDataFieldStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "    Secondary Header Flag: {}",
            self.secondary_header_flag
        )?;
        writeln!(f, "    Synchronization Flag: {}", self.synchronization_flag)?;
        writeln!(f, "    Packet Order Flag: {}", self.packet_order_flag)?;
        writeln!(f, "    Segment Length ID: {:#b}", self.segment_length_id)?;
        write!(f, "    First Header pointer: {}", self.first_header_pointer)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, DekuRead, DekuWrite, DekuSize)]
pub struct TransferFramePrimaryHeader {
    pub master_channel_id: MasterChannelIdentifier,
    #[deku(bits = 3)]
    pub virtual_channel_id: u8,
    pub operational_control_field_flag: OperationalControlFieldFlag,
    #[deku(bytes = 1)]
    pub master_channel_frame_count: u8,
    #[deku(bytes = 1)]
    pub virtual_channel_frame_count: u8,
    pub transfer_frame_data_field_status: TransferFrameDataFieldStatus,
}

impl std::fmt::Display for TransferFramePrimaryHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Primary Header:")?;
        writeln!(f, "  Master Channel ID:")?;
        write!(f, "{}", self.master_channel_id)?;
        writeln!(f)?;
        writeln!(
            f,
            "  Virtual Channel ID: {} ({:#x})",
            self.virtual_channel_id, self.virtual_channel_id
        )?;
        writeln!(
            f,
            "  Operational Control Field Flag: {}",
            self.operational_control_field_flag
        )?;
        writeln!(
            f,
            "  Master Channel Frame Count: {}",
            self.master_channel_frame_count
        )?;
        writeln!(
            f,
            "  Virtual Channel Frame Count: {}",
            self.virtual_channel_frame_count
        )?;
        writeln!(
            f,
            "  Data Field Status:\n{}",
            self.transfer_frame_data_field_status
        )?;
        write!(
            f,
            "  Frame: {}",
            hex::encode(
                self.to_bytes()
                    .expect("Deku::to_bytes() failed, invalid data")
            )
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_frame_primary_header_is_parsed() {
        let frame = [0xa5_u8, 0xb3, 0x12, 0x34, 0xab, 0xcd, 0x00, 0x00, 0xFF];
        let header = TransferFramePrimaryHeader::try_from(&frame[..6]).expect("Checked value");

        assert_eq!(header.master_channel_id.transfer_frame_version_number, 2);
        assert_eq!(header.master_channel_id.spacecraft_id, 0b1001011011);
        assert_eq!(header.virtual_channel_id, 1);
        assert!(matches!(
            header.operational_control_field_flag,
            OperationalControlFieldFlag::Present
        ));
        assert_eq!(header.master_channel_frame_count, 0x12);
        assert_eq!(header.virtual_channel_frame_count, 0x34);
        // assert_eq!(header.transfer_frame_data_field_status, 0xabcd);
    }

    #[test]
    fn ensure_tf_datafield_status_parses_correctly() {
        let frame = vec![0b10101011, 0b11001101];

        let result = TransferFrameDataFieldStatus::try_from(frame.as_slice()).unwrap();
        assert_eq!(result.secondary_header_flag, SecondaryHeaderFlag::Present);
        assert_eq!(result.synchronization_flag, 0);
        assert_eq!(result.packet_order_flag, 1);
        assert_eq!(result.segment_length_id, 0b01);
        assert_eq!(result.first_header_pointer, 973)
    }
}
