#!/usr/bin/env python3
"""Write the third-party license file of each component: every crate its
binary links on the platforms it ships for (`cargo tree -e normal`, procedural
macros left out: they run at build time and ship in no binary), with its
license and the license files its package ships. A crate that ships none gets
the standard text of the license it declares (for "A OR B", the first of MIT,
Apache-2.0, Zlib, BSD-3-Clause, BSL-1.0, AGPL-3.0 it offers). Crates whose
texts are identical share one copy. Run after a dependency change:
    python3 -I epublift-gui/tools/third_party.py            # all three
    python3 -I epublift-gui/tools/third_party.py gui cli    # some
Desktop: epublift-gui/assets/ (the About box); CLI: THIRD-PARTY-LICENSES.txt
in the repository root (in the release archives, .deb and .rpm); web:
epublift-web/static/ (served at /third-party-licenses.txt).
"""
import json, pathlib, subprocess, sys, hashlib, collections

HERE = pathlib.Path(__file__).resolve().parent.parent      # epublift-gui/
ROOT = HERE.parent                                         # the workspace
# component: (package, features, targets, output, title, note)
COMPONENTS = {
    "gui": ("epublift-gui", None,
            ["aarch64-apple-darwin", "x86_64-apple-darwin",
             "x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"],
            HERE / "assets" / "THIRD-PARTY-LICENSES.txt", "desktop", []),
    # The feature set release.yml ships.
    "cli": ("epublift", "epub34,metadata,pdf-ocr,markdown,validate",
            ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl",
             "x86_64-pc-windows-msvc", "aarch64-apple-darwin", "x86_64-apple-darwin"],
            ROOT / "THIRD-PARTY-LICENSES.txt", "command line", []),
    "web": ("epublift-web", None,
            ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"],
            ROOT / "epublift-web" / "static" / "THIRD-PARTY-LICENSES.txt", "web service",
            ["Validate and Repair run in your browser as WebAssembly builds of",
             "epubveri and epubsana (both AGPL-3.0-only, listed below); the crates",
             "those builds link are listed in their repositories,",
             "github.com/veripublica/epubveri and github.com/veripublica/epubsana.", ""]),
}
NAMES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "OFL", "UFL", "UNLICENSE")

def run(args):
    return subprocess.run(args, check=True, capture_output=True, text=True,
                          cwd=ROOT).stdout

def linked(package, features, targets):
    """(name, version) of every crate the package links on the targets."""
    out = set()
    feat = ["--features", features] if features else []
    for t in targets:
        for line in run(["cargo", "tree", "-p", package, "-e", "normal", *feat,
                         "--target", t, "--prefix", "none", "--format", "{p}",
                         "--locked"]).splitlines():
            if "proc-macro" in line or not line.strip():
                continue
            name, ver = line.split()[:2]
            out.add((name, ver.lstrip("v")))
    return out

MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""

ZLIB = """This software is provided 'as-is', without any express or implied
warranty. In no event will the authors be held liable for any damages arising
from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software in a
   product, an acknowledgment in the product documentation would be
   appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution."""

BSD3 = """Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.
3. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software
   without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE."""

BSL = """Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE."""

def apache_text():
    """The Apache-2.0 text, as another package in the registry ships it."""
    for f in sorted(pathlib.Path.home().glob(".cargo/registry/src/*/*/LICENSE-APACHE")):
        t = f.read_text(errors="replace")
        if "Apache License" in t and "Version 2.0" in t:
            return t.strip()
    sys.exit("no Apache-2.0 text found in the cargo registry")

def standard_text(pkg):
    """The declared license's standard text, for a package that ships none."""
    lic = (pkg.get("license") or "").replace("/", " OR ")
    offered = [x.strip(" ()") for x in lic.split(" OR ")]
    authors = ", ".join(pkg.get("authors") or []) or f"the {pkg['name']} authors"
    for want in ("MIT", "Apache-2.0", "Zlib", "BSD-3-Clause", "BSL-1.0", "AGPL-3.0-only"):
        if want in offered:
            if want == "MIT":
                return f"MIT License\n\nCopyright (c) {authors}\n\n{MIT}"
            if want == "Apache-2.0":
                return apache_text()
            if want == "Zlib":
                return f"zlib License\n\nCopyright (c) {authors}\n\n{ZLIB}"
            if want == "BSD-3-Clause":
                return f"BSD 3-Clause License\n\nCopyright (c) {authors}\n\n{BSD3}"
            if want == "BSL-1.0":
                return BSL
            return (ROOT / "LICENSE").read_text().strip()
    return None

def license_files(pkg):
    d = pathlib.Path(pkg["manifest_path"]).parent
    files = []
    for f in sorted(d.iterdir()):
        if f.is_file() and f.name.upper().startswith(NAMES):
            files.append(f)
    for sub in ("licenses", "LICENSES"):
        s = d / sub
        if s.is_dir():
            files += [f for f in sorted(s.iterdir())
                      if f.is_file() and f.name.upper().startswith(NAMES)]
    # Bundled fonts carry their licenses as text files beside them.
    if (d / "fonts").is_dir():
        files += [f for f in sorted((d / "fonts").iterdir())
                  if f.is_file() and f.suffix.lower() == ".txt"]
    if pkg.get("license_file"):
        f = d / pkg["license_file"]
        if f.is_file() and f not in files:
            files.append(f)
    return files

def write(md, package, features, targets, dest, title, note):
    by_nv = {(p["name"], p["version"]): p for p in md["packages"]}
    pkgs = {k: by_nv[k] for k in linked(package, features, targets) if k in by_nv}
    own = {"epublift-gui", "epublift-web", "epublift"}
    groups = collections.OrderedDict()   # text hash -> (text, [crates])
    missing = []
    rows = []
    for p in sorted(pkgs.values(), key=lambda p: (p["name"], p["version"])):
        if p["name"] in own:
            continue
        lic = p.get("license") or "(see its license files)"
        rows.append(f"{p['name']} {p['version']}  —  {lic}")
        files = license_files(p)
        texts = [(f.name, f.read_text(errors="replace").strip()) for f in files]
        # Only font or notice files: the crate's own license still needs its text.
        main_names = ("LICENSE", "LICENCE", "COPYING", "UNLICENSE")
        if texts and not any(f.name.upper().startswith(main_names) for f in files):
            std = standard_text(p)
            if std:
                texts.append(("standard text of its declared license", std))
        if not texts:
            std = standard_text(p)
            if std is None:
                missing.append(f"{p['name']} {p['version']} ({lic})")
                continue
            texts = [("standard text of its declared license", std)]
        for fname, text in texts:
            h = hashlib.sha256(text.encode()).hexdigest()
            groups.setdefault(h, [text, []])[1].append(f"{p['name']} {p['version']} ({fname})")
    out = [
        f"Third-party software in ePubLift ({title})",
        "=" * len(f"Third-party software in ePubLift ({title})"),
        "",
        "ePubLift is free software under the GNU Affero General Public License,",
        "version 3 or later. It is built with the components below, each under its",
        "own license. This file lists them, then gives each license text once, with",
        "the components it applies to.",
        "",
        *note,
        f"Components ({len(rows)}):",
        "",
        *rows,
        "",
    ]
    for text, crates in groups.values():
        out += ["-" * 76, "Applies to: " + ", ".join(crates), "-" * 76, "", text, ""]
    dest.write_text("\n".join(out) + "\n")
    print(f"{len(rows)} components, {len(groups)} distinct license texts, "
          f"{dest.stat().st_size // 1024} KB -> {dest.relative_to(ROOT)}")
    if missing:
        print(f"{len(missing)} without any license text:", file=sys.stderr)
        for m in missing:
            print("  " + m, file=sys.stderr)
        return False
    return True

def main():
    names = sys.argv[1:] or list(COMPONENTS)
    unknown = [n for n in names if n not in COMPONENTS]
    if unknown:
        sys.exit(f"unknown component {unknown[0]!r}: one of {', '.join(COMPONENTS)}")
    md = json.loads(run(["cargo", "metadata", "--format-version", "1", "--locked"]))
    ok = all([write(md, *COMPONENTS[n]) for n in names])
    sys.exit(0 if ok else 1)

main()
