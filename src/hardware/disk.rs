use aligned_vec::{avec, AVec, ConstAlign};
use rand::Rng;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::time::Instant;

const TEST_FILE_SIZE: u64 = 1024 * 1024 * 1024; // 1GB
const BLOCK_SIZE: usize = 4096; // 4K
const NUM_OPS: usize = 1000;

const SECTOR_ALIGN: u64 = 4096; // covers both 512 and 4096 physical sector sizes

fn temp_bench_path() -> std::path::PathBuf {
    std::env::temp_dir().join("moetune_bench")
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

#[cfg(target_os = "macos")]
fn open_direct(path: &std::path::Path) -> std::io::Result<File> {
    use std::os::unix::io::AsRawFd;
    let file = OpenOptions::new().read(true).open(path)?;
    // SAFETY: fcntl with F_NOCACHE flag does not violate any safety invariants.
    // The fd is valid (just opened), the arg is a small integer, and the call
    // is read-only side-effect (sets a caching hint). Return value is checked.
    let ret = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_NOCACHE, 1) };
    if ret == -1 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(file)
}

/// Measures random 4K read IOPS (Q1T1, synchronous) across 5 runs, returns median.
/// Variance may be high if the SSD has internal caching; returns 0 if noise is excessive.
pub fn benchmark_random_read_iops() -> u64 {
    const NUM_RUNS: usize = 5;
    const MAX_CV: f64 = 0.5; // Refuse if coefficient of variation > 50%

    let path = temp_bench_path();
    if ensure_test_file(&path).is_err() {
        return 0;
    }

    let mut results = Vec::with_capacity(NUM_RUNS);

    for _ in 0..NUM_RUNS {
        let mut file = match open_direct(&path) {
            Ok(f) => f,
            Err(_) => return 0,
        };
        let file_size = match file.metadata() {
            Ok(m) => m.len(),
            Err(_) => return 0,
        };

        let mut buffer: AVec<u8, ConstAlign<4096>> = avec![[4096]| 0u8; BLOCK_SIZE];
        let mut rng = rand::thread_rng();
        let max_aligned_offset = file_size.saturating_sub(BLOCK_SIZE as u64) / SECTOR_ALIGN;

        // Warm-up: 200 ops to warm the file descriptor and SSD's read cache
        for _ in 0..200 {
            let offset = rng.gen_range(0..=max_aligned_offset) * SECTOR_ALIGN;
            if file.seek(SeekFrom::Start(offset)).is_ok() {
                let _ = file.read_exact(&mut buffer);
            }
        }

        let mut successful_ops = 0u64;
        let start = Instant::now();
        for _ in 0..NUM_OPS {
            let offset = rng.gen_range(0..=max_aligned_offset) * SECTOR_ALIGN;
            if file.seek(SeekFrom::Start(offset)).is_err() {
                continue;
            }
            if file.read_exact(&mut buffer).is_ok() {
                successful_ops += 1;
            }
        }
        let elapsed = start.elapsed();

        let secs = elapsed.as_secs_f64();
        let iops = (successful_ops as f64 / secs) as u64;
        results.push(iops);
    }

    // Return median; refuse if variance is too high
    results.sort_unstable();
    let median = results[results.len() / 2];

    // Compute coefficient of variation to detect excessive cache noise
    let mean = results.iter().map(|&x| x as f64).sum::<f64>() / results.len() as f64;
    let variance =
        results.iter().map(|&x| (x as f64 - mean).powi(2)).sum::<f64>() / results.len() as f64;
    let stddev = variance.sqrt();
    let cv = stddev / mean.max(1.0);

    if cv > MAX_CV {
        return 0; // Variance too high; results unreliable
    }

    median
}

/// Measures sequential read throughput in MB/s (cached; buffered I/O).
/// This is NOT O_DIRECT — it measures what OS readahead provides, which is useful
/// for model loading speed but not for random page-fault patterns.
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

    let secs = elapsed.as_secs_f64();
    let mb = total_read as f64 / 1024.0 / 1024.0;
    (mb / secs).max(1.0) as u64
}

/// Clean up the 1GB benchmark file (called optionally after profiling).
pub fn cleanup_bench_file() {
    let path = temp_bench_path();
    let _ = std::fs::remove_file(&path);
}
