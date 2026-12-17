#!/usr/bin/env bash
# usage: check_one.sh <idx> <url> <outdir>
idx="$1"; url="$2"; outdir="$3"
tmp="$outdir/_raw/${idx}.body"
res=$(curl -sS -L -m 30 -A "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126 Safari/537.36" -o "$tmp" -w '%{http_code}\t%{size_download}\t%{content_type}\t%{url_effective}' "$url" 2>"/tmp/curl_err_$idx.txt")
rc=$?
if [ $rc -ne 0 ]; then
  err=$(tr '\n' ' ' < "/tmp/curl_err_$idx.txt" | cut -c1-160)
  printf '%s\t%s\t%s\t0\t0\t-\t-\tcurl_exit_%s: %s\n' "$idx" "$url" "" "$rc" "$err" >> "$outdir/_status.tsv"
else
  printf '%s\t%s\t%s\t%s\n' "$idx" "$url" "$res" >> "$outdir/_status.tsv"
fi
