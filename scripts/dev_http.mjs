// Loopback-only HTTP entry point for the development dashboard.
import http from "node:http";
import https from "node:https";
import { readFileSync } from "node:fs";
import { X509Certificate } from "node:crypto";

const certificate = new URL("../data/certificates/dashboard-local.pem", import.meta.url);
const port = 8080;
http.createServer((req, res) => {
  const host = req.headers.host;
  if (!["127.0.0.1:8080", "localhost:8080"].includes(host) ||
      (req.headers.origin && req.headers.origin !== `http://${host}`)) {
    res.writeHead(403).end();
    return;
  }
  const headers = { ...req.headers, host: "127.0.0.1:8443" };
  if (headers.origin) headers.origin = "https://127.0.0.1:8443";
  let ca;
  try {
    ca = new X509Certificate(readFileSync(certificate)).toString();
  } catch {
    res.writeHead(503).end("Development server is starting");
    return;
  }
  const upstream = https.request({
    hostname: "127.0.0.1", port: 8443, method: req.method, path: req.url, headers, ca,
  }, reply => {
    res.writeHead(reply.statusCode, reply.headers);
    reply.pipe(res);
  });
  upstream.on("error", () => {
    if (!res.headersSent) res.writeHead(502);
    res.end();
  });
  res.on("close", () => upstream.destroy());
  req.pipe(upstream);
}).listen(port, "127.0.0.1");
