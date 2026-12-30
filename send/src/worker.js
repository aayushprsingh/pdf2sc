// The receiving side of "Send a drawing": a Cloudflare Worker with a private R2 bucket. It takes a form, then each file,
// then the page's confirmation, without which nothing counts, and deletes by code. Nothing in it lists or gives out a file. Original code; Cloudflare's public documentation of
// Workers, R2 and Turnstile. The limits: limits.js. What we promise: docs/send.md.

import { fits, keysOf, kindOf, newCode, readCode, readForm, Refused, ROLES } from "./check.js";
import { DAY_MS, KEEP_DAYS, MAX_FILE, MAX_FORM, MAX_REFUSED, REFUSED_MS } from "./limits.js";

export { Counter } from "./counter.js";

const VERIFY = "https://challenges.cloudflare.com/turnstile/v0/siteverify";
const HEADERS = { "cache-control": "no-store", "x-content-type-options": "nosniff" };
const answer = (status, body) => Response.json(body, { status, headers: HEADERS });
const PIECE = 256 * 1024;
const counter = (env) => env.COUNTER.get(env.COUNTER.idFromName("all"));
const isOpen = (env) => env.OPEN === "yes" && Boolean(env.SITEKEY && env.TURNSTILE_SECRET);
const mustBeOpen = (env) => {
  if (!isOpen(env)) throw new Refused(503, "Sending is not open.");
};
const day = (ms) => new Date(ms).toISOString().slice(0, 10);

async function readJson(request) {
  const parts = [];
  let length = 0;
  for await (const part of request.body ?? []) {
    length += part.length;
    if (length > MAX_FORM) throw new Refused(413, "The form is too long.");
    parts.push(part);
  }
  try {
    return JSON.parse(await new Blob(parts).text());
  } catch {
    throw new Refused(400, "This is not the form.");
  }
}

// The address of the sender is not passed on here: `remoteip` is optional.
async function noRobot(token, request, env) {
  let result;
  try {
    const body = JSON.stringify({ secret: env.TURNSTILE_SECRET, response: token });
    result = await (await fetch(VERIFY, { method: "POST", headers: { "content-type": "application/json" }, body })).json();
  } catch {
    throw new Refused(503, "The check against robots does not answer. Please try again later.");
  }
  if (result?.success !== true || result.action !== "send" || result.hostname !== new URL(request.url).hostname) {
    throw new Refused(403, "The check against robots did not pass. Please try again.");
  }
}

const NO_ROOM = {
  sender: "You have sent as much as one sender can in a day. Please come back tomorrow.",
  large: "There is little room at the moment, so a drawing and its STEP file can have 25 MB together. Try it without the STEP file.",
  day: "So many drawings came today that no more fit. Please come back tomorrow.",
  full: "There is no room for more drawings at the moment.",
};

async function takeForm(request, env, ip) {
  mustBeOpen(env);
  const { token, choice, note, contact, sizes } = readForm(await readJson(request));
  await noRobot(token, request, env);
  const [code, now] = [newCode(), Date.now()];
  const room = await counter(env).reserve(code, ip, sizes, now);
  if (room !== "ok") throw new Refused(429, NO_ROOM[room]);
  const files = Object.fromEntries(ROLES.filter((r) => sizes[r]).map((r) => [r, sizes[r]]));
  const record = { format: 1, code, choice, sent: day(now), delete_by: day(now + KEEP_DAYS * DAY_MS), files };
  try {
    await env.SENT.put(`sent/${code}/record.json`, JSON.stringify(record));
    if (note || contact) await env.SENT.put(`sent/${code}/person.json`, JSON.stringify({ note, contact }));
  } catch (e) {
    await drop(code, env, ip);
    throw e;
  }
  return answer(201, { code });
}

// Deletes a sending that did not come in whole or right.
async function drop(code, env, ip) {
  await counter(env).forget(code, ip, Date.now());
  await env.SENT.delete(keysOf(code));
  await counter(env).remove([code]);
}

const NOT_BEGUN = {
  unknown: [404, "This sending is not known."],
  twice: [409, "This file came already."],
  size: [400, "The file has another size than the form said."],
  large: [413, "A file is larger than 25 MB."],
};

// Reads what is still to come of a refused file and keeps nothing of it. The server closes the connection when the answer
// goes out before that, and then the sender sees now and then a broken connection in place of the answer. In large
// pieces, because the Free plan gives a request 10 ms of computing time. Who sends too slowly gets the answer at once
// when the time is over.
async function readRest(body) {
  if (!body) return;
  const reader = body.getReader({ mode: "byob" });
  let timer;
  const late = new Promise((done) => { timer = setTimeout(done, REFUSED_MS, "late"); });
  const read = async () => {
    let piece = new Uint8Array(PIECE);
    for (let length = 0; length < MAX_REFUSED; length += piece.length) {
      const { value, done } = await reader.readAtLeast(PIECE, new Uint8Array(piece.buffer));
      if (done) return;
      piece = value;
    }
  };
  try {
    const reading = read();
    reading.catch(() => {}); // what still waits when the reader is cancelled
    if ((await Promise.race([reading, late])) === "late") await reader.cancel();
  } finally {
    clearTimeout(timer);
  }
}

async function takeFile(request, env, ip, role) {
  mustBeOpen(env); // before the counter is asked
  if (!ROLES.includes(role)) throw new Refused(404, "Not found.");
  const code = readCode(request.headers.get("x-code"));
  const said = request.headers.get("content-length") ?? "";
  if (!code) throw new Refused(...NOT_BEGUN.unknown);
  if (!/^\d{1,12}$/.test(said)) throw new Refused(411, "The size of the file is missing.");
  const size = Number(said);
  const state = size > MAX_FILE ? "large" : await counter(env).begin(code, role, size);
  if (state !== "ok") {
    await readRest(request.body);
    throw new Refused(...NOT_BEGUN[state]);
  }
  const key = `sent/${code}/${role}`;
  let here = false;
  try {
    // Straight into the bucket, never whole in the memory. Then the first bytes are looked at.
    await env.SENT.put(key, request.body);
    const start = await env.SENT.get(key, { range: { offset: 0, length: Math.min(64, size) } });
    if (!start || !fits(role, kindOf(new Uint8Array(await start.arrayBuffer())))) {
      throw new Refused(415, role === "step" ? "The second file is not a STEP file." : "The drawing is not a PDF, PNG, JPG or TIFF.");
    }
    here = await counter(env).arrived(code, role);
  } finally {
    if (!here) await drop(code, env, ip);
  }
  if (!here) throw new Refused(410, "This sending was deleted.");
  return answer(200, { ok: true });
}

// The last word of the page: it has the code, and all files came. Only now the sending counts. It may ask twice, because
// the answer can be lost. When this stops after the mark, the counter does not know it and the night deletes all.
async function takeConfirmation(request, env, ip) {
  mustBeOpen(env);
  const code = readCode((await readJson(request))?.code);
  const state = code ? await counter(env).ready(code) : "unknown";
  if (state === "unknown") throw new Refused(...NOT_BEGUN.unknown);
  if (state === "files") throw new Refused(409, "Not all files have arrived.");
  await env.SENT.put(`sent/${code}/whole`, "yes");
  if (!(await counter(env).confirm(code))) {
    await drop(code, env, ip);
    throw new Refused(410, "This sending was deleted.");
  }
  return answer(200, { ok: true });
}

async function deleteByCode(request, env, ip) {
  const code = readCode((await readJson(request))?.code);
  if (!code) throw new Refused(400, "This is not a code. A code has 24 letters and digits.");
  const state = await counter(env).forget(code, ip, Date.now());
  if (state === "sender") throw new Refused(429, "Too many tries today. Please come back tomorrow.");
  if (state === "unknown") throw new Refused(404, "There is no drawing with this code. Look at the code again; or it is deleted already.");
  await env.SENT.delete(keysOf(code));
  await counter(env).removeUnlessComing(code);
  return answer(200, { ok: true });
}

async function route(request, env) {
  const { method } = request;
  const { pathname, origin } = new URL(request.url);
  const ip = request.headers.get("cf-connecting-ip") ?? "unknown";
  if (method === "GET" && pathname === "/api/open") return answer(200, isOpen(env) ? { open: true, sitekey: env.SITEKEY } : { open: false });
  if (method !== "POST" && method !== "PUT") throw new Refused(404, "Not found.");
  // Only our own page: another site cannot send in the name of its visitors.
  if (request.headers.get("origin") !== origin) throw new Refused(403, "Use the page to send a drawing.");
  if (method === "POST" && pathname === "/api/send") return takeForm(request, env, ip);
  if (method === "POST" && pathname === "/api/confirm") return takeConfirmation(request, env, ip);
  if (method === "POST" && pathname === "/api/delete") return deleteByCode(request, env, ip);
  if (method === "PUT" && pathname.startsWith("/api/file/")) return takeFile(request, env, ip, pathname.slice("/api/file/".length));
  throw new Refused(404, "Not found.");
}

export default {
  async fetch(request, env) {
    try {
      return await route(request, env);
    } catch (e) {
      if (e instanceof Refused) return answer(e.status, { error: e.message });
      return answer(500, { error: "Something went wrong on our side. Please try again later." });
    }
  },

  // Each night: what is old (KEEP_DAYS), what the page never confirmed, and what a delete left behind.
  async scheduled(event, env) {
    const codes = await counter(env).old(event.scheduledTime);
    if (!codes.length) return;
    await env.SENT.delete(codes.flatMap(keysOf));
    await counter(env).remove(codes);
  },
};
