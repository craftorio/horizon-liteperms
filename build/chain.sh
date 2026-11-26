#!/usr/bin/env bash
# The native mod chain on Linux, step by step; a step whose result is there is skipped.
set -euxo pipefail
git config --global --add safe.directory '*'
cd /work
[[ -d horizon ]] || git clone -q /src/horizon horizon
H=/work/horizon
git -C $H checkout -q -f "$(cat /src/liteperms/HORIZON_COMMIT)"
[[ -f sdk/horizon-prebuilt.json ]] || (cd $H && python3 tools/prebuilt_game.py build --server /work/sdk)
echo "== sdk done"
R=$H/target/release
[[ -x $R/horizon-client ]] || (cd $H && cargo build --release --locked -p horizon-game --bin horizon-client)
[[ -x $R/horizon-ctl ]] || (cd $H && cargo build --release --locked -p horizon-client-lib --bin horizon-ctl)
[[ -x $R/horizon-prepare && -x $R/horizon-server && -x $R/cargo-horizon-mod ]] \
  || (cd $H && cargo build --release --locked -p horizon-prepare -p horizon-server -p cargo-horizon-mod)
[[ -f $R/horizon-wasm-std.wasm ]] || (cd $H && $R/cargo-horizon-mod horizon-mod wasm-std $R/horizon-wasm-std.wasm)
echo "== programs done"
if [[ ! -f $H/exporters/manifest.json ]]; then
  (cd $H && $R/horizon-prepare compile-exporters --root $H)
  # the compiled exporters go into the checkout's exporters/ (docs/modding/.../07-local-developer-builds.md)
  built=$(ls -d $H/.local/exporters/*/ | head -1)
  mkdir -p $H/exporters && cp -R "$built"server "$built"client "$built"manifest.json $H/exporters/
fi
ls $H/exporters
echo "== exporters done"
L=$H/launcher/target/release/horizon-launcher
[[ -x $L ]] || (cd $H/launcher && cargo build --release --locked)
echo "== launcher done"
export HORIZON_LAUNCHER_HOME=/work/launcher-home
if [[ ! -s /work/base.tag ]]; then
  $L developer-install $H --program $R/horizon-client --trust-unsigned 2>&1 | tee /work/base.log
  grep 'Local unsigned developer build' /work/base.log | grep -o 'developer-[0-9a-f]*' | tail -1 > /work/base.tag
fi
echo "== base $(cat /work/base.tag)"
if [[ ! -f /work/prepared.ok ]]; then
  $L prepare --version "$(cat /work/base.tag)" --minecraft /work/minecraft
  touch /work/prepared.ok
fi
echo "== base prepared"
mod=/work/liteperms
rm -rf $mod && mkdir -p $mod
cp -R /src/liteperms/Cargo.toml /src/liteperms/horizon-mod.toml /src/liteperms/src $mod/
# the registry lock is the launcher's own (native-lock), not a local Cargo.lock
# the launcher takes the API only from its own SDK folder
sed -i 's|path = "\.\./horizon/crates/horizon-mod-api"|path = ".horizon/sdk/api/crates/horizon-mod-api"|' $mod/Cargo.toml
# a native mod's crate is no workspace of its own (the launcher stages it)
sed -i '/^\[workspace\]/d; /^# A mod is its own project/d' $mod/Cargo.toml
# the mod's registry lock starts from the game's pins: a native build never moves the game's versions
python3 /align-lock.py $mod /work/sdk/Cargo.lock
cp $mod/Cargo.lock /work/liteperms.Cargo.lock
rm -rf /work/engine
HORIZON_LAUNCHER_DEVELOPER_SDK=/work/sdk $L native-build $mod --server-output /work/engine --version "$(cat /work/base.tag)" --trust-native-code
ls -la /work/engine
echo "== engine done"
