#!/usr/bin/env python3

import socket
import time
from pathlib import Path
from typing import Tuple


LISTEN_ADDRESS = "127.0.0.1"
LISTEN_PORT = 6666
BUFFER_SIZE = 1024

PROJECT_ROOT = Path(__file__).resolve().parents[1]
CRASH_LOG_ROOT = PROJECT_ROOT / "target-nxp" / "crash-log"
TIMESTAMP_LOG_DIR = CRASH_LOG_ROOT / "timestamp_log"
CRASH_LOG_DIR = CRASH_LOG_ROOT / "crash_log"


def create_session_logs(
    timestamp_log_dir: Path = TIMESTAMP_LOG_DIR,
    crash_log_dir: Path = CRASH_LOG_DIR,
) -> Tuple[Path, Path]:
    timestamp_log_dir.mkdir(parents=True, exist_ok=True)
    crash_log_dir.mkdir(parents=True, exist_ok=True)

    session_timestamp = time.strftime("%Y-%m-%d_%H-%M-%S", time.gmtime())
    timestamp_log = timestamp_log_dir / f"timestamp_log_{session_timestamp}.txt"
    crash_log = crash_log_dir / f"crash_log_{session_timestamp}.txt"

    timestamp_log.write_text("Crash Time Stamp\n", encoding="utf-8")
    crash_log.write_text("Crash log session started\n", encoding="utf-8")
    return timestamp_log, crash_log


def append_line(path: Path, message: str) -> None:
    with path.open("a", encoding="utf-8") as log_file:
        log_file.write(f"{message}\n")


def record_notification(
    timestamp_log: Path,
    crash_log: Path,
    reason: str,
) -> None:
    event_time = time.strftime("%Y-%m-%d %H:%M:%S UTC", time.gmtime())
    reason_separator = f"---------------- {reason} ----------------"

    append_line(timestamp_log, event_time)
    append_line(timestamp_log, reason_separator)

    append_line(crash_log, "[---------------- Crash ----------------]")
    append_line(crash_log, event_time)
    append_line(crash_log, reason_separator)


def listen_for_notifications(timestamp_log: Path, crash_log: Path) -> None:
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as server_socket:
        server_socket.bind((LISTEN_ADDRESS, LISTEN_PORT))
        print(
            f"Crash detector listening on udp://{LISTEN_ADDRESS}:{LISTEN_PORT}"
        )
        print(f"Timestamp log: {timestamp_log}")
        print(f"Crash log: {crash_log}")

        while True:
            message, sender = server_socket.recvfrom(BUFFER_SIZE)
            reason = message.decode("utf-8", errors="replace").strip()
            if not reason:
                reason = "Empty crash notification"

            print(f"Crash notification from {sender[0]}:{sender[1]}: {reason}")
            record_notification(timestamp_log, crash_log, reason)


def main() -> None:
    timestamp_log, crash_log = create_session_logs()
    listen_for_notifications(timestamp_log, crash_log)


if __name__ == "__main__":
    main()
