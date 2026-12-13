"""Reject a local HTTPS server with a self-signed certificate; needs OpenSSL."""
import http.server
import pathlib
import ssl
import subprocess
import sys
import tempfile
import threading


def main():
    binary = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "target/debug/bridge-browser").resolve()
    with tempfile.TemporaryDirectory() as directory:
        root = pathlib.Path(directory)
        cert, key = root / "cert.pem", root / "key.pem"
        subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                        "-keyout", str(key), "-out", str(cert), "-days", "1",
                        "-subj", "/CN=localhost", "-addext", "subjectAltName=DNS:localhost"],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        server = http.server.HTTPServer(("127.0.0.1", 0), http.server.SimpleHTTPRequestHandler)
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(cert, key)
        server.socket = context.wrap_socket(server.socket, server_side=True)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            output = root / "must-not-render.png"
            result = subprocess.run([str(binary), "--url", f"https://localhost:{server.server_port}/",
                                     "--output", str(output)], capture_output=True, text=True, timeout=30)
            assert result.returncode != 0, "Untrusted certificate was accepted"
            assert not output.exists(), "Untrusted page was rendered"
            print("PASS: self-signed HTTPS certificate rejected; no page rendered")
            print(result.stderr.strip())
        finally:
            server.shutdown()


if __name__ == "__main__":
    main()
