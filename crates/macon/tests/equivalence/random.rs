//! Random trees: nested constructors, with SDK methods and macon-ui builders mixed in random order.

use std::collections::HashSet;

use macon_ui::components::{Element, SurfaceRole};
use macon_ui::engine::geometry::Size;
use macon_ui::layouts::{Align, Insets, Length};

use crate::builders::Op;
use crate::constructors::Kind;
use crate::support::{Api, Msg, Screen, assert_same};

const TREES: u64 = 600;
const MAX_DEPTH: usize = 4;

/// SplitMix64: the same trees on every machine, so a failing seed can be run again.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }

    /// Mostly ordinary lengths, sometimes one that macon-ui has to sanitise.
    fn length(&mut self) -> f32 {
        match self.below(12) {
            0 => 0.0,
            1 => -5.0,
            2 => 1.0e9,
            3 => f32::INFINITY,
            _ => self.below(800) as f32 / 4.0,
        }
    }
}

/// A builder of macon-ui that has no SDK form; both trees call it at the same place.
#[derive(Debug, Clone, Copy)]
enum Shared {
    Fill,
    Gap(f32),
    Padding(f32),
    Width(f32),
    MinSize(f32, f32),
    AlignEnd,
    Surface,
    Wrap,
    Disabled,
    Key(usize),
}

impl Shared {
    fn random(rng: &mut Rng) -> Self {
        match rng.below(9) {
            0 => Self::Fill,
            1 => Self::Gap(rng.length()),
            2 => Self::Padding(rng.length()),
            3 => Self::Width(rng.below(4) as f32),
            4 => Self::MinSize(rng.length(), rng.length()),
            5 => Self::AlignEnd,
            6 => Self::Surface,
            7 => Self::Wrap,
            _ => Self::Disabled,
        }
    }

    fn apply(self, e: Element<Msg>) -> Element<Msg> {
        match self {
            Self::Fill => e.fill(),
            Self::Gap(gap) => e.gap(gap),
            Self::Padding(all) => e.padding(Insets::all(all)),
            Self::Width(weight) => e.width(Length::Fill(weight)),
            Self::MinSize(w, h) => e.min_size(Size::new(w, h)),
            Self::AlignEnd => e.align(Align::End),
            Self::Surface => e.surface(SurfaceRole::Primary),
            Self::Wrap => e.wrap(true),
            Self::Disabled => e.disabled(true),
            Self::Key(key) => e.with_key(format!("key {key}")),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Call {
    Sdk(Op),
    Shared(Shared),
}

impl Call {
    fn random(rng: &mut Rng) -> Self {
        if rng.below(3) == 0 {
            return Self::Shared(Shared::random(rng));
        }
        Self::Sdk(match rng.pick(&Op::ALL) {
            Op::Size(..) => Op::Size(rng.length(), rng.length()),
            Op::PaddingXy(..) => Op::PaddingXy(rng.length(), rng.length()),
            op => op,
        })
    }
}

struct Node {
    kind: Kind,
    text: &'static str,
    calls: Vec<Call>,
    children: Vec<Node>,
}

impl Node {
    /// `count` is the number of nodes so far; it makes the keys unique.
    fn random(rng: &mut Rng, depth: usize, count: &mut usize) -> Self {
        *count += 1;
        let key = Shared::Key(*count);
        // The root is a container, so that most trees are more than a leaf.
        let kind = loop {
            let kind = rng.pick(&Kind::ALL);
            if depth > 0 || kind.is_container() {
                break kind;
            }
        };
        let mut calls: Vec<_> = (0..rng.below(6)).map(|_| Call::random(rng)).collect();
        if rng.below(2) == 0 {
            calls.insert(rng.below(calls.len() + 1), Call::Shared(key));
        }
        let children = if kind.is_container() && depth < MAX_DEPTH {
            (0..rng.below(5))
                .map(|_| Self::random(rng, depth + 1, count))
                .collect()
        } else {
            Vec::new()
        };
        Self {
            kind,
            text: rng.pick(&["", "a", "Save", "two words", "xin chào", "a longer text"]),
            calls,
            children,
        }
    }

    fn build(&self, api: Api) -> Element<Msg> {
        let children = self.children.iter().map(|child| child.build(api)).collect();
        let element = self.kind.build(api, self.text, children);
        self.calls.iter().fold(element, |e, call| match *call {
            Call::Sdk(op) => op.apply(api, e),
            Call::Shared(shared) => shared.apply(e),
        })
    }

    fn record(&self, kinds: &mut HashSet<Kind>, methods: &mut HashSet<&'static str>) {
        kinds.insert(self.kind);
        for call in &self.calls {
            if let Call::Sdk(op) = call {
                methods.insert(op.name());
            }
        }
        for child in &self.children {
            child.record(kinds, methods);
        }
    }
}

#[test]
fn random_trees_match_upstream() {
    let (mut kinds, mut methods) = (HashSet::new(), HashSet::new());
    for seed in 0..TREES {
        let mut rng = Rng(seed);
        let tree = Node::random(&mut rng, 0, &mut 0);
        tree.record(&mut kinds, &mut methods);
        let screen = Screen {
            width: 1.0 + rng.below(1400) as f32,
            height: 1.0 + rng.below(1000) as f32,
            scale: rng.pick(&[1.0, 1.25, 1.5, 2.0]),
            dark: rng.below(2) == 0,
        };
        let (sdk, upstream) = (tree.build(Api::Sdk), tree.build(Api::Upstream));
        assert_same(&format!("seed {seed}"), &[screen], &sdk, &upstream);
    }
    assert_eq!(kinds.len(), Kind::ALL.len(), "only {kinds:?} were built");
    assert_eq!(methods.len(), Op::ALL.len(), "only {methods:?} were called");
}
