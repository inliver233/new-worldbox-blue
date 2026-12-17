import http.cookiejar, urllib.request, urllib.error, urllib.parse, sys
PROXY="http://127.0.0.1:7892"
cj=http.cookiejar.MozillaCookieJar(sys.argv[1])
try: cj.load(ignore_discard=True, ignore_expires=True)
except Exception as e: print("load", e)
op=urllib.request.build_opener(urllib.request.ProxyHandler({"http":PROXY,"https":PROXY}), urllib.request.HTTPCookieProcessor(cj), urllib.request.HTTPRedirectHandler())
class NoRedir(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        print("REDIRECT", code, newurl[:200]); return None
op2=urllib.request.build_opener(urllib.request.ProxyHandler({"http":PROXY,"https":PROXY}), urllib.request.HTTPCookieProcessor(cj), NoRedir())
req=urllib.request.Request(sys.argv[2], headers={"User-Agent":"Mozilla/5.0"})
try:
    r=op2.open(req, timeout=40); print(r.status, r.geturl(), len(r.read()))
except urllib.error.HTTPError as e:
    print("HTTPError", e.code, e.headers.get("Location"))
    b=e.read(); print(len(b), b[:200])
