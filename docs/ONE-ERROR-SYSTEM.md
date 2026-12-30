# One error system

How many packages, each with its own errors, end up reporting into one place. The verbs and the reporter are specified in [`FACADE.md`](./FACADE.md) and [`API.md`](./API.md#reporting-facade); this guide is the picture around them.

## The idea

A library never owns the error system. It defines its errors, gives them codes in its own namespace, and reports what happens through four verbs: `report`, `warn`, `notice`, and `trigger`. It does not know or care where those reports go.

The program decides. At boot, first thing in `main`, it installs one reporter. From then on every report from every package, from every thread, lands in that one reporter. It can print, count, filter, forward to listeners and sinks, or send records across the network to a central service.

So a program built from ten packages has one error system, not ten. No package has to agree with another on anything except one rule: each owns its namespace. Codes are plain values (`PAGE-0001`), so they mean the same thing in every package, every process, and every node, with no registry and no translation.

## The picture

```mermaid
flowchart LR
    subgraph program["The program (one binary)"]
        direction LR
        subgraph page["page package<br/>namespace PAGE<br/>pack: page::ERRORS"]
            p1["report(&err)<br/>warn!(...)"]
        end
        subgraph store["store package<br/>namespace STORE<br/>pack: store::ERRORS"]
            s1["report(&err)<br/>notice(...)"]
        end
        subgraph net["net package<br/>namespace NET<br/>pack: net::ERRORS"]
            n1["report(&err)<br/>trigger(SECURITY, ...)"]
        end
        boot["main(), at boot:<br/>merge the packs<br/>install one reporter"]
        reporter(["the one reporter"])
        p1 --> reporter
        s1 --> reporter
        n1 --> reporter
        boot -. installs .-> reporter
    end
    reporter --> listeners["listeners<br/>(filters by level and kind)"]
    listeners --> sinks["sinks<br/>console, file, JSON, metrics"]
    reporter -. later: records over the network .-> central[("central error service<br/>one view of every node")]
```

The same picture in text:

```
 page package (PAGE) ---- report / warn! ----\
 store package (STORE) -- report / notice ----+--> the one reporter --> listeners --> sinks
 net package (NET) ------ report / trigger ---/          ^                  
                                                        |                  \--> central service
 main(), at boot: merge the packs, install the reporter /                       (across nodes, later)
```

Each package exports a pack that names its namespaces, its code catalogs, its level names, and its project kinds. The program merges the packs at boot, which is where every conflict is found. After that the packs play no part: reporting never looks at them.

## Before anything is installed

Until the program installs a reporter, every verb is one atomic load and returns. Nothing is formatted, nothing is allocated, nothing is locked. So a library reports freely, in tests, in tools, and in programs that never install anything, and pays almost nothing for it [measured: 0.2 to 0.4 ns a call, [`PERFORMANCE.md`](./PERFORMANCE.md)].

Warnings raised before installation are not used up: a `warn!` call site that fired early still delivers the first time it fires after the reporter is in.

Once a reporter is installed, the reporting path still takes no lock: each verb reads the control word, the filters, and the reporter, and calls it. An event that a filter drops allocates nothing. `benches/contention.rs` measures the verbs from one thread up to every core.

## Setting it up

With define-err alone, today:

```rust
static REPORTER: MyReporter = MyReporter;

fn main() {
    if let Err(err) = define_err::set_reporter(&REPORTER) {
        eprintln!("{err}");
        std::process::exit(70);
    }
    // the whole program runs after this line
}
```

Checking the codes of every package at boot, today:

```rust
use define_err::catalog::Catalog;

let codes = Catalog::new(&[page::PageError::CATALOG, store::StoreError::CATALOG, net::NetError::CATALOG])?;
```

With packs (since `0.11`; see [`API.md`](./API.md#error-packs)), the program lists only the packages it uses directly, and each pack brings its own sub-packages:

```rust
use define_err::{pack, LevelNames, Severity};

const LEVELS: LevelNames = LevelNames::new(&[("minor", Severity::WARNING), ("major", Severity::ERROR)]);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let merged = pack::merge(LEVELS, &[&store::ERRORS, &net::ERRORS])?;  // store brings page with it
    for name in merged.shared_kinds() {
        eprintln!("kind {name} is used by more than one package");  // one name, one bit
    }
    merged.bind_kinds();
    define_err::set_reporter(&REPORTER)?;
    // ...
    Ok(())
}
```

With error-suite (coming), the same in one call, which also installs the reporter and starts the error service when that feature is on:

```rust
use error_suite as error;

fn main() -> Result<(), error::BootError> {
    error::Suite::builder()
        .pack(store::ERRORS)
        .pack(net::ERRORS)
        .levels(LEVELS)
        .install()?;
    // ...
    Ok(())
}
```

## The checks at boot

The merge refuses to start a program whose packages disagree. Each refusal names both sides and says what to change. Nothing here is checked per event: once the merge has passed, it is never repeated.

Two packages claim one namespace:

```
namespace PAGE is claimed by page 1.2.0 and by cache 0.4.1; give one of them its own namespace
```

One code is defined twice:

```
code PAGE-0001 is defined twice: by PageError::PoolExhausted and by CacheError::Full; give one crate its own namespace
```

A package ships a code in a namespace it does not own:

```
code PAGE-0001 is in the catalog of cache 0.4.1, which does not claim namespace PAGE
```

One level name means two different levels:

```
level name page-fault means FATAL in the program and ERROR in page 1.2.0; rename one
```

The packages name more project kinds than a mask holds:

```
the packs name 33 project kinds, and a mask holds 32
```

A second reporter is installed:

```
a reporter is already installed (at src/main.rs:12:5); install it once, at start-up
```

Two versions of one package in a build are two packs, so they meet the namespace check above, and the error names both versions.

## If you write a library

- Define your errors with `define_errors!` and give them a namespace of your own.
- Report through the verbs. Never install a reporter: that is the program's decision, and the slot is write-once, so a library that installs one takes the choice away from every program that uses it.
- Export one pack, `pub static ERRORS: ErrorPack`, that names your namespaces, your catalogs, your level names, your project kinds, and the packs of the packages you use. That is the only line of setup a library has.
- Name project kinds with a `KindSlot`, not a fixed bit, so the program can give every package's kinds bits that never collide. Two packages that use one name share one kind; the program sees every such name in `shared_kinds`.
- Add a slot kind when you report (`report_with`, `trigger`). A catalog is fixed when it is compiled, so `#[kinds(...)]` cannot name a slot: a code that needs a project kind in its catalog keeps a fixed bit, and its program does not merge kinds.

## If you write an application

- Install once, first thing in `main`, before any library code runs, and treat a failure as a fatal boot error.
- List the packs of the packages you use directly; their own sub-packages come with them.
- Set your level names once. Package level names become aliases for the same points on the severity scale.
- On a cluster, compare each node's pack fingerprint (`Merged::fingerprint`) with the central one, so a node built from different packages is found during a rolling upgrade instead of mislabeling its reports.
