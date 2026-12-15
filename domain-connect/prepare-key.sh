#!/bin/sh
# Run on the VPS as root. Only the public DNS values go to stdout.
set -eu
umask 077
dir=/etc/crayon-mail/domain-connect
key=$dir/dc1.der
install -d -m 0700 "$dir"
tmp=$(mktemp -d "$dir/.prepare.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
if [ ! -e "$key" ]; then
    openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out "$tmp/key.pem"
    openssl pkcs8 -topk8 -nocrypt -in "$tmp/key.pem" -outform DER -out "$tmp/key.der"
    chown 10001:10001 "$tmp/key.der"
    chmod 0400 "$tmp/key.der"
    # Publish atomically. Repeated or concurrent runs must keep the same key.
    ln "$tmp/key.der" "$key" || test -f "$key"
fi
openssl pkey -inform DER -in "$key" -pubout -outform DER -out "$tmp/public.der"
openssl base64 -A -in "$tmp/public.der" -out "$tmp/public.txt"
fold -w 200 "$tmp/public.txt" | awk '{print "p=" NR ",a=RS256,d=" $0}'
