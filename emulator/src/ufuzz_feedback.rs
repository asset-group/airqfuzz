use std::{
    collections::{HashMap, HashSet},
    fs,
    net::UdpSocket,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use anyhow::{Context, Result};
use parking_lot::RwLock;

use crate::StopReason;

const LOCAL_UDP_ADDRESS: &str = "127.0.0.1:8888";
const CRASH_DETECTOR_ADDRESS: &str = "127.0.0.1:6666";
const UFUZZ_FEEDBACK_ADDRESS: &str = "127.0.0.1:9000";
const REFERENCE_EXPORT_ENV: &str = "AIRQFUZZ_PATH_REFERENCE_OUT";
const DEPTH_WEIGHT: usize = 10_000;

static ENABLED: AtomicBool = AtomicBool::new(false);
static REFERENCE_PATH: RwLock<Option<PathBuf>> = RwLock::new(None);
static REFERENCE: RwLock<Option<Vec<u64>>> = RwLock::new(None);

pub(crate) fn enable(reference_path: String) {
    let reference_path = PathBuf::from(reference_path);
    match read_reference(&reference_path) {
        Ok(reference) => {
            log::info!(
                "Loaded {} canonical U-Fuzz basic blocks from {:?}",
                reference.len(),
                reference_path
            );
            *REFERENCE.write() = Some(reference);
        }
        Err(error) => {
            *REFERENCE.write() = None;
            log::error!("Failed to load U-Fuzz path reference: {error:#}");
        }
    }
    *REFERENCE_PATH.write() = Some(reference_path);
    ENABLED.store(true, Ordering::SeqCst);
    log::info!("U-Fuzz execution feedback enabled: detector UDP 6666, optimizer UDP 9000");
}

pub(crate) fn should_trace() -> bool {
    ENABLED.load(Ordering::SeqCst) || std::env::var_os(REFERENCE_EXPORT_ENV).is_some()
}

pub(crate) fn finish_run(run_index: usize, stop_reason: &StopReason, path: &[u64]) {
    if ENABLED.load(Ordering::SeqCst) {
        if let Some((detector_message, ufuzz_command)) = terminal_messages(stop_reason) {
            send_or_warn(&detector_message, CRASH_DETECTOR_ADDRESS);
            send_or_warn(ufuzz_command, UFUZZ_FEEDBACK_ADDRESS);
            return;
        }
    }

    // Hoedur first runs an empty input until the first modeled input read. That
    // bootstrap path is not an input execution and must neither replace the
    // canonical reference nor advance the U-Fuzz optimizer state machine.
    if run_index == 1 {
        log::debug!("Skipping U-Fuzz feedback for emulator bootstrap run");
        return;
    }

    if let Some(path_out) = std::env::var_os(REFERENCE_EXPORT_ENV) {
        let path_out = PathBuf::from(path_out);
        if let Err(error) = write_reference(&path_out, path) {
            log::error!("Failed to export U-Fuzz path reference: {error:#}");
        } else {
            log::info!(
                "Exported {} unique basic blocks to {:?}",
                path.len(),
                path_out
            );
        }
    }

    if !ENABLED.load(Ordering::SeqCst) {
        return;
    }

    match REFERENCE.read().as_ref() {
        Some(reference) => {
            let fitness = path_fitness(&reference, path);
            log::info!(
                "U-Fuzz path fitness: {} (ordered depth {}/{}, novel {}, session {})",
                fitness.score,
                fitness.depth,
                reference.len(),
                fitness.novel_blocks,
                path.len()
            );
            send_or_warn(&fitness.score.to_string(), UFUZZ_FEEDBACK_ADDRESS);
        }
        None => {
            let reference_path = REFERENCE_PATH.read();
            log::error!(
                "Cannot send U-Fuzz path feedback: reference {:?} is not loaded",
                reference_path.as_ref()
            );
        }
    }
}

fn terminal_messages(stop_reason: &StopReason) -> Option<(String, &'static str)> {
    match stop_reason {
        StopReason::Crash { pc, ra, exception } => Some((
            format!("Stop:Crash at PC={pc:#x}, RA={ra:#x}, Exception={exception:?}"),
            "Crash",
        )),
        StopReason::NonExecutable { pc } => {
            Some((format!("Stop:NonExecutable at PC={pc:#x}"), "Crash"))
        }
        StopReason::RomWrite { pc, addr } => Some((
            format!("Stop:RomWrite at PC={pc:#x}, Addr={addr:#x}"),
            "Crash",
        )),
        // A Rust/Python panic belongs to the emulator or packet-processing
        // harness, not to the emulated firmware. Firmware panic/assertion
        // routines are reported through configured exit hooks instead. Do not
        // reward malformed packets for crashing Scapy or hook code.
        StopReason::Panic => None,
        StopReason::ExitHook => Some(("Stop:ExitHook".to_owned(), "exithook")),
        _ => None,
    }
}

fn send_or_warn(message: &str, destination: &str) {
    if let Err(error) = send_udp(message, destination) {
        log::warn!("Failed to send UDP message {message:?} to {destination}: {error}");
    }
}

fn send_udp(message: &str, destination: &str) -> std::io::Result<()> {
    // Preserve the historical AirQFuzz source address and both destination
    // ports so the existing crash detector and U-Fuzz listener need no changes.
    let socket = UdpSocket::bind(LOCAL_UDP_ADDRESS)?;
    socket.send_to(message.as_bytes(), destination)?;
    Ok(())
}

fn read_reference(path: &Path) -> Result<Vec<u64>> {
    let text = fs::read_to_string(&path)
        .with_context(|| format!("read U-Fuzz path reference {path:?}"))?;
    parse_reference(&text).with_context(|| format!("parse U-Fuzz path reference {path:?}"))
}

fn parse_reference(text: &str) -> Result<Vec<u64>> {
    text.lines()
        .filter_map(|line| {
            let value = line.split('#').next().unwrap_or_default().trim();
            (!value.is_empty()).then_some(value)
        })
        .map(|value| {
            value
                .strip_prefix("0x")
                .map_or_else(|| value.parse::<u64>(), |hex| u64::from_str_radix(hex, 16))
                .with_context(|| format!("invalid basic-block address {value:?}"))
        })
        .collect()
}

fn write_reference(path: &Path, blocks: &[u64]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("create reference directory {parent:?}"))?;
    }
    let mut output = String::with_capacity(blocks.len() * 10);
    output.push_str("# KW41Z input-217.bin canonical unique basic blocks, first-seen order.\n");
    for block in blocks {
        output.push_str(&format!("0x{block:08x}\n"));
    }
    fs::write(path, output).with_context(|| format!("write path reference {path:?}"))
}

#[derive(Debug, PartialEq, Eq)]
struct PathFitness {
    score: usize,
    depth: usize,
    novel_blocks: usize,
}

fn path_fitness(reference: &[u64], session: &[u64]) -> PathFitness {
    let reference_positions: HashMap<u64, usize> = reference
        .iter()
        .copied()
        .enumerate()
        .map(|(index, block)| (block, index))
        .collect();
    let reference_blocks: HashSet<u64> = reference.iter().copied().collect();

    let mut next_reference_index = 0;
    let mut depth: usize = 0;
    for block in session {
        if let Some(&reference_index) = reference_positions.get(block) {
            if reference_index >= next_reference_index {
                depth += 1;
                next_reference_index = reference_index + 1;
            }
        }
    }

    let novel_blocks = session
        .iter()
        .filter(|block| !reference_blocks.contains(block))
        .count();

    // Keep depth lexicographically dominant: no amount of novelty from a
    // shallower execution may outscore one additional ordered reference block.
    let novelty_credit = novel_blocks.min(DEPTH_WEIGHT - 1);
    let score = depth
        .saturating_mul(DEPTH_WEIGHT)
        .saturating_add(novelty_credit);

    PathFitness {
        score,
        depth,
        novel_blocks,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::StopReason;

    use super::{
        parse_reference, path_fitness, read_reference, terminal_messages, PathFitness, DEPTH_WEIGHT,
    };

    #[test]
    fn canonical_path_receives_full_depth_without_novelty() {
        assert_eq!(
            path_fitness(&[1, 2, 3], &[1, 2, 3]),
            PathFitness {
                score: 3 * DEPTH_WEIGHT,
                depth: 3,
                novel_blocks: 0,
            }
        );
    }

    #[test]
    fn missing_canonical_suffix_reduces_fitness() {
        let full = path_fitness(&[1, 2, 3], &[1, 2, 3]);
        let truncated = path_fitness(&[1, 2, 3], &[1, 2]);
        assert!(truncated.score < full.score);
        assert_eq!(truncated.depth, 2);
    }

    #[test]
    fn novel_blocks_add_credit_without_breaking_ordered_depth() {
        assert_eq!(
            path_fitness(&[1, 2, 3], &[1, 9, 2, 3]),
            PathFitness {
                score: 3 * DEPTH_WEIGHT + 1,
                depth: 3,
                novel_blocks: 1,
            }
        );
    }

    #[test]
    fn skipped_reference_blocks_do_not_count_as_depth() {
        let fitness = path_fitness(&[1, 2, 3, 4], &[1, 3, 4]);
        assert_eq!(fitness.depth, 3);
        assert_eq!(fitness.score, 3 * DEPTH_WEIGHT);
    }

    #[test]
    fn novelty_cannot_outweigh_one_more_depth_step() {
        let reference = [1, 2];
        let many_novel: Vec<u64> = std::iter::once(1)
            .chain((10_000..20_100).map(|value| value as u64))
            .collect();
        let shallow = path_fitness(&reference, &many_novel);
        let deeper = path_fitness(&reference, &[1, 2]);
        assert!(shallow.score < deeper.score);
    }

    #[test]
    fn reference_parser_accepts_hex_decimal_and_comments() {
        assert_eq!(
            parse_reference("# path\n0x10\n32 # decimal\n").unwrap(),
            vec![16, 32]
        );
    }

    #[test]
    fn kw41z_canonical_reference_receives_full_depth_score() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../target-nxp/unique_basic_block_vec_ref.txt");
        let reference = read_reference(&path).unwrap();
        assert_eq!(reference.len(), 4361);
        assert_eq!(
            path_fitness(&reference, &reference),
            PathFitness {
                score: 4361 * DEPTH_WEIGHT,
                depth: 4361,
                novel_blocks: 0,
            }
        );
    }

    #[test]
    fn terminal_stop_reasons_use_distinct_ufuzz_commands() {
        assert_eq!(
            terminal_messages(&StopReason::ExitHook),
            Some(("Stop:ExitHook".to_owned(), "exithook"))
        );
        assert_eq!(terminal_messages(&StopReason::Panic), None);
    }
}
