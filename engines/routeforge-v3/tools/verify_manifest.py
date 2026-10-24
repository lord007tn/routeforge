"""Verify the delivery manifest without executing the bundled solver."""
import hashlib
from pathlib import Path


def verify(root):
    root = root.resolve()
    count = 0
    for line in (root / "MANIFEST.sha256").read_text().splitlines():
        expected, relative = line.split("  ", 1)
        path = (root / relative).resolve()
        if not path.is_relative_to(root) or not path.is_file():
            raise ValueError(f"invalid/missing manifest path: {relative}")
        actual = hashlib.sha256(path.read_bytes()).hexdigest()
        if expected != actual:
            raise ValueError(f"digest mismatch: {relative}")
        count += 1
    return count


if __name__ == "__main__":
    print(f"Verified {verify(Path(__file__).resolve().parents[1])} files.")
