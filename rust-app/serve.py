"""Local static server for the Rust WASM app, with no-cache headers
to prevent stale fetches when iterating.
Usage: python serve.py [port]
"""
import sys
import os
from http.server import HTTPServer, SimpleHTTPRequestHandler


class NoCacheHandler(SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-store, must-revalidate")
        self.send_header("Pragma", "no-cache")
        self.send_header("Expires", "0")
        # WASM needs cross-origin isolation only for SharedArrayBuffer; not needed here
        super().end_headers()

    def log_message(self, fmt, *args):
        sys.stderr.write("%s - - %s\n" % (self.address_string(), fmt % args))


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 1420
    # serve from the dist/ folder
    os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), "dist"))
    httpd = HTTPServer(("127.0.0.1", port), NoCacheHandler)
    print(f"Serving dist/ at http://127.0.0.1:{port}/", flush=True)
    httpd.serve_forever()


if __name__ == "__main__":
    main()
