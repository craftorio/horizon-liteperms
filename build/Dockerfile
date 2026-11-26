# The tools to build Horizon's server SDK, the Horizon launcher and a native mod on Linux.
FROM rust:1-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends python3 git pkg-config clang cmake \
      libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-dev libx11-xcb-dev libxcb1-dev libxi-dev \
      libfontconfig1-dev libfreetype6-dev libvulkan-dev libasound2-dev libudev-dev libssl-dev libdbus-1-dev \
      curl ca-certificates xz-utils \
    && rm -rf /var/lib/apt/lists/* \
    && rustup toolchain install 1.99.1 --profile minimal --component rust-src
ENV RUSTUP_TOOLCHAIN=1.99.1
RUN arch=$(uname -m | sed 's/x86_64/x64/;s/aarch64/aarch64/') \
    && curl -fsSL "https://api.adoptium.net/v3/binary/latest/25/ga/linux/$arch/jdk/hotspot/normal/eclipse" -o /tmp/jdk.tgz \
    && mkdir -p /opt/jdk && tar -xzf /tmp/jdk.tgz -C /opt/jdk --strip-components=1 && rm /tmp/jdk.tgz
ENV JAVA_HOME=/opt/jdk PATH=/opt/jdk/bin:$PATH
WORKDIR /work
