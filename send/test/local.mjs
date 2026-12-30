// The Worker on this machine, for the tests: Miniflare is Cloudflare's own local simulator, no account and no request to
// the network. The check against robots is answered here: the token "good" passes. Original code.

import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { convertV4MiniflareOptions, Miniflare } from "miniflare";

const src = (name) => fileURLToPath(new URL(`../src/${name}`, import.meta.url));
export const SITE = "http://localhost";
// For the S3 address of the simulator, which checks signatures (fetch.test.mjs). Made up.
export const S3 = { accessKeyId: "made-up-id", secretAccessKey: "made-up-secret" };

// `limits`: other numbers for some of limits.js, so that a test need not wait.
function limitsWith(changes) {
  let text = readFileSync(src("limits.js"), "utf8");
  for (const [name, value] of Object.entries(changes)) {
    const line = new RegExp(`(export const ${name} = )[^;]+;`);
    if (!line.test(text)) throw new Error(`no limit ${name}`);
    text = text.replace(line, `$1${value};`);
  }
  return text;
}

export async function local({ limits = {}, page, open = "yes", host = "localhost" } = {}) {
  const verified = [];
  const mf = new Miniflare(convertV4MiniflareOptions({
    rootPath: src(""),
    modules: ["worker.js", "counter.js", "check.js", "limits.js"].map((name) => ({ type: "ESModule", path: src(name), ...(name === "limits.js" && { contents: limitsWith(limits) }) })),
    compatibilityDate: "2026-12-15",
    cf: false,
    host: "127.0.0.1",
    bindings: { OPEN: open, SITEKEY: "a-site-key", TURNSTILE_SECRET: "a-secret" },
    r2Buckets: { SENT: { id: "pdf2sc-sent", s3Credentials: S3 } },
    durableObjects: { COUNTER: { className: "Counter", useSQLite: true } },
    ...(page && { assets: { directory: page, run_worker_first: ["/api/*"], routerConfig: { has_user_worker: true, static_routing: { user_worker: ["/api/*"] } } } }),
    outboundService: async (request) => {
      if (request.url !== "https://challenges.cloudflare.com/turnstile/v0/siteverify") throw new Error(`a request to ${request.url}`);
      const body = await request.json();
      verified.push(body);
      const about = { good: ["send", host], elsewhere: ["send", "example.com"], other: ["login", host] }[body.response];
      return Response.json(about ? { success: true, action: about[0], hostname: about[1] } : { success: false, "error-codes": ["invalid-input-response"] });
    },
  }));
  const url = await mf.ready;
  const bucket = await mf.getR2Bucket("SENT");

  const t = { mf, url, bucket, verified, close: () => mf.dispose() };
  t.keys = async () => (await bucket.list()).objects.map((o) => o.key).sort();
  t.call = async (method, path, body, headers = {}) => {
    const response = await mf.dispatchFetch(SITE + path, { method, body, headers: { origin: SITE, "cf-connecting-ip": "192.0.2.1", ...headers } });
    return { status: response.status, headers: response.headers, body: await response.json().catch(() => null) };
  };
  t.form = (more = {}, headers = {}) => t.call("POST", "/api/send", JSON.stringify({ choice: "private", mayShare: true, note: "", contact: "", token: "good", files: { drawing: PDF.length }, ...more }), headers);
  t.file = (code, role, bytes, headers = {}) => t.call("PUT", `/api/file/${role}`, bytes, { "x-code": code, ...headers });
  t.confirm = (code) => t.call("POST", "/api/confirm", JSON.stringify({ code }));
  t.remove = (code, headers = {}) => t.call("POST", "/api/delete", JSON.stringify({ code }), headers);
  t.night = async (ms = Date.now()) => (await mf.getWorker()).scheduled({ cron: "10 0 * * *", scheduledTime: new Date(ms) });
  // A whole sending with one drawing, confirmed; gives its code.
  t.send = async (more = {}, headers = {}, bytes = PDF) => {
    const { status, body } = await t.form({ files: { drawing: bytes.length }, ...more }, headers);
    if (status !== 201) throw new Error(`${status} ${body?.error}`);
    const put = await t.file(body.code, "drawing", bytes, headers);
    if (put.status !== 200) throw new Error(`${put.status} ${put.body?.error}`);
    const last = await t.confirm(body.code);
    if (last.status !== 200) throw new Error(`${last.status} ${last.body?.error}`);
    return body.code;
  };
  return t;
}

const bytes = (text) => new Uint8Array(Buffer.from(text, "latin1"));
export const PDF = bytes("%PDF-1.7\n%made up for a test\n%%EOF\n");
export const PNG = bytes("\x89PNG\r\n\x1a\n made up");
export const JPG = bytes("\xff\xd8\xff\xe0 made up");
export const TIFF = bytes("II*\x00 made up");
export const STEP = bytes("ISO-10303-21;\nHEADER;\nENDSEC;\nEND-ISO-10303-21;\n");
export const HTML = bytes("<!doctype html><script>alert(1)</script>");
