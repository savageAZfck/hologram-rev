// CCSDS 133.0-B-2 Space Packet core (no_std, no allocation, zero-copy parser).
// Layout: 6-byte Primary Header + 6-byte CUC secondary timecode + payload + 2-byte CRC-16.
// Primary header: version(3)=0, type(1)=0, sec_hdr(1)=1, APID(11),
//                 seq_flags(2)=3 unsegmented, seq_count(14),
//                 data_length(16) = (data_field_octets - 1).
// CUC timecode: 4-byte coarse seconds + 2-byte fine subseconds.
// Checksum: ISO/IEC 13239 CRC-16-CCITT (init 0xFFFF, reflected 0x8408, xorout 0xFFFF).

pub const PRIMARY_HEADER_LEN: usize = 6;
pub const TIME_CODE_LEN: usize = 6;
pub const CRC_LEN: usize = 2;
pub const APID_SHARD_A: u16 = 0x0A1;
pub const APID_SHARD_B: u16 = 0x0A2;
pub const APID_TELEMETRY: u16 = 0x0A3;
pub const PAYLOAD_LEN: usize = 68;

pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in data {
        crc ^= b as u16;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0x8408;
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ 0xFFFF
}

pub fn crc16_selftest() -> bool {
    crc16_ccitt(b"123456789") == 0x906E
}

pub fn encode_packet(
    buf: &mut [u8],
    apid: u16,
    seq_count: u16,
    coarse: u32,
    fine: u16,
    payload: &[u8],
) -> Option<usize> {
    let data_field = TIME_CODE_LEN + payload.len() + CRC_LEN;
    let total = PRIMARY_HEADER_LEN + data_field;
    if buf.len() < total || apid > 0x07FF || seq_count > 0x3FFF {
        return None;
    }
    let w0: u16 = (0u16 << 13) | (0u16 << 12) | (1u16 << 11) | (apid & 0x07FF);
    let w1: u16 = (3u16 << 14) | (seq_count & 0x3FFF);
    let w2: u16 = (data_field as u16).wrapping_sub(1);
    buf[0] = (w0 >> 8) as u8;
    buf[1] = w0 as u8;
    buf[2] = (w1 >> 8) as u8;
    buf[3] = w1 as u8;
    buf[4] = (w2 >> 8) as u8;
    buf[5] = w2 as u8;
    buf[6..10].copy_from_slice(&coarse.to_be_bytes());
    buf[10..12].copy_from_slice(&fine.to_be_bytes());
    let mut off = 12;
    for &b in payload {
        if off >= total - CRC_LEN {
            return None;
        }
        buf[off] = b;
        off += 1;
    }
    let crc = crc16_ccitt(&buf[..total - CRC_LEN]);
    buf[total - CRC_LEN] = (crc >> 8) as u8;
    buf[total - CRC_LEN + 1] = crc as u8;
    Some(total)
}

#[derive(Clone, Copy)]
pub struct PacketView {
    pub apid: u16,
    pub seq_flags: u8,
    pub seq_count: u16,
    pub data_len: u16,
    pub coarse: u32,
    pub fine: u16,
    pub payload_off: usize,
    pub payload_len: usize,
    pub total_len: usize,
    pub header_ok: bool,
    pub crc_ok: bool,
}

// Zero-copy validation: returns a borrowing view of the next packet.
pub fn parse_packet(buf: &[u8]) -> Option<PacketView> {
    if buf.len() < PRIMARY_HEADER_LEN + TIME_CODE_LEN + CRC_LEN {
        return None;
    }
    let w0 = ((buf[0] as u16) << 8) | buf[1] as u16;
    let w1 = ((buf[2] as u16) << 8) | buf[3] as u16;
    let w2 = ((buf[4] as u16) << 8) | buf[5] as u16;
    let version = (w0 >> 13) & 0x7;
    let ptype = (w0 >> 12) & 0x1;
    let sec_hdr = (w0 >> 11) & 0x1;
    let apid = w0 & 0x07FF;
    let seq_flags = ((w1 >> 14) & 0x3) as u8;
    let seq_count = w1 & 0x3FFF;
    let data_length = w2;
    let data_field = data_length as usize + 1;
    let total_len = PRIMARY_HEADER_LEN + data_field;
    if data_field < TIME_CODE_LEN + CRC_LEN || buf.len() < total_len {
        return None;
    }
    let payload_len = data_field - TIME_CODE_LEN - CRC_LEN;
    let payload_off = PRIMARY_HEADER_LEN + TIME_CODE_LEN;
    let coarse = u32::from_be_bytes([buf[6], buf[7], buf[8], buf[9]]);
    let fine = u16::from_be_bytes([buf[10], buf[11]]);
    let want = ((buf[total_len - CRC_LEN] as u16) << 8) | buf[total_len - CRC_LEN + 1] as u16;
    let got = crc16_ccitt(&buf[..total_len - CRC_LEN]);
    let header_ok = version == 0 && ptype == 0 && sec_hdr == 1 && seq_flags == 3;
    Some(PacketView {
        apid,
        seq_flags,
        seq_count,
        data_len: data_length,
        coarse,
        fine,
        payload_off,
        payload_len,
        total_len,
        header_ok,
        crc_ok: got == want,
    })
}
