"""Exercise welcome -> security link -> reload -> home in a real native window."""
import pathlib
import subprocess
import sys
import time
from ui_smoke import xd, press, wait_title


def click(window, x, y):
    xd("mousemove", "--window", window, x, y)
    xd("mousedown", 1)
    time.sleep(0.25)
    xd("mouseup", 1)
    time.sleep(0.2)


def main():
    binary = pathlib.Path(sys.argv[1]).resolve()
    geometry_binary = pathlib.Path(sys.argv[2]).resolve()
    process = subprocess.Popen([str(binary)])
    try:
        time.sleep(2)
        window = xd("search", "--onlyvisible", "--name", "^Bridge Browser").splitlines()[-1]
        xd("windowfocus", window)
        geometry = dict(line.split("=", 1) for line in xd("getwindowgeometry", "--shell", window).splitlines() if "=" in line)
        x, y = subprocess.check_output([str(geometry_binary), geometry["WIDTH"], geometry["HEIGHT"]], text=True).split()
        xd("mousemove", "--window", window, 600, 350)
        for _ in range(8):
            press("Next")
        time.sleep(0.3)
        click(window, int(float(x)), int(float(y)))
        wait_title(window, "Security and limitations")
        press("F5")
        wait_title(window, "Security and limitations")
        time.sleep(0.5)
        click(window, 145, 72)
        wait_title(window, "A new way across")
        print("PASS: native welcome scroll/security link, offline security navigation, reload and home")
    finally:
        process.terminate()
        process.wait(timeout=5)


if __name__ == "__main__":
    main()
