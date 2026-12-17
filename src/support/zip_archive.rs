use std::collections::HashSet;
use std::fmt;

const LOCAL_FILE_HEADER_SIG: u32 = 0x0403_4b50;
const CENTRAL_DIR_HEADER_SIG: u32 = 0x0201_4b50;
const EOCD_SIG: u32 = 0x0605_4b50;
const UTF8_FILENAME_FLAG: u16 = 0x0800;
const METHOD_STORED: u16 = 0;

pub const MAX_ARCHIVE_ENTRIES: usize = 5_000;
pub const MAX_ARCHIVE_TOTAL_BYTES: u64 = 250 * 1024 * 1024;

const ALLOWED_ARCHIVE_PREFIXES: &[&str] = &[
    "database/",
    "files/public_images/",
    "files/storage_private/",
    "files/storage_public/",
    "files/public_config/",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZipEntry {
    pub path: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZipError {
    InvalidFormat(&'static str),
    UnsupportedCompression(u16),
    UnsafePath(String),
    DuplicatePath(String),
    CrcMismatch {
        path: String,
        expected: u32,
        actual: u32,
    },
    TooLarge(&'static str),
}

impl fmt::Display for ZipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat(msg) => write!(f, "Format arsip ZIP tidak valid: {msg}"),
            Self::UnsupportedCompression(m) => {
                write!(f, "Metode kompresi ZIP ({m}) tidak didukung; gunakan mode STORED (0) atau ekspor dari CMS ini")
            }
            Self::UnsafePath(path) => write!(f, "Path di dalam arsip tidak diizinkan: {path}"),
            Self::DuplicatePath(path) => write!(f, "Path duplikat di dalam arsip: {path}"),
            Self::CrcMismatch {
                path,
                expected,
                actual,
            } => write!(
                f,
                "Checksum CRC-32 tidak cocok pada {path} (diharapkan {expected:#010x}, aktual {actual:#010x})"
            ),
            Self::TooLarge(msg) => write!(f, "Ukuran arsip melebihi batas: {msg}"),
        }
    }
}

impl std::error::Error for ZipError {}

pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffff_u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

pub fn sanitize_archive_path(raw: &str) -> Result<String, ZipError> {
    if raw.is_empty() || raw.contains('\0') || raw.contains('\\') || raw.contains(':') {
        return Err(ZipError::UnsafePath(raw.to_owned()));
    }
    if raw.starts_with('/') || raw.ends_with('/') {
        return Err(ZipError::UnsafePath(raw.to_owned()));
    }

    let mut clean_segments = Vec::new();
    for seg in raw.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return Err(ZipError::UnsafePath(raw.to_owned()));
        }
        clean_segments.push(seg);
    }

    let normalized = clean_segments.join("/");
    let allowed = normalized == "manifest.json"
        || ALLOWED_ARCHIVE_PREFIXES
            .iter()
            .any(|prefix| normalized.starts_with(prefix));

    if !allowed {
        return Err(ZipError::UnsafePath(raw.to_owned()));
    }

    Ok(normalized)
}

struct PendingCentralRecord {
    path_bytes: Vec<u8>,
    crc: u32,
    size: u32,
    local_offset: u32,
}

#[derive(Default)]
pub struct ZipArchiveWriter {
    buffer: Vec<u8>,
    records: Vec<PendingCentralRecord>,
    seen_paths: HashSet<String>,
    total_unpacked: u64,
}

impl ZipArchiveWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_file(&mut self, path: &str, data: &[u8]) -> Result<(), ZipError> {
        let clean_path = sanitize_archive_path(path)?;
        if !self.seen_paths.insert(clean_path.clone()) {
            return Err(ZipError::DuplicatePath(clean_path));
        }
        if self.records.len() >= MAX_ARCHIVE_ENTRIES {
            return Err(ZipError::TooLarge("jumlah file melebihi batas maksimum 5.000 entri"));
        }
        let next_total = self
            .total_unpacked
            .checked_add(data.len() as u64)
            .ok_or(ZipError::TooLarge("ukuran total arsip overflow"))?;
        if next_total > MAX_ARCHIVE_TOTAL_BYTES {
            return Err(ZipError::TooLarge("ukuran total melebihi 250 MB"));
        }
        let size = u32::try_from(data.len())
            .map_err(|_| ZipError::TooLarge("satu entri file melebihi batas PKZIP 4 GB"))?;
        let local_offset = u32::try_from(self.buffer.len())
            .map_err(|_| ZipError::TooLarge("ukuran arsip melebihi batas offset PKZIP"))?;

        let path_bytes = clean_path.into_bytes();
        let name_len = u16::try_from(path_bytes.len())
            .map_err(|_| ZipError::TooLarge("nama file terlalu panjang"))?;
        let crc = crc32(data);

        self.buffer.extend_from_slice(&LOCAL_FILE_HEADER_SIG.to_le_bytes());
        self.buffer.extend_from_slice(&20_u16.to_le_bytes());
        self.buffer.extend_from_slice(&UTF8_FILENAME_FLAG.to_le_bytes());
        self.buffer.extend_from_slice(&METHOD_STORED.to_le_bytes());
        self.buffer.extend_from_slice(&0_u16.to_le_bytes());
        self.buffer.extend_from_slice(&0x5421_u16.to_le_bytes());
        self.buffer.extend_from_slice(&crc.to_le_bytes());
        self.buffer.extend_from_slice(&size.to_le_bytes());
        self.buffer.extend_from_slice(&size.to_le_bytes());
        self.buffer.extend_from_slice(&name_len.to_le_bytes());
        self.buffer.extend_from_slice(&0_u16.to_le_bytes());
        self.buffer.extend_from_slice(&path_bytes);
        self.buffer.extend_from_slice(data);

        self.total_unpacked = next_total;
        self.records.push(PendingCentralRecord {
            path_bytes,
            crc,
            size,
            local_offset,
        });

        Ok(())
    }

    pub fn finish(mut self) -> Vec<u8> {
        let central_offset = u32::try_from(self.buffer.len()).unwrap_or(u32::MAX);

        for rec in &self.records {
            let name_len = rec.path_bytes.len() as u16;
            self.buffer.extend_from_slice(&CENTRAL_DIR_HEADER_SIG.to_le_bytes());
            self.buffer.extend_from_slice(&20_u16.to_le_bytes());
            self.buffer.extend_from_slice(&20_u16.to_le_bytes());
            self.buffer.extend_from_slice(&UTF8_FILENAME_FLAG.to_le_bytes());
            self.buffer.extend_from_slice(&METHOD_STORED.to_le_bytes());
            self.buffer.extend_from_slice(&0_u16.to_le_bytes());
            self.buffer.extend_from_slice(&0x5421_u16.to_le_bytes());
            self.buffer.extend_from_slice(&rec.crc.to_le_bytes());
            self.buffer.extend_from_slice(&rec.size.to_le_bytes());
            self.buffer.extend_from_slice(&rec.size.to_le_bytes());
            self.buffer.extend_from_slice(&name_len.to_le_bytes());
            self.buffer.extend_from_slice(&0_u16.to_le_bytes());
            self.buffer.extend_from_slice(&0_u16.to_le_bytes());
            self.buffer.extend_from_slice(&0_u16.to_le_bytes());
            self.buffer.extend_from_slice(&0_u16.to_le_bytes());
            self.buffer.extend_from_slice(&0_u32.to_le_bytes());
            self.buffer.extend_from_slice(&rec.local_offset.to_le_bytes());
            self.buffer.extend_from_slice(&rec.path_bytes);
        }

        let central_size = u32::try_from(self.buffer.len())
            .unwrap_or(u32::MAX)
            .saturating_sub(central_offset);
        let entry_count = self.records.len() as u16;

        self.buffer.extend_from_slice(&EOCD_SIG.to_le_bytes());
        self.buffer.extend_from_slice(&0_u16.to_le_bytes());
        self.buffer.extend_from_slice(&0_u16.to_le_bytes());
        self.buffer.extend_from_slice(&entry_count.to_le_bytes());
        self.buffer.extend_from_slice(&entry_count.to_le_bytes());
        self.buffer.extend_from_slice(&central_size.to_le_bytes());
        self.buffer.extend_from_slice(&central_offset.to_le_bytes());
        self.buffer.extend_from_slice(&0_u16.to_le_bytes());

        self.buffer
    }
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, ZipError> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or(ZipError::InvalidFormat("header terpotong saat membaca u16"))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, ZipError> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or(ZipError::InvalidFormat("header terpotong saat membaca u32"))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

pub fn parse_zip(bytes: &[u8]) -> Result<Vec<ZipEntry>, ZipError> {
    if bytes.len() < 22 {
        return Err(ZipError::InvalidFormat("berkas terlalu pendek untuk ZIP"));
    }

    let search_start = bytes.len().saturating_sub(65_557);
    let eocd_pos = (search_start..=bytes.len() - 22)
        .rev()
        .find(|&idx| bytes[idx..idx + 4] == EOCD_SIG.to_le_bytes())
        .ok_or(ZipError::InvalidFormat("signature End of Central Directory tidak ditemukan"))?;

    let comment_len = usize::from(read_u16(bytes, eocd_pos + 20)?);
    if eocd_pos + 22 + comment_len > bytes.len() {
        return Err(ZipError::InvalidFormat("komentar EOCD melebihi panjang berkas"));
    }

    let total_entries = usize::from(read_u16(bytes, eocd_pos + 10)?);
    if total_entries > MAX_ARCHIVE_ENTRIES {
        return Err(ZipError::TooLarge("jumlah entri arsip melebihi 5.000 file"));
    }

    let central_size = usize::try_from(read_u32(bytes, eocd_pos + 12)?)
        .map_err(|_| ZipError::InvalidFormat("ukuran central directory tidak valid"))?;
    let central_offset = usize::try_from(read_u32(bytes, eocd_pos + 16)?)
        .map_err(|_| ZipError::InvalidFormat("offset central directory tidak valid"))?;
    let central_end = central_offset
        .checked_add(central_size)
        .ok_or(ZipError::InvalidFormat("central directory overflow"))?;
    if central_end > eocd_pos {
        return Err(ZipError::InvalidFormat("central directory melampaui batas arsip"));
    }

    let mut entries = Vec::with_capacity(total_entries);
    let mut seen_paths = HashSet::with_capacity(total_entries);
    let mut total_unpacked = 0_u64;
    let mut cursor = central_offset;

    for _ in 0..total_entries {
        if cursor + 46 > central_end {
            return Err(ZipError::InvalidFormat("entri central directory terpotong"));
        }
        if read_u32(bytes, cursor)? != CENTRAL_DIR_HEADER_SIG {
            return Err(ZipError::InvalidFormat("signature central directory tidak cocok"));
        }

        let method = read_u16(bytes, cursor + 10)?;
        let cd_crc = read_u32(bytes, cursor + 16)?;
        let comp_size = read_u32(bytes, cursor + 20)?;
        let uncomp_size = read_u32(bytes, cursor + 24)?;
        let name_len = usize::from(read_u16(bytes, cursor + 28)?);
        let extra_len = usize::from(read_u16(bytes, cursor + 30)?);
        let entry_comment_len = usize::from(read_u16(bytes, cursor + 32)?);
        let local_offset = usize::try_from(read_u32(bytes, cursor + 42)?)
            .map_err(|_| ZipError::InvalidFormat("offset lokal tidak valid"))?;

        let name_start = cursor + 46;
        let name_end = name_start + name_len;
        let record_end = name_end + extra_len + entry_comment_len;
        if record_end > central_end {
            return Err(ZipError::InvalidFormat("nama atau ekstra central directory terpotong"));
        }

        let raw_path = std::str::from_utf8(&bytes[name_start..name_end])
            .map_err(|_| ZipError::InvalidFormat("nama file di arsip bukan UTF-8 valid"))?;
        cursor = record_end;

        if raw_path.ends_with('/') {
            continue;
        }
        if method != METHOD_STORED {
            return Err(ZipError::UnsupportedCompression(method));
        }
        if comp_size != uncomp_size {
            return Err(ZipError::InvalidFormat("ukuran terkompresi berbeda untuk entri STORED"));
        }

        let clean_path = sanitize_archive_path(raw_path)?;
        if !seen_paths.insert(clean_path.clone()) {
            return Err(ZipError::DuplicatePath(clean_path));
        }

        total_unpacked = total_unpacked
            .checked_add(u64::from(uncomp_size))
            .ok_or(ZipError::TooLarge("ukuran total unpack overflow"))?;
        if total_unpacked > MAX_ARCHIVE_TOTAL_BYTES {
            return Err(ZipError::TooLarge("ukuran total unpack melebihi 250 MB"));
        }

        if local_offset + 30 > central_offset {
            return Err(ZipError::InvalidFormat("local header berada di luar rentang data"));
        }
        if read_u32(bytes, local_offset)? != LOCAL_FILE_HEADER_SIG {
            return Err(ZipError::InvalidFormat("signature local header tidak cocok"));
        }
        let local_name_len = usize::from(read_u16(bytes, local_offset + 26)?);
        let local_extra_len = usize::from(read_u16(bytes, local_offset + 28)?);
        let data_start = local_offset + 30 + local_name_len + local_extra_len;
        let data_end = data_start
            .checked_add(comp_size as usize)
            .ok_or(ZipError::InvalidFormat("rentang data entri overflow"))?;
        if data_end > central_offset {
            return Err(ZipError::InvalidFormat("payload entri melewati batas data"));
        }

        let data = bytes[data_start..data_end].to_vec();
        let actual_crc = crc32(&data);
        if actual_crc != cd_crc {
            return Err(ZipError::CrcMismatch {
                path: clean_path,
                expected: cd_crc,
                actual: actual_crc,
            });
        }

        entries.push(ZipEntry {
            path: clean_path,
            data,
        });
    }

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_write_and_parse_preserves_bytes() {
        let mut writer = ZipArchiveWriter::new();
        writer
            .add_file("manifest.json", br#"{"version":1}"#)
            .expect("add manifest");
        writer
            .add_file("files/public_images/covers/solo.png", b"\x89PNG\r\n\x1a\nhello")
            .expect("add image");

        let archive = writer.finish();
        let parsed = parse_zip(&archive).expect("parse archive");

        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].path, "manifest.json");
        assert_eq!(parsed[0].data, br#"{"version":1}"#);
        assert_eq!(parsed[1].path, "files/public_images/covers/solo.png");
    }

    #[test]
    fn rejects_crc_tampering_and_unsafe_paths() {
        let mut writer = ZipArchiveWriter::new();
        writer
            .add_file("database/tables/users.json", b"[{\"id\":1}]")
            .expect("add users json");
        let mut archive = writer.finish();

        // Corrupt a payload byte before EOCD
        let payload_idx = archive
            .windows(4)
            .position(|w| w == b"\"id\"")
            .expect("payload marker");
        archive[payload_idx] ^= 0xff;

        let err = parse_zip(&archive).expect_err("corrupt byte must fail CRC");
        assert!(matches!(err, ZipError::CrcMismatch { .. }));

        assert!(matches!(
            sanitize_archive_path("../evil.txt"),
            Err(ZipError::UnsafePath(_))
        ));
        assert!(matches!(
            sanitize_archive_path("files\\public_images\\a.png"),
            Err(ZipError::UnsafePath(_))
        ));
        assert!(matches!(
            sanitize_archive_path("random/file.txt"),
            Err(ZipError::UnsafePath(_))
        ));
    }
}
