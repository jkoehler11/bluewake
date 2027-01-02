#!/bin/bash
# Makes BlueWake's packages with this window in front: package.sh VERSION GAME OUT_DIR [linux|windows]
#   GAME   linux:   BlueWake's AppImage, as scripts/linux/make_appimage.sh makes it
#          windows: the folder of BlueWake's Windows build, or its .zip
#   makes  BlueWake-vVERSION-linux-x86_64.AppImage or BlueWake-vVERSION-windows-x64.zip, each with the whole game and recomplauncher.json inside
# The packages hold BlueWake's translated game code, as those they are made of do: the rules for releases in AGENTS.md are for these too.
# Runs in the container of the Dockerfile:  installer/build.sh ./package.sh 0.14.0 GAME out linux
set -euo pipefail
version=$1 kind=${4:-linux}
game=$(realpath "$2")
mkdir -p "$3"
out=$(realpath "$3")
cd "$(dirname "$0")"
work="$PWD/work/$kind"
rm -rf "$work"
mkdir -p "$work"
[ node_modules/.package-lock.json -nt package-lock.json ] || npm ci --no-fund --no-audit
# RecompLauncher's file: BlueWake's own, with the setup step (src-tauri/src/launch.rs).
python3 - ../recomplauncher.json "$work/recomplauncher.json" <<-'END'
	import json, sys
	d = json.load(open(sys.argv[1]))
	d["start"]["opens"] = "game"
	d["prepare"] = {
	    "program": d["start"]["program"],
	    "args": ["--prepare", "--game={input:game}", "--data={data}"],
	    "label": "The game's code from your disc",
	    "done": ["{data}/ready.txt"],
	}
	json.dump(d, open(sys.argv[2], "w"), indent=2, ensure_ascii=False)
END

if [ "$kind" = linux ]; then
	rm -rf src-tauri/target/release/bundle
	# The AppImage must not bring its own GStreamer and glib, nor what they work with: WebKit takes the computer's, and the two have to fit.
	export LINUXDEPLOY_EXCLUDED_LIBRARIES="libgstreamer-1.0.so*;libgst*-1.0.so*;libglib-2.0.so*;libgobject-2.0.so*;libgio-2.0.so*;libgmodule-2.0.so*;libpcre2-8.so*;libmount.so*;libblkid.so*;libselinux.so*;libsystemd.so*;libudev.so*;libgnutls.so*;libnettle.so*;libhogweed.so*;libp11-kit.so*;libtasn1.so*;libnghttp2.so*"
	PATH="$PWD/bin:$PATH" npx tauri build --bundles appimage --config "{\"version\": \"$version\"}"
	image=$(ls "$PWD"/src-tauri/target/release/bundle/appimage/*.AppImage)
	cd "$work"
	"$image" --appimage-extract >/dev/null
	mv squashfs-root front
	"$game" --appimage-extract >/dev/null
	# The game keeps its own folder and its own libraries.
	mv squashfs-root front/bluewake
	rm -f front/bluewake/{recomplauncher.json,BlueWake.desktop,.DirIcon,BlueWake.png}
	cp recomplauncher.json front/
	chmod -R a+rX front
	to="$out/BlueWake-v$version-linux-x86_64.AppImage"
	rm -f "$to"
	ARCH=x86_64 OUTPUT="$to" LDAI_OUTPUT="$to" "$HOME/.cache/tauri/linuxdeploy-plugin-appimage-x86_64/linuxdeploy-plugin-appimage.AppImage" --appimage-extract-and-run --appdir front
	test -s "$to"
else
	npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --no-bundle --config "{\"version\": \"$version\"}"
	python3 - "$game" src-tauri/target/x86_64-pc-windows-msvc/release/bluewake-setup.exe "$work/recomplauncher.json" "$out/BlueWake-v$version-windows-x64.zip" <<-'END'
		import os, sys, zipfile
		game, front, play, to = sys.argv[1:]
		with zipfile.ZipFile(to + ".part", "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
		    z.write(front, "BlueWake.exe")
		    z.write(play, "recomplauncher.json")
		    if os.path.isdir(game):
		        for folder, _, files in os.walk(game):
		            for f in files:
		                at = os.path.join(folder, f)
		                name = os.path.relpath(at, game).replace(os.sep, "/")
		                if name != "recomplauncher.json":
		                    z.write(at, name if name == "README.txt" or name.startswith("licenses/") else "app/" + name)
		    else:
		        with zipfile.ZipFile(game) as g:
		            for i in g.infolist():
		                if not i.is_dir() and i.filename != "recomplauncher.json":
		                    z.writestr(i.filename if i.filename == "README.txt" or i.filename.startswith("licenses/") else "app/" + i.filename, g.read(i))
		    if "app/BlueWake.exe" not in z.namelist():
		        sys.exit("package.sh: there is no BlueWake.exe in " + game)
		os.replace(to + ".part", to)
	END
fi
rm -rf "$work"
ls -l "$out"
