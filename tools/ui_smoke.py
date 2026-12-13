"""Linux/X11 native-window controls regression; requires xdotool."""
import http.server
import os
import pathlib
import subprocess
import sys
import threading
import time


class Handler(http.server.BaseHTTPRequestHandler):
    hits = []

    def do_GET(self):
        self.hits.append(self.path)
        title = "Second UI" if self.path == "/next" else "Local UI"
        body = f"<title>{title}</title><h1>{title}</h1><p><a href='/next'>Next page</a></p>".encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


def xd(*args):
    return subprocess.check_output(["xdotool", *map(str, args)], text=True).strip()


def press(key):
    xd("keydown", key)
    time.sleep(0.15)
    xd("keyup", key)


def wait_title(window, title):
    deadline = time.monotonic() + 12
    while time.monotonic() < deadline:
        if title in xd("getwindowname", window):
            return
        time.sleep(0.1)
    raise AssertionError(f"Expected {title!r}, got {xd('getwindowname', window)!r}")


def main():
    server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    binary = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "target/debug/bridge-browser").resolve()
    process = subprocess.Popen([str(binary)], stdout=subprocess.DEVNULL)
    try:
        time.sleep(2)
        windows = xd("search", "--onlyvisible", "--name", "^Bridge Browser").splitlines()
        window = windows[-1]
        xd("windowfocus", window)
        xd("keydown", "ctrl")
        press("l")
        time.sleep(0.2)
        xd("keyup", "ctrl")
        xd("type", "--delay", 40, f"http://127.0.0.1:{server.server_port}/")
        press("Return")
        wait_title(window, "Local UI")
        xd("mousemove", "--window", window, 24, 212)
        xd("mousedown", 1)
        time.sleep(0.25)
        xd("mouseup", 1)
        time.sleep(0.2)
        wait_title(window, "Second UI")
        for x, title in [(28, "Local UI"), (65, "Second UI")]:
            xd("mousemove", "--window", window, x, 72)
            xd("mousedown", 1)
            time.sleep(0.25)
            xd("mouseup", 1)
            time.sleep(0.2)
            wait_title(window, title)
        before = len(Handler.hits)
        press("F5")
        time.sleep(1)
        assert len(Handler.hits) > before, "Reload did not request the page"
        xd("mousemove", "--window", window, 145, 72)
        xd("mousedown", 1)
        time.sleep(0.25)
        xd("mouseup", 1)
        time.sleep(0.2)
        wait_title(window, "A new way across")
        print("PASS: Ctrl+L, address entry, link click, back, forward, reload, home")
        print(f"HTTP requests observed: {Handler.hits}")
    except Exception:
        if os.environ.get("BRIDGE_UI_FAILURE_IMAGE"):
            from PIL import ImageGrab
            ImageGrab.grab().save(os.environ["BRIDGE_UI_FAILURE_IMAGE"])
        raise
    finally:
        process.terminate()
        process.wait(timeout=5)
        server.shutdown()


if __name__ == "__main__":
    main()
