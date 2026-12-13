"""Test actual native click callbacks using geometry produced by Bridge layout."""
import pathlib
import subprocess
import sys
import time


def xd(*args):
    return subprocess.check_output(["xdotool", *map(str, args)], text=True).strip()


def wait_title(window, title):
    deadline = time.monotonic() + 8
    while time.monotonic() < deadline:
        if title in xd("getwindowname", window):
            return
        time.sleep(0.1)
    raise AssertionError(f"Expected {title}, got {xd('getwindowname', window)}")


def main():
    binary = pathlib.Path(sys.argv[1]).resolve()
    targets_binary = pathlib.Path(sys.argv[2]).resolve()
    targets = {}
    for line in subprocess.check_output([str(targets_binary)], text=True).splitlines():
        key, x, y = line.split()
        targets[key] = (int(float(x)), int(float(y)))
    process = subprocess.Popen([str(binary), "--url", "bridge:javascript"])
    try:
        time.sleep(2)
        window = xd("search", "--onlyvisible", "--name", "^Bridge Browser").splitlines()[-1]
        xd("windowfocus", window)
        for key, title in [("counter", "Bridge clicks: 1"), ("counter", "Bridge clicks: 2"),
                           ("reset", "Bridge clicks: 0"), ("counter", "Bridge clicks: 1")]:
            x, y = targets[key]
            xd("mousemove", "--window", window, x, y)
            xd("mousedown", 1)
            time.sleep(0.25)
            xd("mouseup", 1)
            time.sleep(0.2)
            wait_title(window, title)
        print("PASS: native clicks dispatch Bridge callbacks, preserve state, update DOM/title, and reset through onclick")
    finally:
        process.terminate()
        process.wait(timeout=5)


if __name__ == "__main__":
    main()
