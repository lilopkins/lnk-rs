use std::fmt;

use binrw::{BinRead, BinWrite};
use jiff::{
    civil::{date, DateTime},
    ToSpan,
};

#[cfg(feature = "serde")]
use serde::Serialize;

/// The FILETIME structure is a 64-bit value that represents the number of
/// 100-nanosecond intervals that have elapsed since January 1, 1601,
/// Coordinated Universal Time (UTC).
#[derive(Clone)]
pub struct FileTime(u64);

impl fmt::Debug for FileTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.datetime())
    }
}

impl BinRead for FileTime {
    type Args<'a> = ();

    fn read_options<R: std::io::Read + std::io::Seek>(
        reader: &mut R,
        _endian: binrw::Endian,
        _args: Self::Args<'_>,
    ) -> binrw::BinResult<Self> {
        let raw: u64 = binrw::BinReaderExt::read_le(reader)?;
        Ok(Self(raw))
    }
}

impl BinWrite for FileTime {
    type Args<'a> = ();

    fn write_options<W: std::io::Write + std::io::Seek>(
        &self,
        writer: &mut W,
        _endian: binrw::Endian,
        _args: Self::Args<'_>,
    ) -> binrw::BinResult<()> {
        self.0.write_le(writer)
    }
}

#[cfg(feature = "serde")]
impl Serialize for FileTime {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&format!("{}", self.0))
    }
}

impl FileTime {
    /// Convert the `FileTime` object to a [[]]
    ///
    /// # Panics
    ///
    /// Panics if the timestamp is so far in the future that a it cannot be converted to a signed integer.
    pub fn datetime(&self) -> DateTime {
        let nanos_since_windows_epoch = i64::try_from(self.0)
            .expect("windows timestamp sets the first bit (i.e. cannot convert to i64)");
        let windows_epoch = date(1601, 1, 1).at(0, 0, 0, 0);
        windows_epoch + (nanos_since_windows_epoch / 10).microseconds()
    }

    /*
    /// Create a new `FileTime` object representing now.
    pub fn now() -> Self {
        Self::from(chrono::Local::now().naive_local())
    }
     */
}

impl Default for FileTime {
    fn default() -> Self {
        let raw = 0u64;
        Self(raw)
    }
}

/*
impl From<NaiveDateTime> for FileTime {
    fn from(value: NaiveDateTime) -> Self {
        let duration = value - Self::epoch();
        let val = duration.num_microseconds().unwrap() * 10;
        let val = val as u64;
        Self::from(val)
    }
}
 */

impl From<FileTime> for u64 {
    fn from(val: FileTime) -> Self {
        val.0
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use binrw::BinWrite;

    use super::FileTime;

    #[test]
    fn test_guid_be() {
        let mut cursor = Cursor::new([0u8; 16]);
        let input = test_data();

        input.write_be(&mut cursor).unwrap();
        cursor.set_position(0);
        let output: FileTime = binrw::BinReaderExt::read_be(&mut cursor).unwrap();
        assert_eq!(input.0, output.0);
    }

    #[test]
    fn test_guid_le() {
        let mut cursor = Cursor::new([0u8; 16]);
        let input = test_data();

        input.write_le(&mut cursor).unwrap();
        cursor.set_position(0);
        let output: FileTime = binrw::BinReaderExt::read_le(&mut cursor).unwrap();
        assert_eq!(input.0, output.0);
    }

    fn test_data() -> FileTime {
        let raw = 123456789000u64;
        FileTime(raw)
    }
}
