"""One temporary loopback-only endpoint for testing the private setup download."""
import hashlib
from http.server import HTTPServer, BaseHTTPRequestHandler
from pathlib import Path
import socket
import time

# Replaced at build time. The URL and file are never taken from the browser.
DIGEST = "PREVIEW_SHA256"
PORT = 52743
FILE = "Account-Switch-Setup.exe"
ROUTE = "/" + DIGEST + "/" + FILE

def serve():
    payload = Path(__file__).with_name(FILE).read_bytes()
    if hashlib.sha256(payload).hexdigest() != DIGEST:
        raise SystemExit("This setup file does not match the private build.")
    class Preview(HTTPServer):
        allow_reuse_address = False
        sent = False
        def server_bind(self):
            if hasattr(socket, "SO_EXCLUSIVEADDRUSE"):
                self.socket.setsockopt(socket.SOL_SOCKET, socket.SO_EXCLUSIVEADDRUSE, 1)
            super().server_bind()
    class Download(BaseHTTPRequestHandler):
        timeout = 3
        def log_message(self, *args):
            pass
        def do_GET(self):
            if self.headers.get("Host") != f"127.0.0.1:{PORT}" or self.path != ROUTE:
                self.send_error(404)
                return
            self.send_response(200)
            self.send_header("Content-Type", "application/octet-stream")
            self.send_header("Content-Disposition", 'attachment; filename="' + FILE + '"')
            self.send_header("X-Content-Type-Options", "nosniff")
            self.send_header("Cache-Control", "no-store")
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)
            self.server.sent = True
    with Preview(("127.0.0.1", PORT), Download) as server:
        print("Ready for Connect Codex. One local download, expires in three minutes.", flush=True)
        server.timeout = 1
        end = time.monotonic() + 180
        while not server.sent and time.monotonic() < end:
            server.handle_request()
        if not server.sent:
            raise SystemExit("Expired without a download. Run this preview again to retry.")
        print("Served the setup file. Compare its SHA-256 with the included checksums.")

if __name__ == "__main__":
    serve()
