//! `CodeInfo::has_own_public`: set only by a written `#[public]` or
//! `with_public`, never by the category's default text.

use define_err::{code, define_errors, Category, CodeInfo, ErrorInfo};

define_errors! {
    namespace = "OWN";
    retired = [9];

    pub enum Svc {
        #[code(1, help = "Wait.")]
        #[category(Unavailable)]
        #[public("The service is down for maintenance.")]
        Written => "written",

        #[code(2, help = "Wait.")]
        #[category(Unavailable)]
        Default => "default",

        // The default's exact words, written by the owner: still the owner's.
        #[code(3, help = "Wait.")]
        #[category(Unavailable)]
        #[public("The service is unavailable. Try again later.")]
        SameWords => "same words",

        #[code(4, help = "No category.")]
        Plain => "plain",
    }
}

define_errors! {
    namespace = "FWD";

    pub enum Outer {
        // Forwards to the inner error: its entry, and its mark, are the inner's.
        #[code(1, help = "See the inner error.")]
        #[public("Outer text.")]
        Wrapped(#[from] inner: Svc) => transparent,

        // An inner error without `ErrorInfo`: the variant's own entry.
        #[code(2, help = "See the formatting error.")]
        #[category(Unavailable)]
        Fmt(#[from] inner: core::fmt::Error) => transparent,
    }
}

fn entry(n: u32) -> &'static CodeInfo {
    Svc::CATALOG.iter().find(|e| e.code.number() == n).unwrap()
}

#[test]
fn test_written_public_is_marked() {
    assert!(entry(1).has_own_public());
    assert_eq!(entry(1).public, "The service is down for maintenance.");
    assert!(Svc::Written.code_info().unwrap().has_own_public());
}

#[test]
fn test_default_public_is_not_marked() {
    assert!(!entry(2).has_own_public());
    assert_eq!(
        entry(2).public,
        Category::Unavailable.default_public_message()
    );
    assert!(!entry(4).has_own_public());
    assert_eq!(entry(4).public, Category::Unknown.default_public_message());
}

#[test]
fn test_default_words_written_by_the_owner_are_marked() {
    assert_eq!(entry(3).public, entry(2).public);
    assert!(entry(3).has_own_public());
}

#[test]
fn test_retired_entry_is_not_marked() {
    assert!(entry(9).state == define_err::CodeState::Retired);
    assert!(!entry(9).has_own_public());
}

#[test]
fn test_forwarded_variant_reports_the_inner_entry() {
    let marked = Outer::Wrapped(Svc::Written);
    assert_eq!(marked.code_info().unwrap().code, code!("OWN", 1));
    assert!(marked.code_info().unwrap().has_own_public());

    // The outer variant's own `#[public]` is not claimed for an inner entry
    // that has none.
    let unmarked = Outer::Wrapped(Svc::Default);
    assert_eq!(unmarked.code_info().unwrap().code, code!("OWN", 2));
    assert!(!unmarked.code_info().unwrap().has_own_public());

    let own = Outer::Fmt(core::fmt::Error);
    assert_eq!(own.code_info().unwrap().code, code!("FWD", 2));
    assert!(!own.code_info().unwrap().has_own_public());

    // With `std`, `io::Error` implements `ErrorInfo` with no entry; the
    // variant forwards that, as every forwarded method does.
    define_errors! {
        namespace = "IOF";
        pub enum Wrapper {
            #[code(1, help = "See the I/O error.")]
            #[public("Own text.")]
            Io(#[from] inner: std::io::Error) => transparent,
        }
    }
    let io = Wrapper::Io(std::io::Error::other("disk"));
    if cfg!(feature = "std") {
        assert!(io.code_info().is_none());
    } else {
        // Without `std`, `io::Error` has no `ErrorInfo`: the variant's own
        // entry, with its own mark.
        assert!(io.code_info().unwrap().has_own_public());
    }
    assert!(Wrapper::CATALOG[0].has_own_public());
}

#[test]
fn test_with_public_and_with_category_order() {
    const BASE: CodeInfo = CodeInfo::new(code!("APP", 1), "Busy", "Wait.");
    assert!(!BASE.has_own_public());

    const AFTER: CodeInfo = BASE
        .with_category(Category::Unavailable)
        .with_public("Own words.");
    assert!(AFTER.has_own_public());
    assert_eq!(AFTER.public, "Own words.");

    // The category puts its default text back, and with it the mark.
    const BEFORE: CodeInfo = BASE
        .with_public("Own words.")
        .with_category(Category::Unavailable);
    assert!(!BEFORE.has_own_public());
    assert_eq!(
        BEFORE.public,
        Category::Unavailable.default_public_message()
    );
}
