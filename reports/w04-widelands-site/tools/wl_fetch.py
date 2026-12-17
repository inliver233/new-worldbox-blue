#!/usr/bin/env python3
"""Fetch a Widelands website page through the local proxy, solving the Anubis
proof-of-work challenge (v1.29, 'fast' sha256 hex-nibble difficulty) when the
site answers with a bot check. Saves raw HTML to the given output path.

Usage: python -I wl_fetch.py <url> <outfile> [--cookie <cookiefile>]
"""
import hashlib
import http.cookiejar
import json
import re
import sys
import time
import urllib.parse
import urllib.request

UA = "Mozilla/5.0"
PROXY = "http://127.0.0.1:7892"
COOKIE_FILE = "cookies.txt"


def build_opener(cookie_file):
    cj = http.cookiejar.MozillaCookieJar(cookie_file)
    try:
        cj.load(ignore_discard=True, ignore_expires=True)
    except Exception:
        pass
    return urllib.request.build_opener(
        urllib.request.ProxyHandler({"http": PROXY, "https": PROXY}),
        urllib.request.HTTPCookieProcessor(cj),
    ), cj


def get(opener, url, timeout=60):
    import urllib.error
    req = urllib.request.Request(url, headers={"User-Agent": UA, "Accept": "text/html,*/*"})
    try:
        with opener.open(req, timeout=timeout) as r:
            return r.geturl(), r.read(), dict(r.headers)
    except urllib.error.HTTPError as e:
        if e.code in (301, 302, 303, 307, 308):
            loc = e.headers.get("Location", "")
            if not loc:
                # site quirk: 301 without Location header but with full body
                return url, e.read(), dict(e.headers)
            print("manual redirect:", e.code, loc[:160], file=sys.stderr)
            nxt = urllib.parse.urljoin(url, loc)
            return get(opener, nxt, timeout)
        raise


def parse_challenge(html):
    m = re.search(r'<script id="anubis_challenge" type="application/json">(.*?)</script>', html, re.S)
    if not m:
        return None
    return json.loads(m.group(1))


def solve(challenge):
    ch = challenge["challenge"]
    data = ch["randomData"]
    difficulty = (challenge.get("rules") or ch).get("difficulty", 2)
    nonce = 0
    full = difficulty // 2
    odd = difficulty % 2 == 1
    while True:
        h = hashlib.sha256((data + str(nonce)).encode()).hexdigest()
        b = bytes.fromhex(h)
        ok = all(b[i] == 0 for i in range(full))
        if ok and odd and (b[full] >> 4) != 0:
            ok = False
        if ok:
            return ch["id"], h, nonce, ch["method"], difficulty
        nonce += 1


def main():
    url = sys.argv[1]
    out = sys.argv[2]
    cookie_file = sys.argv[4] if len(sys.argv) > 4 and sys.argv[3] == "--cookie" else COOKIE_FILE
    opener, cj = build_opener(cookie_file)
    final, body, headers = get(opener, url)
    text = body.decode("utf-8", "replace")
    ch = parse_challenge(text)
    if ch is not None:
        t0 = time.time()
        cid, h, nonce, method, difficulty = solve(ch)
        elapsed = int((time.time() - t0) * 1000) + 5
        u = urllib.parse.urlsplit(final)
        redir = u.path or "/"
        if u.query:
            redir += "?" + u.query
        q = urllib.parse.urlencode(
            {"id": cid, "response": h, "nonce": str(nonce), "redir": redir, "elapsedTime": str(elapsed)}
        )
        pass_url = "https://%s/.within.website/x/cmd/anubis/api/pass-challenge?%s" % (u.netloc, q)
        try:
            _, _, ph = get(opener, pass_url)
        except Exception as e:  # 302 may be followed to the page
            print("pass-challenge followed/exception:", e, file=sys.stderr)
        final, body, headers = get(opener, url)
        text = body.decode("utf-8", "replace")
        if parse_challenge(text) is not None:
            print("ERROR: still challenged after solve", file=sys.stderr)
            sys.exit(2)
    with open(out, "wb") as f:
        f.write(body)
    try:
        cj.save(ignore_discard=True, ignore_expires=True)
    except Exception:
        pass
    print("saved", len(body), "bytes ->", out, "final:", final)


if __name__ == "__main__":
    main()
