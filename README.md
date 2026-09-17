# APK:lib:EMBER

Ember+ — the Lawo control protocol, as a Rust library.

| | |
|---|---|
| **Recipe** | none — a library, not a container: it is linked into the binaries that use it |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.protocol.EMBER.git) — `apkaudio-ember` (feature `python` for oaRustCore) |
| **Used by** | the orchestrator (`APK:BareMetal/SRC/Core`) and oaRustCore; a member of the plugin workspace, so the shared plugin image compiles it |
| **Workspace** | `APK:plugins:Build/SRC/Cargo.toml` |

Has a `config.ini` (`[ember]`), which the orchestrator publishes retained, so it still reads as a module on the bus. Was `APK:BareMetal/PLUGINS/PLUGIN:protocol:EMBER`. The Ember+ bench server is a different thing: `POD:protocols/PROTOCOL:DEV:EMBER`.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*
