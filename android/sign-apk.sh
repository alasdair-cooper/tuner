#!/bin/sh
set -eu

: "${ANDROID_KEYSTORE:?Set the keystore path}"
: "${ANDROID_KEY_ALIAS:?Set the signing key alias}"
: "${ANDROID_KEYSTORE_PASSWORD:?Set the keystore password}"
: "${ANDROID_KEY_PASSWORD:?Set the signing key password}"

tools="$ANDROID_HOME/build-tools/36.0.0"
unsigned=android/app/build/outputs/apk/release/app-release-unsigned.apk
output="${1:?Supply the signed APK output path}"

"$tools/zipalign" -c -P 16 4 "$unsigned"
"$tools/apksigner" sign --ks "$ANDROID_KEYSTORE" --ks-key-alias "$ANDROID_KEY_ALIAS" \
    --ks-pass env:ANDROID_KEYSTORE_PASSWORD --key-pass env:ANDROID_KEY_PASSWORD \
    --v4-signing-enabled false --out "$output" "$unsigned"
"$tools/apksigner" verify --verbose "$output"

"$tools/aapt" dump badging "$output" | python3 -c '
import json, re, sys
with open("android/version.json") as source:
    version = json.load(source)
package = re.search(r"^package: name=\x27([^\x27]+)\x27 versionCode=\x27(\d+)\x27 versionName=\x27([^\x27]+)\x27",
                    sys.stdin.read(), re.MULTILINE)
if not package or package.groups() != ("alasdaircooper.tuner", str(version["versionCode"]), version["versionName"]):
    sys.exit("Signed APK package or version does not match the expected metadata.")
print(f"Verified signed APK: {package[1]} {package[3]} ({package[2]})")
'
