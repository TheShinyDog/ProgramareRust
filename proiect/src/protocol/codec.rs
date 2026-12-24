use std::io::{self, Read, Write};

pub fn write_varint(writer: &mut impl Write, value: i32) -> io::Result<()> {
    let mut val = value as u32;
    loop {
        let mut byte = (val & 0x7F) as u8;
        val >>= 7;
        if val != 0 {
            byte |= 0x80;
        }
        writer.write_all(&[byte])?;
        if val == 0 {
            break;
        }
    }
    Ok(())
}

pub fn read_varint(reader: &mut impl Read) -> io::Result<i32> {
    let mut result: u32 = 0;
    let mut shift: u32 = 0;
    loop {
        let mut buf = [0u8; 1];
        reader.read_exact(&mut buf)?;
        let byte = buf[0];
        if shift == 28 && (byte & 0xF0) != 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "VarInt too big"));
        }
        result |= u32::from(byte & 0x7F) << shift;
        if (byte & 0x80) == 0 {
            return Ok(result as i32);
        } else {
            shift += 7;
        }
    }
}

pub fn write_u16(writer: &mut impl Write, value: u16) -> io::Result<()> {
    writer.write_all(&value.to_be_bytes())
}
pub fn read_u16(reader: &mut impl Read) -> io::Result<u16> {
    let mut buf = [0u8; 2];
    reader.read_exact(&mut buf)?;
    Ok(u16::from_be_bytes(buf))
}

pub fn write_i64(writer: &mut impl Write, value: i64) -> io::Result<()> {
    writer.write_all(&value.to_be_bytes())
}
pub fn read_i64(reader: &mut impl Read) -> io::Result<i64> {
    let mut buf = [0u8; 8];
    reader.read_exact(&mut buf)?;
    Ok(i64::from_be_bytes(buf))
}

pub fn write_bool(writer: &mut impl Write, value: bool) -> io::Result<()> {
    writer.write_all(&[u8::from(value)])
}
pub fn read_bool(reader: &mut impl Read) -> io::Result<bool> {
    let mut buf = [0u8; 1];
    reader.read_exact(&mut buf)?;
    match buf[0] {
        0 => Ok(false),
        1 => Ok(true),
        other => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid bool byte: {other}"),
        )),
    }
}

pub fn read_uuid(reader: &mut impl Read) -> io::Result<[u8; 16]> {
    let mut buf = [0u8; 16];
    reader.read_exact(&mut buf)?;
    Ok(buf)
}

pub fn write_string(writer: &mut impl Write, value: &str) -> io::Result<()> {
    let byte_len = i32::try_from(value.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "string too long for VarInt"))?;
    write_varint(writer, byte_len)?;
    writer.write_all(value.as_bytes())
}
pub fn read_string(reader: &mut impl Read, max_bytes: usize) -> io::Result<String> {
    let raw_len = read_varint(reader)?;
    let len = usize::try_from(raw_len)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "negative string length"))?;
    if len > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("string length {len} exceeds maximum {max_bytes}"),
        ));
    }
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    String::from_utf8(buf).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_varint_roundtrip() -> io::Result<()> {
        let cases: &[(i32, &[u8])] = &[
            (0, &[0x00]),
            (1, &[0x01]),
            (127, &[0x7F]),
            (128, &[0x80, 0x01]),
            (758, &[0xF6, 0x05]),
            (25565, &[0xDD, 0xC7, 0x01]),
            (i32::MAX, &[0xFF, 0xFF, 0xFF, 0xFF, 0x07]),
            (-1, &[0xFF, 0xFF, 0xFF, 0xFF, 0x0F]),
            (i32::MIN, &[0x80, 0x80, 0x80, 0x80, 0x08]),
        ];

        for &(value, expected) in cases {
            let mut buf = Vec::new();
            write_varint(&mut buf, value)?;
            assert_eq!(buf, expected);

            let mut reader = expected;
            let decoded = read_varint(&mut reader)?;
            assert_eq!(decoded, value);
            assert!(reader.is_empty());
        }

        Ok(())
    }

    #[test]
    fn test_varint_too_big() {
        let mut reader: &[u8] = &[0x80, 0x80, 0x80, 0x80, 0x80, 0x01];
        assert!(read_varint(&mut reader).is_err());
    }

    #[test]
    fn test_u16_be() -> io::Result<()> {
        let cases: &[(u16, &[u8])] = &[
            (0, &[0x00, 0x00]),
            (25565, &[0x63, 0xDD]),
            (u16::MAX, &[0xFF, 0xFF]),
        ];

        for &(value, expected) in cases {
            let mut buf = Vec::new();
            write_u16(&mut buf, value)?;
            assert_eq!(buf, expected);

            let mut reader = expected;
            assert_eq!(read_u16(&mut reader)?, value);
            assert!(reader.is_empty());
        }

        let mut short: &[u8] = &[0x63];
        let err = read_u16(&mut short).expect_err("expected EOF");
        assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);

        Ok(())
    }

    #[test]
    fn test_i64_be() -> io::Result<()> {
        let cases: &[(i64, &[u8])] = &[
            (
                0x0102_0304_0506_0708,
                &[0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08],
            ),
            (-1, &[0xFF; 8]),
            (i64::MIN, &[0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]),
        ];

        for &(value, expected) in cases {
            let mut buf = Vec::new();
            write_i64(&mut buf, value)?;
            assert_eq!(buf, expected);

            let mut reader = expected;
            assert_eq!(read_i64(&mut reader)?, value);
            assert!(reader.is_empty());
        }

        let mut short: &[u8] = &[0x01; 7];
        let err = read_i64(&mut short).expect_err("expected EOF");
        assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);

        Ok(())
    }

    #[test]
    fn test_bool() -> io::Result<()> {
        let cases: &[(bool, &[u8])] = &[(false, &[0x00]), (true, &[0x01])];

        for &(value, expected) in cases {
            let mut buf = Vec::new();
            write_bool(&mut buf, value)?;
            assert_eq!(buf, expected);

            let mut reader = expected;
            assert_eq!(read_bool(&mut reader)?, value);
            assert!(reader.is_empty());
        }

        let mut invalid: &[u8] = &[0x02];
        let err = read_bool(&mut invalid).expect_err("expected invalid bool");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);

        let mut empty: &[u8] = &[];
        let err = read_bool(&mut empty).expect_err("expected EOF");
        assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);

        Ok(())
    }

    #[test]
    fn test_uuid() -> io::Result<()> {
        let expected = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D,
            0x0E, 0x0F,
        ];

        let mut reader: &[u8] = &expected;
        assert_eq!(read_uuid(&mut reader)?, expected);
        assert!(reader.is_empty());

        let mut short: &[u8] = &[0x00; 15];
        let err = read_uuid(&mut short).expect_err("expected EOF");
        assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);

        Ok(())
    }

    #[test]
    fn test_string_roundtrip() -> io::Result<()> {
        let cases = ["", "localhost", "salut șțî"];

        for value in cases {
            let mut buf = Vec::new();
            write_string(&mut buf, value)?;

            let mut reader = buf.as_slice();
            let decoded = read_string(&mut reader, 64)?;
            assert_eq!(decoded, value);
            assert!(reader.is_empty());
        }

        let mut utf8_buf = Vec::new();
        write_string(&mut utf8_buf, "salut șțî")?;
        assert_eq!(utf8_buf[0], 0x0C);
        assert_eq!(utf8_buf.len(), 13);

        Ok(())
    }

    #[test]
    fn test_string_errors() {
        let cases: &[(&[u8], usize, io::ErrorKind)] = &[
            (
                &[0xFF, 0xFF, 0xFF, 0xFF, 0x0F],
                64,
                io::ErrorKind::InvalidData,
            ),
            (
                &[0x05, b'h', b'e', b'l', b'l', b'o'],
                4,
                io::ErrorKind::InvalidData,
            ),
            (&[0x02, 0xFF, 0xFE], 16, io::ErrorKind::InvalidData),
            (&[0x05, b'h', b'i'], 16, io::ErrorKind::UnexpectedEof),
        ];

        for &(input, max_bytes, expected_kind) in cases {
            let mut reader = input;
            let err = read_string(&mut reader, max_bytes).expect_err("expected string error");
            assert_eq!(err.kind(), expected_kind);
        }
    }
}
