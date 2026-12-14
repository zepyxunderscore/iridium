import runpy
import sys
from pathlib import Path

sys.argv[0] = "iridium"
runpy.run_path(str(Path(__file__).parent / "iridium"), run_name="__main__")
