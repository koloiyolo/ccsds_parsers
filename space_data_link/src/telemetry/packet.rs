use std::io::Cursor;

use deku::{DekuError, DekuRead, DekuReader, DekuWrite, DekuWriter, writer::Writer};

use crate::telemetry::{
    crc::Crc16Check,
    operational_control_field::{
        OCF_END_IDX_FROM_RIGHT, OCF_START_IDX_FROM_RIGHT, OperationalControlField,
    },
    primary_header::{
        OperationalControlFieldFlag, TMTF_PRIMARY_HEADER_SIZE, TransferFramePrimaryHeader,
    },
};

/// https://ccsds.org/publications/bluebooks/entry/3274/
#[derive(Debug, Clone, DekuRead, DekuWrite)]
#[deku(ctx = "frame_len: usize")]
pub struct TelemetryTransferFrame {
    #[deku(skip, default = "frame_len")]
    pub frame_len: usize,
    #[deku(
        assert = "*frame_len >= TMTF_PRIMARY_HEADER_SIZE + if primary_header.operational_control_field_flag == OperationalControlFieldFlag::Present { OCF_START_IDX_FROM_RIGHT } else { OCF_END_IDX_FROM_RIGHT }"
    )]
    pub primary_header: TransferFramePrimaryHeader,
    #[deku(
        count = "frame_len - TMTF_PRIMARY_HEADER_SIZE - if primary_header.operational_control_field_flag == OperationalControlFieldFlag::Present { OCF_START_IDX_FROM_RIGHT } else { OCF_END_IDX_FROM_RIGHT }"
    )]
    pub data_field: Vec<u8>,
    #[deku(
        cond = "primary_header.operational_control_field_flag == OperationalControlFieldFlag::Present"
    )]
    pub operational_control_field: Option<OperationalControlField>,
    pub crc_16_checksum: u16,
}

impl TelemetryTransferFrame {
    /// Encodes the frame into a byte vector.
    fn encode(&self) -> Result<Vec<u8>, DekuError> {
        let mut cursor = Cursor::new(Vec::new());
        let mut writer = Writer::new(&mut cursor);
        self.to_writer(&mut writer, self.frame_len)?;
        Ok(cursor.into_inner())
    }

    /// Converts the frame into a byte vector.
    pub fn to_bytes(&self) -> Result<Vec<u8>, DekuError> {
        self.encode()
    }
}

impl TryFrom<&[u8]> for TelemetryTransferFrame {
    type Error = deku::DekuError;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        let mut reader = deku::reader::Reader::new(std::io::Cursor::new(bytes));
        Self::from_reader_with_ctx(&mut reader, bytes.len())
    }
}

impl TryFrom<TelemetryTransferFrame> for Vec<u8> {
    type Error = deku::DekuError;

    fn try_from(value: TelemetryTransferFrame) -> Result<Self, Self::Error> {
        value.encode()
    }
}

impl std::fmt::Display for TelemetryTransferFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Parsed Telemetry Transfer Frame")?;
        writeln!(f)?;
        writeln!(f, "{}", self.primary_header)?;
        if let Some(ocf) = self.operational_control_field {
            writeln!(f)?;
            writeln!(f, "{}", ocf)?;
        }
        writeln!(f)?;
        writeln!(
            f,
            "{}",
            Crc16Check::try_from(self).expect("CRC-16 check: invalid data")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telemetry_transfer_frame_has_readable_display() {
        let frame = TelemetryTransferFrame::try_from(
            [0xa5, 0xb2, 0x12, 0x34, 0xab, 0xcd, 0xff, 0xff].as_slice(),
        )
        .expect("Checked frame");

        assert_eq!(
            frame.to_string(),
            concat!(
                "Parsed Telemetry Transfer Frame\n\n",
                "Primary Header:\n",
                "  Master Channel ID:\n",
                "    Transfer Frame Version Number: 2 (0x2)\n",
                "    Spacecraft ID: 603 (0x25b)\n",
                "  Virtual Channel ID: 1 (0x1)\n",
                "  Operational Control Field Flag: Not present\n",
                "  Master Channel Frame Count: 18\n",
                "  Virtual Channel Frame Count: 52\n",
                "  Data Field Status:\n",
                "    Secondary Header Flag: Present\n",
                "    Synchronization Flag: 0\n",
                "    Packet Order Flag: 1\n",
                "    Segment Length ID: 0b1\n",
                "    First Header pointer: 973\n",
                "  Frame: a5b21234abcd\n\n",
                "CRC-16 Check:\tFailed\n",
                "  Checksum:\t0xffff\n",
                "  Calculated:\t0xe04b\n",
            )
        );
    }
}
