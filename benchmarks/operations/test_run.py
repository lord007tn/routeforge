"""The measurement supervisor must not leave a timed-out native child running."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from run import execute


class TimeoutTests(unittest.TestCase):
    @unittest.skipUnless(sys.platform == "linux", "Linux process-group supervision")
    def test_timeout_stops_wrapped_child(self):
        with tempfile.TemporaryDirectory() as directory:
            pid_path = Path(directory) / "child.pid"
            child = "import time; time.sleep(60)"
            wrapper = (
                "import subprocess,sys,time; from pathlib import Path; "
                f"p=subprocess.Popen([sys.executable,'-c',{child!r}]); "
                f"Path({str(pid_path)!r}).write_text(str(p.pid)); time.sleep(60)"
            )
            with self.assertRaises(subprocess.TimeoutExpired):
                execute([sys.executable, "-c", wrapper], os.environ.copy(), 1)
            pid = int(pid_path.read_text())
            state = Path(f"/proc/{pid}/stat")
            if state.exists():
                self.assertEqual(state.read_text().split()[2], "Z")


if __name__ == "__main__":
    unittest.main()
