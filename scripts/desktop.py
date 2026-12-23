"""Package and exercise the actual distributable VST3 and CLAP modules."""
from pathlib import Path
import hashlib
import json
import os
import plistlib
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
MAC = sys.platform == "darwin"
ARCHS = ("aarch64-apple-darwin", "x86_64-apple-darwin") if MAC else ("x86_64-pc-windows-msvc",)
PLATFORM = "macos-universal" if MAC else "windows-x86_64"
ARCHIVE = ROOT / "dist" / f"sevenpitch-lab440-{PLATFORM}.zip"
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
NAME = "Lab 440"
KINDS = ("vst3", "clap")


def run(*args, **kwargs):
    print("+", *args, flush=True)
    subprocess.run(args, check=True, **kwargs)


def module(folder, kind):
    bundle = folder / f"{NAME}.{kind}"
    if MAC:
        return bundle / "Contents" / "MacOS" / NAME
    if kind == "vst3":
        return bundle / "Contents" / "x86_64-win" / bundle.name
    return bundle


def editor_path(arch):
    suffix = "" if MAC else ".exe"
    if os.environ.get("LAB440_HELPERS"):
        return Path(os.environ["LAB440_HELPERS"]) / ("editor-" + arch) / ("lab440-editor" + suffix)
    return TARGET / arch / "editor" / ("lab440-editor" + suffix)


def mac_bundle(folder, kind, version):
    binary = module(folder, kind)
    binary.parent.mkdir(parents=True)
    bundle = binary.parents[2]
    sources = [TARGET / arch / "release" / f"liblab440_{kind}.dylib" for arch in ARCHS]
    run("lipo", "-create", *sources, "-output", binary)
    binary.chmod(0o755)
    helper = binary.with_name("Lab440Editor")
    run("lipo", "-create", *(editor_path(arch) for arch in ARCHS), "-output", helper)
    helper.chmod(0o755)
    run("codesign", "--force", "--sign", "-", "--timestamp=none", helper)
    info = dict(
        CFBundleDevelopmentRegion="en",
        CFBundleExecutable=NAME,
        CFBundleIdentifier=f"dev.sevenpitch.lab440.{kind}",
        CFBundleInfoDictionaryVersion="6.0",
        CFBundleName=NAME,
        CFBundlePackageType="BNDL",
        CFBundleShortVersionString=version,
        CFBundleVersion=version,
        LSMinimumSystemVersion=os.environ["MACOSX_DEPLOYMENT_TARGET"],
    )
    (bundle / "Contents" / "Info.plist").write_bytes(plistlib.dumps(info))
    run("codesign", "--force", "--sign", "-", "--timestamp=none", bundle)


def verify_bridge(helper):
    # Send a v2 patch through the exact inherited IPC endpoint used by the editor.
    state = struct.pack("<4sHH140f", b"L440", 2, 0, *([0.25] * 140))
    frame = struct.pack("<BII", 1, 1100, 600) + state
    command = [helper, "--check-bridge"]
    if sys.platform == "win32":
        response = subprocess.check_output(command, input=frame, timeout=15)
    else:
        parent, child = socket.socketpair(socket.AF_UNIX, socket.SOCK_DGRAM)
        with parent, child:
            parent.settimeout(10)
            parent.send(frame)
            subprocess.run(command, stdin=child, check=True, timeout=15)
            response = parent.recv(8192)
    expected = state + state[:8] + struct.pack("<f", 0.75) + state[12:]
    if response != expected:
        raise RuntimeError("Editor control round trip changed other parameters")
    print("Editor control round trip OK", flush=True)


def verify():
    checksum = ARCHIVE.with_suffix(".zip.sha256")
    if checksum.read_text().strip() != digest():
        raise RuntimeError("Archive checksum mismatch")
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        if MAC:
            run("ditto", "-x", "-k", ARCHIVE, folder)
        else:
            with zipfile.ZipFile(ARCHIVE) as archive:
                archive.extractall(folder)
        for kind in KINDS:
            binary = module(folder, kind)
            if not binary.is_file():
                raise FileNotFoundError(binary)
            if MAC:
                run("lipo", binary, "-verify_arch", "arm64", "x86_64")
                run("plutil", "-lint", binary.parents[1] / "Info.plist")
                run("codesign", "--verify", "--strict", "--all-architectures", binary.parents[2])
            helper = binary.with_name("Lab440Editor" if MAC else "Lab440Editor.exe")
            if MAC:
                run("lipo", helper, "-verify_arch", "arm64", "x86_64")
                run("codesign", "--verify", "--strict", "--all-architectures", helper)
            run(helper, "--check-bank")
            verify_bridge(helper)
            env = dict(os.environ, LAB440_TEST_GUI="1", **{"LAB440_" + kind.upper(): str(binary)})
            run("cargo", "test", "--locked", "--release", "-p", "lab440-" + kind,
                "--test", "host", "--", "--include-ignored", "--nocapture", env=env)


def digest():
    return hashlib.sha256(ARCHIVE.read_bytes()).hexdigest() + "  " + ARCHIVE.name


def build():
    for arch in ARCHS:
        run("rustup", "target", "add", arch)
        if not os.environ.get("LAB440_HELPERS"):
            run("cargo", "build", "--locked", "--profile", "editor", "--target", arch, "-p", "lab440-editor")
        run("cargo", "build", "--release", "--locked", "--target", arch,
            "-p", "lab440-clap", "-p", "lab440-vst3")
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version=1", "--no-deps", "--locked"]))
    versions = {p["version"] for p in metadata["packages"] if p["name"] in
                ("lab440-clap", "lab440-vst3", "lab440-engine")}
    version, = versions
    ARCHIVE.parent.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        for kind in KINDS:
            if MAC:
                mac_bundle(folder, kind, version)
            else:
                path = module(folder, kind)
                path.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(TARGET / ARCHS[0] / "release" / f"lab440_{kind}.dll", path)
                shutil.copyfile(editor_path(ARCHS[0]), path.with_name("Lab440Editor.exe"))
        shutil.copyfile(ROOT / "assets/fonts/OFL.txt", folder / "Inter-OFL.txt")
        for file in ("LICENSE", "README.md", "INSTALL.md"):
            shutil.copyfile(ROOT / file, folder / file)
        shutil.copyfile(ROOT / "patches/gpui-pre-wgpu/LICENSE-APACHE", folder / "LICENSE-APACHE")
        (folder / "SOURCE.txt").write_text(
            "https://github.com/burdier/sevenpitch-lab440/tree/" +
            subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() + "\n"
            "Lab 440 GPL-3.0-only. Dependencies rtrb, vst3 and com-scrape-types under Apache-2.0.\n")
        with zipfile.ZipFile(ARCHIVE, "w", zipfile.ZIP_DEFLATED) as archive:
            for file in sorted(folder.rglob("*")):
                if file.is_file():
                    archive.write(file, file.relative_to(folder))
    ARCHIVE.with_suffix(".zip.sha256").write_text(digest() + "\n", encoding="ascii")
    print(digest())


if __name__ == "__main__":
    os.chdir(ROOT)
    if sys.platform not in ("darwin", "win32"):
        raise SystemExit("Run on macOS or Windows. Use scripts/lab440-linux.sh on Linux.")
    if sys.argv[1:] == ["build"]:
        build()
    elif sys.argv[1:] != ["verify"]:
        raise SystemExit("Expected build or verify")
    verify()
