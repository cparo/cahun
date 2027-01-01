#!/usr/bin/env python3
"""Downloads US patents as PDFs and saves the exact text of their claims.

Usage: python3 -I fetch_claims.py <output folder> <patent>...

Each <patent> is a grant number such as US8326046B2, downloaded from the USPTO, or <number>=<url>
with the "Download PDF" address from the patent's Google Patents page, for a file the USPTO cuts off.
Writes <number>.pdf, <number>.txt (the text of the last 15 pages) and claims/<number>.txt. Downloads
go one at a time. A patent whose claims file already exists is skipped.

Needs macOS with Swift, for text recognition. Standard library only; Python 3.9+. See
docs/architecture/patents.md "Patent claims". Run with `--self-test` to check its behaviour.
"""

import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request
from urllib.parse import urlsplit

USPTO = "https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/"
HOSTS = {"image-ppubs.uspto.gov", "patentimages.storage.googleapis.com"}
PAUSE = 3
TRIES = 2
# The USPTO ends every download after about 60 seconds, finished or not.
LONGEST = 90
LARGEST = 100 * 1024 * 1024


class Refused(Exception):
    """The site asks for no more requests."""


def parse(argument):
    """Returns (digits, url) for one argument; raises ValueError if it is not usable."""
    name, _, url = argument.partition("=")
    match = re.fullmatch(r"(?:US)?([0-9][0-9,]{5,10})(?:B[12])?", name)
    if not match:
        raise ValueError(f"{name}: not a US grant number")
    digits = match.group(1).replace(",", "")
    url = url or USPTO + digits
    parts = urlsplit(url)
    if parts.scheme != "https" or parts.hostname not in HOSTS:
        raise ValueError(f"{name}: only USPTO or Google patent image addresses are downloaded")
    return digits, url


def complete(data):
    return data.startswith(b"%PDF") and b"%%EOF" in data[-1024:]


def download(url):
    """Returns the file's bytes, or None if it was cut off; raises Refused or OSError."""
    started = time.monotonic()
    data = bytearray()
    try:
        with urllib.request.urlopen(url, timeout=30) as response:
            if urlsplit(response.geturl()).hostname not in HOSTS:
                raise OSError("redirected to another site")
            while chunk := response.read1(65536):
                data += chunk
                if len(data) > LARGEST or time.monotonic() - started > LONGEST:
                    return None
    except urllib.error.HTTPError as error:
        if error.code in (429, 503):
            raise Refused(f"HTTP {error.code}, Retry-After: {error.headers.get('Retry-After')}")
        raise
    return bytes(data) if complete(data) else None


def claims_in(text):
    """Returns the text from the start of the claims, or None if no start was found."""
    lead = list(re.finditer(r"^.*(claimed is|claimed:|\b(?:we|I) claim\b).*$", text, re.MULTILINE | re.IGNORECASE))
    # Without that lead-in, the last line that opens a claim 1.
    start = lead or list(re.finditer(r"^ *1\. ?(?:A|An|One|In)\b.*$", text, re.MULTILINE))
    if not start:
        return None
    found = text[start[-1].start():]
    return found if re.search(r"^ *1\. ?[A-Z]", found, re.MULTILINE) else None


def fetch(folder, digits, url, reader):
    """Saves one patent's claims and returns a line that says how it went."""
    target = os.path.join(folder, "claims", digits + ".txt")
    if os.path.exists(target):
        return "already there"
    pdf = os.path.join(folder, digits + ".pdf")
    for attempt in range(TRIES):
        if attempt:
            time.sleep(PAUSE)
        try:
            data = download(url)
        except urllib.error.HTTPError as error:
            return f"FAILED: HTTP {error.code}"
        except OSError as error:
            data, reason = None, str(error)
        else:
            reason = "cut off"
        if data:
            break
    else:
        return f"FAILED: {reason}; try <number>=<url> with the Download PDF address on its Google Patents page"
    with open(pdf, "wb") as file:
        file.write(data)
    result = subprocess.run([reader, pdf], capture_output=True, text=True)
    if result.returncode:
        return f"FAILED: {result.stderr.strip()[-200:]}"
    with open(os.path.join(folder, digits + ".txt"), "w", encoding="utf-8") as file:
        file.write(result.stdout)
    claims = claims_in(result.stdout)
    if claims is None:
        return f"FAILED: no start of the claims found; look in {digits}.txt"
    with open(target, "w", encoding="utf-8") as file:
        file.write(claims)
    return f"ok, {len(claims.split())} words"


def self_test():
    failures = []

    def expect(name, got, wanted):
        if got != wanted:
            failures.append(f"FAIL {name}: got {got!r}, expected {wanted!r}")

    def error(argument):
        try:
            parse(argument)
        except ValueError:
            return True
        return False

    google = "https://patentimages.storage.googleapis.com/a/b/US8953882.pdf"
    expect("grant", parse("US8326046B2"), ("8326046", USPTO + "8326046"))
    expect("commas", parse("10,417,747"), ("10417747", USPTO + "10417747"))
    expect("address", parse("US8953882B2=" + google), ("8953882", google))
    for bad in ("EP4241438B1", "US20210329256A1", "../x", "8326046=http://image-ppubs.uspto.gov/x",
                "8326046=https://example.com/x.pdf", "8326046=file:///etc/passwd"):
        expect(bad, error(bad), True)
    expect("complete", complete(b"%PDF-1.2 x %%EOF\n"), True)
    expect("cut off", complete(b"%PDF-1.2 x"), False)
    expect("error page", complete(b"<html>%%EOF"), False)
    expect("lead-in", claims_in("we claimed is\nx\nWhat is claimed is:\n1. A method\n2. The"),
           "What is claimed is:\n1. A method\n2. The")
    expect("no lead-in", claims_in("text\n1. A method\nof x"), "1. A method\nof x")
    expect("no claims", claims_in("What is claimed is:\nnothing"), None)
    print("\n".join(failures) or "all checks passed")
    return 1 if failures else 0


def main(arguments):
    if arguments == ["--self-test"]:
        return self_test()
    if len(arguments) < 2:
        print(__doc__, file=sys.stderr)
        return 2
    folder = arguments[0]
    try:
        patents = [parse(argument) for argument in arguments[1:]]
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    os.makedirs(os.path.join(folder, "claims"), exist_ok=True)
    reader = os.path.join(folder, "pdf_text")
    source = os.path.join(os.path.dirname(os.path.abspath(__file__)), "pdf_text.swift")
    try:
        subprocess.run(["swiftc", "-O", source, "-o", reader], check=True)
    except (OSError, subprocess.CalledProcessError) as error:
        print(f"cannot build the text reader, which needs macOS with Swift: {error}", file=sys.stderr)
        return 1
    failed = 0
    for index, (digits, url) in enumerate(patents):
        if index:
            time.sleep(PAUSE)
        try:
            outcome = fetch(folder, digits, url, reader)
        except Refused as error:
            left = ", ".join(number for number, _ in patents[index:])
            print(f"STOPPED: {urlsplit(url).hostname} refuses requests ({error}). Not read: {left}")
            return 1
        failed += outcome.startswith("FAILED")
        print(f"{digits}: {outcome}", flush=True)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
