//! A small reader for the unnamed Java NBT that `get-block-entity-nbt` returns.

/// Deepest nesting read; deeper data is rejected like vanilla's limit of 512.
const MAX_DEPTH: usize = 512;

/// One NBT value.
#[derive(Debug, Clone, PartialEq)]
pub enum Tag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    ByteArray(Vec<u8>),
    String(String),
    List(Vec<Tag>),
    Compound(Compound),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
}

/// A compound's named values, in file order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Compound(pub Vec<(String, Tag)>);

impl Compound {
    /// The value under `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Tag> {
        self.0
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, tag)| tag)
    }

    /// A byte, short or int under `key`.
    #[must_use]
    pub fn int(&self, key: &str) -> Option<i32> {
        match self.get(key)? {
            Tag::Byte(value) => Some(i32::from(*value)),
            Tag::Short(value) => Some(i32::from(*value)),
            Tag::Int(value) => Some(*value),
            _ => None,
        }
    }

    /// A string under `key`.
    #[must_use]
    pub fn string(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Tag::String(value) => Some(value),
            _ => None,
        }
    }

    /// A list under `key`.
    #[must_use]
    pub fn list(&self, key: &str) -> Option<&[Tag]> {
        match self.get(key)? {
            Tag::List(values) => Some(values),
            _ => None,
        }
    }

    /// A compound under `key`.
    #[must_use]
    pub fn compound(&self, key: &str) -> Option<&Self> {
        match self.get(key)? {
            Tag::Compound(value) => Some(value),
            _ => None,
        }
    }
}

/// Reads a document written without the root's name: `0x0a`, then the content.
#[must_use]
pub fn read_unnamed(bytes: &[u8]) -> Option<Compound> {
    let mut reader = Reader { bytes, pos: 0 };
    if reader.u8()? != COMPOUND {
        return None;
    }
    reader.compound(0)
}

const END: u8 = 0;
const COMPOUND: u8 = 10;

/// A cursor over the input.
struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let end = self.pos.checked_add(N)?;
        let chunk = self.bytes.get(self.pos..end)?.try_into().ok()?;
        self.pos = end;
        Some(chunk)
    }

    fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|[byte]| byte)
    }

    fn len(&mut self) -> Option<usize> {
        usize::try_from(i32::from_be_bytes(self.take()?)).ok()
    }

    fn string(&mut self) -> Option<String> {
        let len = usize::from(u16::from_be_bytes(self.take()?));
        let end = self.pos.checked_add(len)?;
        let raw = self.bytes.get(self.pos..end)?;
        self.pos = end;
        // Modified UTF-8 matches UTF-8 except for NUL and characters outside the BMP.
        Some(String::from_utf8_lossy(raw).into_owned())
    }

    fn array<T, const N: usize>(&mut self, convert: fn([u8; N]) -> T) -> Option<Vec<T>> {
        let len = self.len()?;
        if len > self.bytes.len().saturating_sub(self.pos) / N {
            return None;
        }
        (0..len).map(|_| self.take().map(convert)).collect()
    }

    fn compound(&mut self, depth: usize) -> Option<Compound> {
        if depth > MAX_DEPTH {
            return None;
        }
        let mut entries = Vec::new();
        loop {
            let kind = self.u8()?;
            if kind == END {
                return Some(Compound(entries));
            }
            let name = self.string()?;
            entries.push((name, self.payload(kind, depth + 1)?));
        }
    }

    fn list(&mut self, depth: usize) -> Option<Vec<Tag>> {
        let kind = self.u8()?;
        let len = self.len()?;
        if kind == END {
            return (len == 0).then(Vec::new);
        }
        // Every payload but an end takes a byte at least, so this caps the loop.
        if len > self.bytes.len().saturating_sub(self.pos) {
            return None;
        }
        (0..len).map(|_| self.payload(kind, depth + 1)).collect()
    }

    fn payload(&mut self, kind: u8, depth: usize) -> Option<Tag> {
        Some(match kind {
            1 => Tag::Byte(i8::from_be_bytes(self.take()?)),
            2 => Tag::Short(i16::from_be_bytes(self.take()?)),
            3 => Tag::Int(i32::from_be_bytes(self.take()?)),
            4 => Tag::Long(i64::from_be_bytes(self.take()?)),
            5 => Tag::Float(f32::from_be_bytes(self.take()?)),
            6 => Tag::Double(f64::from_be_bytes(self.take()?)),
            7 => Tag::ByteArray(self.array(|[byte]: [u8; 1]| byte)?),
            8 => Tag::String(self.string()?),
            9 => Tag::List(self.list(depth)?),
            COMPOUND => Tag::Compound(self.compound(depth)?),
            11 => Tag::IntArray(self.array(i32::from_be_bytes)?),
            12 => Tag::LongArray(self.array(i64::from_be_bytes)?),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Compound, Tag, read_unnamed};

    /// `{id:"minecraft:chest", Items:[{id:"minecraft:dirt", count:3, Slot:1b}], x:-2}`.
    fn chest_bytes() -> Vec<u8> {
        let mut out = vec![10];
        out.extend([8, 0, 2]);
        out.extend(b"id");
        out.extend([0, 15]);
        out.extend(b"minecraft:chest");
        out.extend([9, 0, 5]);
        out.extend(b"Items");
        out.extend([10, 0, 0, 0, 1]);
        out.extend([8, 0, 2]);
        out.extend(b"id");
        out.extend([0, 14]);
        out.extend(b"minecraft:dirt");
        out.extend([3, 0, 5]);
        out.extend(b"count");
        out.extend(3_i32.to_be_bytes());
        out.extend([1, 0, 4]);
        out.extend(b"Slot");
        out.extend([1, 0]);
        out.extend([3, 0, 1, b'x']);
        out.extend((-2_i32).to_be_bytes());
        out.push(0);
        out
    }

    #[test]
    fn reads_a_chest() {
        let nbt = read_unnamed(&chest_bytes());
        let nbt = nbt.as_ref();
        assert_eq!(nbt.and_then(|n| n.string("id")), Some("minecraft:chest"));
        assert_eq!(nbt.and_then(|n| n.int("x")), Some(-2));
        let item = match nbt.and_then(|n| n.list("Items")).and_then(<[_]>::first) {
            Some(Tag::Compound(item)) => Some(item),
            _ => None,
        };
        assert_eq!(item.and_then(|i| i.string("id")), Some("minecraft:dirt"));
        assert_eq!(item.and_then(|i| i.int("count")), Some(3));
        assert_eq!(item.and_then(|i| i.int("Slot")), Some(1));
    }

    #[test]
    fn rejects_truncated_input() {
        let bytes = chest_bytes();
        for len in 0..bytes.len() {
            assert_eq!(read_unnamed(&bytes[..len]), None, "length {len}");
        }
    }

    #[test]
    fn rejects_oversized_lengths() {
        // A list that claims two billion bytes.
        let bytes = [10, 9, 0, 1, b'l', 1, 0x7f, 0xff, 0xff, 0xff, 0];
        assert_eq!(read_unnamed(&bytes), None);
        // An int array that claims more than is left.
        let bytes = [10, 11, 0, 1, b'a', 0, 0, 0, 2, 0, 0, 0, 1, 0];
        assert_eq!(read_unnamed(&bytes), None);
    }

    #[test]
    fn reads_arrays_and_empty_lists() {
        let bytes = [
            10, 11, 0, 1, b'a', 0, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0, 2, 9, 0, 1, b'e', 0, 0, 0, 0, 0, 0,
        ];
        let expected = Compound(vec![
            ("a".into(), Tag::IntArray(vec![1, 2])),
            ("e".into(), Tag::List(Vec::new())),
        ]);
        assert_eq!(read_unnamed(&bytes), Some(expected));
    }
}
