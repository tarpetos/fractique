#!/usr/bin/env python3
import json
import pathlib
import re
import sys

LIMITS = {"name": 30, "subtitle": 30, "keywords": 100, "promotional_text": 170, "description": 4000}
PLAY_LIMITS = {"title": 30, "short_description": 80, "full_description": 4000}
LOCALES = [
    "en-US", "de-DE", "es-ES", "fr-FR", "hi", "id", "it", "ja", "ko",
    "pl", "pt-BR", "ru", "tr", "uk", "zh-Hans",
]


def words(text):
    return {w for w in re.split(r"[^\w’']+", text.lower()) if w}


def check(folder):
    errors = []
    for locale in LOCALES:
        path = folder / f"{locale}.json"
        if not path.exists():
            errors.append(f"{locale}: missing")
            continue
        fields = json.loads(path.read_text(encoding="utf-8"))
        if set(fields) != set(LIMITS):
            errors.append(f"{locale}: fields {sorted(fields)}")
            continue
        for key, limit in LIMITS.items():
            length = len(fields[key])
            if length == 0 or length > limit:
                errors.append(f"{locale}: {key} is {length} characters, the limit is {limit}")
        if not fields["name"].startswith("Fractique"):
            errors.append(f"{locale}: the name does not start with Fractique")
        keywords = fields["keywords"].split(",")
        if any(k != k.strip() or not k for k in keywords):
            errors.append(f"{locale}: a space around a comma or an empty keyword")
        if len(set(keywords)) != len(keywords):
            errors.append(f"{locale}: a keyword twice")
        shown = words(fields["name"]) | words(fields["subtitle"])
        repeated = sorted(k for k in keywords if k in shown)
        if repeated:
            errors.append(f"{locale}: keywords already in the name or subtitle: {', '.join(repeated)}")
    return errors


def check_play(folder):
    errors = []
    for locale in LOCALES:
        path = folder / f"{locale}.json"
        fields = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
        for key, limit in PLAY_LIMITS.items():
            length = len(fields.get(key, ""))
            if length == 0 or length > limit:
                errors.append(f"play {locale}: {key} is {length} characters, the limit is {limit}")
        if re.search(r"iPhone|iPad|App Store|Apple", " ".join(fields.values())):
            errors.append(f"play {locale}: names Apple")
    return errors


def main():
    folder = pathlib.Path(__file__).resolve().parents[2] / "store" / "listing"
    errors = check(folder) + check_play(folder.parent / "play")
    for error in errors:
        print(error)
    if errors:
        sys.exit(1)
    for locale in LOCALES:
        fields = json.loads((folder / f"{locale}.json").read_text(encoding="utf-8"))
        print(f"{locale:8} name {len(fields['name']):2}  subtitle {len(fields['subtitle']):2}  "
              f"keywords {len(fields['keywords']):3}  promo {len(fields['promotional_text']):3}  "
              f"description {len(fields['description']):4}")


if __name__ == "__main__":
    main()
