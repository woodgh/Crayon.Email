"""Ephemeral D1/R2 HTTP fixture for the Rust mailbox pilot round-trip test."""
import json
import sqlite3
from http.server import BaseHTTPRequestHandler, HTTPServer

db = sqlite3.connect(":memory:")
db.row_factory = sqlite3.Row
objects = {}


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def reply(self, body, code=200):
        data = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.send_response(code)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.path.endswith("/domains/managed"):
            self.reply({"success": True, "result": {"enabled": self.path.startswith("/public/")}})
        elif self.path.endswith("/domains/custom"):
            self.reply({"success": True, "result": {"domains": []}})
        elif self.path.startswith("/corrupt/"):
            self.reply(b"damaged")
        elif self.path in objects:
            self.reply(objects[self.path])
        else:
            self.reply({}, 404)

    def do_PUT(self):
        objects[self.path] = self.rfile.read(int(self.headers["Content-Length"]))
        self.reply({})

    def do_POST(self):
        query = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        try:
            with db:
                db.execute("BEGIN")
                results = [{"success": True, "results": [dict(r) for r in db.execute(q["sql"], q["params"])]}
                           for q in query.get("batch", [query])]
            self.reply({"success": True, "result": results})
        except sqlite3.Error:
            self.reply({"success": False, "result": []}, 400)


with HTTPServer(("127.0.0.1", 0), Handler) as server:
    print(server.server_port, flush=True)
    server.serve_forever()
