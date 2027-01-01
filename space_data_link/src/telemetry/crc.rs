use crate::TelemetryTransferFrame;
use common::ParserError;
use crc16::CCITT_FALSE;

pub const CRC16_BYTE_LEN: usize = 2;

#[derive(Debug, Clone, Copy)]
pub enum Crc16Check {
    Passed { checksum: u16 },
    Failed { checksum: u16, calculated: u16 },
}

impl Crc16Check {
    /// Checks the frame against provided checksum.
    fn check(provided_checksum: u16, bytes: &[u8]) -> Self {
        let calculated_checksum = crc16::State::<CCITT_FALSE>::calculate(bytes);
        match provided_checksum == calculated_checksum {
            true => Crc16Check::Passed {
                checksum: provided_checksum,
            },
            false => Crc16Check::Failed {
                checksum: provided_checksum,
                calculated: calculated_checksum,
            },
        }
    }
}

impl std::fmt::Display for Crc16Check {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Crc16Check::Passed { checksum } => {
                writeln!(f, "CRC-16 Check:\tPassed")?;
                write!(f, "  Checksum:\t{:#x}", checksum)
            }
            Crc16Check::Failed {
                checksum,
                calculated,
            } => {
                writeln!(f, "CRC-16 Check:\tFailed")?;
                writeln!(f, "  Checksum:\t{:#x}", checksum)?;
                write!(f, "  Calculated:\t{:#x}", calculated)
            }
        }
    }
}

impl TryFrom<&TelemetryTransferFrame> for Crc16Check {
    type Error = ParserError;
    fn try_from(value: &TelemetryTransferFrame) -> Result<Self, Self::Error> {
        let bytes = value.to_bytes()?;
        let bytes_len = bytes.len();
        if bytes_len < CRC16_BYTE_LEN {
            return Err(ParserError::CrcCheckFailed {
                reason: "Checksum retrieval failed.".to_string(),
            });
        }
        Ok(Crc16Check::check(
            value.crc_16_checksum,
            &bytes[..bytes_len - CRC16_BYTE_LEN],
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_crc_failed() {
        let invalid_crc: [u8; 2] = [0xff, 0xff];
        let crc_check = Crc16Check::check(0xffff, &invalid_crc);
        let crc_check_display = format!("{}", crc_check);
        assert!(matches!(
            crc_check,
            Crc16Check::Failed {
                calculated: _,
                checksum: _
            }
        ));
        assert_eq!(
            crc_check_display,
            "CRC-16 Check:\tFailed\n  Checksum:\t0xffff\n  Calculated:\t0x0"
        );
    }
    #[test]
    fn test_calculate_crc_passed() {
        let valid_crc: [u8; 2] = [0xff, 0xff];
        let crc_check = Crc16Check::check(0x0000, &valid_crc);
        let crc_check_display = format!("{}", crc_check);
        assert!(matches!(crc_check, Crc16Check::Passed { checksum: 0x0 }));
        assert_eq!(crc_check_display, "CRC-16 Check:\tPassed\n  Checksum:\t0x0");
    }
}
