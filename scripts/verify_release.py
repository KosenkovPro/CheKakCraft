"""Verify every public release package without executing it or keeping a local copy."""
import argparse
import concurrent.futures
import hashlib
import json
import re
import urllib.request


def download(url):
    request = urllib.request.Request(url, headers={"User-Agent": "CheKakCraft-release-verification"})
    return urllib.request.urlopen(request, timeout=120)


def check_asset(pair):
    asset, expected = pair
    digest = hashlib.sha256()
    size = 0
    with download(asset["browser_download_url"]) as response:
        while chunk := response.read(1024 * 1024):
            digest.update(chunk)
            size += len(chunk)
    if size != asset["size"] or digest.hexdigest() != expected:
        raise ValueError(f"Incorrect size or checksum for {asset['name']}")
    if asset.get("digest") and asset["digest"] != "sha256:" + expected:
        raise ValueError(f"GitHub digest does not match for {asset['name']}")
    print(asset["name"], size, digest.hexdigest(), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag", nargs="?", default="v1.0.0")
    tag = parser.parse_args().tag
    if not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        parser.error("Expected a stable version tag")
    base = "https://api.github.com/repos/KosenkovPro/CheKakCraft/releases/tags/"
    with download(base + tag) as response:
        release = json.load(response)
    if release["draft"] or release["prerelease"] or release["tag_name"] != tag:
        raise ValueError("This is not a public stable release")
    assets = {asset["name"]: asset for asset in release["assets"]}
    print(release["html_url"], flush=True)
    with download(assets.pop("SHA256SUMS")["browser_download_url"]) as response:
        sums = {}
        for line in response.read().decode().splitlines():
            sha, filename = line.split(maxsplit=1)
            if filename in sums or not re.fullmatch(r"[a-f0-9]{64}", sha):
                raise ValueError("Invalid checksum manifest")
            sums[filename] = sha
    if sums.keys() != assets.keys():
        raise ValueError("Incomplete manifest")
    for suffix in ["-setup.exe", ".msi", ".deb", ".AppImage", ".pkg.tar.zst", "x64.dmg", "aarch64.dmg"]:
        if sum(name.endswith(suffix) for name in assets) != 1:
            raise ValueError("Missing or duplicate package " + suffix)
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        list(pool.map(check_asset, [(asset, sums[name]) for name, asset in assets.items()]))


if __name__ == "__main__":
    main()
