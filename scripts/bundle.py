import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import struct
import subprocess
import sys
import tempfile
import zipfile

if sys.version_info < (3, 11):
    sys.exit("Use PYTHON to select Python 3.11 or later")
import tomllib


ARM = "aarch64-unknown-linux-gnu"
BROWSER = "wasm32-unknown-emscripten"
ENTRIES = {ARM: ("bin/red-tide", "lite"), BROWSER: ("index.html", "full")}
DESTINATION = Path(os.environ.get("DIST_DIR", "dist")).resolve()


def query(*command):
    return subprocess.check_output(command, text=True).strip()


def configuration(target):
    with open("gizlet.toml", "rb") as source:
        spec = tomllib.load(source)
    if (spec["id"], spec["kind"], spec["runtime"]) != ("io.gizlet.idy.red-tide", "app", 1):
        sys.exit("Expected a Red Tide Runtime 1 app in gizlet.toml")
    if not re.fullmatch(r"\d+\.\d+\.\d+(?:[-+][\w.+-]+)?", spec["version"], re.ASCII):
        sys.exit("Check the version in gizlet.toml")
    entries = [(item["entry"], item["tier"]) for item in spec["packages"] if item["target"] == target]
    if entries != [ENTRIES[target]]:
        sys.exit(f"Expected one {target} package with entry and tier {ENTRIES[target]}")
    return spec


def cargo_layout(target):
    features = ["--features=gizlet-os"] if target == ARM else []
    metadata = json.loads(query("cargo", "metadata", "--locked", "--format-version=1",
                                "--filter-platform", target, *features))
    graph = metadata["resolve"]
    edges = {node["id"]: node["deps"] for node in graph["nodes"]}
    required = set()

    def follow(package):
        for edge in edges[package]:
            if edge["pkg"] not in required and any(link["kind"] is None for link in edge["dep_kinds"]):
                required.add(edge["pkg"])
                follow(edge["pkg"])

    follow(graph["root"])
    crates = {item["name"]: Path(item["manifest_path"]).parent
              for item in metadata["packages"] if item["id"] in required}
    return Path(metadata["target_directory"]) / target / "release", crates


def copy(source, destination):
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)


def project_files(directory):
    root = Path(directory)
    if root.is_symlink() or not root.is_dir():
        sys.exit(f"Expected a project directory at {directory}")
    for item in sorted(root.rglob("*")):
        if any(component.startswith(".") for component in item.parts):
            continue
        if item.is_symlink() or re.search(r"[\x00-\x1f\\]", item.as_posix()):
            sys.exit(f"Cannot distribute {item}")
        if item.is_file():
            with item.open("rb") as source:
                if source.read(42).startswith(b"version https://git-lfs.github.com/spec/"):
                    sys.exit(f"Fetch Git LFS content for {item} before packaging")
            yield item


def credits(folder, crates):
    copy("LICENSE", folder / "LICENSE")
    copy("ASSETS.md", folder / "ASSETS.md")
    for notice in project_files("licenses"):
        copy(notice, folder / notice)
    for name, root in crates.items():
        if name == "raylib-sys":
            copy(root / "raylib/LICENSE", folder / "licenses/raylib.txt")
        else:
            notice = "LICENSE" if name == "gizlet-device-input" else "LICENSE-MIT"
            copy(root / notice, folder / "licenses" / f"{name}.txt")


def compile_game(target, **environment):
    command = ["cargo", "build", "--locked", "--release", "--target", target, "--bin", "red-tide"]
    if target == ARM:
        command.append("--features=gizlet-os")
    flags = os.environ.get("CARGO_ENCODED_RUSTFLAGS")
    if flags is None:
        flags = "\x1f".join(os.environ.get("RUSTFLAGS", "").split())
    locations = [(Path.home(), "/home/build"), (Path.cwd(), "/red-tide")]
    if target == BROWSER:
        locations.append((environment["RED_TIDE_EMSCRIPTEN"], "/emscripten"))
    for location, replacement in locations:
        flags += ("\x1f" if flags else "") + f"--remap-path-prefix={location}={replacement}"
    subprocess.run(command, check=True, env={**os.environ, "CARGO_ENCODED_RUSTFLAGS": flags, **environment})


def check_arm64(binary):
    contents = binary.read_bytes()
    if (not contents.startswith(b"\x7fELF\x02\x01") or struct.unpack_from("<H", contents, 18)[0] != 183
            or b"\0libraylib.so.600\0" not in contents):
        sys.exit(f"Expected ARM64 ELF using Runtime 1 raylib 6.0 (.so.600) at {binary}")


def device_build(folder, release):
    if not os.getenv("GIZLET_RAYLIB_LIB"):
        sys.exit("Set GIZLET_RAYLIB_LIB to the directory containing Runtime 1 libraylib.so")
    runtime = Path(os.environ["GIZLET_RAYLIB_LIB"]).resolve()
    check_arm64(runtime / "libraylib.so")
    match = re.search(r'lib_dir\s*=\s*"([^"]+)"', query("zig", "env"))
    if not match:
        sys.exit("Cannot resolve libc headers from zig env. Use Zig 0.17.1")
    zig = Path(match[1])
    copy(zig / "libunwind/LICENSE.TXT", folder / "licenses/llvm.txt")
    include = zig / "libc/include"
    arguments = []
    for subdir in ["aarch64-linux-gnu", "generic-glibc", "any-linux-any"]:
        arguments.extend(["-isystem", str(include / subdir)])
    compiler = str(Path("scripts/arm64-cc").resolve())
    compile_game(ARM, GIZLET_RAYLIB_LIB=str(runtime),
                 CC_aarch64_unknown_linux_gnu=compiler, AR_aarch64_unknown_linux_gnu="zig ar",
                 CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=compiler,
                 BINDGEN_EXTRA_CLANG_ARGS_aarch64_unknown_linux_gnu=shlex.join(arguments))
    check_arm64(release / "red-tide")
    copy(release / "red-tide", folder / ENTRIES[ARM][0])


def browser_build(folder, release, input_sdk, assets):
    if not shutil.which("em-config") or not shutil.which("emcc"):
        sys.exit("Activate Emscripten 7.0.1 first with source /path/to/emsdk/emsdk_env.sh")
    tools = Path(query("em-config", "EMSCRIPTEN_ROOT"))
    headers = Path(query("em-config", "CACHE")) / "sysroot"
    compile_game(BROWSER, RED_TIDE_INPUT_SDK=str(input_sdk), EMCC_CFLAGS="-sUSE_GLFW=3",
                 RED_TIDE_EMSCRIPTEN=str(tools),
                 CMAKE_TOOLCHAIN_FILE_wasm32_unknown_emscripten=str(Path("scripts/web.cmake").resolve()),
                 BINDGEN_EXTRA_CLANG_ARGS_wasm32_unknown_emscripten=shlex.quote(f"--sysroot={headers}"))
    copy(tools / "LICENSE", folder / "licenses/emscripten.txt")
    copy(tools / "system/lib/libc/musl/COPYRIGHT", folder / "licenses/musl.txt")
    copy(tools / "system/lib/compiler-rt/LICENSE.TXT", folder / "licenses/llvm.txt")
    for name in ["index.html", "console.css", "player.js"]:
        copy(Path("web", name), folder / name)
    copy(release / "red-tide.js", folder / "game.js")
    copy(release / "red_tide.wasm", folder / "red_tide.wasm")
    subprocess.run([sys.executable, tools / "tools/file_packager.py", "game.data",
                    "--js-output=assets.js", "--export-es6", "--no-node", "--quiet",
                    "--preload", "assets@/assets"],
                   cwd=folder, check=True)
    for asset in assets:
        if asset.suffix.lower() not in {".txt", ".md"} and not asset.name.startswith("LICENSE"):
            (folder / asset).unlink()


def archive(folder, spec, target):
    entry, tier = ENTRIES[target]
    fields = ["id", "version", "kind", "name", "names", "description", "descriptions",
              "category", "color", "runtime", "platform", "background"]
    manifest = {field: spec[field] for field in fields if field in spec}
    manifest.update(schema=3, target=target, entry=entry, tier=tier)
    icon = Path(spec["icon"])
    if icon.is_absolute() or icon.is_symlink() or not icon.resolve().is_relative_to(Path.cwd()):
        sys.exit("The icon must be a project file")
    manifest["icon"] = "icon" + icon.suffix.lower()
    copy(icon, folder / manifest["icon"])
    package = folder.parent / f"{spec['id']}-{spec['version']}-{target}-{tier}.gzl"
    listing = json.dumps(manifest, ensure_ascii=False, indent=2, sort_keys=True) + "\n"
    files = {item.relative_to(folder).as_posix(): item for item in folder.rglob("*") if item.is_file()}
    files["manifest.json"] = None
    checksums = []
    with zipfile.ZipFile(package, "w") as output:
        def write(relative, data):
            record = zipfile.ZipInfo(relative)
            record.create_system = 3
            record.external_attr = (0o100755 if relative == ENTRIES[ARM][0] else 0o100644) << 16
            output.writestr(record, data, zipfile.ZIP_DEFLATED)

        for relative, item in sorted(files.items()):
            data = item.read_bytes() if item else listing.encode()
            write(relative, data)
            checksums.append(f"{hashlib.sha256(data).hexdigest()}  {relative}\n")
        write("CHECKSUMS", "".join(checksums).encode())
    print(package.replace(DESTINATION / package.name), flush=True)


def install_preview(folder):
    previous = DESTINATION / "web"
    if previous.is_symlink() or (previous.exists() and not previous.is_dir()):
        sys.exit(f"Invalid output directory {previous}")
    if previous.exists():
        if any(previous.iterdir()) and not (previous / "red_tide.wasm").is_file():
            sys.exit(f"Refusing to overwrite unrelated files in {previous}")
        previous.rename(folder.parent / "old")
    folder.rename(previous)
    print(previous / "index.html", flush=True)


def main():
    parser = argparse.ArgumentParser(prog="./scripts/dev.sh")
    modes = parser.add_subparsers(dest="mode", required=True)
    modes.add_parser("package").add_argument("targets", nargs="*")
    modes.add_parser("web")
    modes.add_parser("test-web").add_argument("--serve", action="store_true")
    options = parser.parse_args()
    if options.mode == "test-web":
        if not (DESTINATION / "web/index.html").is_file():
            sys.exit("Run ./scripts/dev.sh web first")
        crates = cargo_layout(BROWSER)[1]
        command = ["node", "web/check.mjs", str(DESTINATION / "web"), str(crates["gizlet-device-input"] / "web/src")]
        if options.serve:
            command.append("--serve")
        os.execvp("node", command)
    targets = [BROWSER] if options.mode == "web" else options.targets or [ARM]
    if set(targets).difference(ENTRIES):
        parser.error(f"Choose {ARM} or {BROWSER}")
    assets = list(project_files("assets"))
    for required in ["assets/fonts/Tide.ttf", "assets/intro.png", "assets/audio/title.ogg"]:
        if Path(required) not in assets:
            sys.exit(f"Missing runtime asset {required}")
    DESTINATION.mkdir(parents=True, exist_ok=True)
    for target in dict.fromkeys(targets):
        spec = configuration(target)
        release, crates = cargo_layout(target)
        with tempfile.TemporaryDirectory(dir=DESTINATION, prefix=".red-tide-") as stage:
            folder = Path(stage, "app")
            credits(folder, crates)
            for asset in assets:
                copy(asset, folder / asset)
            if target == BROWSER:
                browser_build(folder, release, crates["gizlet-device-input"] / "web/src", assets)
            else:
                device_build(folder, release)
            if options.mode == "package":
                archive(folder, spec, target)
            if target == BROWSER:
                install_preview(folder)


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as failure:
        sys.exit(failure.returncode)
    except (OSError, ValueError, KeyError, struct.error) as failure:
        sys.exit(f"Red Tide packaging failed: {failure}")
