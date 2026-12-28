//! The judge's own holder of the checkers of its store's events, for a
//! materializer, which runs where no open store is there to ask: while
//! LiveStore opens the store, in a replay in memory, and in the WebAssembly
//! module. A reader of an open store gives that store's holder in its place.
//! Each checker is weir's
//! (weir-instance-holds-the-one-check-of-a-value-against-its-version),
//! built at the first event of its name and held for each later one.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use weir_instance::{Checker, Checkers, Refused};

/// The checkers built so far, each by its event's name. A name whose
/// checker is refused is held nowhere, so names of no event do not make it
/// grow.
pub struct Held {
    build: fn(&str) -> Result<Checker, Refused>,
    held: Mutex<BTreeMap<String, Arc<Checker>>>,
}

impl Held {
    /// Holds no checker yet, and builds each by `build`.
    pub fn new(build: fn(&str) -> Result<Checker, Refused>) -> Held {
        Held {
            build,
            held: Mutex::default(),
        }
    }
}

impl Checkers for Held {
    /// The checker of `name`, built here where none is held. It builds
    /// under the lock, so a name that two threads meet first is built once.
    fn checker(&self, name: &str) -> Result<Arc<Checker>, Refused> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(checker) = held.get(name) {
            return Ok(checker.clone());
        }
        let checker = Arc::new((self.build)(name)?);
        held.insert(name.to_owned(), checker.clone());
        Ok(checker)
    }
}

/// The holder of this process, which the materializers use.
pub fn own() -> &'static Held {
    static OWN: LazyLock<Held> = LazyLock::new(|| Held::new(crate::events::checker));
    &OWN
}

/// The holder of the checkers of the entries' definitions, each by its
/// event's name, which the check of a new entry alone uses
/// ([`crate::entry::fields_not_known`]). No materializer does.
pub(crate) fn definitions() -> &'static Held {
    static DEFINITIONS: LazyLock<Held> =
        LazyLock::new(|| Held::new(crate::entry::definition_checker));
    &DEFINITIONS
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::entry::Event;

    /// Two events of one name are read by one checker, and a name of no
    /// event is refused and held nowhere.
    #[test]
    fn each_checker_is_built_once() {
        static BUILT: AtomicUsize = AtomicUsize::new(0);
        fn counted(name: &str) -> Result<Checker, Refused> {
            BUILT.fetch_add(1, Ordering::Relaxed);
            crate::events::checker(name)
        }
        let held = Held::new(counted);
        for signed in [r#"{"act":"withdrawn"}"#, r#"{"act":"withdrawn","at":2}"#] {
            let event = Event::of(signed, None, &[]);
            assert_eq!(
                Event::read(&event.name, &event.args(), &held),
                Ok(event.clone())
            );
        }
        assert_eq!(BUILT.load(Ordering::Relaxed), 1);

        let args = serde_json::json!({});
        for _ in 0..2 {
            assert_eq!(
                Event::read("v99.Example", &args, &held),
                Err("its event v99.Example is none of boom's schema".to_owned())
            );
        }
        assert_eq!(held.held.lock().unwrap().len(), 1);
    }
}
