# Changelog

Each release lists the macon-ui and macon-engine commits it was built against; the full table is in
[API-POLICY.md](API-POLICY.md#compatibility).

## Unreleased (0.1.0-alpha.1, Foundation)

Upstream: macon-ui `1124a1153518334065f688e3dd2ac5797928704f`, macon-engine
`b77f1d0e69329029afcd4a032f868d235b50ba9b`.

### Added

- Package `macon-sdk` with the library `macon`.
- `macon::prelude` and the modules `app`, `layout`, `theme` and `widgets`: named re-exports of macon-ui items.
- `macon::Error`, the error type of `run`.
- Example `hello`.
