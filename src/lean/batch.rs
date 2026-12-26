//! Bounded, length-checked batches of signed integer mirror calls.
//! Wire (little endian): name bytes u16, arity u16, rows u32; UTF-8 name;
//! rows * arity i64. Each answer is u16 count then that many i64s;
//! 0xffff denotes outside. EOF is valid only before an answer count.
use std::io::{self, Read, Write};

const MAX_ROWS: usize = 4096;
const MAX_BYTES: usize = 1 << 20;
const OUTSIDE: u16 = u16::MAX;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub(super) struct Writer<W> {
    out: W,
    name: &'static str,
    arity: usize,
    rows: usize,
    bytes: Vec<u8>,
}

impl<W: Write> Writer<W> {
    pub(super) fn new(out: W) -> Self {
        Self { out, name: "", arity: 0, rows: 0, bytes: Vec::new() }
    }

    pub(super) fn push(&mut self, name: &'static str, args: &[i64]) -> io::Result<()> {
        let bytes = args.len().saturating_mul(8);
        if name.is_empty() || u16::try_from(name.len()).is_err() || u16::try_from(args.len()).is_err()
            || name.len().saturating_add(bytes) > MAX_BYTES {
            return Err(invalid("invalid mirror request size"));
        }
        if self.name != name || self.arity != args.len() || self.rows == MAX_ROWS
            || name.len().saturating_add(self.bytes.len()).saturating_add(bytes) > MAX_BYTES {
            self.flush_batch()?;
        }
        self.name = name;
        self.arity = args.len();
        self.rows = self.rows.saturating_add(1);
        for a in args {
            self.bytes.extend_from_slice(&a.to_le_bytes());
        }
        Ok(())
    }

    fn flush_batch(&mut self) -> io::Result<()> {
        if self.rows == 0 { return Ok(()); }
        let name = u16::try_from(self.name.len()).map_err(|e| invalid(&format!("name length: {e}")))?;
        let arity = u16::try_from(self.arity).map_err(|e| invalid(&format!("arity: {e}")))?;
        let rows = u32::try_from(self.rows).map_err(|e| invalid(&format!("batch count: {e}")))?;
        self.out.write_all(&name.to_le_bytes())?;
        self.out.write_all(&arity.to_le_bytes())?;
        self.out.write_all(&rows.to_le_bytes())?;
        self.out.write_all(self.name.as_bytes())?;
        self.out.write_all(&self.bytes)?;
        self.rows = 0;
        self.bytes.clear();
        Ok(())
    }

    pub(super) fn finish(&mut self) -> io::Result<()> {
        self.flush_batch()?;
        self.out.flush()
    }
}

/// None = EOF before an answer, Some(false) = outside, Some(true) = values.
/// A partial header or response is an error, never an answer.
pub(super) fn read_answer(reader: &mut impl Read, values: &mut Vec<i64>) -> io::Result<Option<bool>> {
    values.clear();
    let mut first = [0u8; 1];
    loop {
        match reader.read(&mut first) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    let mut second = [0u8; 1];
    reader.read_exact(&mut second)?;
    let [lo] = first;
    let [hi] = second;
    let n = u16::from_le_bytes([lo, hi]);
    if n == OUTSIDE { return Ok(Some(false)); }
    for _ in 0..n {
        let mut b = [0u8; 8];
        reader.read_exact(&mut b)?;
        values.push(i64::from_le_bytes(b));
    }
    Ok(Some(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batching_preserves_order_and_arity() {
        let mut out = Vec::new();
        let mut w = Writer::new(&mut out);
        w.push("a", &[i64::MIN, i64::MAX]).expect("write");
        w.push("a", &[0, -1]).expect("write");
        w.push("a", &[]).expect("new arity");
        w.push("b", &[1]).expect("new mirror");
        w.finish().expect("finish");
        let mut expected = Vec::new();
        for (name, arity, rows, args) in [
            ("a", 2u16, 2u32, &[i64::MIN, i64::MAX, 0, -1][..]),
            ("a", 0, 1, &[][..]), ("b", 1, 1, &[1][..])
        ] {
            expected.extend_from_slice(&1u16.to_le_bytes());
            expected.extend_from_slice(&arity.to_le_bytes());
            expected.extend_from_slice(&rows.to_le_bytes());
            expected.extend_from_slice(name.as_bytes());
            for a in args { expected.extend_from_slice(&a.to_le_bytes()); }
        }
        assert_eq!(out, expected);
    }

    #[test]
    fn batch_size_limit_keeps_every_row() {
        let mut out = Vec::new();
        let mut w = Writer::new(&mut out);
        for _ in 0..=MAX_ROWS { w.push("a", &[]).expect("write"); }
        w.finish().expect("finish");
        assert_eq!(out, [1,0,0,0,0,16,0,0,b'a',1,0,0,0,1,0,0,0,b'a']);
    }

    #[test]
    fn response_round_trip_and_truncation() {
        let mut bytes = 2u16.to_le_bytes().to_vec();
        bytes.extend_from_slice(&i64::MIN.to_le_bytes());
        bytes.extend_from_slice(&i64::MAX.to_le_bytes());
        bytes.extend_from_slice(&OUTSIDE.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        let mut reader = bytes.as_slice();
        let mut got = Vec::new();
        assert_eq!(read_answer(&mut reader, &mut got).expect("values"), Some(true));
        assert_eq!(got, [i64::MIN, i64::MAX]);
        assert_eq!(read_answer(&mut reader, &mut got).expect("outside"), Some(false));
        assert_eq!(read_answer(&mut reader, &mut got).expect("empty"), Some(true));
        assert!(got.is_empty());
        assert_eq!(read_answer(&mut reader, &mut got).expect("EOF"), None);
        for end in 1..18 {
            let mut partial = &bytes[..end];
            assert!(read_answer(&mut partial, &mut got).is_err(), "{end}");
        }
    }
}
