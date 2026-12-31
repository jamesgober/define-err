//! Error packs: how a package hands its codes, level names, and project kinds
//! to the program as one value, and how the program merges them at boot with
//! every conflict named (dev/PLAN.md D-104, D-107).
//!
//! Each package exports one `static` [`ErrorPack`]. The program passes the
//! packs it uses directly to `merge` (with `alloc`), which walks the tree of
//! sub-packs once per pack and checks, in order: one owner per namespace,
//! every code inside its pack's namespaces, no code twice, level names that
//! agree, and at most 32 project kinds. Nothing registers itself at link
//! time; the explicit tree is the whole list.
//!
//! The merge runs once, at boot. No verb reads its result, and a
//! [`KindSlot`] read is one atomic load of a byte.
//!
//! # Examples
//!
//! ```
//! use define_err::pack::{ErrorPack, KindSlot};
//! use define_err::{define_errors, namespace, LevelNames, Severity};
//!
//! define_errors! {
//!     namespace = "PAGE";
//!
//!     pub enum PageError {
//!         #[code(1, help = "Raise pool.pages or lower the load.")]
//!         PoolExhausted => "buffer pool exhausted",
//!     }
//! }
//!
//! pub static EVICTION: KindSlot = KindSlot::new("eviction");
//!
//! pub static ERRORS: ErrorPack = ErrorPack::new("page", "1.2.0")
//!     .with_namespaces(&[namespace!("PAGE")])
//!     .with_catalogs(&[PageError::CATALOG])
//!     .with_levels(LevelNames::new(&[("page-fault", Severity::ERROR)]))
//!     .with_kinds(&[&EVICTION]);
//!
//! assert_eq!(ERRORS.to_string(), "page 1.2.0");
//! assert!(EVICTION.get().is_empty()); // no merge has bound it yet
//! ```

#[cfg(feature = "alloc")]
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use core::{
    fmt,
    sync::atomic::{AtomicU8, Ordering},
};

use crate::{catalog, Code, CodeInfo, Kinds, LevelNames, Namespace, Severity};
#[cfg(feature = "alloc")]
use crate::{Action, CodeState};

/// One package's errors as one value: its namespaces, catalogs, level names,
/// project kinds, and the packs of its own sub-packages.
///
/// Built at compile time with [`new`](ErrorPack::new) and the `const`
/// `with_*` methods, each of which replaces one field. Keep it in a
/// `static`, not a `const`: a `const` cannot refer to the [`KindSlot`]
/// statics on the minimum Rust, and one address per pack is what lets
/// `merge` take a pack reached by two paths once.
///
/// `Display` writes the name and version, as boot errors show them.
///
/// # Examples
///
/// ```
/// use define_err::pack::ErrorPack;
/// use define_err::namespace;
///
/// static PAGE: ErrorPack = ErrorPack::new("page", "1.2.0").with_namespaces(&[namespace!("PAGE")]);
/// static STORE: ErrorPack = ErrorPack::new("store", "0.4.0")
///     .with_namespaces(&[namespace!("STORE")])
///     .with_packs(&[&PAGE]);
///
/// assert_eq!(STORE.packs[0].name, "page");
/// assert_eq!(STORE.to_string(), "store 0.4.0");
/// ```
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct ErrorPack {
    /// The package name, `env!("CARGO_PKG_NAME")`.
    pub name: &'static str,
    /// The package version, `env!("CARGO_PKG_VERSION")`, so that two
    /// versions of one package in a build are told apart.
    pub version: &'static str,
    /// The namespaces this pack owns. Every code in its catalogs is in one
    /// of them.
    pub namespaces: &'static [Namespace],
    /// The pack's catalogs: generated `CATALOG`s or hand-written ones.
    pub catalogs: &'static [&'static [CodeInfo]],
    /// The package's own level names; each becomes an alias for its point.
    pub levels: LevelNames,
    /// The package's project kinds, by name.
    pub kinds: &'static [&'static KindSlot],
    /// The packs of the package's own sub-packages.
    pub packs: &'static [&'static ErrorPack],
}

impl ErrorPack {
    /// An empty pack: no namespaces, catalogs, level names, kinds, or
    /// sub-packs.
    ///
    /// # Examples
    ///
    /// ```
    /// static ERRORS: define_err::pack::ErrorPack =
    ///     define_err::pack::ErrorPack::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    /// assert!(ERRORS.catalogs.is_empty());
    /// ```
    #[must_use]
    pub const fn new(name: &'static str, version: &'static str) -> ErrorPack {
        ErrorPack {
            name,
            version,
            namespaces: &[],
            catalogs: &[],
            levels: LevelNames::new(&[]),
            kinds: &[],
            packs: &[],
        }
    }

    /// Sets the namespaces the pack owns.
    #[must_use]
    pub const fn with_namespaces(mut self, namespaces: &'static [Namespace]) -> ErrorPack {
        self.namespaces = namespaces;
        self
    }

    /// Sets the catalogs.
    #[must_use]
    pub const fn with_catalogs(mut self, catalogs: &'static [&'static [CodeInfo]]) -> ErrorPack {
        self.catalogs = catalogs;
        self
    }

    /// Sets the package's level names.
    #[must_use]
    pub const fn with_levels(mut self, levels: LevelNames) -> ErrorPack {
        self.levels = levels;
        self
    }

    /// Sets the package's project kinds.
    #[must_use]
    pub const fn with_kinds(mut self, kinds: &'static [&'static KindSlot]) -> ErrorPack {
        self.kinds = kinds;
        self
    }

    /// Sets the packs of the package's sub-packages.
    #[must_use]
    pub const fn with_packs(mut self, packs: &'static [&'static ErrorPack]) -> ErrorPack {
        self.packs = packs;
        self
    }
}

impl fmt::Display for ErrorPack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.version.is_empty() {
            f.write_str(self.name)
        } else {
            write!(f, "{} {}", self.name, self.version)
        }
    }
}

/// Sub-packs and kinds by name only, so a cycle in the tree prints once.
impl fmt::Debug for ErrorPack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        struct Names<I>(I);
        impl<I: Iterator<Item = &'static str> + Clone> fmt::Debug for Names<I> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_list().entries(self.0.clone()).finish()
            }
        }
        f.debug_struct("ErrorPack")
            .field("name", &self.name)
            .field("version", &self.version)
            .field("namespaces", &self.namespaces)
            .field(
                "codes",
                &self.catalogs.iter().map(|c| c.len()).sum::<usize>(),
            )
            .field("levels", &self.levels)
            .field("kinds", &Names(self.kinds.iter().map(|k| k.name)))
            .field("packs", &Names(self.packs.iter().map(|p| p.name)))
            .finish()
    }
}

/// A project kind that a package names but does not number.
///
/// `Merged::bind_kinds` gives every distinct kind name in the program one
/// project bit and writes it into each slot with that name. Until then
/// [`get`](KindSlot::get) returns [`Kinds::NONE`], so a kind read before
/// boot finishes matches no mask. Names compare ignoring ASCII case, and two
/// packages that use one name share one bit, as level names do;
/// `Merged::shared_kinds` lists every name more than one pack uses.
///
/// A catalog entry's kinds are fixed when it is compiled, so a slot kind
/// cannot appear in `#[kinds(...)]` or [`CodeInfo::kinds`]. Add it when
/// reporting (`report_with`, `trigger`). A package that needs a project kind
/// in its catalog keeps a fixed bit (`Kinds::project::<N>()`), and its
/// program does not merge kinds.
///
/// Bits go to names in sorted order, so every node built from the same packs
/// agrees. A bit is not stable across builds that add or remove a kind:
/// store the kind's name, never its bit.
///
/// # Examples
///
/// ```
/// use define_err::pack::KindSlot;
/// use define_err::Kinds;
///
/// static EVICTION: KindSlot = KindSlot::new("eviction");
///
/// assert_eq!(EVICTION.name(), "eviction");
/// assert_eq!(EVICTION.get(), Kinds::NONE); // unbound
/// define_err::trigger(EVICTION.get() | Kinds::RESOURCE, "pool evicted a pinned page");
/// ```
pub struct KindSlot {
    name: &'static str,
    /// The bit plus one; 0 while unbound. Loads and stores only, so the
    /// slot works on targets without compare-and-swap.
    bit: AtomicU8,
}

impl KindSlot {
    /// An unbound slot for the kind `name`.
    #[must_use]
    pub const fn new(name: &'static str) -> KindSlot {
        KindSlot {
            name,
            bit: AtomicU8::new(0),
        }
    }

    /// The kind's name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The kind's project bit, or [`Kinds::NONE`] while no merge has bound
    /// it. One `Acquire` load of a byte [est. under 1 ns].
    #[must_use]
    #[inline]
    pub fn get(&self) -> Kinds {
        match self.bit.load(Ordering::Acquire).checked_sub(1) {
            Some(bit) => match Kinds::try_project(bit) {
                Some(kinds) => kinds,
                None => Kinds::NONE,
            },
            None => Kinds::NONE,
        }
    }
}

impl fmt::Debug for KindSlot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KindSlot")
            .field("name", &self.name)
            .field("kinds", &self.get())
            .finish()
    }
}

/// A conflict found by `merge`.
///
/// It holds references only, so it is in `core`. `Display` names both sides
/// and the fix.
///
/// # Examples
///
/// ```
/// use define_err::pack::{ErrorPack, PackError};
/// use define_err::namespace;
///
/// static PAGE: ErrorPack = ErrorPack::new("page", "1.2.0").with_namespaces(&[namespace!("PAGE")]);
/// static CACHE: ErrorPack = ErrorPack::new("cache", "0.4.1").with_namespaces(&[namespace!("PAGE")]);
///
/// let err = PackError::NamespaceClaimed { namespace: namespace!("PAGE"), first: &PAGE, second: &CACHE };
/// assert_eq!(
///     err.to_string(),
///     "namespace PAGE is claimed by page 1.2.0 and by cache 0.4.1; give one of them its own namespace"
/// );
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum PackError {
    /// Two packs claim one namespace.
    NamespaceClaimed {
        /// The namespace.
        namespace: Namespace,
        /// The pack that claimed it first, in walk order.
        first: &'static ErrorPack,
        /// The pack that claimed it second.
        second: &'static ErrorPack,
    },
    /// A pack's catalog holds a code outside the pack's namespaces.
    ForeignCode {
        /// The code.
        code: Code,
        /// The pack whose catalog holds it.
        pack: &'static ErrorPack,
    },
    /// Two catalog entries have one code.
    DuplicateCode(catalog::DuplicateCode),
    /// One level name means two severities.
    LevelClash {
        /// The name, as the second side spells it.
        name: &'static str,
        /// The severity it was given first.
        first: Severity,
        /// The severity it was given second.
        second: Severity,
        /// Where the first came from; `None` is the program's own names.
        first_pack: Option<&'static ErrorPack>,
        /// Where the second came from; `None` is the program's own names.
        second_pack: Option<&'static ErrorPack>,
    },
    /// More distinct kind names than a mask has project bits.
    TooManyKinds {
        /// How many distinct names the packs use.
        names: usize,
    },
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        struct Origin(Option<&'static ErrorPack>);
        impl fmt::Display for Origin {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self.0 {
                    Some(pack) => pack.fmt(f),
                    None => f.write_str("the program"),
                }
            }
        }
        match *self {
            PackError::NamespaceClaimed {
                namespace,
                first,
                second,
            } => write!(
                f,
                "namespace {namespace} is claimed by {first} and by {second}; \
                 give one of them its own namespace"
            ),
            PackError::ForeignCode { code, pack } => write!(
                f,
                "code {code} is in the catalog of {pack}, which does not claim namespace {}",
                code.namespace()
            ),
            PackError::DuplicateCode(ref duplicate) => duplicate.fmt(f),
            PackError::LevelClash {
                name,
                first,
                second,
                first_pack,
                second_pack,
            } => write!(
                f,
                "level name {name} means {first} in {} and {second} in {}; rename one",
                Origin(first_pack),
                Origin(second_pack)
            ),
            PackError::TooManyKinds { names } => write!(
                f,
                "the packs name {names} project kinds, and a mask holds {}",
                PROJECT_BITS
            ),
        }
    }
}

impl core::error::Error for PackError {}

/// Project bits in a kinds mask.
const PROJECT_BITS: usize = 32;

/// Every pack in a program merged into one error system: the result of
/// [`merge`].
///
/// # Examples
///
/// See [`merge`].
#[cfg(feature = "alloc")]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
#[derive(Debug)]
pub struct Merged {
    catalog: catalog::Catalog,
    /// Walk order.
    packs: Vec<&'static ErrorPack>,
    owners: BTreeMap<Namespace, &'static ErrorPack>,
    canonical: LevelNames,
    /// By name, ignoring ASCII case.
    levels: Vec<Level>,
    /// By name, ignoring ASCII case; the index is the project bit.
    kinds: Vec<KindRow>,
}

#[cfg(feature = "alloc")]
#[derive(Debug)]
struct Level {
    name: &'static str,
    severity: Severity,
    canonical: bool,
    from: Option<&'static ErrorPack>,
}

#[cfg(feature = "alloc")]
#[derive(Debug)]
struct KindRow {
    name: &'static str,
    slots: Vec<&'static KindSlot>,
    packs: Vec<&'static ErrorPack>,
}

/// Merges the program's packs into one error system, or names the first
/// conflict.
///
/// `levels` are the program's own level names, the canonical ones. `packs`
/// are the packs the program uses directly. The tree is walked depth first,
/// in list order, and each pack is merged once, by address; a cycle is
/// walked once and is not an error. Then these rules apply, in this order:
///
/// 1. One namespace belongs to one pack ([`PackError::NamespaceClaimed`]).
///    Namespaces compare by text, so `DB` with four digits and `DB` with five
///    are one namespace.
/// 2. Every code in a pack's catalogs is in one of that pack's namespaces
///    ([`PackError::ForeignCode`]): this catches a catalog copied or
///    re-exported from another package.
/// 3. No code appears twice, retired ones included
///    ([`PackError::DuplicateCode`]).
/// 4. The canonical level names come first, then each pack's in walk order.
///    A name already seen at the same point is an alias; at another point it
///    is [`PackError::LevelClash`]. Names compare ignoring ASCII case.
/// 5. The distinct kind names across every pack get project bits in sorted
///    order; more than 32 is [`PackError::TooManyKinds`].
///
/// Call [`Merged::bind_kinds`] before installing the reporter. The merge
/// does not bind on its own, so a merge that is only checked (in a test, or
/// by a tool) changes nothing.
///
/// Costs [est.]: one sort of catalog references and small tables, about
/// 1 ms at 10,000 codes, once at boot. No verb reads the result.
///
/// # Errors
///
/// The first [`PackError`] found, by the rules above in order.
///
/// # Examples
///
/// ```
/// use define_err::pack::{self, ErrorPack, KindSlot};
/// use define_err::{define_errors, namespace, LevelNames, Severity};
///
/// define_errors! {
///     namespace = "PAGE";
///     pub enum PageError {
///         #[code(1, help = "Raise pool.pages.")]
///         PoolExhausted => "buffer pool exhausted",
///     }
/// }
///
/// static EVICTION: KindSlot = KindSlot::new("eviction");
/// static PAGE: ErrorPack = ErrorPack::new("page", "1.2.0")
///     .with_namespaces(&[namespace!("PAGE")])
///     .with_catalogs(&[PageError::CATALOG])
///     .with_levels(LevelNames::new(&[("page-fault", Severity::ERROR)]))
///     .with_kinds(&[&EVICTION]);
/// static STORE: ErrorPack = ErrorPack::new("store", "0.4.0")
///     .with_namespaces(&[namespace!("STORE")])
///     .with_packs(&[&PAGE]);
///
/// const LEVELS: LevelNames = LevelNames::new(&[("minor", Severity::WARNING), ("major", Severity::ERROR)]);
///
/// let merged = pack::merge(LEVELS, &[&STORE])?;
/// merged.bind_kinds();
/// assert_eq!(merged.severity_of("page-fault"), Some(Severity::ERROR)); // an alias
/// assert_eq!(merged.name_of(Severity::ERROR), Some("major"));          // shown by the canonical name
/// assert_eq!(merged.owner(namespace!("PAGE")).map(|p| p.name), Some("page"));
/// assert_eq!(EVICTION.get(), merged.kind("eviction").unwrap());
/// let _check: u64 = merged.fingerprint(); // compared with the central node's
/// # Ok::<(), define_err::pack::PackError>(())
/// ```
#[cfg(feature = "alloc")]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
pub fn merge(levels: LevelNames, packs: &[&'static ErrorPack]) -> Result<Merged, PackError> {
    let packs = walk(packs);
    let owners = owners(&packs)?;
    for &pack in &packs {
        for entry in pack.catalogs.iter().flat_map(|entries| entries.iter()) {
            if !pack.namespaces.contains(&entry.code.namespace()) {
                return Err(PackError::ForeignCode {
                    code: entry.code,
                    pack,
                });
            }
        }
    }
    let catalogs: Vec<&'static [CodeInfo]> = packs
        .iter()
        .flat_map(|pack| pack.catalogs.iter().copied())
        .collect();
    let catalog = catalog::Catalog::new(&catalogs).map_err(PackError::DuplicateCode)?;
    Ok(Merged {
        catalog,
        levels: merge_levels(levels, &packs)?,
        kinds: merge_kinds(&packs)?,
        owners,
        canonical: levels,
        packs,
    })
}

/// Every pack in the tree once, depth first, a pack before its sub-packs.
/// An explicit stack, so a deep tree cannot overflow the call stack.
#[cfg(feature = "alloc")]
fn walk(roots: &[&'static ErrorPack]) -> Vec<&'static ErrorPack> {
    let mut seen: BTreeSet<*const ErrorPack> = BTreeSet::new();
    let mut order = Vec::new();
    let mut stack: Vec<&'static ErrorPack> = roots.iter().rev().copied().collect();
    while let Some(pack) = stack.pop() {
        if seen.insert(pack) {
            order.push(pack);
            stack.extend(pack.packs.iter().rev().copied());
        }
    }
    order
}

#[cfg(feature = "alloc")]
fn owners(
    packs: &[&'static ErrorPack],
) -> Result<BTreeMap<Namespace, &'static ErrorPack>, PackError> {
    let mut owners: BTreeMap<Namespace, &'static ErrorPack> = BTreeMap::new();
    for &pack in packs {
        for &namespace in pack.namespaces {
            match owners.get(&namespace) {
                Some(&first) if !core::ptr::eq(first, pack) => {
                    return Err(PackError::NamespaceClaimed {
                        namespace,
                        first,
                        second: pack,
                    });
                }
                Some(_) => {}
                None => {
                    let _ = owners.insert(namespace, pack);
                }
            }
        }
    }
    Ok(owners)
}

#[cfg(feature = "alloc")]
fn merge_levels(
    canonical: LevelNames,
    packs: &[&'static ErrorPack],
) -> Result<Vec<Level>, PackError> {
    let mut table: Vec<Level> = Vec::new();
    let named = canonical
        .pairs()
        .iter()
        .map(|&(name, severity)| (name, severity, None))
        .chain(packs.iter().flat_map(|&pack| {
            pack.levels
                .pairs()
                .iter()
                .map(move |&(name, severity)| (name, severity, Some(pack)))
        }));
    for (name, severity, from) in named {
        match table
            .iter()
            .find(|level| level.name.eq_ignore_ascii_case(name))
        {
            Some(level) if level.severity != severity => {
                return Err(PackError::LevelClash {
                    name,
                    first: level.severity,
                    second: severity,
                    first_pack: level.from,
                    second_pack: from,
                });
            }
            Some(_) => {}
            None => table.push(Level {
                name,
                severity,
                canonical: from.is_none(),
                from,
            }),
        }
    }
    table.sort_by(|a, b| cmp_ignoring_case(a.name, b.name));
    Ok(table)
}

#[cfg(feature = "alloc")]
fn merge_kinds(packs: &[&'static ErrorPack]) -> Result<Vec<KindRow>, PackError> {
    let mut rows: Vec<KindRow> = Vec::new();
    for &pack in packs {
        for &slot in pack.kinds {
            let row = match rows
                .iter()
                .position(|row| row.name.eq_ignore_ascii_case(slot.name))
            {
                Some(index) => &mut rows[index],
                None => {
                    rows.push(KindRow {
                        name: slot.name,
                        slots: Vec::new(),
                        packs: Vec::new(),
                    });
                    let last = rows.len() - 1;
                    &mut rows[last]
                }
            };
            if !row.slots.iter().any(|known| core::ptr::eq(*known, slot)) {
                row.slots.push(slot);
            }
            if !row.packs.iter().any(|known| core::ptr::eq(*known, pack)) {
                row.packs.push(pack);
            }
        }
    }
    if rows.len() > PROJECT_BITS {
        return Err(PackError::TooManyKinds { names: rows.len() });
    }
    rows.sort_by(|a, b| cmp_ignoring_case(a.name, b.name));
    Ok(rows)
}

/// Byte order after ASCII lowercasing: the order of the level and kind
/// tables, and of the fingerprint.
#[cfg(feature = "alloc")]
fn cmp_ignoring_case(a: &str, b: &str) -> core::cmp::Ordering {
    a.bytes()
        .map(|byte| byte.to_ascii_lowercase())
        .cmp(b.bytes().map(|byte| byte.to_ascii_lowercase()))
}

#[cfg(feature = "alloc")]
impl Merged {
    /// Every code of every pack, indexed for lookups by code.
    #[must_use]
    pub fn catalog(&self) -> &catalog::Catalog {
        &self.catalog
    }

    /// Every pack in the tree once, in walk order: depth first, a pack
    /// before its sub-packs.
    pub fn packs(&self) -> impl Iterator<Item = &'static ErrorPack> + '_ {
        self.packs.iter().copied()
    }

    /// The pack that owns `namespace`.
    #[must_use]
    pub fn owner(&self, namespace: Namespace) -> Option<&'static ErrorPack> {
        self.owners.get(&namespace).copied()
    }

    /// The severity named `name`, by a canonical name or an alias, ignoring
    /// ASCII case.
    #[must_use]
    pub fn severity_of(&self, name: &str) -> Option<Severity> {
        self.levels
            .binary_search_by(|level| cmp_ignoring_case(level.name, name))
            .ok()
            .map(|index| self.levels[index].severity)
    }

    /// The canonical name of `severity`, with the nearest-lower rule of
    /// [`LevelNames::name_of`]. Aliases are never shown: the program decides
    /// how levels read.
    #[must_use]
    pub fn name_of(&self, severity: Severity) -> Option<&'static str> {
        self.canonical.name_of(severity)
    }

    /// The project bit of the kind `name`, ignoring ASCII case.
    #[must_use]
    pub fn kind(&self, name: &str) -> Option<Kinds> {
        let index = self
            .kinds
            .binary_search_by(|row| cmp_ignoring_case(row.name, name))
            .ok()?;
        Kinds::try_project(u8::try_from(index).ok()?)
    }

    /// Every kind name with its project bit, in bit order.
    pub fn kinds(&self) -> impl Iterator<Item = (&'static str, Kinds)> + '_ {
        self.kinds
            .iter()
            .zip(0_u8..)
            .filter_map(|(row, bit)| Kinds::try_project(bit).map(|kinds| (row.name, kinds)))
    }

    /// The packs that name the kind `name`, in walk order.
    pub fn kind_packs(&self, name: &str) -> impl Iterator<Item = &'static ErrorPack> + '_ {
        self.kinds
            .binary_search_by(|row| cmp_ignoring_case(row.name, name))
            .ok()
            .map(|index| &self.kinds[index])
            .into_iter()
            .flat_map(|row| row.packs.iter().copied())
    }

    /// The kind names that more than one pack uses, which therefore share a
    /// bit. A program can log these at boot, so a share by accident is seen.
    pub fn shared_kinds(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.kinds
            .iter()
            .filter(|row| row.packs.len() > 1)
            .map(|row| row.name)
    }

    /// Writes each kind's bit into every slot in the tree with its name.
    /// Call it once, before installing the reporter; a later call from
    /// another merge overwrites the bits.
    pub fn bind_kinds(&self) {
        for (row, bit) in self.kinds.iter().zip(1_u8..) {
            for slot in &row.slots {
                slot.bit.store(bit, Ordering::Release);
            }
        }
    }

    /// A 64-bit hash of what the program's codes, levels, and kinds mean,
    /// to compare between nodes.
    ///
    /// Titles, help, documentation links, and public text are left out, so
    /// a wording fix does not split a cluster; pack names and versions are
    /// left out, so a release that changes no code does not either. The
    /// value is the same on every platform and in every build, and does not
    /// depend on the order packs are listed: FNV-1a over fixed-width
    /// little-endian values and ASCII-lowercased names, in the layout fixed
    /// in `docs/STABILITY-1.0.md`. It detects a mismatch between nodes that
    /// trust each other; it is not a security check.
    ///
    /// One pass [est. 0.1 ms at 10,000 codes].
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        self.hash(false)
    }

    /// [`fingerprint`](Merged::fingerprint) with the wording included:
    /// titles, help, documentation links, public text and whether its owner
    /// wrote it, and the version a code was deprecated in. Two nodes that agree on this show every code
    /// the same way. A separate value, so a cluster can check meaning and
    /// text apart.
    #[must_use]
    pub fn fingerprint_with_text(&self) -> u64 {
        self.hash(true)
    }

    fn hash(&self, text: bool) -> u64 {
        let mut fnv = Fnv::new();
        fnv.bytes(if text {
            &b"define-err/pack-text/2"[..]
        } else {
            &b"define-err/pack/1"[..]
        });
        fnv.len(self.catalog.len());
        for entry in self.catalog.iter() {
            fnv.u64(entry.code.identity());
            fnv.u8(entry.category.grpc_code());
            fnv.u8(entry.severity.get());
            fnv.u64(entry.kinds.bits());
            fnv.u8(action_byte(entry.action));
            match entry.state {
                CodeState::Active => fnv.u8(0),
                CodeState::Deprecated { replacement, .. } => {
                    fnv.u8(1);
                    fnv.u64(replacement.map_or(0, Code::identity));
                }
                CodeState::Retired => fnv.u8(2),
            }
            if text {
                fnv.text(entry.title);
                fnv.text(entry.help);
                match entry.docs {
                    Some(docs) => {
                        fnv.u8(1);
                        fnv.text(docs);
                    }
                    None => fnv.u8(0),
                }
                fnv.text(entry.public);
                fnv.u8(u8::from(entry.has_own_public()));
                if let CodeState::Deprecated { since, .. } = entry.state {
                    fnv.text(since);
                }
            }
        }
        fnv.len(self.kinds.len());
        for (row, bit) in self.kinds.iter().zip(0_u8..) {
            fnv.name(row.name);
            fnv.u8(bit);
        }
        fnv.len(self.levels.len());
        for level in &self.levels {
            fnv.name(level.name);
            fnv.u8(level.severity.get());
            fnv.u8(u8::from(level.canonical));
        }
        fnv.0
    }
}

/// The fingerprint's fixed byte for each action.
#[cfg(feature = "alloc")]
const fn action_byte(action: Action) -> u8 {
    match action {
        Action::None => 0,
        Action::Retry => 1,
        Action::FixRequest => 2,
        Action::FixConfig => 3,
        Action::Operator => 4,
        Action::PageOnCall => 5,
    }
}

/// 64-bit FNV-1a, fed fixed-width little-endian values.
#[cfg(feature = "alloc")]
struct Fnv(u64);

#[cfg(feature = "alloc")]
impl Fnv {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    const fn new() -> Fnv {
        Fnv(Fnv::OFFSET)
    }

    fn u8(&mut self, byte: u8) {
        self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(Fnv::PRIME);
    }

    fn bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.u8(byte);
        }
    }

    fn u64(&mut self, value: u64) {
        self.bytes(&value.to_le_bytes());
    }

    /// A count or a length, as a `u32`.
    fn len(&mut self, len: usize) {
        self.bytes(&u32::try_from(len).unwrap_or(u32::MAX).to_le_bytes());
    }

    /// A name: its length, then its bytes lowercased.
    fn name(&mut self, name: &str) {
        self.len(name.len());
        for byte in name.bytes() {
            self.u8(byte.to_ascii_lowercase());
        }
    }

    /// Wording: its length, then its bytes as written.
    fn text(&mut self, text: &str) {
        self.len(text.len());
        self.bytes(text.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::format;

    use super::{ErrorPack, KindSlot};
    use crate::Kinds;

    static A: ErrorPack = ErrorPack::new("a", "1.0.0").with_packs(&[&B]);
    static B: ErrorPack = ErrorPack::new("b", "").with_packs(&[&A]);
    static SLOT: KindSlot = KindSlot::new("eviction");

    #[test]
    fn test_debug_prints_a_cycle_once() {
        let text = format!("{A:?}");
        assert!(text.contains(r#"packs: ["b"]"#), "{text}");
        assert_eq!(format!("{B}"), "b");
    }

    #[test]
    fn test_unbound_slot_is_none_and_bound_slot_is_its_bit() {
        assert_eq!(SLOT.get(), Kinds::NONE);
        let local = KindSlot::new("x");
        local.bit.store(4, core::sync::atomic::Ordering::Release);
        assert_eq!(local.get(), Kinds::project::<3>());
        local.bit.store(200, core::sync::atomic::Ordering::Release);
        assert_eq!(
            local.get(),
            Kinds::NONE,
            "an out-of-range byte reads as no kind"
        );
        assert!(format!("{local:?}").contains("\"x\""));
    }
}
