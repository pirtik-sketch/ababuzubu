//! Ababuzubu.exe: the whole program in one file. Rust 2024, std only, Windows x64.
//!
//! The payload (`pack.py`) is compiled in. The first start of a version unpacks
//! it to `%LOCALAPPDATA%\Ababuzubu\runtime\<id>` and starts the program there;
//! later starts only check that every file is still in place.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

static PAYLOAD: &[u8] = include_bytes!(env!("ABABUZUBU_PAYLOAD"));
/// Content id of the payload: names the folder it unpacks to.
const PAYLOAD_ID: &str = env!("ABABUZUBU_PAYLOAD_ID");
const MAGIC: &[u8] = b"ABZ1";
const PROGRAM: &str = if cfg!(windows) {
    "Ababuzubu.exe"
} else {
    "Ababuzubu"
};
const LAUNCHER_ENV: &str = "ABABUZUBU_LAUNCHER";
/// Set by the build's smoke test: wait and pass the exit code on.
const WAIT_ENV: &str = "ABABUZUBU_WAIT";

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Entry<'a> {
    name: &'a str,
    size: usize,
    crc: u32,
    data: &'a [u8],
}

fn main() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(err) => {
            show_error(&format!("Ababuzubü açılamadı.\n\n{err}"));
            std::process::exit(1);
        }
    }
}

fn run() -> Result<i32> {
    let root = data_root()?.join("Ababuzubu").join("runtime");
    let entries = parse(PAYLOAD)?;
    let dir = root.join(PAYLOAD_ID);
    if !intact(&dir, &entries) {
        install(&root, &dir, &entries)?;
    }
    remove_other_versions(&root);
    let mut command = Command::new(dir.join(PROGRAM));
    command
        .args(std::env::args_os().skip(1))
        .env(LAUNCHER_ENV, std::env::current_exe()?);
    let mut child = command.spawn()?;
    if std::env::var_os(WAIT_ENV).is_some() {
        return Ok(child.wait()?.code().unwrap_or(1));
    }
    Ok(0)
}

fn data_root() -> Result<PathBuf> {
    let name = if cfg!(windows) {
        "LOCALAPPDATA"
    } else {
        "XDG_DATA_HOME"
    };
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| format!("{name} bulunamadı.").into())
}

fn intact(dir: &Path, entries: &[Entry]) -> bool {
    entries.iter().all(|entry| {
        fs::metadata(dir.join(entry.name))
            .is_ok_and(|meta| meta.is_file() && meta.len() == entry.size as u64)
    })
}

/// Unpacks beside the final folder and renames it into place, so a start that
/// is cut short never leaves half a program under the final name.
fn install(root: &Path, dir: &Path, entries: &[Entry]) -> Result<()> {
    let staging = root.join(format!("{PAYLOAD_ID}.new-{}", std::process::id()));
    let result = unpack(&staging, entries).and_then(|()| {
        if dir.exists() {
            let damaged = root.join(format!("{PAYLOAD_ID}.old-{}", std::process::id()));
            fs::rename(dir, damaged)?;
        }
        rename_retrying(&staging, dir)
    });
    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
        // Two first starts at once: the other one finished the same work.
        if intact(dir, entries) {
            return Ok(());
        }
    }
    result
}

/// A virus scanner may hold a file it is still reading.
fn rename_retrying(from: &Path, to: &Path) -> Result<()> {
    let mut tries = 0;
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(err) if tries >= 40 || to.exists() => return Err(err.into()),
            Err(_) => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
        }
    }
}

fn unpack(staging: &Path, entries: &[Entry]) -> Result<()> {
    for entry in entries {
        let bytes = inflate(entry.data, entry.size)?;
        if crc32(&bytes) != entry.crc {
            return Err(format!("Dosya bozuk: {}. Uygulamayı yeniden indir.", entry.name).into());
        }
        let path = staging.join(entry.name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = fs::File::create(&path)?;
        file.write_all(&bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(())
}

/// Older versions go once nothing runs from them. Windows refuses to rename a
/// folder with a running program in it, so the rename comes first: a version
/// still in use is left whole.
fn remove_other_versions(root: &Path) {
    let Ok(found) = fs::read_dir(root) else {
        return;
    };
    for item in found.flatten() {
        let name = item.file_name().to_string_lossy().into_owned();
        // `.new-*` may be another start that is unpacking right now.
        if name == PAYLOAD_ID || name.contains(".new-") {
            continue;
        }
        let path = item.path();
        if name.contains(".old-") {
            let _ = fs::remove_dir_all(&path);
            continue;
        }
        let gone = root.join(format!("{name}.old-{}", std::process::id()));
        if fs::rename(&path, &gone).is_ok() {
            let _ = fs::remove_dir_all(&gone);
        }
    }
}

fn parse(payload: &[u8]) -> Result<Vec<Entry<'_>>> {
    let mut at = 0;
    let mut take = |count: usize| -> Result<&[u8]> {
        let end = at + count;
        let bytes = payload.get(at..end).ok_or("Dosya eksik indirilmiş.")?;
        at = end;
        Ok(bytes)
    };
    if take(4)? != MAGIC {
        return Err("Dosya biçimi tanınmadı.".into());
    }
    let count = u32::from_le_bytes(take(4)?.try_into()?);
    let mut entries = Vec::new();
    for _ in 0..count {
        let name_len = u16::from_le_bytes(take(2)?.try_into()?) as usize;
        let name = std::str::from_utf8(take(name_len)?)?;
        let size = u32::from_le_bytes(take(4)?.try_into()?) as usize;
        let packed = u32::from_le_bytes(take(4)?.try_into()?) as usize;
        let crc = u32::from_le_bytes(take(4)?.try_into()?);
        let data = take(packed)?;
        let safe = !name.contains(['\\', ':'])
            && name.split('/').all(|part| !matches!(part, "" | "." | ".."));
        if !safe {
            return Err(format!("Geçersiz dosya adı: {name}").into());
        }
        entries.push(Entry {
            name,
            size,
            crc,
            data,
        });
    }
    Ok(entries)
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (index, slot) in table.iter_mut().enumerate() {
        let mut value = index as u32;
        for _ in 0..8 {
            value = if value & 1 == 1 {
                0xEDB8_8320 ^ (value >> 1)
            } else {
                value >> 1
            };
        }
        *slot = value;
    }
    !bytes.iter().fold(!0u32, |crc, byte| {
        table[((crc ^ u32::from(*byte)) & 0xFF) as usize] ^ (crc >> 8)
    })
}

// Raw DEFLATE (RFC 1951).

const MAX_BITS: usize = 15;
const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DISTANCE_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DISTANCE_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    hold: u64,
    held: u32,
    /// Zero bytes supplied past the end, so a full table lookup stays valid.
    padding: u32,
}

impl Bits<'_> {
    fn fill(&mut self) {
        while self.held <= 56 {
            let byte = match self.data.get(self.at) {
                Some(byte) => *byte,
                None => {
                    self.padding += 1;
                    0
                }
            };
            self.at += 1;
            self.hold |= u64::from(byte) << self.held;
            self.held += 8;
        }
    }

    fn drop_bits(&mut self, count: u32) {
        self.hold >>= count;
        self.held -= count;
    }

    fn take(&mut self, count: u32) -> usize {
        if self.held < count {
            self.fill();
        }
        let value = self.hold & ((1u64 << count) - 1);
        self.drop_bits(count);
        value as usize
    }

    fn overrun(&self) -> bool {
        self.padding * 8 > self.held
    }
}

/// A full 15-bit table: each slot is `symbol << 4 | code length`.
struct Table(Vec<u16>);

impl Table {
    fn new(lengths: &[u8]) -> Result<Self> {
        let mut counts = [0u32; MAX_BITS + 1];
        for length in lengths {
            counts[*length as usize] += 1;
        }
        counts[0] = 0;
        let mut next = [0u32; MAX_BITS + 2];
        for bits in 1..=MAX_BITS {
            next[bits + 1] = (next[bits] + counts[bits]) << 1;
            if next[bits] + counts[bits] > 1 << bits {
                return Err("Bozuk sıkıştırma tablosu.".into());
            }
        }
        let mut slots = vec![0u16; 1 << MAX_BITS];
        for (symbol, length) in lengths
            .iter()
            .enumerate()
            .filter(|(_, length)| **length > 0)
        {
            let bits = *length as usize;
            let code = next[bits];
            next[bits] += 1;
            let first = (code.reverse_bits() >> (32 - bits)) as usize;
            for slot in slots.iter_mut().skip(first).step_by(1 << bits) {
                *slot = (symbol as u16) << 4 | u16::from(*length);
            }
        }
        Ok(Self(slots))
    }

    fn read(&self, bits: &mut Bits) -> Result<usize> {
        if bits.held < MAX_BITS as u32 {
            bits.fill();
        }
        let slot = self.0[(bits.hold & 0x7FFF) as usize];
        if slot == 0 {
            return Err("Bozuk sıkıştırma kodu.".into());
        }
        bits.drop_bits(u32::from(slot & 15));
        Ok(usize::from(slot >> 4))
    }
}

fn inflate(data: &[u8], size: usize) -> Result<Vec<u8>> {
    let corrupt = || -> Box<dyn Error> { "Bozuk sıkıştırılmış veri.".into() };
    let mut bits = Bits {
        data,
        at: 0,
        hold: 0,
        held: 0,
        padding: 0,
    };
    let mut out = Vec::with_capacity(size);
    loop {
        let last = bits.take(1) == 1;
        match bits.take(2) {
            0 => {
                bits.drop_bits(bits.held % 8);
                let length = bits.take(16);
                if bits.take(16) != length ^ 0xFFFF || out.len() + length > size {
                    return Err(corrupt());
                }
                for _ in 0..length {
                    out.push(bits.take(8) as u8);
                }
            }
            kind @ (1 | 2) => {
                let (literals, distances) = if kind == 1 {
                    let mut lengths = [8u8; 288];
                    lengths[144..256].fill(9);
                    lengths[256..280].fill(7);
                    (Table::new(&lengths)?, Table::new(&[5; 30])?)
                } else {
                    dynamic_tables(&mut bits)?
                };
                loop {
                    let symbol = literals.read(&mut bits)?;
                    if symbol < 256 {
                        if out.len() == size {
                            return Err(corrupt());
                        }
                        out.push(symbol as u8);
                        continue;
                    }
                    if symbol == 256 {
                        break;
                    }
                    let base = *LENGTH_BASE.get(symbol - 257).ok_or_else(corrupt)?;
                    let length =
                        usize::from(base) + bits.take(u32::from(LENGTH_EXTRA[symbol - 257]));
                    let symbol = distances.read(&mut bits)?;
                    let base = *DISTANCE_BASE.get(symbol).ok_or_else(corrupt)?;
                    let distance = usize::from(base) + bits.take(u32::from(DISTANCE_EXTRA[symbol]));
                    if distance > out.len() || out.len() + length > size || bits.overrun() {
                        return Err(corrupt());
                    }
                    let start = out.len() - distance;
                    if distance >= length {
                        out.extend_from_within(start..start + length);
                    } else {
                        for index in start..start + length {
                            out.push(out[index]);
                        }
                    }
                }
            }
            _ => return Err(corrupt()),
        }
        if bits.overrun() {
            return Err(corrupt());
        }
        if last {
            break;
        }
    }
    if out.len() == size {
        Ok(out)
    } else {
        Err(corrupt())
    }
}

fn dynamic_tables(bits: &mut Bits) -> Result<(Table, Table)> {
    let literals = bits.take(5) + 257;
    let distances = bits.take(5) + 1;
    let code_lengths = bits.take(4) + 4;
    let mut lengths = [0u8; 19];
    for index in CODE_LENGTH_ORDER.iter().take(code_lengths) {
        lengths[*index] = bits.take(3) as u8;
    }
    let codes = Table::new(&lengths)?;
    let total = literals + distances;
    let mut lengths = Vec::with_capacity(total);
    while lengths.len() < total {
        let (value, count) = match codes.read(bits)? {
            symbol @ 0..=15 => (symbol as u8, 1),
            16 => {
                let previous = *lengths.last().ok_or("Bozuk sıkıştırma tablosu.")?;
                (previous, 3 + bits.take(2))
            }
            17 => (0, 3 + bits.take(3)),
            _ => (0, 11 + bits.take(7)),
        };
        lengths.resize(lengths.len() + count, value);
    }
    if lengths.len() != total {
        return Err("Bozuk sıkıştırma tablosu.".into());
    }
    let (literal_lengths, distance_lengths) = lengths.split_at(literals);
    Ok((Table::new(literal_lengths)?, Table::new(distance_lengths)?))
}

#[cfg(windows)]
fn show_error(message: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            owner: *mut core::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            kind: u32,
        ) -> i32;
    }
    const MB_ICONERROR: u32 = 0x10;
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    if std::env::var_os(WAIT_ENV).is_some() {
        return;
    }
    let (text, caption) = (wide(message), wide("Ababuzubü"));
    // SAFETY: both strings are null-terminated and outlive the call.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            caption.as_ptr(),
            MB_ICONERROR,
        )
    };
}

#[cfg(not(windows))]
fn show_error(message: &str) {
    eprintln!("{message}");
}
