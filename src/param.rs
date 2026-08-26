use alloc::vec::Vec;

use crate::arg::FormatArg;

/// The arguments of one `format` call, split into a positional channel
/// (addressable by `{0}` / `{}`) and a named channel (addressable by
/// `{name}`).
///
/// The reference lifetimes are tied to the borrowed `FormatParam`, so the same
/// argument may be referenced by multiple placeholders with different specs.
pub(crate) struct Args<'a> {
    positional: Vec<&'a dyn FormatArg>,
    named: Vec<(&'a str, &'a dyn FormatArg)>,
}

impl<'a> Args<'a> {
    pub(crate) fn new() -> Self {
        Self {
            positional: Vec::new(),
            named: Vec::new(),
        }
    }

    /// Routes an argument to the positional or named channel based on its
    /// optional name.
    pub(crate) fn push(&mut self, name: Option<&'a str>, arg: &'a dyn FormatArg) {
        match name {
            Some(name) => self.named.push((name, arg)),
            None => self.positional.push(arg),
        }
    }

    /// How many positional arguments were supplied.
    pub(crate) fn positional_len(&self) -> usize {
        self.positional.len()
    }

    /// The argument at a positional index, if supplied.
    pub(crate) fn get(&self, index: usize) -> Option<&'a dyn FormatArg> {
        self.positional.get(index).copied()
    }

    /// The argument bound to `name`, if supplied. Linear scan; argument counts
    /// are small.
    pub(crate) fn get_named(&self, name: &str) -> Option<&'a dyn FormatArg> {
        self.named
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, arg)| *arg)
    }
}

/// All arguments of one `format` call, handed to the visitor one by one in
/// declaration order.
///
/// Each argument carries an optional name: `None` marks a positional argument,
/// `Some(name)` a named one. Tuples and other positional containers always
/// yield `None`; a named container (or a builder assembling named arguments)
/// yields the name alongside its value.
///
/// The reference lifetime is tied to `&self`, so callers can collect the
/// `&dyn FormatArg` values and reuse them (the same argument may be
/// referenced by multiple placeholders with different specs).
pub trait FormatParam {
    fn visit<'fmt>(&'fmt self, visitor: &mut dyn FnMut(Option<&'fmt str>, &'fmt dyn FormatArg));
}

/// Collects the arguments of one call into their positional and named channels.
pub(crate) fn collect_args(param: &dyn FormatParam) -> Args<'_> {
    let mut args = Args::new();
    param.visit(&mut |name, arg| args.push(name, arg));
    args
}

impl FormatParam for () {
    fn visit<'fmt>(&'fmt self, _visitor: &mut dyn FnMut(Option<&'fmt str>, &'fmt dyn FormatArg)) {}
}

macro_rules! impl_format_param {
    ($($idx:tt $T:ident),+ $(,)?) => {
        impl<$($T: FormatArg),+> FormatParam for ($($T,)+) {
            fn visit<'fmt>(&'fmt self, visit: &mut dyn FnMut(Option<&'fmt str>, &'fmt dyn FormatArg)) {
                $(visit(None, &self.$idx);)+
            }
        }
    };
}

impl_format_param!(0 A);
impl_format_param!(0 A, 1 B);
impl_format_param!(0 A, 1 B, 2 C);
impl_format_param!(0 A, 1 B, 2 C, 3 D);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K, 11 L);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K, 11 L, 12 M);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K, 11 L, 12 M, 13 N);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K, 11 L, 12 M, 13 N, 14 O);
impl_format_param!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K, 11 L, 12 M, 13 N, 14 O, 15 P);
