#!/bin/bash
# Runs inside linux-bundle (amd64): turns the AppDir prepared by `tauri build` into /target/out.AppImage.
# linuxdeploy and its plugins come from tauri's cache (mounted at /tools); they are unpacked
# because FUSE is not available in Docker.
set -e
x() {
  for off in $(grep -abo hsqs "$1" | cut -d: -f1); do
    if unsquashfs -s -o "$off" "$1" >/dev/null 2>&1; then
      mkdir -p "$2"; unsquashfs -q -f -o "$off" -d "$2" "$1" >/dev/null; return 0
    fi
  done
  echo "no squashfs in $1" >&2; return 1
}
x /tools/linuxdeploy-x86_64.AppImage /ld
x /tools/linuxdeploy-plugin-appimage.AppImage /ldai
mkdir -p /p && cp /tools/linuxdeploy-plugin-gtk.sh /p/ && chmod +x /p/*.sh && ln -sf /ldai/AppRun /p/linuxdeploy-plugin-appimage
export PATH=/p:$PATH
cd /target/x86_64-unknown-linux-gnu/release/bundle/appimage
rm -f linuxdeploy-plugin-* ./*.AppImage /target/out.AppImage
/ld/AppRun --appdir "Social Downloader.AppDir" --plugin gtk --output appimage 2>&1 | tail -3
test -s /target/out.AppImage
