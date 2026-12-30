//! The batches that wait on a person, which boom's judge computes from
//! the tables (`booms-judge-crate-computes-the-batches-that-wait-on-a-person`),
//! at their paths in boom, and the command that accepts them, which
//! names the machine's key as boom's settings say.

pub use boom_judge::batch::*;

use crate::settings::Signing;

/// The command that accepts `batch`, where Boom does not refuse it,
/// naming the key as `signing` says.
pub fn command(batch: &Batch, signing: &Signing) -> Option<String> {
    accept_command([batch], signing)
}

/// The one command that accepts each of `batches` that Boom does not
/// refuse, in one entry that the key signs one time: the head of each
/// narrative and ruling, then `--cause` with the head of each revision,
/// then `--correlation` with the id of each elaboration, each in the order
/// given, and the key as `signing` says; none where
/// Boom refuses each of them.
pub fn accept_command<'a>(
    batches: impl IntoIterator<Item = &'a Batch>,
    signing: &Signing,
) -> Option<String> {
    let mut targets = Vec::new();
    let mut causes = Vec::new();
    let mut elaborations = Vec::new();
    for batch in batches.into_iter().filter(|batch| !batch.refused()) {
        let (list, argument) = match (batch.elaboration(), batch.shape) {
            (Some(id), _) => (&mut elaborations, correlation_argument(id)),
            (None, Shape::Revision) => (&mut causes, format!("--cause {}", batch.head.target())),
            (None, _) => (&mut targets, batch.head.target()),
        };
        if !list.contains(&argument) {
            list.push(argument);
        }
    }
    if targets.is_empty() && causes.is_empty() && elaborations.is_empty() {
        return None;
    }
    let mut command = String::from("boom accept");
    for argument in targets.iter().chain(&causes).chain(&elaborations) {
        command.push(' ');
        command.push_str(argument);
    }
    command.push_str(signing.key_words());
    Some(command)
}

/// The argument that names the correlation id `id` in a command, which a
/// shell gives boom as it is stored: `--correlation <id>`, or
/// `--correlation='<id>'` where the id holds a character that a shell could
/// read or begins with `-`.
pub fn correlation_argument(id: &str) -> String {
    let plain = !id.is_empty()
        && !id.starts_with('-')
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:/@".contains(&byte));
    if plain {
        format!("--correlation {id}")
    } else {
        format!("--correlation='{}'", id.replace('\'', "'\\''"))
    }
}
