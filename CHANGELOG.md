# Changelog

Each release lists the macon-ui and macon-engine commits it was built against; the full table is in
[API-POLICY.md](API-POLICY.md#compatibility).

## Unreleased (0.1.0-alpha.2, Fluent API Core)

Upstream: the same commits as 0.1.0-alpha.1.

### Added

- `macon::constructors`: `column`, `row`, `stack`, `panel`, `label`, `button`, `input` and `textarea`.
  Those with children take an array, a `Vec` or any other `IntoIterator` of elements: `column([label("a"), row([])])`.
- `macon::fluent::ElementExt`: methods of `Element` for text roles (`headline`, `title`, `body`, `caption`, `mono`),
  button tones (`primary`, `secondary`, `danger`, `ghost`) and layout (`size`, `fill_width`, `fill_height`,
  `padding_xy`, `align_center`, `justify_center`, `justify_between`).
- `macon::prelude` exports the constructors and `ElementExt`.
- Example `counter`.

## Unreleased (0.1.0-alpha.1, Foundation)

Upstream: macon-ui `1124a1153518334065f688e3dd2ac5797928704f`, macon-engine
`b77f1d0e69329029afcd4a032f868d235b50ba9b`.

### Added

- Package `macon-sdk` with the library `macon`.
- `macon::prelude` and the modules `app`, `layout`, `theme` and `widgets`: named re-exports of macon-ui items.
- `macon::Error`, the error type of `run`.
- Example `hello`.
