# One Durable Object, with a portable core

All state and scheduling live in a single SQLite-backed Cloudflare Durable Object, because there is one user and its alarm can wake at the exact time of the next nudge or follow-up. This ties the outer layer to Cloudflare, so the app's rules live in a plain Rust library that knows nothing about Cloudflare; moving to a VPS replaces only the shell around it.

## Considered Options

- **D1 plus a cron trigger**: closer to an ordinary server and easier to move, but it has to poll every minute, and the free plan allows a cron run only 10 ms of CPU, which is tight for encrypting pushes.
- **VPS with Coolify**: no such limits, but costs money and upkeep before the idea is proven.

## Outcome

ADR-0003 replaces the single object with one for each owner. The portable core stays.
