"""Check official language packs without any network access or dependencies."""
import json
import re
from pathlib import Path

ui = Path(__file__).resolve().parents[1] / "ui"
root = ui / "locales"
groups = ("interface", "catalog", "messages")


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate key: {key}")
        result[key] = value
    return result


def read(path):
    try:
        data = json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique)
        for key, value in data.items():
            if not isinstance(value, str) or not value.strip() or re.search(r"[<>\x00-\x08\x0b-\x1f]|\$t\(", value):
                raise ValueError(f"invalid text: {key}")
        return data
    except ValueError as error:
        raise ValueError(f"{path}: {error}") from error


def check_keys(actual, expected, label):
    if actual != expected:
        raise ValueError(f"{label}: missing {expected-actual}, extra {actual-expected}")


codes = read(root / "languages.json")
check_keys({p.name for p in root.iterdir() if p.is_dir()}, set(codes), "languages")
source = {g: read(root / "en" / f"{g}.json") for g in groups}
keys = set().union(*source.values())
if len(keys) != sum(map(len, source.values())):
    raise ValueError("keys shared across components")
protected = re.compile(r"Apache-2\.0|AGPL-3\.0|GPL-2\.0|GPL-3\.0|LGPL-2\.1|LGPL|MIT|unRAR|Extension Pack|WSL|Classic|Pro\b|OpenSSL|Ollama|FFmpeg|KDE|GitHub|Codeberg|Thunderbird|SHA-256|CheKakCraft|MCP|APT|Sources")
for code in codes:
    if not re.fullmatch(r"[a-z]{2,3}(-[A-Za-z0-9]+)*", code):
        raise ValueError(code)
    for group, original in source.items():
        path = root / code / f"{group}.json"
        data = read(path)
        check_keys(set(data), set(original), path)
        for key, text in data.items():
            if code != "ru" and re.search(r"[ыэъё]" if code == "uk" else r"[а-яё]", text, re.I):
                raise ValueError(f"{path}: unexpected Russian text in {key}")
            if re.search(r"(?:Comment|GenericName|Name)$|&quot;|<unk>", text):
                raise ValueError(f"{path}: translation artifact in {key}")
            for term in protected.findall(original[key]):
                if term not in text:
                    raise ValueError(f"{path}: {key} lost {term}")
            pattern = r"\{\{[^{}]+\}\}"
            if sorted(re.findall(pattern, text)) != sorted(re.findall(pattern, original[key])):
                raise ValueError(f"{path}: placeholders in {key}")

bindings = read(root / "bindings.json")
catalog = json.loads((ui / "catalog.json").read_text(encoding="utf-8"))
prefixes = read(root / "prefixes.json")
# All native Russian literals must have an official translation or a format prefix.
for path in (ui.parent / "src").glob("*.rs"):
    text = path.read_text(encoding="utf-8").split("#[cfg(test)]\nmod tests")[0]
    for literal in re.findall(r'"([^"\n]*)"', text):
        if not re.search("[а-яё]", literal, re.I):
            continue
        if literal in ("е", "Проводник") or literal in bindings.values():
            continue
        if not any(literal.startswith(prefix+"{") for prefix in prefixes.values()):
            raise ValueError(f"{path}: unbound native message {literal}")
required = set(bindings) | set(prefixes) | {"app_" + a["id"] for a in catalog["apps"]}
for path in ui.glob("*.js"):
    required.update(re.findall(r"""\btr\(['"]([^'"]+)['"]\)""", path.read_text(encoding="utf-8")))
required.update(re.findall(r'data-i18n="([^"]+)"', (ui / "index.html").read_text(encoding="utf-8")))
if required - keys:
    raise ValueError(f"undefined keys: {required-keys}")
print(f"OK: {len(codes)} languages, {len(keys)} keys each, {len(catalog['apps'])} apps")
