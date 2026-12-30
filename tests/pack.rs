//! Error packs: the tree walk, each merge conflict by name, kind binding, and
//! the fingerprint (PCK-01 to PCK-05, dev/PLAN.md D-104, D-107).

#![cfg(feature = "alloc")]

use define_err::pack::{self, ErrorPack, KindSlot, PackError};
use define_err::{
    code, define_errors, namespace, Action, CodeInfo, CodeState, Kinds, LevelNames, Severity,
};

define_errors! {
    namespace = "PAGE";

    pub enum PageError {
        #[code(1, help = "Raise pool.pages or lower the load.")]
        #[category(ResourceExhausted)]
        PoolExhausted => "buffer pool exhausted",
        #[code(2, help = "Check the file.")]
        Torn => "torn page",
    }
}

define_errors! {
    namespace = "STORE";

    pub enum StoreError {
        #[code(1, help = "Retry the write.")]
        Busy => "store busy",
    }
}

const NONE: LevelNames = LevelNames::new(&[]);

// A tree with a shared sub-pack and a cycle: STORE and NET both list PAGE,
// and PAGE lists STORE back.
static PAGE_EVICTION: KindSlot = KindSlot::new("eviction");
static PAGE: ErrorPack = ErrorPack::new("page", "1.2.0")
    .with_namespaces(&[namespace!("PAGE")])
    .with_catalogs(&[PageError::CATALOG])
    .with_levels(LevelNames::new(&[("page-fault", Severity::ERROR)]))
    .with_kinds(&[&PAGE_EVICTION])
    .with_packs(&[&STORE]);
static STORE_EVICTION: KindSlot = KindSlot::new("Eviction");
static STORE_COMPACTION: KindSlot = KindSlot::new("compaction");
static STORE: ErrorPack = ErrorPack::new("store", "0.4.0")
    .with_namespaces(&[namespace!("STORE")])
    .with_catalogs(&[StoreError::CATALOG])
    .with_kinds(&[&STORE_EVICTION, &STORE_COMPACTION])
    .with_packs(&[&PAGE]);
static NET: ErrorPack = ErrorPack::new("net", "2.0.0")
    .with_namespaces(&[namespace!("NET")])
    .with_packs(&[&PAGE]);

#[test]
fn test_merge_walks_each_pack_once_depth_first() {
    let merged = pack::merge(NONE, &[&NET, &STORE, &NET]).unwrap();
    let names: Vec<&str> = merged.packs().map(|p| p.name).collect();
    assert_eq!(names, ["net", "page", "store"]);
    assert_eq!(merged.catalog().len(), 3);
    assert_eq!(
        merged.owner(namespace!("STORE")).map(|p| p.name),
        Some("store")
    );
    assert_eq!(
        merged.owner(namespace!("NET", width = 6)).map(|p| p.name),
        Some("net")
    );
    assert!(merged.owner(namespace!("DB")).is_none());
}

#[test]
fn test_namespace_claimed_names_both_packs() {
    static CACHE: ErrorPack =
        ErrorPack::new("cache", "0.4.1").with_namespaces(&[namespace!("PAGE", width = 5)]);
    let err = pack::merge(NONE, &[&PAGE, &CACHE]).unwrap_err();
    match err {
        PackError::NamespaceClaimed {
            namespace,
            first,
            second,
        } => {
            assert_eq!(namespace, namespace!("PAGE"));
            assert_eq!((first.name, second.name), ("page", "cache"));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        err.to_string(),
        "namespace PAGE is claimed by page 1.2.0 and by cache 0.4.1; give one of them its own namespace"
    );
}

#[test]
fn test_a_pack_may_list_its_own_namespace_twice() {
    static TWICE: ErrorPack =
        ErrorPack::new("twice", "1.0.0").with_namespaces(&[namespace!("TW"), namespace!("TW")]);
    assert!(pack::merge(NONE, &[&TWICE]).is_ok());
}

#[test]
fn test_foreign_code_names_the_pack() {
    // A catalog re-exported by a package that does not own its namespace.
    static CACHE: ErrorPack = ErrorPack::new("cache", "0.4.1")
        .with_namespaces(&[namespace!("CACHE")])
        .with_catalogs(&[PageError::CATALOG]);
    let err = pack::merge(NONE, &[&CACHE]).unwrap_err();
    assert!(matches!(err, PackError::ForeignCode { pack, .. } if pack.name == "cache"));
    assert_eq!(
        err.to_string(),
        "code PAGE-0001 is in the catalog of cache 0.4.1, which does not claim namespace PAGE"
    );
}

#[test]
fn test_duplicate_code_across_packs() {
    const ONE: &[CodeInfo] = &[CodeInfo::new(code!("DUP", 1), "a", "a").with_type_name("A::X")];
    const TWO: &[CodeInfo] = &[CodeInfo::new(code!("DUP", 1), "b", "b").with_type_name("B::Y")];
    static ONE_PACK: ErrorPack = ErrorPack::new("one", "1.0.0")
        .with_namespaces(&[namespace!("DUP")])
        .with_catalogs(&[ONE, TWO]);
    let err = pack::merge(NONE, &[&ONE_PACK]).unwrap_err();
    assert!(matches!(err, PackError::DuplicateCode(d) if d.first == "A::X" && d.second == "B::Y"));
    assert!(err
        .to_string()
        .starts_with("code DUP-0001 is defined twice: by A::X and by B::Y"));
}

#[test]
fn test_rules_apply_in_order() {
    // Both a namespace claimed twice and a duplicate code: rule 1 is named.
    static LEFT: ErrorPack = ErrorPack::new("left", "1.0.0")
        .with_namespaces(&[namespace!("PAGE")])
        .with_catalogs(&[PageError::CATALOG]);
    static RIGHT: ErrorPack = ErrorPack::new("right", "1.0.0")
        .with_namespaces(&[namespace!("PAGE")])
        .with_catalogs(&[PageError::CATALOG]);
    assert!(matches!(
        pack::merge(NONE, &[&LEFT, &RIGHT]),
        Err(PackError::NamespaceClaimed { .. })
    ));
}

#[test]
fn test_level_names_alias_and_clash() {
    const LEVELS: LevelNames =
        LevelNames::new(&[("minor", Severity::WARNING), ("major", Severity::ERROR)]);
    let merged = pack::merge(LEVELS, &[&PAGE]).unwrap();
    assert_eq!(merged.severity_of("PAGE-FAULT"), Some(Severity::ERROR));
    assert_eq!(merged.severity_of("minor"), Some(Severity::WARNING));
    assert_eq!(merged.severity_of("none"), None);
    assert_eq!(merged.name_of(Severity::ERROR), Some("major"));
    assert_eq!(
        merged.name_of(Severity::CRITICAL),
        Some("major"),
        "nearest lower, canonical only"
    );

    // The same name at the same point is an alias, not a clash.
    const SAME: LevelNames = LevelNames::new(&[("Page-Fault", Severity::ERROR)]);
    assert!(pack::merge(SAME, &[&PAGE]).is_ok());

    // Program against pack.
    const CLASH: LevelNames = LevelNames::new(&[("page-fault", Severity::FATAL)]);
    let err = pack::merge(CLASH, &[&PAGE]).unwrap_err();
    assert!(matches!(
        err,
        PackError::LevelClash { first: Severity::FATAL, second: Severity::ERROR, first_pack: None, second_pack: Some(p), .. }
            if p.name == "page"
    ));
    assert_eq!(
        err.to_string(),
        "level name page-fault means FATAL in the program and ERROR in page 1.2.0; rename one"
    );

    // Pack against pack.
    static OTHER: ErrorPack = ErrorPack::new("other", "3.0.0")
        .with_levels(LevelNames::new(&[("PAGE-FAULT", Severity::WARNING)]));
    let err = pack::merge(NONE, &[&PAGE, &OTHER]).unwrap_err();
    assert_eq!(
        err.to_string(),
        "level name PAGE-FAULT means ERROR in page 1.2.0 and WARNING in other 3.0.0; rename one"
    );
}

#[test]
fn test_kinds_get_sorted_bits_and_shares_are_listed() {
    let merged = pack::merge(NONE, &[&NET]).unwrap();
    let kinds: Vec<(&str, Kinds)> = merged.kinds().collect();
    assert_eq!(
        kinds,
        [
            ("compaction", Kinds::project::<0>()),
            ("eviction", Kinds::project::<1>())
        ]
    );
    assert_eq!(merged.kind("EVICTION"), Some(Kinds::project::<1>()));
    assert_eq!(merged.kind("missing"), None);
    let users: Vec<&str> = merged.kind_packs("eviction").map(|p| p.name).collect();
    assert_eq!(users, ["page", "store"]);
    assert_eq!(merged.shared_kinds().collect::<Vec<_>>(), ["eviction"]);
    assert_eq!(merged.kind_packs("missing").count(), 0);
}

#[test]
fn test_bind_kinds_writes_every_slot_with_the_name() {
    static A: KindSlot = KindSlot::new("spill");
    static B: KindSlot = KindSlot::new("SPILL");
    static C: KindSlot = KindSlot::new("audit-trail");
    static UNLISTED: KindSlot = KindSlot::new("spill");
    static P: ErrorPack = ErrorPack::new("p", "1").with_kinds(&[&A, &C]);
    static Q: ErrorPack = ErrorPack::new("q", "1").with_kinds(&[&B]);
    let merged = pack::merge(NONE, &[&P, &Q]).unwrap();
    assert_eq!(A.get(), Kinds::NONE, "merge alone binds nothing");
    merged.bind_kinds();
    assert_eq!(C.get(), Kinds::project::<0>());
    assert_eq!(A.get(), Kinds::project::<1>());
    assert_eq!(B.get(), Kinds::project::<1>());
    assert_eq!(
        UNLISTED.get(),
        Kinds::NONE,
        "a slot outside the tree is untouched"
    );
}

#[test]
fn test_too_many_kinds() {
    const NAMES: [&str; 33] = [
        "k00", "k01", "k02", "k03", "k04", "k05", "k06", "k07", "k08", "k09", "k10", "k11", "k12",
        "k13", "k14", "k15", "k16", "k17", "k18", "k19", "k20", "k21", "k22", "k23", "k24", "k25",
        "k26", "k27", "k28", "k29", "k30", "k31", "k32",
    ];
    let slots: &'static [KindSlot] = Box::leak(NAMES.iter().map(|&n| KindSlot::new(n)).collect());
    let refs: &'static [&'static KindSlot] = Box::leak(slots.iter().collect());
    let full: &'static ErrorPack = Box::leak(Box::new(
        ErrorPack::new("full", "1").with_kinds(&refs[..32]),
    ));
    assert_eq!(pack::merge(NONE, &[full]).unwrap().kinds().count(), 32);
    let over: &'static ErrorPack =
        Box::leak(Box::new(ErrorPack::new("over", "1").with_kinds(refs)));
    let err = pack::merge(NONE, &[over]).unwrap_err();
    assert!(matches!(err, PackError::TooManyKinds { names: 33 }));
    assert_eq!(
        err.to_string(),
        "the packs name 33 project kinds, and a mask holds 32"
    );
}

#[test]
fn test_fingerprint_ignores_order_and_wording_but_not_meaning() {
    const WORDED: &[CodeInfo] = &[CodeInfo::new(code!("FP", 1), "Timeout", "Raise the limit.")];
    const REWORDED: &[CodeInfo] = &[CodeInfo::new(
        code!("FP", 1),
        "Timed out",
        "Raise pool.size.",
    )];
    const GRAVER: &[CodeInfo] =
        &[CodeInfo::new(code!("FP", 1), "Timeout", "Raise the limit.")
            .with_severity(Severity::FATAL)];
    static WORDED_PACK: ErrorPack = ErrorPack::new("fp", "1.0.0")
        .with_namespaces(&[namespace!("FP")])
        .with_catalogs(&[WORDED]);
    static REWORDED_PACK: ErrorPack = ErrorPack::new("fp", "1.0.1")
        .with_namespaces(&[namespace!("FP")])
        .with_catalogs(&[REWORDED]);
    static GRAVER_PACK: ErrorPack = ErrorPack::new("fp", "1.1.0")
        .with_namespaces(&[namespace!("FP")])
        .with_catalogs(&[GRAVER]);

    let base = pack::merge(NONE, &[&WORDED_PACK, &NET]).unwrap();
    let swapped = pack::merge(NONE, &[&NET, &WORDED_PACK]).unwrap();
    let reworded = pack::merge(NONE, &[&REWORDED_PACK, &NET]).unwrap();
    let graver = pack::merge(NONE, &[&GRAVER_PACK, &NET]).unwrap();

    assert_eq!(base.fingerprint(), swapped.fingerprint(), "list order");
    assert_eq!(
        base.fingerprint_with_text(),
        swapped.fingerprint_with_text()
    );
    assert_eq!(base.fingerprint(), reworded.fingerprint(), "wording");
    assert_ne!(
        base.fingerprint_with_text(),
        reworded.fingerprint_with_text()
    );
    assert_ne!(base.fingerprint(), graver.fingerprint(), "severity");
    assert_ne!(base.fingerprint(), base.fingerprint_with_text());

    const LEVELS: LevelNames = LevelNames::new(&[("major", Severity::ERROR)]);
    let levelled = pack::merge(LEVELS, &[&WORDED_PACK, &NET]).unwrap();
    assert_ne!(base.fingerprint(), levelled.fingerprint(), "levels");
}

/// The byte layout of `docs/STABILITY-1.0.md`, fixed: a change here splits
/// every cluster in a rolling upgrade.
#[test]
fn test_fingerprint_golden() {
    const GOLDEN: &[CodeInfo] = &[
        CodeInfo::new(code!("GD", 1), "Timeout", "Raise the limit.")
            .with_docs("https://docs.example.com/{code}")
            .with_kinds(Kinds::ERROR)
            .with_action(Action::Retry),
        CodeInfo::new(code!("GD", 2), "Old", "Use GD-0001.").with_state(CodeState::Deprecated {
            since: "1.1.0",
            replacement: Some(code!("GD", 1)),
        }),
        CodeInfo::new(code!("GD", 3), "", "").with_state(CodeState::Retired),
    ];
    static GD_KIND: KindSlot = KindSlot::new("Spill");
    static GD: ErrorPack = ErrorPack::new("gd", "1.0.0")
        .with_namespaces(&[namespace!("GD")])
        .with_catalogs(&[GOLDEN])
        .with_levels(LevelNames::new(&[("Page-Fault", Severity::ERROR)]))
        .with_kinds(&[&GD_KIND]);
    const LEVELS: LevelNames =
        LevelNames::new(&[("major", Severity::ERROR), ("minor", Severity::WARNING)]);

    let merged = pack::merge(LEVELS, &[&GD]).unwrap();
    assert_eq!(merged.fingerprint(), 0x0959_539d_5008_8c46);
    assert_eq!(merged.fingerprint_with_text(), 0xce90_e935_cacb_7168);
}
