const BRIDGE_BASE = "http://127.0.0.1:45821";
const MENU_ID = "ldm-download-link";
const recentUrls = new Map();

const DEFAULT_CONFIG = {
  enabled: true,
  autoStart: true,
  minSizeMB: 1,
  language: "en",
};

async function getConfig() {
  const stored = await chrome.storage.local.get(Object.keys(DEFAULT_CONFIG));
  return { ...DEFAULT_CONFIG, ...stored };
}

async function flashBadge(text, bgColor) {
  try {
    await chrome.action.setBadgeBackgroundColor({ color: bgColor });
    await chrome.action.setBadgeText({ text });
    setTimeout(async () => {
      try {
        await chrome.action.setBadgeText({ text: "" });
      } catch {}
    }, 3000);
  } catch {}
}

const PAIR_POLL_MS = 1000;
const PAIR_TIMEOUT_MS = 125000;
let pairingInFlight = null;

function toHex(bytes) {
  return Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
}

function randomNonce() {
  const a = new Uint8Array(16);
  crypto.getRandomValues(a);
  return toHex(a);
}

async function hmacHex(key, message) {
  const enc = new TextEncoder();
  const cryptoKey = await crypto.subtle.importKey(
    "raw",
    enc.encode(key),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"],
  );
  const sig = await crypto.subtle.sign("HMAC", cryptoKey, enc.encode(message));
  return toHex(new Uint8Array(sig));
}

function sameString(a, b) {
  if (typeof a !== "string" || typeof b !== "string" || a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
}

async function getPairToken() {
  const { pairToken } = await chrome.storage.local.get("pairToken");
  return typeof pairToken === "string" && pairToken.length >= 32 ? pairToken : null;
}

async function fetchJson(path, { method = "GET", body, token, timeoutMs = 3000 } = {}) {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  try {
    const headers = {};
    if (body !== undefined) headers["Content-Type"] = "application/json";
    if (token) headers["X-LDM-Token"] = token;
    const resp = await fetch(`${BRIDGE_BASE}${path}`, {
      method,
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
      signal: controller.signal,
    });
    let data = null;
    try {
      data = await resp.json();
    } catch {}
    return { status: resp.status, data };
  } catch {
    return { status: 0, data: null };
  } finally {
    clearTimeout(timer);
  }
}

// Asks LDM to prove it knows our pairing token before we send it any cookies. A program
// that took the port while LDM is closed cannot answer, so it never sees the cookies.
// Result: { ok } reachable, { paired } proof checked, { outdated } app has no pairing.
async function checkBridge(timeoutMs = 350) {
  const nonce = randomNonce();
  const { status, data } = await fetchJson(`/health?nonce=${nonce}`, { timeoutMs });
  if (status !== 200 || !data?.ok || data.app !== "LDM") return { ok: false };
  if (!data.pairing) return { ok: true, health: data, paired: false, outdated: true };
  const token = await getPairToken();
  if (!token) return { ok: true, health: data, paired: false };
  const expected = await hmacHex(token, `ldm-health:${nonce}`);
  return { ok: true, health: data, paired: sameString(data.proof, expected), token };
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Pairing: LDM shows an Allow/Deny prompt and we poll until the user answers.
async function runPairing() {
  if (pairingInFlight) return pairingInFlight;
  pairingInFlight = (async () => {
    const start = await fetchJson("/pair", { method: "POST", body: {} });
    if (start.status !== 200 || !start.data?.request_id) {
      return { ok: false, error: start.status === 0 ? "offline" : start.data?.error || "failed" };
    }
    const requestId = start.data.request_id;
    const deadline = Date.now() + PAIR_TIMEOUT_MS;
    while (Date.now() < deadline) {
      await sleep(PAIR_POLL_MS);
      // An extension API call each round keeps the service worker alive while the user decides.
      await chrome.storage.local.get("pairToken");
      const st = await fetchJson("/pair/status", { method: "POST", body: { request_id: requestId } });
      const state = st.data?.status;
      if (state === "approved" && typeof st.data.token === "string") {
        await chrome.storage.local.set({ pairToken: st.data.token });
        await flashBadge("OK", "#C8F542");
        return { ok: true };
      }
      if (state === "denied" || state === "expired") return { ok: false, error: state };
    }
    return { ok: false, error: "timeout" };
  })();
  try {
    return await pairingInFlight;
  } finally {
    pairingInFlight = null;
  }
}

async function getCookieHeader(url) {
  try {
    const cookies = await chrome.cookies.getAll({ url });
    if (!cookies || cookies.length === 0) return null;
    return cookies.map((c) => `${c.name}=${c.value}`).join("; ");
  } catch {
    return null;
  }
}

function extractBaseName(pathStr) {
  if (!pathStr) return null;
  const parts = pathStr.split(/[\\/]/);
  const last = parts[parts.length - 1];
  return last && last.trim() ? last.trim() : null;
}

async function sendToLdm({ url, fileName, referer, autoStart, token }) {
  if (!token) return { ok: false, unpaired: true };
  const cookie = await getCookieHeader(url);
  const payload = {
    url,
    file_name: fileName || null,
    referer: referer || null,
    cookie: cookie || null,
    user_agent: navigator.userAgent || null,
    auto_start: Boolean(autoStart),
  };

  const { status, data } = await fetchJson("/enqueue", { method: "POST", body: payload, token, timeoutMs: 4000 });
  if (status === 401) return { ok: false, unpaired: true };
  if (status !== 200) return { ok: false, status, error: data?.error };
  return data || { ok: false };
}

// Verifies LDM, then sends. Never sends cookies to a bridge that failed the proof.
async function verifiedSend(args, healthTimeoutMs) {
  const bridge = await checkBridge(healthTimeoutMs);
  if (!bridge.ok) return { ok: false, offline: true };
  if (!bridge.paired) return { ok: false, unpaired: true, outdated: Boolean(bridge.outdated) };
  return sendToLdm({ ...args, token: bridge.token });
}

async function setupContextMenu() {
  try {
    await chrome.contextMenus.removeAll();
    chrome.contextMenus.create({
      id: MENU_ID,
      title: "Download with LDM",
      contexts: ["link", "image", "video", "audio"],
    });
  } catch {}
}

chrome.runtime.onInstalled.addListener(async () => {
  const current = await chrome.storage.local.get(Object.keys(DEFAULT_CONFIG));
  await chrome.storage.local.set({ ...DEFAULT_CONFIG, ...current });
  await setupContextMenu();
});

chrome.runtime.onStartup.addListener(async () => {
  await setupContextMenu();
});

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  if (info.menuItemId !== MENU_ID) return;
  const targetUrl = info.linkUrl || info.srcUrl;
  if (!targetUrl || (!targetUrl.startsWith("http://") && !targetUrl.startsWith("https://"))) {
    return;
  }

  const cfg = await getConfig();
  const res = await verifiedSend(
    {
      url: targetUrl,
      fileName: null,
      referer: info.pageUrl || tab?.url || null,
      autoStart: cfg.autoStart,
    },
    500,
  );

  if (res?.ok) {
    await flashBadge("LDM", "#C8F542");
  } else if (res?.offline) {
    await flashBadge("OFF", "#FF6A3D");
  } else if (res?.unpaired) {
    await flashBadge("PAIR", "#FF6A3D");
  } else {
    await flashBadge("ERR", "#FF6A3D");
  }
});

chrome.downloads.onCreated.addListener(async (item) => {
  if (item.state && item.state !== "in_progress") {
    return;
  }
  if (item.startTime) {
    const startedMs = Date.parse(item.startTime);
    if (Number.isFinite(startedMs) && Date.now() - startedMs > 30000) {
      return;
    }
  }

  const url = item.finalUrl || item.url;
  if (!url || (!url.startsWith("http://") && !url.startsWith("https://"))) {
    return;
  }
  if (item.byExtensionId === chrome.runtime.id) {
    return;
  }

  const now = Date.now();
  const prevTs = recentUrls.get(url);
  if (prevTs && now - prevTs < 5000) {
    return;
  }
  recentUrls.set(url, now);
  if (recentUrls.size > 50) {
    for (const [k, ts] of recentUrls) {
      if (now - ts > 15000) recentUrls.delete(k);
    }
  }

  const cfg = await getConfig();
  if (!cfg.enabled) {
    return;
  }

  const minBytes = (Number(cfg.minSizeMB) || 0) * 1024 * 1024;
  if (minBytes > 0 && item.totalBytes > 0 && item.totalBytes < minBytes) {
    return;
  }

  try {
    await chrome.downloads.pause(item.id);
  } catch {}

  const res = await verifiedSend(
    {
      url,
      fileName: extractBaseName(item.filename),
      referer: item.referrer || null,
      autoStart: cfg.autoStart,
    },
    350,
  );

  if (res?.ok) {
    try {
      await chrome.downloads.cancel(item.id);
      await chrome.downloads.erase({ id: item.id });
    } catch {}
    await flashBadge("LDM", "#C8F542");
  } else {
    try {
      await chrome.downloads.resume(item.id);
    } catch {}
    if (res?.unpaired) await flashBadge("PAIR", "#FF6A3D");
  }
});

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  (async () => {
    if (msg?.type === "check-health") {
      const bridge = await checkBridge(600);
      sendResponse({
        ok: bridge.ok,
        health: bridge.health || null,
        paired: Boolean(bridge.paired),
        outdated: Boolean(bridge.outdated),
      });
      return;
    }
    if (msg?.type === "pair") {
      sendResponse(await runPairing());
      return;
    }
    if (msg?.type === "manual-enqueue" && msg.url) {
      const cfg = await getConfig();
      const res = await verifiedSend(
        {
          url: msg.url,
          fileName: null,
          referer: null,
          autoStart: cfg.autoStart,
        },
        600,
      );
      if (res?.ok) await flashBadge("LDM", "#C8F542");
      sendResponse(res);
      return;
    }
    sendResponse({ ok: false });
  })();
  return true;
});
