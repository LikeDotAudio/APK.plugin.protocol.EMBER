# 🛣 Improvements — LIB.EMBER (from the 2026-10-30 architecture audit)

What this repo should change to meet the standard, most valuable first. Source: [🔍Audits/ARCHITECTURE-AUDIT.md](../%F0%9F%94%8DAudits/ARCHITECTURE-AUDIT.md).
← [Roadmap](INDEX.md)

Delivered items are recorded in [🌍Publishing/DELIVERY.md](../%F0%9F%8C%8DPublishing/DELIVERY.md).

| # | Improvement | Category | Effort (S/M/L) | Evidence |
|---|---|---|---|---|
| 1 | Consume `apkaudio-contracts` by version (SDK tag `sdk-v0.5`) instead of `path = "../../../NODE.BareMetal/..."`, so the repo builds on its own; keep the workspace membership as a local override. **Waiting on DISCOVERY.Engine (handoff filed):** the manifest change must land together with the engine's `members/LIB.EMBER` link; the LIB side is a ready, verified patch | Coupling & Cohesion | M | `SRC/Cargo.toml:2,8` |
