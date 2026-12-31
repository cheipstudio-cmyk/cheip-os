#!/usr/bin/env python3
"""Wrap the phone's raw WCN3990 BDF in ath10k's board-2 container.

The container layout follows Qualcomm's permissively licensed
ath10k-bdencoder format. The BDF itself is read from this phone at boot and
is not included in the source package.
"""

import struct
import sys
from pathlib import Path


def ie(kind: int, payload: bytes) -> bytes:
    padding = b"\x6d" * (-len(payload) % 4)
    return struct.pack("<II", kind, len(payload)) + payload + padding


def main() -> int:
    if len(sys.argv) != 3:
        print(f"usage: {sys.argv[0]} INPUT_BDF OUTPUT_BOARD2", file=sys.stderr)
        return 2

    bdf = Path(sys.argv[1]).read_bytes()
    name = b"bus=snoc,qmi-board-id=ff,qmi-chip-id=120,variant=Xiaomi_ginkgo"
    board = ie(0, name) + ie(1, bdf)
    output = b"QCA-ATH10K-BOARD\0" + b"\x6d" * 3 + ie(0, board)
    Path(sys.argv[2]).write_bytes(output)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
