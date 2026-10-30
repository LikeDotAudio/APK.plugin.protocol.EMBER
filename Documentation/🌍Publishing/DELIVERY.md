# Delivery — LIB.EMBER

← [Wiki home](../README.md)

A library, so it ships inside the binaries that link it:

| Where | How |
|---|---|
| `apk-plugins:local` (`DISCOVERY.Engine`) | workspace member (`DISCOVERY.Engine/SRC/Cargo.toml` line 164); `DISCOVERY.Engine/Docker/Dockerfile` line 61 copies `LIBRARY/` whole |
| `node-baremetal:local` (`NODE.BareMetal`) | `NODE.BareMetal/Docker/Dockerfile` line 68 copies `SRC/`; oaRustCore (`NODE.BareMetal/SRC/Core/Cargo.toml`) links it with `features = ["python"]` and mounts `ember_tree` |

Rebuild after a change: `PODS/POD.manager/MANAGER.Docktor/K8/up-stack.sh DISCOVERY.Engine` and `… NODE.BareMetal`.

Test: `cd PODS/POD.THICK/DISCOVERY.Engine/SRC && cargo test -p apkaudio-ember` (11 pass). Smoke: `python3 .apk.scripts/smoke.py PODS/POD.THICK/LIBRARY/LIB.EMBER` (root; repo pushed) — [SMOKE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md).

**Not automated:** no CI; no gate runs its tests; `--keep-going` in the plugin image means a compile failure here would not stop that build. No live URL.
