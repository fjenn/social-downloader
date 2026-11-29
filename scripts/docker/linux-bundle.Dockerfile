# amd64 image (emulated) that runs linuxdeploy on the AppDir; also used for the xvfb update test.
FROM ubuntu:22.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
    file patchelf libfuse2 xdg-utils ca-certificates squashfs-tools dpkg-dev python3 procps \
    libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo3 \
    xvfb xauth dbus-x11 && rm -rf /var/lib/apt/lists/*
