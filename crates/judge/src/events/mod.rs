// Written by `weir schema gen` from versions 1, 2, 3, 5, 6, 7 and 8 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
pub mod v2;
pub mod v3;
pub mod v5;
pub mod v6;
pub mod v7;
pub mod v8;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1, 2, 3, 5, 6, 7, 8];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.Accepted",
    "v1.Appended",
    "v1.Approved",
    "v1.Noted",
    "v1.Proposed",
    "v1.Recorded",
    "v1.Registered",
    "v1.Rejected",
    "v1.RepositorySet",
    "v1.Sent",
    "v1.Withdrawn",
    "v2.Accepted",
    "v2.KeyAdded",
    "v2.KeyRemoved",
    "v2.Rejected",
    "v3.Recorded",
    "v5.Proposed",
    "v6.IntentAnswered",
    "v6.IntentCanceled",
    "v6.IntentMarkedDone",
    "v6.IntentProposed",
    "v6.IntentReopened",
    "v7.IntentAnswered",
    "v7.Proposed",
    "v7.RepositorySet",
    "v8.Deprecated",
    "v8.Proposed",
    "v8.RepositorySet",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[
    v1::SCHEMA,
    v2::SCHEMA,
    v3::SCHEMA,
    v5::SCHEMA,
    v6::SCHEMA,
    v7::SCHEMA,
    v8::SCHEMA,
];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
/// Builds the checker of `name`, `v<N>.<Name>`, as weir's one check
/// builds it: it holds any number of values to the file and builds
/// nothing more. The caller keeps it. A name of no event is refused.
pub fn checker(
    name: &str,
) -> ::std::result::Result<::weir_instance::Checker, ::weir_instance::Refused> {
    ::weir_instance::checker(SCHEMA, name)
}
/// The name `v<N>.<Name>` of each event marked skippable, by
/// version and then by name: a reader that does not know one of
/// these events may pass over it. Every other event is critical,
/// and a reader that does not know it stops at it.
pub const SKIPPABLE: &[&str] = &[];
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    Accepted(v1::Accepted),
    Appended(v1::Appended),
    Approved(v1::Approved),
    Noted(v1::Noted),
    Proposed(v1::Proposed),
    Recorded(v1::Recorded),
    Registered(v1::Registered),
    Rejected(v1::Rejected),
    RepositorySet(v1::RepositorySet),
    Sent(v1::Sent),
    Withdrawn(v1::Withdrawn),
    V2Accepted(v2::Accepted),
    KeyAdded(v2::KeyAdded),
    KeyRemoved(v2::KeyRemoved),
    V2Rejected(v2::Rejected),
    V3Recorded(v3::Recorded),
    V5Proposed(v5::Proposed),
    IntentAnswered(v6::IntentAnswered),
    IntentCanceled(v6::IntentCanceled),
    IntentMarkedDone(v6::IntentMarkedDone),
    IntentProposed(v6::IntentProposed),
    IntentReopened(v6::IntentReopened),
    V7IntentAnswered(v7::IntentAnswered),
    V7Proposed(v7::Proposed),
    V7RepositorySet(v7::RepositorySet),
    Deprecated(v8::Deprecated),
    V8Proposed(v8::Proposed),
    V8RepositorySet(v8::RepositorySet),
}
impl ::std::convert::From<v1::Accepted> for Event {
    fn from(event: v1::Accepted) -> Self {
        Event::Accepted(event)
    }
}
impl ::std::convert::From<v1::Appended> for Event {
    fn from(event: v1::Appended) -> Self {
        Event::Appended(event)
    }
}
impl ::std::convert::From<v1::Approved> for Event {
    fn from(event: v1::Approved) -> Self {
        Event::Approved(event)
    }
}
impl ::std::convert::From<v1::Noted> for Event {
    fn from(event: v1::Noted) -> Self {
        Event::Noted(event)
    }
}
impl ::std::convert::From<v1::Proposed> for Event {
    fn from(event: v1::Proposed) -> Self {
        Event::Proposed(event)
    }
}
impl ::std::convert::From<v1::Recorded> for Event {
    fn from(event: v1::Recorded) -> Self {
        Event::Recorded(event)
    }
}
impl ::std::convert::From<v1::Registered> for Event {
    fn from(event: v1::Registered) -> Self {
        Event::Registered(event)
    }
}
impl ::std::convert::From<v1::Rejected> for Event {
    fn from(event: v1::Rejected) -> Self {
        Event::Rejected(event)
    }
}
impl ::std::convert::From<v1::RepositorySet> for Event {
    fn from(event: v1::RepositorySet) -> Self {
        Event::RepositorySet(event)
    }
}
impl ::std::convert::From<v1::Sent> for Event {
    fn from(event: v1::Sent) -> Self {
        Event::Sent(event)
    }
}
impl ::std::convert::From<v1::Withdrawn> for Event {
    fn from(event: v1::Withdrawn) -> Self {
        Event::Withdrawn(event)
    }
}
impl ::std::convert::From<v2::Accepted> for Event {
    fn from(event: v2::Accepted) -> Self {
        Event::V2Accepted(event)
    }
}
impl ::std::convert::From<v2::KeyAdded> for Event {
    fn from(event: v2::KeyAdded) -> Self {
        Event::KeyAdded(event)
    }
}
impl ::std::convert::From<v2::KeyRemoved> for Event {
    fn from(event: v2::KeyRemoved) -> Self {
        Event::KeyRemoved(event)
    }
}
impl ::std::convert::From<v2::Rejected> for Event {
    fn from(event: v2::Rejected) -> Self {
        Event::V2Rejected(event)
    }
}
impl ::std::convert::From<v3::Recorded> for Event {
    fn from(event: v3::Recorded) -> Self {
        Event::V3Recorded(event)
    }
}
impl ::std::convert::From<v5::Proposed> for Event {
    fn from(event: v5::Proposed) -> Self {
        Event::V5Proposed(event)
    }
}
impl ::std::convert::From<v6::IntentAnswered> for Event {
    fn from(event: v6::IntentAnswered) -> Self {
        Event::IntentAnswered(event)
    }
}
impl ::std::convert::From<v6::IntentCanceled> for Event {
    fn from(event: v6::IntentCanceled) -> Self {
        Event::IntentCanceled(event)
    }
}
impl ::std::convert::From<v6::IntentMarkedDone> for Event {
    fn from(event: v6::IntentMarkedDone) -> Self {
        Event::IntentMarkedDone(event)
    }
}
impl ::std::convert::From<v6::IntentProposed> for Event {
    fn from(event: v6::IntentProposed) -> Self {
        Event::IntentProposed(event)
    }
}
impl ::std::convert::From<v6::IntentReopened> for Event {
    fn from(event: v6::IntentReopened) -> Self {
        Event::IntentReopened(event)
    }
}
impl ::std::convert::From<v7::IntentAnswered> for Event {
    fn from(event: v7::IntentAnswered) -> Self {
        Event::V7IntentAnswered(event)
    }
}
impl ::std::convert::From<v7::Proposed> for Event {
    fn from(event: v7::Proposed) -> Self {
        Event::V7Proposed(event)
    }
}
impl ::std::convert::From<v7::RepositorySet> for Event {
    fn from(event: v7::RepositorySet) -> Self {
        Event::V7RepositorySet(event)
    }
}
impl ::std::convert::From<v8::Deprecated> for Event {
    fn from(event: v8::Deprecated) -> Self {
        Event::Deprecated(event)
    }
}
impl ::std::convert::From<v8::Proposed> for Event {
    fn from(event: v8::Proposed) -> Self {
        Event::V8Proposed(event)
    }
}
impl ::std::convert::From<v8::RepositorySet> for Event {
    fn from(event: v8::RepositorySet) -> Self {
        Event::V8RepositorySet(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::Accepted(_) => "v1.Accepted",
            Event::Appended(_) => "v1.Appended",
            Event::Approved(_) => "v1.Approved",
            Event::Noted(_) => "v1.Noted",
            Event::Proposed(_) => "v1.Proposed",
            Event::Recorded(_) => "v1.Recorded",
            Event::Registered(_) => "v1.Registered",
            Event::Rejected(_) => "v1.Rejected",
            Event::RepositorySet(_) => "v1.RepositorySet",
            Event::Sent(_) => "v1.Sent",
            Event::Withdrawn(_) => "v1.Withdrawn",
            Event::V2Accepted(_) => "v2.Accepted",
            Event::KeyAdded(_) => "v2.KeyAdded",
            Event::KeyRemoved(_) => "v2.KeyRemoved",
            Event::V2Rejected(_) => "v2.Rejected",
            Event::V3Recorded(_) => "v3.Recorded",
            Event::V5Proposed(_) => "v5.Proposed",
            Event::IntentAnswered(_) => "v6.IntentAnswered",
            Event::IntentCanceled(_) => "v6.IntentCanceled",
            Event::IntentMarkedDone(_) => "v6.IntentMarkedDone",
            Event::IntentProposed(_) => "v6.IntentProposed",
            Event::IntentReopened(_) => "v6.IntentReopened",
            Event::V7IntentAnswered(_) => "v7.IntentAnswered",
            Event::V7Proposed(_) => "v7.Proposed",
            Event::V7RepositorySet(_) => "v7.RepositorySet",
            Event::Deprecated(_) => "v8.Deprecated",
            Event::V8Proposed(_) => "v8.Proposed",
            Event::V8RepositorySet(_) => "v8.RepositorySet",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::Accepted(_) => 1,
            Event::Appended(_) => 1,
            Event::Approved(_) => 1,
            Event::Noted(_) => 1,
            Event::Proposed(_) => 1,
            Event::Recorded(_) => 1,
            Event::Registered(_) => 1,
            Event::Rejected(_) => 1,
            Event::RepositorySet(_) => 1,
            Event::Sent(_) => 1,
            Event::Withdrawn(_) => 1,
            Event::V2Accepted(_) => 2,
            Event::KeyAdded(_) => 2,
            Event::KeyRemoved(_) => 2,
            Event::V2Rejected(_) => 2,
            Event::V3Recorded(_) => 3,
            Event::V5Proposed(_) => 5,
            Event::IntentAnswered(_) => 6,
            Event::IntentCanceled(_) => 6,
            Event::IntentMarkedDone(_) => 6,
            Event::IntentProposed(_) => 6,
            Event::IntentReopened(_) => 6,
            Event::V7IntentAnswered(_) => 7,
            Event::V7Proposed(_) => 7,
            Event::V7RepositorySet(_) => 7,
            Event::Deprecated(_) => 8,
            Event::V8Proposed(_) => 8,
            Event::V8RepositorySet(_) => 8,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::Accepted(event) => ::serde_json::to_value(event),
            Event::Appended(event) => ::serde_json::to_value(event),
            Event::Approved(event) => ::serde_json::to_value(event),
            Event::Noted(event) => ::serde_json::to_value(event),
            Event::Proposed(event) => ::serde_json::to_value(event),
            Event::Recorded(event) => ::serde_json::to_value(event),
            Event::Registered(event) => ::serde_json::to_value(event),
            Event::Rejected(event) => ::serde_json::to_value(event),
            Event::RepositorySet(event) => ::serde_json::to_value(event),
            Event::Sent(event) => ::serde_json::to_value(event),
            Event::Withdrawn(event) => ::serde_json::to_value(event),
            Event::V2Accepted(event) => ::serde_json::to_value(event),
            Event::KeyAdded(event) => ::serde_json::to_value(event),
            Event::KeyRemoved(event) => ::serde_json::to_value(event),
            Event::V2Rejected(event) => ::serde_json::to_value(event),
            Event::V3Recorded(event) => ::serde_json::to_value(event),
            Event::V5Proposed(event) => ::serde_json::to_value(event),
            Event::IntentAnswered(event) => ::serde_json::to_value(event),
            Event::IntentCanceled(event) => ::serde_json::to_value(event),
            Event::IntentMarkedDone(event) => ::serde_json::to_value(event),
            Event::IntentProposed(event) => ::serde_json::to_value(event),
            Event::IntentReopened(event) => ::serde_json::to_value(event),
            Event::V7IntentAnswered(event) => ::serde_json::to_value(event),
            Event::V7Proposed(event) => ::serde_json::to_value(event),
            Event::V7RepositorySet(event) => ::serde_json::to_value(event),
            Event::Deprecated(event) => ::serde_json::to_value(event),
            Event::V8Proposed(event) => ::serde_json::to_value(event),
            Event::V8RepositorySet(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version. A writer makes its
    /// event from JSON with `write`, which refuses a property that the
    /// version lacks and names its place. It builds a checker for
    /// this one event: for many events, call `check_by`.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// `check`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn check_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<(), ::weir_instance::Refused> {
        checkers.checker(self.name())?.check(&self.args())
    }
    /// Reads the event of `name`, which a store gave, from its
    /// arguments: leaves out each property that the event's version
    /// lacks, at any depth, and holds the rest to the version. A
    /// name of no event is refused, and so are arguments whose rest
    /// the check refuses, as it refuses it. A writer makes its event
    /// with `write`, which refuses a property that this read would
    /// leave out. It builds a checker for this one event: for many
    /// events, call `read_by`.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = ::weir_instance::read(SCHEMA, name, args)?;
        Event::typed(name, args)
    }
    /// `read`, by the checker of `name` that `checkers` hold.
    pub fn read_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = checkers.checker(name)?.read(args)?;
        Event::typed(name, args)
    }
    /// Makes the event of `name`, which a tool means to write, from
    /// its arguments. It refuses a property that the event's version
    /// lacks, at any depth, naming the place of each, and then what
    /// the check refuses. It writes nothing. It builds a checker for
    /// this one event: for many events, call `write_by`.
    pub fn write(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        ::weir_instance::write(SCHEMA, name, &args)?;
        Event::typed(name, args)
    }
    /// `write`, by the checker of `name` that `checkers` hold.
    pub fn write_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        checkers.checker(name)?.write(&args)?;
        Event::typed(name, args)
    }
    /// The event of `name` from arguments that its version takes.
    fn typed(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let unread = || ::weir_instance::Refused::Unread {
            name: name.to_string(),
        };
        match name {
            "v1.Accepted" => {
                ::serde_json::from_value(args).map(Event::Accepted).map_err(|_| unread())
            }
            "v1.Appended" => {
                ::serde_json::from_value(args).map(Event::Appended).map_err(|_| unread())
            }
            "v1.Approved" => {
                ::serde_json::from_value(args).map(Event::Approved).map_err(|_| unread())
            }
            "v1.Noted" => {
                ::serde_json::from_value(args).map(Event::Noted).map_err(|_| unread())
            }
            "v1.Proposed" => {
                ::serde_json::from_value(args).map(Event::Proposed).map_err(|_| unread())
            }
            "v1.Recorded" => {
                ::serde_json::from_value(args).map(Event::Recorded).map_err(|_| unread())
            }
            "v1.Registered" => {
                ::serde_json::from_value(args)
                    .map(Event::Registered)
                    .map_err(|_| unread())
            }
            "v1.Rejected" => {
                ::serde_json::from_value(args).map(Event::Rejected).map_err(|_| unread())
            }
            "v1.RepositorySet" => {
                ::serde_json::from_value(args)
                    .map(Event::RepositorySet)
                    .map_err(|_| unread())
            }
            "v1.Sent" => {
                ::serde_json::from_value(args).map(Event::Sent).map_err(|_| unread())
            }
            "v1.Withdrawn" => {
                ::serde_json::from_value(args)
                    .map(Event::Withdrawn)
                    .map_err(|_| unread())
            }
            "v2.Accepted" => {
                ::serde_json::from_value(args)
                    .map(Event::V2Accepted)
                    .map_err(|_| unread())
            }
            "v2.KeyAdded" => {
                ::serde_json::from_value(args).map(Event::KeyAdded).map_err(|_| unread())
            }
            "v2.KeyRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::KeyRemoved)
                    .map_err(|_| unread())
            }
            "v2.Rejected" => {
                ::serde_json::from_value(args)
                    .map(Event::V2Rejected)
                    .map_err(|_| unread())
            }
            "v3.Recorded" => {
                ::serde_json::from_value(args)
                    .map(Event::V3Recorded)
                    .map_err(|_| unread())
            }
            "v5.Proposed" => {
                ::serde_json::from_value(args)
                    .map(Event::V5Proposed)
                    .map_err(|_| unread())
            }
            "v6.IntentAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::IntentAnswered)
                    .map_err(|_| unread())
            }
            "v6.IntentCanceled" => {
                ::serde_json::from_value(args)
                    .map(Event::IntentCanceled)
                    .map_err(|_| unread())
            }
            "v6.IntentMarkedDone" => {
                ::serde_json::from_value(args)
                    .map(Event::IntentMarkedDone)
                    .map_err(|_| unread())
            }
            "v6.IntentProposed" => {
                ::serde_json::from_value(args)
                    .map(Event::IntentProposed)
                    .map_err(|_| unread())
            }
            "v6.IntentReopened" => {
                ::serde_json::from_value(args)
                    .map(Event::IntentReopened)
                    .map_err(|_| unread())
            }
            "v7.IntentAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::V7IntentAnswered)
                    .map_err(|_| unread())
            }
            "v7.Proposed" => {
                ::serde_json::from_value(args)
                    .map(Event::V7Proposed)
                    .map_err(|_| unread())
            }
            "v7.RepositorySet" => {
                ::serde_json::from_value(args)
                    .map(Event::V7RepositorySet)
                    .map_err(|_| unread())
            }
            "v8.Deprecated" => {
                ::serde_json::from_value(args)
                    .map(Event::Deprecated)
                    .map_err(|_| unread())
            }
            "v8.Proposed" => {
                ::serde_json::from_value(args)
                    .map(Event::V8Proposed)
                    .map_err(|_| unread())
            }
            "v8.RepositorySet" => {
                ::serde_json::from_value(args)
                    .map(Event::V8RepositorySet)
                    .map_err(|_| unread())
            }
            _ => {
                Err(::weir_instance::Refused::Unknown {
                    name: name.to_string(),
                })
            }
        }
    }
    /// LiveStore's input of the event, only once it passes its check.
    /// It builds a checker for this one event: for many events, call
    /// `input_by`.
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(self.unchecked())
    }
    /// `input`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn input_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check_by(checkers)?;
        Ok(self.unchecked())
    }
    /// LiveStore's input of the event, which passed its check.
    fn unchecked(&self) -> ::livestore_schema::EventInput {
        match self {
            Event::Accepted(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Appended(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Approved(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Noted(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Proposed(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Recorded(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Registered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::Rejected(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::RepositorySet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::Sent(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::Withdrawn(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V2Accepted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::KeyAdded(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::KeyRemoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V2Rejected(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V3Recorded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V5Proposed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::IntentAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::IntentCanceled(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::IntentMarkedDone(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::IntentProposed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::IntentReopened(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V7IntentAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V7Proposed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V7RepositorySet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::Deprecated(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V8Proposed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V8RepositorySet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
        }
    }
}
impl ::std::cmp::PartialEq for Event {
    fn eq(&self, other: &Self) -> bool {
        self.name() == other.name() && self.args() == other.args()
    }
}
impl ::std::cmp::Eq for Event {}
impl ::serde::Serialize for Event {
    fn serialize<S: ::serde::Serializer>(
        &self,
        serializer: S,
    ) -> ::std::result::Result<S::Ok, S::Error> {
        use ::serde::ser::SerializeStruct;
        let mut form = serializer.serialize_struct("Event", 2)?;
        form.serialize_field("name", self.name())?;
        form.serialize_field("args", &self.args())?;
        form.end()
    }
}
impl<'de> ::serde::Deserialize<'de> for Event {
    fn deserialize<D: ::serde::Deserializer<'de>>(
        deserializer: D,
    ) -> ::std::result::Result<Self, D::Error> {
        #[derive(::serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Form {
            name: ::std::string::String,
            args: ::serde_json::Value,
        }
        let form = Form::deserialize(deserializer)?;
        Event::read(&form.name, form.args).map_err(::serde::de::Error::custom)
    }
}
