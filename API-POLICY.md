# API policy

## Stability tiers

| Tier | What is in it | Promise |
|---|---|---|
| Stable | Nothing yet; starts with 1.0.0 | No breaking change within a major version |
| Preview | Everything in `macon::prelude`, from 0.1.0-beta.1 | Breaking changes only in a minor release, with a deprecation first when one is possible |
| Experimental | Every public item during the 0.1.0 alphas, and anything documented as experimental later | May change in any release; every change is in the changelog |

An item is never more stable than the upstream item it re-exports. macon-ui documents its whole API as
experimental today, so no SDK item can be anything else yet.

Items marked `#[doc(hidden)]`, the contents of `tests/`, and the exact pixels an application draws are not API.

## Versioning

The SDK follows [Semantic Versioning](https://semver.org) on its own schedule, independent of macon-ui and
macon-engine. Pre-releases are `0.1.0-alpha.N`, then `0.1.0-beta.N`. Cargo does not treat two pre-releases of one
version as incompatible, so pin an exact version or commit during that period.

Because the SDK re-exports upstream types, **an incompatible change of a re-exported upstream item is an
incompatible change of the SDK**, even when no SDK file changed.

## Deprecation

1. Add the replacement first, in the same release or an earlier one.
2. Mark the old item `#[deprecated(since = "...", note = "use ... instead")]` and list it in the changelog.
3. From 0.1.0-beta.1 on, keep it for at least one minor release; from 1.0.0 on, until the next major release.

During the alphas an item may be removed without a deprecation period, but never without a changelog entry. When
upstream removes an item first, the SDK cannot keep it and says so in the changelog.

## Re-exports

1. **By name, never by glob.** `pub use macon_ui::...::*` would make every upstream addition part of the SDK
   without a decision. `tests/policy.rs` rejects it.
2. **With a reason.** The source gives one for each re-export: the contract needs it, or a public builder takes
   or returns it.
3. **The item itself, not a copy.** No wrapper types and no parallel widget tree. `tests/prelude.rs` checks
   that each prelude name is the same type as upstream.
4. **Through public upstream paths only**, and macon-engine only through macon-ui (`macon_ui::engine`). The SDK
   has no direct dependency on macon-engine.
5. **A small prelude.** It holds what almost every application needs; the rest stays in its module. Adding a name
   is compatible, removing one is not.
6. **Engine types are listed.** [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#engine-types-in-the-public-api)
   names every engine type the SDK exposes; adding one needs a reason there.

## Additions of the SDK

1. **Short forms only.** A constructor or a method of `ElementExt` calls public macon-ui API and nothing else. A
   constructor takes at least what the macon-ui function behind it takes.
2. **Equivalence.** `tests/equivalence` compares every one with its macon-ui form, and fails when a new one has no case.
3. **`ElementExt` is sealed.** Only `Element` implements it, so a new method is a compatible change for implementors.
   It can still collide with a method of the same name in another trait that an application uses on `Element`; the
   changelog lists every new name.
4. **Short names are in the prelude** because they are meant to replace `Element::..` in every view. A local function or
   variable of the same name takes precedence over a glob import.

Examples use only `macon`. The compiler would not object to more, because examples share the dependencies of the
package, so `tests/policy.rs` checks it.

### Children

`column`, `row`, `stack` and `panel` take `impl IntoIterator<Item = Element<Msg>>`, where macon-ui takes a `Vec`. That
is a commitment: an array, a `Vec` and an iterator of elements stay accepted, in their order, and a constructor added
later that takes a list of children takes it in the same way. Going back to one collection type is an incompatible
change.

`tests/equivalence/arguments.rs` compares each form with the tree of macon-ui. Forms that do not compile today (a bare
`.collect()` or `.into()`, a list without children where nothing names the message type) are not part of the commitment.

## Upstream pins

`Cargo.toml` pins macon-ui to a full commit SHA, and `Cargo.lock` is committed. macon-engine has no pin of its
own here: its commit is the one macon-ui pins.

Reasons: neither project is on crates.io yet; a branch would let an upstream merge change or break the SDK with no
change here; and a commit is the only way to say exactly what a release was tested against. When both are
released, the pin becomes a version requirement.

To move the pin, in a pull request of its own:

1. Pick a commit of macon-ui `main` whose CI is green, and read the changes since the current pin.
2. Compare the public API of the two commits (the rustdoc of macon-ui at each). Look for removed or changed items
   the SDK re-exports, and for **new inherent methods of `Element` with the name of an SDK extension method**: the
   inherent one silently wins.
3. Change `rev` in `Cargo.toml`, then run `cargo update -p macon-ui`. Nothing else in `Cargo.lock` should move
   except what macon-ui itself moved.
4. Update the table below and the changelog. `tests/policy.rs` fails when the table misses a locked commit.
5. Run the checks of CI, on Windows and Linux.

## Compatibility

| SDK | macon-ui | macon-engine | Rust |
|---|---|---|---|
| 0.1.0-alpha.1 (unreleased) | 0.0.1 at `1124a1153518334065f688e3dd2ac5797928704f` | 0.1.0-alpha.1 at `b77f1d0e69329029afcd4a032f868d235b50ba9b` | 1.96.0 |

The Rust column is the toolchain in `rust-toolchain.toml`, the only one tested. A minimum supported version is not
defined yet.
