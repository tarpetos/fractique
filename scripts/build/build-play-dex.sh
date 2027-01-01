#!/usr/bin/env bash
# Compiles crates/fractique-app/android/play/Billing.java with the Google Play Billing Library into one classes.dex, which
# build-android.sh puts into the App Bundle: scripts/build/build-play-dex.sh OUTPUT. Needs ANDROID_HOME with platform 36,
# JDK 17 and Python. The libraries come from Google's Maven and Maven Central, once, into target/play.
set -euo pipefail
output="$1"
root="$(cd -- "$(dirname -- "$0")" && git rev-parse --show-toplevel)"
play="$root/crates/fractique-app/android/play"
jar="$ANDROID_HOME/platforms/android-36/android.jar"
java="${JAVA_HOME:+$JAVA_HOME/bin/}"
libs="$root/target/play"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
mkdir -p "$libs" "$out"/{ids,classes,dex}

rules=() jars=() r8=""
while read -r sum repo path; do
    [[ -z "$sum" || "$sum" == \#* ]] && continue
    case "$repo" in
        google) url="https://dl.google.com/dl/android/maven2/$path" ;;
        central) url="https://repo1.maven.org/maven2/$path" ;;
        *) echo "$path: no such repository: $repo" >&2 && exit 1 ;;
    esac
    file="$libs/${path##*/}"
    if [ ! -f "$file" ]; then
        curl -fsSL --retry 3 -o "$file.part" "$url"
        mv "$file.part" "$file"
    fi
    echo "$sum  $file" | sha256sum -c --quiet - >&2
    name="$(basename "${file%.*}")"
    case "$file" in
        */r8-*) r8="$file" ;;
        *.jar) jars+=("$file") ;;
        *.aar)
            mkdir "$out/$name"
            unzip -q "$file" -d "$out/$name"
            [ ! -f "$out/$name/classes.jar" ] || jars+=("$out/$name/classes.jar")
            [ ! -s "$out/$name/proguard.txt" ] || rules+=(--pg-conf "$out/$name/proguard.txt")
            ;;
    esac
done <"$play/libraries.txt"

# The libraries tag views with ids that Gradle would number: any numbers of a package that is not the app's (0x7f) do.
# The texts and the icon of a notification the app never causes stand on resources every Android has.
python3 -I - "$out" <<'PY'
import pathlib
import re
import sys

out, number = pathlib.Path(sys.argv[1]), 0x7E010000
stands = {"string": "android.R.string.dialog_alert_title", "drawable": "android.R.drawable.stat_sys_warning"}
for manifest in sorted(out.glob("*/AndroidManifest.xml")):
    table = manifest.with_name("R.txt")
    rows = [x.split()[1:3] for x in table.read_text().splitlines() if x.startswith("int ")] if table.exists() else []
    package = re.search(r'package="([^"]+)"', manifest.read_text())[1]
    kinds = {}
    for kind, name in rows:
        if kind == "id":
            number += 1
            kinds.setdefault(kind, []).append((name, number))
        elif kind in stands and package.startswith("com.google.android.gms."):
            kinds.setdefault(kind, []).append((name, stands[kind]))
    if not kinds:
        continue
    folder = out / "ids" / package
    folder.mkdir(parents=True)
    classes = " ".join(
        f"public static final class {kind} {{ "
        + " ".join(f"public static final int {name} = {value};" for name, value in rows)
        + " }"
        for kind, rows in kinds.items()
    )
    (folder / "R.java").write_text(f"package {package}; public final class R {{ {classes} }}\n")
PY

classpath="$(IFS=:; echo "$jar:${jars[*]}")"
"${java}javac" -nowarn -Xlint:-options --release 8 -proc:none -cp "$classpath" -d "$out/classes" \
    "$play/Billing.java" $(find "$out/ids" -name R.java | sort)
(cd "$out/classes" && find . -name '*.class' | sort | zip -q -X "$out/ours.jar" -@)
"${java}java" -cp "$r8" com.android.tools.r8.R8 --release --min-api 26 --lib "$jar" --output "$out/dex" \
    --pg-conf "$play/keep.pro" "${rules[@]}" "$out/ours.jar" "${jars[@]}" >"$out/log" 2>&1 ||
    { cat "$out/log" >&2 && exit 1; }
[ ! -e "$out/dex/classes2.dex" ]
version="$(sed -n 's/.*billingclient\/billing\/\([^/]*\)\/.*/\1/p' "$play/libraries.txt")"
grep -q "billingclient.version\" android:value=\"$version\"" "$play/components.xml" ||
    { echo "components.xml names another version than $version" >&2 && exit 1; }
cp "$out/dex/classes.dex" "$output"
