"""Archive complete local raw runs and fixtures; publish compact indexed evidence."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import shutil
import tarfile

LAB = Path(__file__).resolve().parents[1]
ROOT = LAB / "results/fleet-quality-2026-10-19"


def sha(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def collect_files(roots):
    files = {}
    root_counts = []
    for root in roots:
        root = root.resolve()
        if not root.is_dir():
            raise ValueError(f"archive root is missing or is not a directory: {root}")
        count = 0
        for path in root.rglob("*"):
            if path.is_file() and "__pycache__" not in path.parts:
                relative = path.relative_to(LAB).as_posix()
                if relative in files:
                    raise ValueError("overlapping roots")
                files[relative] = path
                count += 1
        if not count:
            raise ValueError(f"archive root contains no eligible files: {root}")
        root_counts.append({"root": root.relative_to(LAB).as_posix(), "files": count})
    if not files:
        raise ValueError("archive has no eligible files")
    return files, root_counts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("name")
    parser.add_argument("roots", nargs="+", type=Path)
    args = parser.parse_args()
    archive = ROOT / "archives" / f"{args.name}.tar.gz"
    compact = ROOT / "evidence" / args.name
    files, root_counts = collect_files(args.roots)
    archive.parent.mkdir(parents=True, exist_ok=True)
    compact.mkdir(parents=True, exist_ok=False)
    inventory = {name: {"sha256": sha(path), "bytes": path.stat().st_size} for name, path in sorted(files.items())}
    with archive.open("xb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0, compresslevel=3) as compressed:
            with tarfile.open(fileobj=compressed, mode="w|", format=tarfile.PAX_FORMAT) as tar:
                for name, path in sorted(files.items()):
                    info = tar.gettarinfo(str(path), arcname=name)
                    info.mtime = info.uid = info.gid = 0
                    info.uname = info.gname = ""
                    with path.open("rb") as stream:
                        tar.addfile(info, stream)
    readback_inventory = {}
    with tarfile.open(archive, "r:gz") as tar:
        for member in tar:
            if member.name not in inventory or not member.isfile() or member.name in readback_inventory:
                raise ValueError("unexpected or duplicate archive member")
            stream = tar.extractfile(member)
            h = hashlib.sha256()
            size = 0
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                h.update(chunk)
                size += len(chunk)
            readback_inventory[member.name] = {"sha256": h.hexdigest(), "bytes": size}
            if readback_inventory[member.name] != inventory[member.name] or member.size != size:
                raise ValueError("archive byte mismatch")
    if readback_inventory != inventory or any(sha(p) != inventory[n]["sha256"] for n, p in files.items()):
        raise ValueError("incomplete archive or changed source")
    for name, path in files.items():
        # Raw requests/results, code snapshots, executables and huge duplicate
        # summaries stay in the verified local archive. Small measured facts
        # and exact logs are published for review.
        if path.suffix in (".log", ".resource") or path.name.endswith(".receipt.json") or path.name in (
                "metrics.json", "failure.json", "inventory.json", "manifest.json", "input-index.json", "plan.json"):
            target = compact / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
            if sha(target) != inventory[name]["sha256"]:
                raise ValueError("compact copy mismatch")
    receipt = {"archive_local_only": str(archive.relative_to(LAB)), "sha256": sha(archive),
               "bytes": archive.stat().st_size, "verified_entries": len(inventory),
               "roots": root_counts, "files": inventory, "archive_readback_inventory": readback_inventory}
    (compact / "ARCHIVE.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps({k: v for k, v in receipt.items()
                      if k not in ("files", "archive_readback_inventory")}), flush=True)


if __name__ == "__main__":
    main()
