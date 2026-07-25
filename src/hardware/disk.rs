use aligned_vec::{avec, AVec};
use rand::Rng;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::time::Instant;

const TEST_FILE_SIZE: u64 = 1024 * 1024 * 1024; // 1GB
const BLOCK_SIZE: usize = 4096; // 4K
const NUM_OPS: usize = 1000;

fn temp_bench_path() -> std::path::PathBuf {
    std::env::temp_dir().join("strata_bench")
}

fn ensure_test_file(path: &std::path::Path) -> std::io::Result<()> {
    if path.metadata().map(|m| m.len() == TEST_FILE_SIZE).unwrap_or(false) {
        return Ok(());
    }
    let mut file = File::create(path)?;
    let chunk: AVec<u8> = avec![0u8; 4 * 1024 * 1024];
    let mut written = 0u64;
    while written < TEST_FILE_SIZE {
        file.write_all(&chunk)?;
        written += chunk.len() as u64;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn open_direct(path: &std::path::Path) -> std::io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECT)
        .open(path)
}

#[cfg(target_os = "windows")]
fn open_direct(path: &std::path::Path) -> std::io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(winapi::um::winbase::FILE_FLAG_NO_BUFFERING)
        .open(path)
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn open_direct(path: &std::path::Path) -> std::io::Result<File> {
    // macOS true O_DIRECT (F_NOCACHE) requires an fcntl call; fall back to
    // buffered reads here rather than adding a macOS-only unsafe path.
    File::open(path)
}

/// Measures random 4K read IOPS, bypassing the OS page cache where possible.
pub fn benchmark_random_read_iops() -> u64 {
    let path = temp_bench_path();
    if ensure_test_file(&path).is_err() {
        return 0;
    }
    let mut file = match open_direct(&path) {
        Ok(f) => f,
        Err(_) => return 0,
    };
    let file_size = match file.metadata() {
        Ok(m) => m.len(),
        Err(_) => return 0,
    };

    let mut buffer: AVec<u8> = avec![0; BLOCK_SIZE];
    let mut rng = rand::thread_rng();

    let start = Instant::now();
    for _ in 0..NUM_OPS {
        let max_offset = file_size.saturating_sub(BLOCK_SIZE as u64);
        let offset = rng.gen_range(0..=max_offset);
        if file.seek(SeekFrom::Start(offset)).is_err() {
            continue;
        }
        let _ = file.read_exact(&mut buffer);
    }
    let elapsed = start.elapsed();

    let secs = elapsed.as_secs_f64().max(0.001);
    (NUM_OPS as f64 / secs) as u64
}

/// Measures sequential read throughput in MB/s over the same test file.
pub fn benchmark_sequential_read_mbps() -> u64 {
    let path = temp_bench_path();
    if ensure_test_file(&path).is_err() {
        return 0;
    }
    let mut file = match File::open(&path) {
        Ok(f) => f,
        Err(_) => return 0,
    };

    let mut buffer = vec![0u8; 1024 * 1024]; // 1MB chunks
    let start = Instant::now();
    let mut total_read = 0u64;
    while let Ok(n) = file.read(&mut buffer) {
        if n == 0 {
            break;
        }
        total_read += n as u64;
    }
    let elapsed = start.elapsed();

    let secs = elapsed.as_secs_f64().max(0.001);
    let mb = total_read as f64 / 1024.0 / 1024.0;
    (mb / secs) as u64
}
