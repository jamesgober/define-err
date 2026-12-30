//! Every format flag in a plain message, beside thiserror itself: a field
//! named in the string must format exactly as thiserror formats it.

#![allow(clippy::approx_constant)]

mod theirs {
    #[derive(Debug, thiserror::Error)]
    pub enum F {
        #[error("[{n}] [{n:?}] [{n:>6}] [{n:<6}] [{n:^6}] [{n:*^7}] [{n:06}] [{n:+}] [{n:x}] [{n:#x}] [{n:X}] [{n:#X}] [{n:o}] [{n:#o}] [{n:b}] [{n:#b}] [{n:#010x}] [{n:e}] [{n:E}]")]
        Int { n: i32 },
        #[error("[{v}] [{v:.2}] [{v:9.3}] [{v:+.1}] [{v:e}] [{v:E}] [{v:<9}] [{v:09.2}]")]
        Float { v: f64 },
        #[error("[{s}] [{s:?}] [{s:>8}] [{s:.2}] [{s:-^9.3}]")]
        Text { s: String },
        #[error("[{list:?}] [{list:#?}]")]
        Debug { list: Vec<u8> },
        #[error("[{n:>width$}] [{v:.prec$}] [{v:width$.prec$}]")]
        Counts {
            n: i32,
            v: f64,
            width: usize,
            prec: usize,
        },
        #[error("[{ptr:p}] [{ptr:?}] [{ptr:>24p}]")]
        Pointer { ptr: *const u8 },
        #[error("[{r:p}]")]
        RefPointer { r: &'static u8 },
        #[error("[{0}] [{0:>5}] [{1:.1}] [{0:#x}]")]
        Tuple(u32, f32),
    }
}

define_err::define_errors! {
    pub enum F {
        Int { n: i32 } => "[{n}] [{n:?}] [{n:>6}] [{n:<6}] [{n:^6}] [{n:*^7}] [{n:06}] [{n:+}] [{n:x}] [{n:#x}] [{n:X}] [{n:#X}] [{n:o}] [{n:#o}] [{n:b}] [{n:#b}] [{n:#010x}] [{n:e}] [{n:E}]",
        Float { v: f64 } => "[{v}] [{v:.2}] [{v:9.3}] [{v:+.1}] [{v:e}] [{v:E}] [{v:<9}] [{v:09.2}]",
        Text { s: String } => "[{s}] [{s:?}] [{s:>8}] [{s:.2}] [{s:-^9.3}]",
        Debug { list: Vec<u8> } => "[{list:?}] [{list:#?}]",
        Counts { n: i32, v: f64, width: usize, prec: usize } => "[{n:>width$}] [{v:.prec$}] [{v:width$.prec$}]",
        Pointer { ptr: *const u8 } => "[{ptr:p}] [{ptr:?}] [{ptr:>24p}]",
        RefPointer { r: &'static u8 } => "[{r:p}]",
        Tuple(a: u32, b: f32) => "[{a}] [{a:>5}] [{b:.1}] [{a:#x}]",
    }
}

static BYTE: u8 = 7;

#[test]
fn test_every_flag_matches_thiserror() {
    let p: *const u8 = &BYTE;
    let cases: [(String, String); 8] = [
        (
            theirs::F::Int { n: -42 }.to_string(),
            F::Int { n: -42 }.to_string(),
        ),
        (
            theirs::F::Float { v: 3.14159 }.to_string(),
            F::Float { v: 3.14159 }.to_string(),
        ),
        (
            theirs::F::Text { s: "hello".into() }.to_string(),
            F::Text { s: "hello".into() }.to_string(),
        ),
        (
            theirs::F::Debug { list: vec![1, 2] }.to_string(),
            F::Debug { list: vec![1, 2] }.to_string(),
        ),
        (
            theirs::F::Counts {
                n: 5,
                v: 2.0 / 3.0,
                width: 7,
                prec: 3,
            }
            .to_string(),
            F::Counts {
                n: 5,
                v: 2.0 / 3.0,
                width: 7,
                prec: 3,
            }
            .to_string(),
        ),
        (
            theirs::F::Pointer { ptr: p }.to_string(),
            F::Pointer { ptr: p }.to_string(),
        ),
        (
            theirs::F::RefPointer { r: &BYTE }.to_string(),
            F::RefPointer { r: &BYTE }.to_string(),
        ),
        (
            theirs::F::Tuple(255, 1.25).to_string(),
            F::Tuple(255, 1.25).to_string(),
        ),
    ];
    for (theirs, ours) in &cases {
        assert_eq!(ours, theirs);
    }
    // The pointer is the field's own value, not where the field is stored.
    assert_eq!(
        F::Pointer { ptr: p }.to_string(),
        format!("[{p:p}] [{p:?}] [{p:>24p}]")
    );
}
