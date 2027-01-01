#!/bin/sh
# Builds the Android APK and, with the release key, the App Bundle for Google Play: scripts/build/build-android.sh.
# Needs ANDROID_HOME with platform 36 and build-tools 36, ANDROID_NDK_ROOT, JDK 17, zip, unzip and `cargo install cargo-apk`.
# CARGO_APK_RELEASE_KEYSTORE and CARGO_APK_RELEASE_KEYSTORE_PASSWORD sign both. ANDROID_TARGET builds an APK for that
# target alone (x86_64-linux-android for an emulator).
set -eu
root="$(CDPATH= cd -- "$(dirname -- "$0")" && git rev-parse --show-toplevel)"
cd "$root"
app="$root/crates/fractique-app"
apk="$root/target/release/apk"
tools="$ANDROID_HOME/build-tools/36.0.0"
platform="$ANDROID_HOME/platforms/android-36/android.jar"
version="$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -n1)"
: "${CARGO_APK_RELEASE_KEYSTORE:?}" "${CARGO_APK_RELEASE_KEYSTORE_PASSWORD:?}"

rm -rf "$apk"
(cd "$app" && cargo apk build --release --lib ${ANDROID_TARGET:+--target "$ANDROID_TARGET"})

readelf="$(ls "$ANDROID_NDK_ROOT"/toolchains/llvm/prebuilt/*/bin/llvm-readelf | head -n1)"
for lib in "$apk"/lib/*/*.so; do
    if "$readelf" -lW "$lib" | awk '$1 == "LOAD" && $NF != "0x4000" { bad = 1 } END { exit !bad }'; then
        echo "$lib is not linked for 16 KB pages" >&2
        exit 1
    fi
done

# From target 36 on Android gives the app no Back key unless the new way of going back is declined, which cargo-apk
# cannot write into the manifest: the APK is put together again with it.
mkdir "$apk/manifest"
sed 's#<application #<application android:enableOnBackInvokedCallback="false" #' "$apk/AndroidManifest.xml" \
    >"$apk/manifest/AndroidManifest.xml"
grep -q enableOnBackInvokedCallback "$apk/manifest/AndroidManifest.xml"
(
    cd "$apk"
    "$tools/aapt" package -f -F unaligned.apk -M manifest/AndroidManifest.xml -I "$platform" -S "$app/android/res"
    find lib -name '*.so' | sort | xargs "$tools/aapt" add unaligned.apk >/dev/null
    "$tools/zipalign" -f -p 4 unaligned.apk fractique-app.apk
    "$tools/apksigner" sign --ks "$CARGO_APK_RELEASE_KEYSTORE" \
        --ks-pass env:CARGO_APK_RELEASE_KEYSTORE_PASSWORD fractique-app.apk
)
mkdir -p dist
cp "$apk/fractique-app.apk" "dist/Fractique_${version}_android.apk"
echo "dist/Fractique_${version}_android.apk"
[ -z "${ANDROID_TARGET:-}" ] || exit 0

bundletool="$root/target/android-tools/bundletool-1.18.3.jar"
if [ ! -f "$bundletool" ]; then
    mkdir -p "$(dirname "$bundletool")"
    curl -fsSL -o "$bundletool.part" \
        https://github.com/google/bundletool/releases/download/1.18.3/bundletool-all-1.18.3.jar
    mv "$bundletool.part" "$bundletool"
fi
echo "a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29  $bundletool" | sha256sum -c - >&2

out="$root/target/release/aab"
aab="$root/dist/Fractique_${version}_play.aab"
rm -rf "$out" "$aab"
mkdir -p "$out/base/manifest"
"$tools/aapt2" compile --dir "$app/android/res" -o "$out/res.zip"
"$tools/aapt2" link --proto-format --auto-add-overlay -I "$platform" \
    --manifest "$apk/manifest/AndroidManifest.xml" -o "$out/linked.zip" "$out/res.zip"
(
    cd "$out/base"
    unzip -q "$out/linked.zip"
    mv AndroidManifest.xml manifest/
    cp -R "$apk/lib" lib
    zip -q -r -X "$out/base.zip" .
)
cat >"$out/config.json" <<'EOF'
{ "optimizations": { "uncompressNativeLibraries": { "enabled": true, "alignment": "PAGE_ALIGNMENT_16K" } } }
EOF
java="${JAVA_HOME:+$JAVA_HOME/bin/}"
"${java}java" -jar "$bundletool" build-bundle --modules="$out/base.zip" --config="$out/config.json" --output="$aab"
alias="$("${java}keytool" -list -v -keystore "$CARGO_APK_RELEASE_KEYSTORE" \
    -storepass:env CARGO_APK_RELEASE_KEYSTORE_PASSWORD | sed -n 's/^Alias name: //p' | head -n1)"
"${java}jarsigner" -keystore "$CARGO_APK_RELEASE_KEYSTORE" -storepass:env CARGO_APK_RELEASE_KEYSTORE_PASSWORD \
    "$aab" "$alias" >&2
"${java}java" -jar "$bundletool" validate --bundle="$aab" >/dev/null
echo "dist/Fractique_${version}_play.aab"
