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
